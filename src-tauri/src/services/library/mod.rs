pub mod artists;
pub mod artwork;
pub mod badges;
mod browse;
pub mod edit;
pub use browse::{AlbumRow, Browse, Category, GroupRow};
pub mod home;
pub mod lyrics;
mod metadata;
pub use metadata::supported as is_audio;
pub mod playlists;
pub mod profile;
pub mod recap;
mod recovery;
mod scan;
mod similar;
pub mod tags;
#[cfg(test)]
mod tests;
pub mod watch;

use super::queue::{Entry, TrackRef};
use crate::error::AppError;
use rusqlite::{Connection, OpenFlags, OptionalExtension, Row};
use serde::Serialize;
use specta::Type;
use std::{
    path::Path,
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering},
    },
};

pub use scan::Progress;
type Result<T> = std::result::Result<T, AppError>;

pub struct Library {
    writer: Arc<Mutex<Connection>>,
    reader: Mutex<Connection>,
    progress: Mutex<Progress>,
    cancel: AtomicBool,
}

#[derive(Serialize, Type, Clone)]
pub struct Folder {
    pub id: u32,
    pub path: String,
}

#[derive(Clone, Serialize, Type)]
pub struct Track {
    id: u32,
    pub(super) title: String,
    pub(super) artist: String,
    album: Option<String>,
    genre: Option<String>,
    year: Option<u32>,
    date_added: f64,
    modified: f64,
    pub(super) duration_ms: Option<u32>,
    pub(super) missing: bool,
    tag_error: Option<String>,
    custom_tags: String,
}

impl Track {
    fn genre(&self) -> Option<&str> {
        self.genre.as_deref()
    }
    fn year(&self) -> Option<u32> {
        self.year
    }
}

#[derive(Serialize, Type)]
pub struct TrackDetail {
    pub(super) track: Track,
    pub(super) path: String,
    genre: Option<String>,
    year: Option<u32>,
    album_artist: Option<String>,
    track_no: Option<u32>,
    disc_no: Option<u32>,
    date_added: f64,
    modified: f64,
    size: f64,
}

fn track(row: &Row) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get("id")?,
        title: row.get("title")?,
        artist: row.get("artist")?,
        album: row.get("album")?,
        genre: row.get("genre")?,
        year: row.get("year")?,
        date_added: row.get("date_added")?,
        modified: row.get::<_, f64>("mtime")? / 1e9,
        duration_ms: row.get("duration_ms")?,
        missing: row.get("missing")?,
        tag_error: row.get("tag_error")?,
        custom_tags: row.get("custom_tags")?,
    })
}

// SQLite aggregates a JSON array so artist names containing commas stay intact.
fn artist_names(raw: String) -> Vec<String> {
    let mut names: Vec<String> = serde_json::from_str(&raw).unwrap_or_default();
    names.retain(|name| !name.trim().is_empty());
    names.sort_by_cached_key(|name| name.to_lowercase());
    names.dedup_by(|a, b| a.to_lowercase() == b.to_lowercase());
    names
}

// Keep the original path for display and file I/O, including extended paths.
fn key(path: &str) -> String {
    let normalized = path.replace('\\', "/").to_lowercase();
    if let Some(rest) = normalized.strip_prefix("//?/unc/") {
        return format!("//{rest}");
    }
    normalized.trim_start_matches("//?/").to_owned()
}

#[derive(Default, Serialize, Type)]
pub struct FolderImport {
    pub added: u32,
    pub duplicate: u32,
    pub nested: u32,
    pub invalid: u32,
}

impl Library {
    // Open With adds playable queue entries without importing their parent folders.
    pub fn open_files(&self, paths: &[std::path::PathBuf]) -> Result<Vec<TrackRef>> {
        let mut tracks = Vec::new();
        for path in paths {
            if !metadata::supported(path) || !path.is_file() {
                continue;
            }
            let file = metadata::File::inspect(path)?;
            let cached=self.read()?.query_row(
                "SELECT id FROM playable_tracks WHERE path_key=? AND missing=0 AND size=? AND mtime=?",
                (&file.key,file.stamp.0,file.stamp.1),|r|r.get(0)).optional()?;
            let id = if let Some(id) = cached {
                id
            } else {
                let tags = file.read();
                let mut db = self.write()?;
                let tx = db.transaction()?;
                tags.save(&tx)?;
                let id = tx.query_row(
                    "UPDATE tracks SET standalone=NOT in_library WHERE path_key=? RETURNING id",
                    [&tags.file.key],
                    |r| r.get(0),
                )?;
                tx.commit()?;
                id
            };
            tracks.push(TrackRef::Local(id));
        }
        if tracks.is_empty() {
            return Err(AppError::InvalidFile);
        }
        Ok(tracks)
    }

    pub fn new(dir: &Path, writer: Arc<Mutex<Connection>>) -> Result<Self> {
        let reader = Connection::open_with_flags(
            dir.join("tunebox.sqlite3"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
        reader.pragma_update(None, "cache_size", -32768)?;
        Ok(Self {
            writer,
            reader: Mutex::new(reader),
            progress: Mutex::default(),
            cancel: AtomicBool::new(false),
        })
    }

    fn read(&self) -> Result<MutexGuard<'_, Connection>> {
        self.reader.lock().map_err(|_| AppError::Unavailable)
    }

    pub(super) fn write(&self) -> Result<MutexGuard<'_, Connection>> {
        self.writer.lock().map_err(|_| AppError::Unavailable)
    }

    pub fn folders(&self) -> Result<Vec<Folder>> {
        let db = self.read()?;
        let mut stmt = db.prepare("SELECT id,path FROM folders ORDER BY prefix")?;
        Ok(stmt
            .query_map([], |r| {
                Ok(Folder {
                    id: r.get(0)?,
                    path: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Subfolders that were taken out of the library.
    fn excluded(&self) -> Result<Vec<String>> {
        Ok(self
            .read()?
            .prepare("SELECT prefix FROM excluded_folders")?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Whether any song is somewhere below this folder, given as a key with a
    /// slash at the end.
    fn holds(&self, prefix: &str) -> bool {
        // "0" comes right after "/", so this covers all that begins with it.
        let end = format!("{}0", prefix.trim_end_matches('/'));
        self.read().is_ok_and(|db| {
            db.query_row(
                "SELECT EXISTS(SELECT 1 FROM tracks WHERE path_key>=?1 AND path_key<?2)",
                [prefix, &end],
                |r| r.get(0),
            )
            .unwrap_or(true)
        })
    }

    #[cfg(test)]
    pub fn add(&self, root: &Path) -> Result<FolderImport> {
        self.add_folders(&[root.to_owned()])
    }

    pub fn add_folders(&self, roots: &[std::path::PathBuf]) -> Result<FolderImport> {
        let mut report = FolderImport::default();
        let mut candidates = Vec::new();
        for root in roots {
            let Some(path) = root
                .to_str()
                .filter(|_| root.is_absolute() && std::fs::read_dir(root).is_ok())
            else {
                report.invalid += 1;
                continue;
            };
            let prefix = format!("{}/", key(path).trim_end_matches('/'));
            candidates.push((prefix, path));
        }
        // Parents sort before their children, even when Explorer sends children first.
        candidates.sort_unstable();
        let _guard = self.idle()?;
        let mut db = self.write()?;
        let tx = db.transaction()?;
        for (prefix, path) in candidates {
            if tx.execute("DELETE FROM excluded_folders WHERE prefix=?", [&prefix])? > 0 {
                tx.execute(
                    "UPDATE tracks SET in_library=1 WHERE instr(path_key,?)=1 AND missing=0",
                    [&prefix],
                )?;
                report.added += 1;
                continue;
            }
            if tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM excluded_folders WHERE instr(?1,prefix)=1)",
                [&prefix],
                |r| r.get::<_, bool>(0),
            )? {
                report.invalid += 1;
                continue;
            }
            // The trailing separator distinguishes e.g. Music from Music Live.
            let covered: Option<bool> = tx.query_row(
                "SELECT prefix=?1 FROM folders WHERE instr(?1,prefix)=1 ORDER BY length(prefix) DESC LIMIT 1",
                [&prefix], |row| row.get(0)
            ).optional()?;
            match covered {
                Some(true) => report.duplicate += 1,
                Some(false) => report.nested += 1,
                None => {
                    tx.execute(
                        "INSERT INTO folders(path,prefix) VALUES (?,?)",
                        (path, prefix),
                    )?;
                    report.added += 1;
                }
            }
        }
        tx.commit()?;
        Ok(report)
    }

    pub fn stop_scanning(&self, id: u32, subfolder: &str) -> Result<()> {
        let mut progress = self.idle()?;
        let mut db = self.write()?;
        let tx = db.transaction()?;
        let mut prefix: String =
            tx.query_row("SELECT prefix FROM folders WHERE id=?", [id], |r| r.get(0))?;
        if subfolder.is_empty() {
            tx.execute("DELETE FROM folders WHERE id=?", [id])?;
        } else {
            if subfolder
                .split(['/', '\\'])
                .any(|p| matches!(p, "" | "." | ".."))
            {
                return Err(AppError::InvalidFolder);
            }
            prefix.push_str(&key(subfolder));
            prefix.push('/');
        }
        if tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM folders WHERE instr(?1,prefix)=1)",
            [&prefix],
            |r| r.get::<_, bool>(0),
        )? {
            tx.execute("DELETE FROM folders WHERE instr(prefix,?)=1", [&prefix])?;
            tx.execute(
                "DELETE FROM excluded_folders WHERE instr(prefix,?)=1",
                [&prefix],
            )?;
            tx.execute(
                "INSERT OR IGNORE INTO excluded_folders VALUES(?)",
                [&prefix],
            )?;
            tx.execute(
                "UPDATE tracks SET in_library=0 WHERE instr(path_key,?)=1",
                [&prefix],
            )?;
        }
        tx.execute("DELETE FROM excluded_folders WHERE NOT EXISTS (SELECT 1 FROM folders WHERE instr(excluded_folders.prefix,folders.prefix)=1)", [])?;
        tx.commit()?;
        *progress = Progress::default();
        Ok(())
    }

    pub fn remove_missing(&self, ids: &[u32]) -> Result<()> {
        let _guard = self.idle()?;
        // Retain identities for playlists, tags and future move recovery.
        self.write()?.execute(
            "UPDATE tracks SET in_library=0 WHERE missing=1 AND in_library=1
             AND id IN (SELECT value FROM json_each(?))",
            [serde_json::json!(ids).to_string()],
        )?;
        Ok(())
    }

    fn idle(&self) -> Result<MutexGuard<'_, Progress>> {
        let state = self.progress.lock().map_err(|_| AppError::Unavailable)?;
        if state.running {
            return Err(AppError::ScanBusy);
        }
        Ok(state)
    }

    pub fn progress(&self) -> Result<Progress> {
        Ok(self
            .progress
            .lock()
            .map_err(|_| AppError::Unavailable)?
            .clone())
    }

    pub fn cancel(&self) {
        self.cancel.store(true, Ordering::Relaxed);
    }

    pub fn album_artists(&self, name: &str) -> Result<Vec<String>> {
        let db = self.read()?;
        let raw: String = db.query_row(
            "SELECT json_group_array(DISTINCT artist) FROM library_tracks WHERE record_name=?",
            [name],
            |r| r.get(0),
        )?;
        Ok(artist_names(raw))
    }

    pub fn album(&self, id: u32) -> Result<Vec<TrackRef>> {
        let db = self.read()?;
        let mut stmt=db.prepare("SELECT t.id FROM library_tracks t JOIN library_tracks seed ON seed.id=?1
            WHERE t.record_name=seed.record_name AND seed.record_name<>''
            ORDER BY coalesce(t.disc_no,1), t.track_no IS NULL,t.track_no,t.title COLLATE NOCASE,t.id")?;
        Ok(stmt
            .query_map([id], |r| Ok(TrackRef::Local(r.get(0)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn queue_rows(&self, entries: &[Entry]) -> Result<Vec<QueueRow>> {
        let db = self.read()?;
        let mut stmt =
            db.prepare_cached("SELECT title,artist,missing FROM playable_tracks WHERE id=coalesce((SELECT redirect FROM tracks WHERE id=?1),?1)")?;
        entries
            .iter()
            .map(|entry| {
                let TrackRef::Local(id) = entry.track;
                let (title, artist, missing) = stmt
                    .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
                    .optional()?
                    .unwrap_or_else(|| ("Unavailable song".into(), String::new(), true));
                Ok(QueueRow {
                    key: entry.key,
                    track_id: id,
                    title,
                    artist,
                    missing,
                })
            })
            .collect()
    }

    pub fn detail(&self, id: u32) -> Result<Option<TrackDetail>> {
        Ok(self
            .read()?
            .query_row("SELECT * FROM playable_tracks WHERE id=coalesce((SELECT redirect FROM tracks WHERE id=?1),?1)", [id], |r| {
                Ok(TrackDetail {
                    track: track(r)?,
                    path: r.get("path")?,
                    genre: r.get("genre")?,
                    year: r.get("year")?,
                    album_artist: r.get("album_artist")?,
                    track_no: r.get("track_no")?,
                    disc_no: r.get("disc_no")?,
                    date_added: r.get("date_added")?,
                    modified: r.get::<_, f64>("mtime")? / 1e9,
                    size: r.get("size")?,
                })
            })
            .optional()?)
    }
}

#[derive(Serialize, Type)]
pub struct QueueRow {
    key: u32,
    track_id: u32,
    title: String,
    artist: String,
    missing: bool,
}

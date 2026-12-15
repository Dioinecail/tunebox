mod metadata;
mod scan;
#[cfg(test)]
mod tests;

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

#[derive(Serialize, Type)]
pub struct Track {
    id: u32,
    pub(super) title: String,
    pub(super) artist: String,
    album: Option<String>,
    pub(super) duration_ms: Option<u32>,
    pub(super) missing: bool,
    tag_error: Option<String>,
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
        duration_ms: row.get("duration_ms")?,
        missing: row.get("missing")?,
        tag_error: row.get("tag_error")?,
    })
}

// Keep the original path for display and file I/O, including extended paths.
fn key(path: &str) -> String {
    let normalized = path.replace('\\', "/").to_lowercase();
    if let Some(rest) = normalized.strip_prefix("//?/unc/") {
        return format!("//{rest}");
    }
    normalized.trim_start_matches("//?/").to_owned()
}

const FILTER: &str = "FROM library_tracks WHERE
    (?1 IS NULL OR instr(path_key, (SELECT prefix FROM folders WHERE id=?1))=1)
    AND (?2='' OR instr(lower(title),lower(?2)) OR instr(lower(artist),lower(?2))
         OR instr(lower(album),lower(?2)))";

impl Library {
    pub fn new(dir: &Path, writer: Arc<Mutex<Connection>>) -> Result<Self> {
        let reader = Connection::open_with_flags(
            dir.join("tunebox.sqlite3"),
            OpenFlags::SQLITE_OPEN_READ_ONLY,
        )?;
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

    pub fn add(&self, root: &Path) -> Result<()> {
        if !root.is_dir() || !root.is_absolute() {
            return Err(AppError::InvalidFolder);
        }
        let path = root.to_str().ok_or(AppError::InvalidFolder)?;
        let prefix = format!("{}/", key(path).trim_end_matches('/'));
        let _guard = self.idle()?;
        self.write()?.execute(
            "INSERT INTO folders(path,prefix) VALUES (?1,?2)
            ON CONFLICT(prefix) DO UPDATE SET path=excluded.path",
            [path, &prefix],
        )?;
        Ok(())
    }

    pub fn remove(&self, id: u32) -> Result<()> {
        let mut progress = self.idle()?;
        self.write()?
            .execute("DELETE FROM folders WHERE id=?1", [id])?;
        *progress = Progress::default();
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

    pub fn count(&self, folder: Option<u32>, query: &str) -> Result<u32> {
        Ok(self
            .read()?
            .query_row(&format!("SELECT count(*) {FILTER}"), (folder, query), |r| {
                r.get(0)
            })?)
    }

    pub fn selection(&self, folder: Option<u32>, query: &str) -> Result<Vec<TrackRef>> {
        let db = self.read()?;
        let mut stmt = db.prepare(&format!(
            "SELECT id {FILTER} ORDER BY title COLLATE NOCASE,id"
        ))?;
        Ok(stmt
            .query_map((folder, query), |r| Ok(TrackRef::Local(r.get(0)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn album(&self, id: u32) -> Result<Vec<TrackRef>> {
        let db = self.read()?;
        let mut stmt=db.prepare("SELECT t.id FROM library_tracks t JOIN library_tracks seed ON seed.id=?1
            WHERE t.album=seed.album COLLATE NOCASE AND seed.album<>''
            AND coalesce(nullif(t.album_artist,''),t.artist)=coalesce(nullif(seed.album_artist,''),seed.artist) COLLATE NOCASE
            ORDER BY coalesce(t.disc_no,1), t.track_no NULLS LAST,t.title COLLATE NOCASE,t.id")?;
        Ok(stmt
            .query_map([id], |r| Ok(TrackRef::Local(r.get(0)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn queue_rows(&self, entries: &[Entry]) -> Result<Vec<QueueRow>> {
        let db = self.read()?;
        let mut stmt =
            db.prepare_cached("SELECT title,artist,missing FROM library_tracks WHERE id=?")?;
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
                    title,
                    artist,
                    missing,
                })
            })
            .collect()
    }

    pub fn tracks(
        &self,
        folder: Option<u32>,
        query: &str,
        offset: u32,
        limit: u32,
    ) -> Result<Vec<Track>> {
        let db = self.read()?;
        let mut stmt = db.prepare_cached(&format!(
            "SELECT id,title,artist,album,duration_ms,missing,tag_error
            {FILTER} ORDER BY title COLLATE NOCASE,id LIMIT ?3 OFFSET ?4"
        ))?;
        Ok(stmt
            .query_map((folder, query, limit.min(250), offset), track)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn detail(&self, id: u32) -> Result<Option<TrackDetail>> {
        Ok(self
            .read()?
            .query_row("SELECT * FROM library_tracks WHERE id=?1", [id], |r| {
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
    title: String,
    artist: String,
    missing: bool,
}

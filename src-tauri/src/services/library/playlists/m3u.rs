use super::{AppError, Library, Result, append, create, musicbee};
use crate::services::library::{key, metadata};
use std::{
    collections::HashMap,
    fs,
    io::Write,
    path::{Path, PathBuf},
};

fn extension(path: &Path) -> Result<bool> {
    match path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase()
        .as_str()
    {
        "m3u" => Ok(false),
        "m3u8" => Ok(true),
        _ => Err(AppError::InvalidFile),
    }
}

/// The song a playlist line points to.
fn local(line: &str, base: &Path) -> Result<Option<PathBuf>> {
    // Only local audio paths. Never follow stream URLs or network shares
    // supplied by an imported playlist.
    if line.contains("://") || line.starts_with(['\\', '/']) || line.contains('\0') {
        return Ok(None);
    }
    let path = Path::new(line);
    if !metadata::supported(path) || (!path.is_absolute() && line.contains(':')) {
        return Ok(None);
    }
    Ok(Some(std::path::absolute(base.join(path))?))
}

fn paths(file: &Path) -> Result<Vec<PathBuf>> {
    let base = file.parent().ok_or(AppError::InvalidFile)?;
    let mut paths = Vec::new();
    if file
        .extension()
        .is_some_and(|ext| ext.eq_ignore_ascii_case("mbp"))
    {
        for song in musicbee::songs(file)? {
            paths.extend(local(&song, base)?);
        }
        if paths.is_empty() {
            return Err(AppError::InvalidFile);
        }
        return Ok(paths);
    }
    let strict = extension(file)?;
    if fs::metadata(file)?.len() > 16 * 1024 * 1024 {
        return Err(AppError::InvalidFile);
    }
    let bytes = fs::read(file)?;
    let text = match std::str::from_utf8(&bytes) {
        Ok(s) => s.into(),
        Err(_) if !strict => encoding_rs::WINDOWS_1252.decode(&bytes).0,
        _ => return Err(AppError::InvalidFile),
    };
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        paths.extend(local(line.trim_matches('"'), base)?);
    }
    if paths.is_empty() {
        return Err(AppError::InvalidFile);
    }
    Ok(paths)
}

enum Source {
    Known,
    New(Box<metadata::Tags>),
    Absent,
}

impl Library {
    fn known(&self, file: &metadata::File) -> Result<bool> {
        Ok(self.read()?.query_row(
            "SELECT EXISTS(SELECT 1 FROM tracks WHERE path_key=? AND missing=0 AND size=? AND mtime=?)",
            (&file.key, file.stamp.0, file.stamp.1),
            |r| r.get(0),
        )?)
    }

    pub fn import_playlist(&self, file: &Path) -> Result<u32> {
        let paths = paths(file)?;
        // Read tags once per unique file, before opening the write transaction.
        // Songs the library already knows don't need reading at all.
        let mut sources = HashMap::new();
        let mut order = Vec::new();
        for path in paths {
            let original = path.to_str().ok_or(AppError::InvalidFile)?.to_owned();
            let normalized = key(&original);
            order.push(normalized.clone());
            if sources.contains_key(&normalized) {
                continue;
            }
            let source = match metadata::File::inspect(&path) {
                Ok(file) if self.known(&file)? => Source::Known,
                Ok(file) => Source::New(Box::new(file.read())),
                Err(_) => Source::Absent,
            };
            sources.insert(normalized, (original, source));
        }
        let _idle = self.idle()?;
        let mut db = self.write()?;
        let tx = db.transaction()?;
        let base = file
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("Imported")
            .chars()
            .take(86)
            .collect::<String>();
        let mut name = base.clone();
        let mut suffix = 2;
        while tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM playlists WHERE name_key=?)",
            [name.trim().to_lowercase()],
            |r| r.get::<_, bool>(0),
        )? {
            name = format!("{base} ({suffix})");
            suffix += 1;
        }
        let id = create(&tx, &name)?;
        let mut ids = HashMap::new();
        for (normalized, (path, source)) in sources {
            match source {
                Source::Known => {}
                Source::New(tags) => tags.save(&tx)?,
                Source::Absent => {
                    let title = Path::new(&path)
                        .file_stem()
                        .unwrap_or_default()
                        .to_string_lossy();
                    tx.execute(
                        "INSERT INTO tracks(path,path_key,title,artist,missing,size,mtime)
                        VALUES(?,?,?,'Unknown Artist',1,0,0) ON CONFLICT(path_key) DO NOTHING",
                        (&path, &normalized, title.as_ref()),
                    )?;
                }
            }
            let track:u32=tx.query_row("UPDATE tracks SET standalone=NOT in_library,pending_move=0 WHERE path_key=? RETURNING id",[&normalized],|r|r.get(0))?;
            ids.insert(normalized, track);
        }
        append(&tx, id, &order.iter().map(|k| ids[k]).collect::<Vec<_>>())?;
        tx.commit()?;
        Ok(id)
    }

    pub fn export_playlist(&self, id: u32, file: &Path) -> Result<()> {
        extension(file)?;
        let base = file.parent().ok_or(AppError::InvalidFile)?;
        let entries = self.playlist_entries(id)?;
        if entries.is_empty() {
            return Err(AppError::StaleSelection);
        }
        let mut temp = tempfile::NamedTempFile::new_in(base)?;
        writeln!(temp, "#EXTM3U")?;
        for row in entries {
            let path = Path::new(&row.path);
            if let Ok(relative) = path.strip_prefix(base) {
                writeln!(temp, ".\\{}", relative.display())?;
            } else {
                writeln!(temp, "{}", path.display())?;
            }
        }
        temp.flush()?;
        temp.persist(file).map_err(|e| e.error)?;
        Ok(())
    }
}

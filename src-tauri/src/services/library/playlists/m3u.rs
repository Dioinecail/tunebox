use super::{AppError, Library, Result, append, create};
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

fn paths(file: &Path) -> Result<Vec<PathBuf>> {
    let strict = extension(file)?;
    let base = file.parent().ok_or(AppError::InvalidFile)?;
    if fs::metadata(file)?.len() > 16 * 1024 * 1024 {
        return Err(AppError::InvalidFile);
    }
    let bytes = fs::read(file)?;
    let text = match std::str::from_utf8(&bytes) {
        Ok(s) => s.into(),
        Err(_) if !strict => encoding_rs::WINDOWS_1252.decode(&bytes).0,
        _ => return Err(AppError::InvalidFile),
    };
    let mut paths = Vec::new();
    for line in text.trim_start_matches('\u{feff}').lines().map(str::trim) {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let line = line.trim_matches('"');
        // Only local audio paths. Never follow stream URLs or network shares
        // supplied by an imported playlist.
        if line.contains("://") || line.starts_with(['\\', '/']) || line.contains('\0') {
            continue;
        }
        let path = Path::new(line);
        if !metadata::supported(path) || (!path.is_absolute() && line.contains(':')) {
            continue;
        }
        let absolute = std::path::absolute(base.join(path))?;
        paths.push(absolute);
    }
    if paths.is_empty() {
        return Err(AppError::InvalidFile);
    }
    Ok(paths)
}

impl Library {
    pub fn import_playlist(&self, file: &Path) -> Result<u32> {
        let paths = paths(file)?;
        // Read tags once per unique file, before opening the write transaction.
        let mut sources = HashMap::new();
        let mut order = Vec::new();
        for path in paths {
            let original = path.to_str().ok_or(AppError::InvalidFile)?.to_owned();
            let normalized = key(&original);
            order.push(normalized.clone());
            sources.entry(normalized).or_insert_with(|| {
                let tags = metadata::File::inspect(&path)
                    .ok()
                    .map(metadata::File::read);
                (original, tags)
            });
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
        for (normalized, (path, tags)) in sources {
            if let Some(tags) = tags {
                let unchanged=tx.query_row("SELECT EXISTS(SELECT 1 FROM tracks WHERE path_key=? AND missing=0 AND size=? AND mtime=?)",
                    (&normalized,tags.file.stamp.0,tags.file.stamp.1),|r|r.get::<_,bool>(0))?;
                if !unchanged {
                    tags.save(&tx)?;
                }
            } else {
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

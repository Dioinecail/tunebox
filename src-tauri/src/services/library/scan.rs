use super::{
    Library, Result, key,
    metadata::{self, File},
};
use crate::error::AppError;
use jwalk::{Parallelism, WalkDir};
use rayon::prelude::*;
use serde::Serialize;
use specta::Type;
use std::{
    collections::HashMap,
    fs,
    io::Read,
    sync::{
        Arc,
        atomic::{AtomicU64, Ordering},
    },
    time::{Duration, Instant},
};

#[derive(Default, Clone, Serialize, Type)]
pub struct Progress {
    pub running: bool,
    pub cancelled: bool,
    pub hashing: bool,
    /// Songs expected, or zero until a new folder has been counted.
    pub total: u32,
    /// Songs whose contents still need a fingerprint when hashing starts.
    pub to_hash: u32,
    pub scanned: u32,
    pub updated: u32,
    pub hashed: u32,
    pub relinked: u32,
    pub warnings: u32,
    pub issues: Vec<String>,
}

impl Progress {
    fn warn(&mut self, issue: String) {
        tracing::warn!(%issue);
        self.warnings += 1;
        if self.issues.len() < 10 {
            self.issues.push(issue);
        }
    }
}

// Count a new folder on its own thread. The import can then show a percentage
// without waiting for a second walk of a slow drive before it starts.
struct Counter(Arc<AtomicU64>);

impl Counter {
    const PENDING: u64 = u64::MAX;

    fn start(roots: Vec<String>, known: u32) -> Self {
        let count = Arc::new(AtomicU64::new(Self::PENDING));
        let shared = count.clone();
        let _ = std::thread::Builder::new()
            .name("import-count".into())
            .spawn(move || {
                let mut found = u64::from(known);
                for root in roots {
                    for entry in WalkDir::new(root).skip_hidden(false).into_iter().flatten() {
                        // Nobody is listening once the scan has ended.
                        if Arc::strong_count(&shared) == 1 {
                            return;
                        }
                        if entry.file_type().is_file() && metadata::supported(&entry.path()) {
                            found += 1;
                        }
                    }
                }
                shared.store(found, Ordering::Release);
            });
        Self(count)
    }

    fn total(&self) -> u32 {
        match self.0.load(Ordering::Acquire) {
            Self::PENDING => 0,
            n => n.min(u64::from(u32::MAX)) as u32,
        }
    }
}

struct Known {
    id: u32,
    stamp: (u64, i64),
    missing: bool,
}

impl Library {
    fn cancelled(&self) -> bool {
        self.cancel.load(Ordering::Relaxed)
    }

    pub fn scan(&self, notify: impl Fn(&Progress)) -> Result<Vec<u32>> {
        let mut state = Progress {
            running: true,
            ..Default::default()
        };
        {
            let mut guard = self.idle()?;
            self.cancel.store(false, Ordering::Relaxed);
            *guard = state.clone();
        }
        notify(&state);
        let mut last = Instant::now();
        let mut publish = |p: &Progress| {
            if last.elapsed() >= Duration::from_millis(150) || !p.running {
                *self.progress.lock().unwrap() = p.clone();
                notify(p);
                last = Instant::now();
            }
        };
        let mut missing = Vec::new();
        let result = self.run_scan(&mut state, &mut publish, &mut missing);
        if let Err(e) = &result {
            state.warn(e.to_string());
        }
        state.cancelled = self.cancelled();
        state.running = false;
        state.hashing = false;
        publish(&state);
        result?;
        Ok(if state.cancelled { Vec::new() } else { missing })
    }

    fn run_scan(
        &self,
        state: &mut Progress,
        publish: &mut impl FnMut(&Progress),
        missing: &mut Vec<u32>,
    ) -> Result<()> {
        let excluded = {
            let db = self.read()?;
            db.prepare("SELECT prefix FROM excluded_folders")?
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<std::collections::HashSet<_>>>()?
        };
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(4)
            .build()
            .map_err(|e| AppError::Storage(std::io::Error::other(e)))?;
        let mut completed = Vec::<String>::new();
        let mut absent_roots = Vec::new();
        let counter = self.count_songs()?;
        for root in self.folders()? {
            if self.cancelled() {
                return Ok(());
            }
            let prefix = format!("{}/", key(&root.path).trim_end_matches('/'));
            if completed.iter().any(|parent| prefix.starts_with(parent)) {
                continue;
            }
            if let Err(e) = fs::read_dir(&root.path) {
                // A renamed root with an accessible parent can participate in
                // verified moves. Never infer missing songs from an offline drive.
                if e.kind() == std::io::ErrorKind::NotFound
                    && std::path::Path::new(&root.path)
                        .parent()
                        .is_some_and(|p| fs::read_dir(p).is_ok())
                {
                    absent_roots.push(prefix);
                }
                state.warn(format!("{}: {e}", root.path));
                continue;
            }
            let mut remaining: HashMap<String, Known> = {
                let db = self.read()?;
                let mut stmt = db.prepare(
                    "SELECT path_key,id,size,mtime,missing FROM library_tracks WHERE instr(path_key,?1)=1",
                )?;
                stmt.query_map([&prefix], |r| {
                    Ok((
                        r.get(0)?,
                        Known {
                            id: r.get(1)?,
                            stamp: (r.get(2)?, r.get(3)?),
                            missing: r.get(4)?,
                        },
                    ))
                })?
                .collect::<rusqlite::Result<_>>()?
            };
            let mut complete = true;
            let mut files = Vec::with_capacity(128);
            let skip = excluded.clone();
            let walk = WalkDir::new(&root.path)
                .skip_hidden(false)
                .process_read_dir(move |_, _, _, entries| {
                    if skip.is_empty() {
                        return;
                    }
                    for entry in entries.iter_mut().flatten() {
                        if entry.file_type().is_dir()
                            && skip.contains(&(key(&entry.path().to_string_lossy()) + "/"))
                        {
                            entry.read_children_path = None;
                        }
                    }
                })
                .parallelism(Parallelism::RayonNewPool(2));
            for entry in walk {
                if self.cancelled() {
                    return Ok(());
                }
                let entry = match entry {
                    Ok(e) => e,
                    Err(e) => {
                        state.warn(e.to_string());
                        complete = false;
                        continue;
                    }
                };
                if let Some(error) = entry.read_children_error.as_ref() {
                    state.warn(error.to_string());
                    complete = false;
                }
                if !entry.file_type().is_file() {
                    continue;
                }
                let path = entry.path();
                if !metadata::supported(&path) {
                    continue;
                }
                state.scanned += 1;
                state.total = counter.total().max(state.total);
                let file = match File::inspect(&path) {
                    Ok(file) => file,
                    Err(e) => {
                        state.warn(format!("{}: {e}", path.display()));
                        complete = false;
                        continue;
                    }
                };
                if !remaining
                    .remove(&file.key)
                    .is_some_and(|old| old.stamp == file.stamp && !old.missing)
                {
                    files.push(file);
                }
                if files.len() == 128 {
                    self.store_batch(&pool, &mut files, state)?;
                }
                publish(state);
            }
            self.store_batch(&pool, &mut files, state)?;
            // Never infer deletions from a partial traversal or an offline root.
            if complete && fs::read_dir(&root.path).is_ok() && !self.cancelled() {
                let mut writer = self.write()?;
                let tx = writer.transaction()?;
                for old in remaining.values().filter(|r| !r.missing) {
                    if self.cancelled() {
                        return Ok(());
                    }
                    tx.prepare_cached("UPDATE tracks SET missing=1 WHERE id=?")?
                        .execute([old.id])?;
                }
                tx.commit()?;
                missing.extend(remaining.values().map(|old| old.id));
                completed.push(prefix);
            }
        }
        state.total = state.scanned;
        state.to_hash = self.read()?.query_row(
            "SELECT count(*) FROM library_tracks WHERE content_hash IS NULL AND missing=0",
            [],
            |r| r.get(0),
        )?;
        state.hashing = true;
        self.hash_pending(state, publish)?;
        if !self.cancelled() {
            state.relinked = self.reconcile_moves(&absent_roots)?;
            // Offer only verified absences that survived move reconciliation.
            if !missing.is_empty() {
                let db = self.read()?;
                *missing = db.prepare("SELECT id FROM library_tracks WHERE missing=1 AND id IN (SELECT value FROM json_each(?))")?
                    .query_map([serde_json::json!(missing).to_string()], |r| r.get(0))?
                    .collect::<rusqlite::Result<_>>()?;
            }
        }
        Ok(())
    }

    // Folders already in the library know their size. Only walk the new ones.
    fn count_songs(&self) -> Result<Counter> {
        let mut known = 0;
        let mut new = Vec::new();
        for root in self.folders()? {
            let prefix = format!("{}/", key(&root.path).trim_end_matches('/'));
            let songs: u32 = self.read()?.query_row(
                "SELECT count(*) FROM tracks WHERE instr(path_key,?1)=1 AND missing=0",
                [&prefix],
                |r| r.get(0),
            )?;
            if songs == 0 {
                new.push(root.path);
            }
            known += songs;
        }
        Ok(Counter::start(new, known))
    }

    fn store_batch(
        &self,
        pool: &rayon::ThreadPool,
        files: &mut Vec<File>,
        state: &mut Progress,
    ) -> Result<()> {
        if files.is_empty() {
            return Ok(());
        }
        let tags = pool.install(|| {
            files
                .par_drain(..)
                .filter(|_| !self.cancelled())
                .map(File::read)
                .collect::<Vec<_>>()
        });
        if self.cancelled() {
            return Ok(());
        }
        let mut writer = self.write()?;
        let tx = writer.transaction()?;
        for tag in tags {
            if let Some(e) = &tag.error {
                state.warn(format!("{}: {e}", tag.file.path));
            }
            tag.save(&tx)?;
            state.updated += 1;
        }
        tx.commit()?;
        Ok(())
    }

    // Run after metadata is visible. Never hold a DB lock while reading audio.
    fn hash_pending(
        &self,
        state: &mut Progress,
        publish: &mut impl FnMut(&Progress),
    ) -> Result<()> {
        let mut cursor = 0u32;
        let mut buffer = vec![0; 256 * 1024];
        while !self.cancelled() {
            let batch = {
                let db = self.read()?;
                let mut stmt = db.prepare(
                    "SELECT id,path,size,mtime FROM library_tracks
                    WHERE id>? AND content_hash IS NULL AND missing=0 ORDER BY id LIMIT 64",
                )?;
                stmt.query_map([cursor], |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        r.get::<_, String>(1)?,
                        (r.get::<_, u64>(2)?, r.get::<_, i64>(3)?),
                    ))
                })?
                .collect::<rusqlite::Result<Vec<_>>>()?
            };
            if batch.is_empty() {
                break;
            }
            let mut hashes = Vec::new();
            for (id, path, expected) in batch {
                cursor = id;
                let result = (|| -> std::io::Result<_> {
                    let mut file = fs::File::open(&path)?;
                    let mut hash = blake3::Hasher::new();
                    while !self.cancelled() {
                        let n = file.read(&mut buffer)?;
                        if n == 0 {
                            break;
                        }
                        hash.update(&buffer[..n]);
                    }
                    Ok((metadata::stamp(&file.metadata()?)?, hash.finalize()))
                })();
                if self.cancelled() {
                    return Ok(());
                }
                match result {
                    Ok((stamp, hash)) if stamp == expected => {
                        hashes.push((id, hash));
                        state.hashed += 1;
                    }
                    Ok(_) => state.warn(format!("{path}: changed during scan")),
                    Err(e) => state.warn(format!("{path}: {e}")),
                }
                publish(state);
            }
            let mut writer = self.write()?;
            let tx = writer.transaction()?;
            for (id, hash) in hashes {
                tx.prepare_cached("UPDATE tracks SET content_hash=? WHERE id=?")?
                    .execute((hash.as_bytes(), id))?;
            }
            tx.commit()?;
        }
        Ok(())
    }
}

use super::{Library, Progress, key, metadata};
use crate::error::AppError;
use notify::{
    Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher,
    event::{ModifyKind, RenameMode},
};
use std::{
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    time::{Duration, Instant},
};

// Copying an album or a slow download should end in one scan, not in many.
const QUIET: Duration = Duration::from_secs(2);
const MAX_WAIT: Duration = Duration::from_secs(30);

#[derive(Default)]
struct Signals {
    /// Watch the folders anew, for example because the list has changed.
    rearm: AtomicBool,
    /// Scan right away.
    asked: AtomicBool,
    /// Scan once the changes have settled.
    changed: AtomicBool,
    /// The first change since the last scan, for the log.
    cause: Mutex<Option<PathBuf>>,
    stop: AtomicBool,
}

/// Scans the music folders at launch and when something in them changes. It
/// sleeps in between: there are no scans on a schedule.
pub struct LiveUpdates {
    wake: SyncSender<()>,
    signals: Arc<Signals>,
}

impl Drop for LiveUpdates {
    fn drop(&mut self) {
        self.signals.stop.store(true, Ordering::Release);
        let _ = self.wake.try_send(());
    }
}

fn picture(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s.to_ascii_lowercase().as_str(),
            "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp"
        )
    })
}

/// Whether a change can make a difference to the library.
fn matters(library: &Library, excluded: &[String], kind: &EventKind, path: &Path) -> bool {
    let place = key(&path.to_string_lossy()) + "/";
    if excluded.iter().any(|dir| place.starts_with(dir)) {
        return false;
    }
    if metadata::supported(path) || picture(path) {
        return true;
    }
    match kind {
        // What is gone can't be looked at. It was a folder if songs were in it.
        EventKind::Remove(_) | EventKind::Modify(ModifyKind::Name(RenameMode::From)) => {
            library.holds(&place)
        }
        EventKind::Create(_) | EventKind::Modify(ModifyKind::Name(_)) => path.is_dir(),
        // A folder also changes with everything in it, which is reported itself.
        EventKind::Modify(_) | EventKind::Access(_) => false,
        _ => true,
    }
}

fn subscribe(
    library: &Arc<Library>,
    mut excluded: Vec<String>,
    wake: SyncSender<()>,
    signals: Arc<Signals>,
) -> Option<RecommendedWatcher> {
    let folders = library.folders().ok()?;
    excluded.extend(library.excluded().ok()?);
    let known = library.clone();
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        match event {
            Ok(e) if matches!(e.kind, EventKind::Access(_)) => return,
            Ok(e) if !e.need_rescan() => {
                let Some(path) = e
                    .paths
                    .iter()
                    .find(|p| matters(&known, &excluded, &e.kind, p))
                else {
                    return;
                };
                if let Ok(mut cause) = signals.cause.lock() {
                    cause.get_or_insert_with(|| path.clone());
                }
            }
            _ => signals.rearm.store(true, Ordering::Release),
        }
        signals.changed.store(true, Ordering::Release);
        // A single queued signal covers all intervening events, including overflow.
        let _ = wake.try_send(());
    })
    .map_err(|e| tracing::warn!(%e,"Live updates unavailable; use Rescan"))
    .ok()?;
    for folder in folders {
        if let Err(e) = watcher.watch(folder.path.as_ref(), RecursiveMode::Recursive) {
            tracing::warn!(%e,"Folder watch unavailable; use Rescan");
        }
    }
    Some(watcher)
}

impl LiveUpdates {
    /// Watches the current folders and scans them right away.
    pub fn refresh(&self) {
        self.signals.asked.store(true, Ordering::Release);
        self.renew();
    }

    /// Watches the current folders without scanning them.
    pub fn renew(&self) {
        self.signals.rearm.store(true, Ordering::Release);
        let _ = self.wake.try_send(());
    }

    pub fn start(
        library: Arc<Library>,
        excluded: Vec<PathBuf>,
        publish: impl Fn(&Progress) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel(1);
        let signals = Arc::new(Signals {
            rearm: true.into(),
            asked: true.into(),
            ..Default::default()
        });
        let service = Self {
            wake: tx.clone(),
            signals: signals.clone(),
        };
        let excluded: Vec<String> = excluded
            .iter()
            .map(|dir| key(&dir.to_string_lossy()) + "/")
            .collect();
        std::thread::Builder::new()
            .name("library-watch".into())
            .spawn(move || {
                let mut _watcher = None;
                // When the first change came and when to scan for it.
                let mut pending: Option<(Instant, Instant)> = None;
                while !signals.stop.load(Ordering::Acquire) {
                    if signals.rearm.swap(false, Ordering::AcqRel) {
                        _watcher =
                            subscribe(&library, excluded.clone(), tx.clone(), signals.clone());
                    }
                    let now = Instant::now();
                    if signals.changed.swap(false, Ordering::AcqRel) {
                        let first = pending.map_or(now, |(first, _)| first);
                        pending = Some((first, (now + QUIET).min(first + MAX_WAIT)));
                    }
                    if signals.asked.swap(false, Ordering::AcqRel) {
                        pending = Some((now, now));
                    }
                    if pending.is_some_and(|(_, due)| now >= due) {
                        pending = None;
                        let cause = signals.cause.lock().ok().and_then(|mut c| c.take());
                        if !library.folders().is_ok_and(|f| f.is_empty()) {
                            if matches!(library.scan(&publish), Err(AppError::ScanBusy)) {
                                let now = Instant::now();
                                pending = Some((now, now + QUIET));
                            } else if let Ok(p) = library.progress() {
                                tracing::info!(
                                    ?cause,
                                    scanned = p.scanned,
                                    updated = p.updated,
                                    "Scanned the music"
                                );
                            }
                        }
                        // Look at what has come in meanwhile before going to sleep.
                        continue;
                    }
                    if let Some((_, due)) = pending {
                        let _ = rx.recv_timeout(due.saturating_duration_since(now));
                    } else if rx.recv().is_err() {
                        break;
                    }
                }
            })?;
        Ok(service)
    }
}

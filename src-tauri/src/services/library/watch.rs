use super::{Library, Progress};
use crate::error::AppError;
use notify::{Event, EventKind, RecommendedWatcher, RecursiveMode, Watcher};
use std::{
    path::PathBuf,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, SyncSender},
    },
    time::{Duration, Instant},
};

const QUIET: Duration = Duration::from_millis(600);
const MAX_WAIT: Duration = Duration::from_secs(5);
// Some Windows drivers lose an entire buffer without emitting a rescan flag.
const SAFETY_SCAN: Duration = Duration::from_secs(15 * 60);

#[derive(Default)]
struct Signals {
    rearm: AtomicBool,
    stop: AtomicBool,
}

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

fn subscribe(
    library: &Library,
    excluded: Vec<PathBuf>,
    wake: SyncSender<()>,
    signals: Arc<Signals>,
) -> Option<RecommendedWatcher> {
    let mut watcher = notify::recommended_watcher(move |event: notify::Result<Event>| {
        match event {
            Ok(e) if !e.need_rescan() => {
                if matches!(e.kind, EventKind::Access(_))
                    || (!e.paths.is_empty()
                        && e.paths
                            .iter()
                            .all(|p| excluded.iter().any(|dir| p.starts_with(dir))))
                {
                    return;
                }
            }
            _ => signals.rearm.store(true, Ordering::Release),
        }
        // A single queued signal covers all intervening events, including overflow.
        let _ = wake.try_send(());
    })
    .map_err(|e| tracing::warn!(%e,"Live updates unavailable; use Rescan"))
    .ok()?;
    for folder in library.folders().ok()? {
        if let Err(e) = watcher.watch(folder.path.as_ref(), RecursiveMode::Recursive) {
            tracing::warn!(%e,"Folder watch unavailable; use Rescan");
        }
    }
    Some(watcher)
}

impl LiveUpdates {
    pub fn refresh(&self) {
        self.signals.rearm.store(true, Ordering::Release);
        let _ = self.wake.try_send(());
    }

    pub fn start(
        library: Arc<Library>,
        excluded: Vec<PathBuf>,
        publish: impl Fn(&Progress) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel(1);
        let signals = Arc::new(Signals::default());
        let service = Self {
            wake: tx.clone(),
            signals: signals.clone(),
        };
        std::thread::Builder::new()
            .name("library-watch".into())
            .spawn(move || {
                let mut _watcher = None;
                let mut safety = Instant::now();
                let mut pending = None;
                let mut due = safety;
                while !signals.stop.load(Ordering::Acquire) {
                    let now = Instant::now();
                    if signals.rearm.swap(false, Ordering::AcqRel) || now >= safety {
                        _watcher =
                            subscribe(&library, excluded.clone(), tx.clone(), signals.clone());
                        safety = now + SAFETY_SCAN;
                        if pending.is_none() && library.folders().is_ok_and(|f| !f.is_empty()) {
                            pending = Some(now);
                            due = now + QUIET;
                        }
                    }
                    if pending.is_some() && now >= due {
                        if matches!(library.scan(&publish), Err(AppError::ScanBusy)) {
                            pending = Some(Instant::now());
                            due = Instant::now() + QUIET;
                        } else {
                            pending = None;
                        }
                    }
                    let next = if pending.is_some() {
                        due.min(safety)
                    } else {
                        safety
                    };
                    if rx
                        .recv_timeout(next.saturating_duration_since(Instant::now()))
                        .is_ok()
                    {
                        let now = Instant::now();
                        due = (now + QUIET).min(*pending.get_or_insert(now) + MAX_WAIT);
                    }
                }
            })?;
        Ok(service)
    }
}

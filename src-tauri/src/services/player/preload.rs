use super::{CurrentTrack, Entry, Library, Source, TrackRef};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc::{self, Receiver, SyncSender},
};

pub(super) struct Prepared {
    pub source: Source,
    pub track: CurrentTrack,
}

struct Request {
    entry: Entry,
    rate: u32,
    cancel: Arc<AtomicBool>,
    reply: SyncSender<Prepared>,
}

pub(super) struct Pending {
    pub entry: Entry,
    cancel: Arc<AtomicBool>,
    rx: Receiver<Prepared>,
    pub ready: Option<Prepared>,
    // Absolute frame where the new track starts in the same output ring.
    pub boundary: Option<u64>,
}

impl Drop for Pending {
    fn drop(&mut self) {
        self.cancel.store(true, Ordering::Release);
    }
}

impl Pending {
    pub fn poll(&mut self) {
        if self.ready.is_none() {
            self.ready = self.rx.try_recv().ok();
        }
    }
}

pub(super) struct Worker(SyncSender<Request>);

impl Worker {
    pub fn start(library: Arc<Library>) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::sync_channel::<Request>(1);
        std::thread::Builder::new()
            .name("gapless-predecode".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    if job.cancel.load(Ordering::Acquire) {
                        continue;
                    }
                    let TrackRef::Local(id) = job.entry.track;
                    let Ok(Some(detail)) = library.detail(id) else {
                        continue;
                    };
                    if detail.track.missing {
                        continue;
                    }
                    let Ok(mut source) = Source::open(detail.path.as_ref(), job.rate) else {
                        continue;
                    };
                    while !source.eof
                        && source.pending.len() < super::output::reserve_frames(job.rate)
                    {
                        if job.cancel.load(Ordering::Acquire) || source.decode_packet().is_err() {
                            break;
                        }
                    }
                    if !source.pending.is_empty() && !job.cancel.load(Ordering::Acquire) {
                        let track = CurrentTrack {
                            id,
                            title: detail.track.title,
                            artist: detail.track.artist,
                            duration_ms: source.duration_ms.or(detail.track.duration_ms),
                        };
                        let _ = job.reply.send(Prepared { source, track });
                    }
                }
            })?;
        Ok(Self(tx))
    }

    pub fn prepare(&self, entry: Entry, rate: u32) -> Option<Pending> {
        let cancel = Arc::new(AtomicBool::new(false));
        let (reply, rx) = mpsc::sync_channel(1);
        self.0
            .try_send(Request {
                entry,
                rate,
                cancel: cancel.clone(),
                reply,
            })
            .ok()?;
        Some(Pending {
            entry,
            cancel,
            rx,
            ready: None,
            boundary: None,
        })
    }
}

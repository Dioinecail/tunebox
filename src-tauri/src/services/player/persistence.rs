use super::{Engine, EqError, EqState, Library, Queue, Result, Status, TrackRef};
use rusqlite::OptionalExtension;
use std::{
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
        mpsc::{self, Sender},
    },
    thread::JoinHandle,
};

pub(super) fn load(library: &Library, default_volume: u8) -> Result<(Queue, u32, u8)> {
    let db = library.write()?;
    let saved = db
        .query_row(
            "SELECT orders,cursor,repeat_mode,position_ms,volume FROM queue_state JOIN queue_orders USING(id) WHERE id=1",
            [],
            |r| {
                Ok((
                    r.get::<_, String>(0)?,
                    r.get(1)?,
                    r.get::<_, String>(2)?,
                    r.get(3)?,
                    r.get(4)?,
                ))
            },
        )
        .optional()?;
    let (queue, position, volume) = if let Some((orders, cursor, mode, position, volume)) = saved {
        let queue = Queue {
            orders: serde_json::from_str(&orders)?,
            cursor,
            repeat: serde_json::from_str(&mode)?,
        };
        if !queue.entries().is_empty() && queue.current().is_none() {
            return Err("Invalid queue cursor".into());
        }
        (queue, position, volume)
    } else {
        (Queue::default(), 0, default_volume)
    };
    let override_volume = db.execute("DELETE FROM settings WHERE key='next_volume'", [])? != 0;
    Ok((
        queue,
        position,
        if override_volume {
            default_volume
        } else {
            volume
        },
    ))
}

/// What to remember about the queue. The entries are left out when only the
/// position moved.
struct Session {
    orders: Option<String>,
    cursor: usize,
    repeat: String,
    position: u32,
    volume: u8,
}

enum Note {
    Session(Session),
    Equalizer(Box<EqState>),
    Play(TrackRef),
    Flush(Sender<()>),
}

/// Saves playback from a thread of its own. A scan or an import can keep the
/// database busy for seconds, and the music must never wait for that.
pub(super) struct Store {
    tx: Option<Sender<Note>>,
    thread: Option<JoinHandle<()>>,
    lost_session: Arc<AtomicBool>,
    lost_equalizer: Arc<AtomicBool>,
}

impl Store {
    pub fn start(library: Arc<Library>) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let lost_session = Arc::new(AtomicBool::new(false));
        let lost_equalizer = Arc::new(AtomicBool::new(false));
        let lost = (lost_session.clone(), lost_equalizer.clone());
        let thread = std::thread::Builder::new()
            .name("playback-store".into())
            .spawn(move || {
                while let Ok(first) = rx.recv() {
                    // Only the latest state matters if several piled up.
                    let mut session: Option<Session> = None;
                    let mut equalizer = None;
                    let mut done = Vec::new();
                    for note in std::iter::once(first).chain(rx.try_iter()) {
                        match note {
                            Note::Session(mut next) => {
                                if next.orders.is_none() {
                                    next.orders = session.take().and_then(|old| old.orders);
                                }
                                session = Some(next);
                            }
                            Note::Equalizer(next) => equalizer = Some(next),
                            Note::Play(track) => {
                                if let Err(e) = library.record_play(track) {
                                    tracing::warn!(%e, "Could not record play");
                                }
                            }
                            Note::Flush(reply) => done.push(reply),
                        }
                    }
                    if let Some(session) = session
                        && let Err(e) = session.save(&library)
                    {
                        tracing::error!(%e, "Could not save playback session");
                        lost.0.store(true, Ordering::Release);
                    }
                    if let Some(equalizer) = equalizer
                        && let Err(error) = library
                            .write()
                            .map_err(|_| EqError::Storage)
                            .and_then(|db| equalizer.persist(&db))
                    {
                        tracing::error!(?error, "Could not persist equalizer");
                        lost.1.store(true, Ordering::Release);
                    }
                    for reply in done {
                        let _ = reply.send(());
                    }
                }
            })?;
        Ok(Self {
            tx: Some(tx),
            thread: Some(thread),
            lost_session,
            lost_equalizer,
        })
    }

    fn send(&self, note: Note) {
        if let Some(tx) = &self.tx {
            let _ = tx.send(note);
        }
    }
    pub fn equalizer(&self, state: &EqState) {
        self.send(Note::Equalizer(Box::new(state.clone())));
    }
    pub fn play(&self, track: TrackRef) {
        self.send(Note::Play(track));
    }
    /// Answers once everything sent so far is on disk.
    pub fn flush(&self, done: Sender<()>) {
        self.send(Note::Flush(done));
    }
    /// True once after a session could not be saved.
    pub fn lost_session(&self) -> bool {
        self.lost_session.swap(false, Ordering::AcqRel)
    }
    pub fn lost_equalizer(&self) -> bool {
        self.lost_equalizer.swap(false, Ordering::AcqRel)
    }
}

impl Drop for Store {
    fn drop(&mut self) {
        // Closing the channel lets the thread finish what is waiting.
        self.tx = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

impl Session {
    fn save(self, library: &Library) -> Result<()> {
        let mut db = library.write()?;
        let values = (self.cursor, self.repeat, self.position, self.volume);
        if let Some(orders) = self.orders {
            let tx = db.transaction()?;
            tx.execute(
                "INSERT OR REPLACE INTO queue_orders (id,orders) VALUES (1,?)",
                [orders],
            )?;
            tx.execute(
                "INSERT OR REPLACE INTO queue_state
                (id,cursor,repeat_mode,position_ms,volume) VALUES(1,?1,?2,?3,?4)",
                values,
            )?;
            tx.commit()?;
        } else {
            db.execute(
                "UPDATE queue_state SET cursor=?1,repeat_mode=?2,position_ms=?3,volume=?4 WHERE id=1",
                values,
            )?;
        }
        Ok(())
    }
}

impl Engine {
    pub(super) fn save(&self, structural: bool) -> Result<()> {
        self.store.send(Note::Session(Session {
            orders: structural
                .then(|| serde_json::to_string(&self.queue.orders))
                .transpose()?,
            cursor: self.queue.cursor,
            repeat: serde_json::to_string(&self.queue.repeat)?,
            position: if self.state.status == Status::Stopped {
                0
            } else {
                self.state.position_ms
            },
            volume: self.state.volume,
        }));
        Ok(())
    }
}

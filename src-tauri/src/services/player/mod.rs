mod decoder;
mod output;
mod persistence;
#[cfg(test)]
mod tests;

use super::library::Library;
use super::queue::{Entry, Queue, Repeat, TrackRef};
use decoder::Source;
use output::Output;
use serde::Serialize;
use specta::Type;
use std::{
    sync::{
        Arc, Mutex,
        mpsc::{self, Receiver, RecvTimeoutError, Sender},
    },
    time::{Duration, Instant},
};

type Frame = [f32; 2];
type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;

#[derive(serde::Deserialize, Type)]
pub enum Context {
    View {
        folder: Option<u32>,
        query: String,
        start: Option<u32>,
    },
    Album(u32),
}
pub enum Command {
    Play(TrackRef),
    Context(Context),
    Next,
    Previous,
    Shuffle(bool),
    Repeat(Repeat),
    Add(TrackRef, bool),
    Move(u32, usize),
    Remove(u32),
    Select(u32),
    Flush(Sender<()>),
    Pause,
    Resume,
    Stop,
    Seek(u32),
    Volume(u8),
}

#[derive(Clone, Serialize, Type, PartialEq)]
pub enum Status {
    Stopped,
    Playing,
    Paused,
}

#[derive(Clone, Serialize, Type)]
pub struct CurrentTrack {
    id: u32,
    title: String,
    artist: String,
    duration_ms: Option<u32>,
}

#[derive(Clone, Serialize, Type)]
pub struct PlayerState {
    revision: u32,
    status: Status,
    track: Option<CurrentTrack>,
    position_ms: u32,
    volume: u8,
    queue_len: u32,
    queue_index: u32,
    queue_revision: u32,
    shuffle: bool,
    repeat: Repeat,
    error: Option<String>,
}

impl PlayerState {
    pub fn queue_version(&self) -> (u32, u32) {
        (self.queue_revision, self.queue_index)
    }
}

pub enum Event {
    State,
    Position,
    TrackChanged,
    Error,
}

pub struct Player {
    tx: Sender<Command>,
    snapshot: Arc<Mutex<PlayerState>>,
    entries: Arc<Mutex<Vec<Entry>>>,
}

impl Player {
    pub fn start(
        library: Arc<Library>,
        volume: u8,
        mut emit: impl FnMut(Event, &PlayerState) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let (queue, position_ms, volume) =
            persistence::load(&library, volume).unwrap_or_else(|e| {
                tracing::warn!(%e,"Failed to restore playback");
                (Queue::default(), 0, volume)
            });
        let entries = Arc::new(Mutex::new(queue.entries().to_vec()));
        let shared_entries = entries.clone();
        let track = queue.current().and_then(|e| metadata(&library, e.track));
        let state = PlayerState {
            revision: 0,
            status: if track.is_some() {
                Status::Paused
            } else {
                Status::Stopped
            },
            track,
            position_ms,
            queue_len: queue.entries().len() as u32,
            queue_index: queue.cursor as u32,
            queue_revision: 0,
            shuffle: queue.shuffled(),
            repeat: queue.repeat,
            volume,
            error: None,
        };
        let snapshot = Arc::new(Mutex::new(state.clone()));
        let shared = snapshot.clone();
        std::thread::Builder::new()
            .name("tunebox-player".into())
            .spawn(move || {
                let mut engine = Engine {
                    library,
                    state,
                    session: None,
                    queue,
                };
                let mut revision = 0;
                engine.run(rx, |event, state, queue| {
                    if revision != state.queue_revision {
                        *shared_entries.lock().unwrap() = queue.entries().to_vec();
                        revision = state.queue_revision;
                    }
                    *shared.lock().unwrap() = state.clone();
                    emit(event, state);
                });
            })?;
        Ok(Self {
            tx,
            snapshot,
            entries,
        })
    }

    pub fn send(&self, cmd: Command) -> bool {
        self.tx.send(cmd).is_ok()
    }
    pub fn snapshot(&self) -> PlayerState {
        self.snapshot.lock().unwrap().clone()
    }
    pub fn entries(&self, offset: u32, limit: u32) -> Vec<Entry> {
        let entries = self.entries.lock().unwrap();
        entries
            .iter()
            .skip(offset as usize)
            .take(limit.min(250) as usize)
            .copied()
            .collect()
    }
    pub fn flush(&self) {
        let (tx, rx) = mpsc::channel();
        if self.send(Command::Flush(tx)) {
            let _ = rx.recv_timeout(Duration::from_secs(3));
        }
    }
}

fn metadata(library: &Library, track: TrackRef) -> Option<CurrentTrack> {
    let TrackRef::Local(id) = track;
    let detail = library.detail(id).ok()??;
    Some(CurrentTrack {
        id,
        title: detail.track.title,
        artist: detail.track.artist,
        duration_ms: detail.track.duration_ms,
    })
}

struct Engine {
    library: Arc<Library>,
    state: PlayerState,
    session: Option<Session>,
    queue: Queue,
}

struct Session {
    source: Source,
    output: Output,
    base_ms: u32,
    draining: Option<Instant>,
}

impl Session {
    fn position(&self) -> u32 {
        self.base_ms
            .saturating_add((self.output.consumed() * 1000 / self.output.rate as u64) as u32)
    }

    fn seek(&mut self, ms: u32) -> Result<()> {
        self.output.reset();
        self.source.seek(ms)?;
        self.base_ms = ms;
        self.draining = None;
        Ok(())
    }

    // Decode at most one packet per turn so transport commands can interrupt
    // preroll and buffering. Gain is applied when frames leave the ring.
    fn pump(&mut self, playing: bool) -> Result<bool> {
        if self.output.failed() {
            return Err("Audio device disconnected".into());
        }
        if !playing {
            return Ok(false);
        }
        if self.output.free() > 0 {
            if self.source.pending.is_empty() && !self.source.eof {
                self.source.decode_packet()?;
            }
            let n = self.output.free().min(self.source.pending.len());
            // Phase 3A: process these output-rate stereo frames through the EQ here.
            self.output.write(self.source.pending.drain(..n));
        }
        if self.source.eof || self.output.queued() >= self.output.rate as usize / 20 {
            self.output.pause(false);
        }
        if self.source.eof && self.source.pending.is_empty() && self.output.queued() == 0 {
            if self.output.consumed() == 0 && self.base_ms == 0 {
                return Err("No decodable audio".into());
            }
            // Let the device present the final callback before dropping the stream.
            return Ok(self.draining.get_or_insert_with(Instant::now).elapsed()
                >= Duration::from_millis(100));
        }
        Ok(false)
    }
}

impl Engine {
    fn run(&mut self, rx: Receiver<Command>, mut publish: impl FnMut(Event, &PlayerState, &Queue)) {
        let mut last = Instant::now();
        let mut checkpoint = last;
        let mut saved_revision = None;
        loop {
            let timeout = match &self.session {
                None => Duration::from_secs(60),
                Some(_) if self.state.status == Status::Paused => Duration::from_millis(100),
                Some(s)
                    if s.output.free() > 0 && (!s.source.eof || !s.source.pending.is_empty()) =>
                {
                    Duration::ZERO
                }
                Some(_) => Duration::from_millis(5),
            };
            let mut event = match rx.recv_timeout(timeout) {
                Ok(Command::Flush(done)) => {
                    if let Some(session) = &self.session {
                        self.state.position_ms = session.position();
                    }
                    if let Err(e) = self.save(saved_revision != Some(self.state.queue_revision)) {
                        tracing::error!(%e,"Session flush failed");
                    }
                    let _ = done.send(());
                    continue;
                }
                Ok(cmd) => Some(self.apply(cmd)),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            };
            if let Some(session) = &mut self.session {
                let playing = self.state.status == Status::Playing;
                let result = session.pump(playing);
                let position = session.position();
                self.state.position_ms = self
                    .state
                    .track
                    .as_ref()
                    .and_then(|t| t.duration_ms)
                    .map_or(position, |duration| position.min(duration));
                match result {
                    Ok(true) => {
                        self.session = None;
                        self.state.status = Status::Stopped;
                        event = Some(self.advance(true));
                    }
                    Err(e) => event = Some(self.fail("Playback interrupted", e)),
                    Ok(false)
                        if playing
                            && event.is_none()
                            && last.elapsed() >= Duration::from_millis(125) =>
                    {
                        event = Some(Event::Position);
                    }
                    _ => {}
                }
            }
            if let Some(event) = event {
                self.state.queue_len = self.queue.entries().len() as u32;
                self.state.queue_index = self.queue.cursor as u32;
                self.state.shuffle = self.queue.shuffled();
                self.state.repeat = self.queue.repeat;
                if !matches!(event, Event::Position)
                    || checkpoint.elapsed() >= Duration::from_secs(5)
                {
                    if let Err(e) = self.save(saved_revision != Some(self.state.queue_revision)) {
                        tracing::error!(%e,"Could not save playback session");
                        self.state.error = Some("Couldn’t save the playback session.".into());
                    } else {
                        saved_revision = Some(self.state.queue_revision);
                    }
                    checkpoint = Instant::now();
                }
                self.state.revision = self.state.revision.wrapping_add(1);
                publish(event, &self.state, &self.queue);
                last = Instant::now();
            }
        }
    }

    fn fail(&mut self, context: &str, error: Box<dyn std::error::Error>) -> Event {
        tracing::warn!(%error, context, "Player error");
        self.session = None;
        self.state.status = Status::Stopped;
        self.state.position_ms = 0;
        self.state.error = Some(format!("{context}: {error}"));
        Event::Error
    }

    fn apply(&mut self, command: Command) -> Event {
        self.state.error = None;
        match command {
            Command::Play(track) => {
                self.queue.replace(vec![track], Some(track));
                self.changed();
                return self.start_current(false, 0);
            }
            Command::Context(context) => {
                let (tracks, start) = match context {
                    Context::View {
                        folder,
                        query,
                        start,
                    } => (
                        self.library.selection(folder, &query),
                        start.map(TrackRef::Local),
                    ),
                    Context::Album(id) => (self.library.album(id), None),
                };
                match tracks {
                    Ok(items) if !items.is_empty() => {
                        self.queue.replace(items, start);
                        self.changed();
                        return self.start_current(false, 0);
                    }
                    _ => {
                        self.state.error = Some("No songs in this selection.".into());
                        return Event::Error;
                    }
                }
            }
            Command::Next => return self.advance(false),
            Command::Previous => {
                let pos = self
                    .session
                    .as_ref()
                    .map_or(self.state.position_ms, Session::position);
                if let Some(index) = self.queue.previous(pos) {
                    self.queue.cursor = index;
                    return self.start_current(true, 0);
                }
            }
            Command::Shuffle(enabled) => {
                self.queue.set_shuffle(enabled);
                self.changed();
            }
            Command::Repeat(mode) => self.queue.repeat = mode,
            Command::Add(track, next) => {
                let empty = self.queue.current().is_none();
                self.queue.add(track, next);
                self.changed();
                if empty {
                    self.state.track = metadata(&self.library, track);
                    self.state.position_ms = 0;
                }
            }
            Command::Move(key, to) => {
                if self.queue.move_to(key, to) {
                    self.changed();
                }
            }
            Command::Select(key) => {
                if self.queue.select(key) {
                    return self.start_current(false, 0);
                }
            }
            Command::Remove(key) => {
                let current = self.queue.current().is_some_and(|e| e.key == key);
                let last = self.queue.cursor + 1 == self.queue.entries().len();
                if self.queue.remove(key) {
                    self.changed();
                    if current {
                        self.session = None;
                        self.state.position_ms = 0;
                        if self.state.status == Status::Playing
                            && (!last || self.queue.repeat == Repeat::All)
                            && self.queue.current().is_some()
                        {
                            return self.start_current(false, 0);
                        }
                        self.state.track = self
                            .queue
                            .current()
                            .and_then(|e| metadata(&self.library, e.track));
                        if last || self.state.track.is_none() {
                            self.state.status = Status::Stopped;
                        }
                        return Event::TrackChanged;
                    }
                }
            }
            Command::Flush(_) => unreachable!(),
            Command::Pause => {
                if let Some(s) = &self.session {
                    s.output.pause(true);
                    self.state.status = Status::Paused;
                }
            }
            Command::Resume => {
                if let Some(s) = &self.session {
                    self.state.status = Status::Playing;
                    s.output.pause(false);
                } else if self.queue.current().is_some() {
                    let ms = if self.state.status == Status::Paused {
                        self.state.position_ms
                    } else {
                        0
                    };
                    return self.start_current(false, ms);
                }
            }
            Command::Stop => {
                self.session = None;
                self.state.status = Status::Stopped;
                self.state.position_ms = 0;
            }
            Command::Seek(ms) => {
                if self.state.status == Status::Paused && self.session.is_none() {
                    self.state.position_ms = self
                        .state
                        .track
                        .as_ref()
                        .and_then(|t| t.duration_ms)
                        .map_or(ms, |d| ms.min(d.saturating_sub(1)));
                }
                if let Some(s) = &mut self.session {
                    let duration = self.state.track.as_ref().and_then(|t| t.duration_ms);
                    if duration.is_some_and(|end| ms >= end) {
                        if self.state.status == Status::Playing {
                            return self.advance(true);
                        }
                        self.session = None;
                        self.state.status = Status::Stopped;
                        self.state.position_ms = duration.unwrap_or(ms);
                    } else if let Err(e) = s.seek(ms) {
                        return self.fail("Couldn’t seek", e);
                    }
                }
            }
            Command::Volume(volume) => {
                self.state.volume = volume.min(100);
                if let Some(s) = &self.session {
                    s.output.volume(self.state.volume);
                }
            }
        }
        Event::State
    }

    fn changed(&mut self) {
        self.state.queue_revision = self.state.queue_revision.wrapping_add(1);
    }

    fn advance(&mut self, automatic: bool) -> Event {
        if let Some(index) = self.queue.next(automatic) {
            self.queue.cursor = index;
            return self.start_current(false, 0);
        }
        self.session = None;
        self.state.status = Status::Stopped;
        if !automatic {
            self.state.position_ms = 0;
        }
        Event::State
    }

    fn start_current(&mut self, backward: bool, ms: u32) -> Event {
        self.session = None;
        self.state.track = None;
        let mut last_error: Box<dyn std::error::Error> = "No available tracks".into();
        let mut output = None;
        let first = self.queue.cursor;
        for index in self.queue.candidates(backward, true) {
            let track = self.queue.entries()[index].track;
            let TrackRef::Local(id) = track;
            let detail = match self.library.detail(id) {
                Ok(Some(detail))
                    if !detail.track.missing && std::path::Path::new(&detail.path).is_file() =>
                {
                    detail
                }
                Ok(_) => {
                    last_error = "File missing. Reconnect the drive and rescan.".into();
                    continue;
                }
                Err(e) => return self.fail("Couldn’t read the library", e.into()),
            };
            // Device failures affect every song. Open once per transition, not once per candidate.
            let device = match output.take() {
                Some(device) => device,
                None => match Output::open(self.state.volume) {
                    Ok(device) => device,
                    Err(e) => return self.fail("Couldn’t open audio output", e),
                },
            };
            let offset = if index == first { ms } else { 0 };
            let decoded = Source::open(detail.path.as_ref(), device.rate).and_then(|mut source| {
                if offset > 0 {
                    source.seek(offset)?;
                }
                Ok(source)
            });
            match decoded {
                Ok(source) => {
                    self.queue.cursor = index;
                    self.state.track = Some(CurrentTrack {
                        id,
                        title: detail.track.title,
                        artist: detail.track.artist,
                        duration_ms: source.duration_ms.or(detail.track.duration_ms),
                    });
                    self.state.position_ms = offset;
                    self.state.status = Status::Playing;
                    self.session = Some(Session {
                        source,
                        output: device,
                        base_ms: offset,
                        draining: None,
                    });
                    return Event::TrackChanged;
                }
                Err(e) => {
                    last_error = e;
                    output = Some(device);
                }
            }
        }
        self.fail("Couldn’t play the selection", last_error)
    }
}

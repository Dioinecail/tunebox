mod decoder;
mod health;
mod output;
mod persistence;
mod preload;
pub mod sketch;
mod spectrum;
#[cfg(test)]
mod tests;

use super::eq::{Edit, EqError, EqState, Equalizer};
use super::library::{Browse, Library};
use super::queue::{Entry, PlayingList, Queue, Repeat, TrackRef};
use decoder::Source;
use output::Output;
use serde::Serialize;
use specta::Type;
pub use spectrum::{Sound, Spectrum};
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
        view: Browse,
        start: Option<u32>,
    },
    Album(u32),
    Playlist {
        id: u32,
        entry: Option<u32>,
    },
    /// A generated list such as a mix. `start` is a position in `ids`.
    Songs {
        ids: Vec<u32>,
        start: Option<u32>,
    },
    /// Songs that go with the first one, which plays on if it already is.
    Mix(Vec<u32>),
}
pub enum Command {
    Device(Option<String>),
    /// The outputs that exist now, and the one Windows prefers.
    RefreshDevice(Vec<String>, Option<String>),
    Files(Vec<TrackRef>),
    OpenError(String),
    Eq(
        Edit,
        tokio::sync::oneshot::Sender<std::result::Result<(), EqError>>,
    ),
    Play(TrackRef),
    Context(Context),
    Next,
    Previous,
    Shuffle(bool),
    Repeat(Repeat),
    Add(Vec<TrackRef>, bool),
    Move(u32, usize),
    Remove(u32),
    Select(u32),
    Flush(Sender<()>),
    Pause,
    Resume,
    Stop,
    Seek(u32),
    Volume(u8),
    /// The playing song may have new tags.
    Refresh,
}

#[derive(Clone, Serialize, Type, PartialEq)]
pub enum Status {
    Stopped,
    Playing,
    Paused,
}

#[derive(Clone, PartialEq, Serialize, Type)]
pub struct CurrentTrack {
    pub id: u32,
    pub title: String,
    pub artist: String,
    pub duration_ms: Option<u32>,
}

#[derive(Clone, Serialize, Type)]
pub struct PlayerState {
    eq: EqState,
    eq_clipping: bool,
    output_rate: Option<u32>,
    pub preferred_device: Option<String>,
    pub active_device: Option<String>,
    pub underruns: u32,
    revision: u32,
    pub status: Status,
    pub track: Option<CurrentTrack>,
    pub position_ms: u32,
    /// Where the listener last jumped to.
    sought: Option<u32>,
    volume: u8,
    pub queue_len: u32,
    queue_index: u32,
    queue_revision: u32,
    /// Set while the queue was started from a playlist.
    playlist: Option<PlayingList>,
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
    Equalizer,
    Profiles,
    State,
    Position,
    TrackChanged,
    Error,
}

pub struct Player {
    tx: Sender<Command>,
    snapshot: Arc<Mutex<PlayerState>>,
    entries: Arc<Mutex<Vec<Entry>>>,
    spectrum: Spectrum,
}

impl Player {
    pub fn devices() -> Vec<String> {
        Output::devices().unwrap_or_default()
    }

    pub fn monitor_devices(&self) -> std::io::Result<()> {
        let tx = self.tx.clone();
        let weak = Arc::downgrade(&self.snapshot);
        std::thread::Builder::new()
            .name("audio-devices".into())
            .spawn(move || {
                let mut changes = output::Changes::new(output::endpoints());
                let mut tried = Instant::now();
                loop {
                    std::thread::sleep(Duration::from_millis(700));
                    let Some(snapshot) = weak.upgrade() else {
                        break;
                    };
                    let current = output::endpoints();
                    let retry = tried.elapsed() >= Duration::from_secs(2)
                        && current.default.is_some()
                        && snapshot.lock().is_ok_and(|state| {
                            state.status == Status::Paused
                                && state.active_device.is_none()
                                && state.error.is_some()
                        });
                    if changes.settled(current) || retry {
                        tried = Instant::now();
                        // Listing names opens every device, which takes a while.
                        // Do it here rather than in the middle of the music.
                        let (names, default) = (Self::devices(), Output::default_name());
                        if tx.send(Command::RefreshDevice(names, default)).is_err() {
                            break;
                        }
                    }
                }
            })?;
        Ok(())
    }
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
            preferred_device: library.write().ok().and_then(|db| {
                db.query_row(
                    "SELECT value FROM settings WHERE key='output_device'",
                    [],
                    |r| r.get(0),
                )
                .ok()
            }),
            active_device: None,
            underruns: 0,
            eq: EqState::restore(&library).unwrap_or_else(|error| {
                tracing::warn!(?error, "Could not restore equalizer");
                EqState::default()
            }),
            eq_clipping: false,
            output_rate: None,
            revision: 0,
            status: if track.is_some() {
                Status::Paused
            } else {
                Status::Stopped
            },
            track,
            position_ms,
            sought: None,
            queue_len: queue.entries().len() as u32,
            queue_index: queue.cursor as u32,
            queue_revision: 0,
            playlist: queue.playlist(),
            shuffle: queue.shuffled(),
            repeat: queue.repeat,
            volume,
            error: None,
        };
        let snapshot = Arc::new(Mutex::new(state.clone()));
        let shared = snapshot.clone();
        let worker = preload::Worker::start(library.clone())?;
        let store = persistence::Store::start(library.clone())?;
        let spectrum = Spectrum::default();
        let levels = spectrum.clone();
        std::thread::Builder::new()
            .name("soulgem-player".into())
            .spawn(move || {
                output::hurry();
                let mut engine = Engine {
                    worker,
                    store,
                    disconnected: false,
                    library,
                    state,
                    session: None,
                    queue,
                    listen: Listen::default(),
                    spectrum: levels,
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
            spectrum,
        })
    }

    pub fn send(&self, cmd: Command) -> bool {
        self.tx.send(cmd).is_ok()
    }
    pub async fn edit_eq(&self, edit: Edit) -> std::result::Result<(), EqError> {
        let (tx, rx) = tokio::sync::oneshot::channel();
        if !self.send(Command::Eq(edit, tx)) {
            return Err(EqError::Unavailable);
        }
        rx.await.map_err(|_| EqError::Unavailable)?
    }
    pub fn spectrum(&self) -> Sound {
        self.spectrum.poll()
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
    worker: preload::Worker,
    store: persistence::Store,
    disconnected: bool,
    library: Arc<Library>,
    state: PlayerState,
    session: Option<Session>,
    queue: Queue,
    listen: Listen,
    spectrum: Spectrum,
}

/// Counts a song as played once enough of it was actually heard. Skipping
/// through a song or seeking to its end does not make it a favourite.
#[derive(Default)]
struct Listen {
    entry: Option<u32>,
    position: u32,
    heard: u32,
    counted: bool,
}

impl Listen {
    const ENOUGH: u32 = 30_000;

    fn update(&mut self, entry: u32, position: u32, duration: Option<u32>) -> bool {
        // Repeating a song starts it over; a device change resumes in place.
        if self.entry != Some(entry) || (self.counted && position + 2000 < self.position) {
            *self = Self {
                entry: Some(entry),
                ..Default::default()
            };
        }
        let step = position.saturating_sub(self.position);
        if step < 2000 {
            self.heard += step;
        }
        self.position = position;
        let enough = duration.map_or(Self::ENOUGH, |ms| Self::ENOUGH.min(ms / 2));
        let count = !self.counted && self.heard > 0 && self.heard >= enough;
        self.counted |= count;
        count
    }
}

struct Session {
    next: Option<preload::Pending>,
    start_frame: u64,
    eq: Equalizer,
    analyzer: spectrum::Analyzer,
    clipped_at: Option<Instant>,
    source: Source,
    output: Output,
    base_ms: u32,
    /// Where a jump goes. The old sound plays on until the new one is ready.
    landing: Option<u32>,
    draining: Option<Instant>,
}

impl Session {
    fn position(&self) -> u32 {
        if let Some(ms) = self.landing {
            return ms;
        }
        self.base_ms.saturating_add(
            (self.output.consumed().saturating_sub(self.start_frame) * 1000
                / self.output.rate as u64) as u32,
        )
    }

    fn seek(&mut self, ms: u32) -> Result<()> {
        self.next = None;
        self.source.seek(ms)?;
        self.landing = Some(ms);
        self.draining = None;
        Ok(())
    }

    /// Switch from the old sound to the new one.
    fn land(&mut self, settings: &EqState) {
        if let Some(ms) = self.landing.take() {
            self.start_frame = 0;
            self.output.reset();
            self.eq = Equalizer::new(self.output.rate, settings);
            self.analyzer.restart();
            self.clipped_at = None;
            self.base_ms = ms;
        }
    }

    /// Enough sound to start with.
    fn preroll(&self) -> usize {
        self.output.rate as usize / 8
    }

    fn prepare(
        &mut self,
        worker: &preload::Worker,
        entry: Option<Entry>,
        settings: &EqState,
    ) -> Result<()> {
        if self.next.as_ref().map(|p| p.entry) != entry {
            // If some future frames have already entered the ring, invalidate the
            // epoch and rebuild the audible tail before accepting a replacement.
            if self.next.take().is_some_and(|p| p.boundary.is_some()) {
                self.seek(self.position())?;
                // The song that isn't next anymore must not be heard.
                self.land(settings);
            }
            self.next = entry.and_then(|e| worker.prepare(e, self.output.rate));
        }
        if let Some(next) = &mut self.next {
            next.poll();
        }
        Ok(())
    }

    fn transition(&mut self) -> Option<CurrentTrack> {
        let next = self.next.as_mut()?;
        let boundary = next.boundary?;
        if self.output.consumed() < boundary {
            return None;
        }
        let ready = next.ready.take()?;
        self.source = ready.source;
        self.next = None;
        self.base_ms = 0;
        self.start_frame = boundary;
        self.draining = None;
        self.output.ending(false);
        Some(ready.track)
    }

    // Decode at most one packet per turn so transport commands can interrupt
    // preroll and buffering. Gain is applied when frames leave the ring.
    fn pump(&mut self, playing: bool, settings: &EqState) -> Result<bool> {
        if self.output.failed() {
            return Err("Audio device disconnected".into());
        }
        if !playing {
            return Ok(false);
        }
        self.analyzer.publish(self.output.consumed());
        if self.landing.is_some() {
            if self.source.pending.len() < self.preroll() && !self.source.eof {
                self.source.decode_packet()?;
                return Ok(false);
            }
            self.land(settings);
        }
        if self.output.free() > 0 {
            if self.source.pending.is_empty() && !self.source.eof {
                self.source.decode_packet()?;
            }
            let mut pending = &mut self.source.pending;
            if self.source.eof
                && pending.is_empty()
                && self.output.sent > self.start_frame
                && let Some(next) = self.next.as_mut()
                && let Some(ready) = next.ready.as_mut()
            {
                next.boundary.get_or_insert(self.output.sent);
                pending = &mut ready.source.pending;
            }
            let n = self.output.free().min(pending.len());
            if n > 0 {
                self.eq.update(settings);
                let mut peak = 0f32;
                let mut index = self.output.sent;
                self.output.write(pending.drain(..n).map(|input| {
                    let frame = self.eq.process(input);
                    index += 1;
                    self.analyzer.push(frame, index);
                    peak = peak.max(frame[0].abs()).max(frame[1].abs());
                    frame
                }));
                if peak > 1.0 {
                    self.clipped_at = Some(Instant::now());
                }
            }
        }
        self.output.ending(
            self.source.eof
                && self.source.pending.is_empty()
                && self.next.as_ref().is_none_or(|p| p.boundary.is_none()),
        );
        // Count only frames from this seek, not stale frames awaiting discard.
        if self.source.eof || self.output.sent >= self.preroll() as u64 {
            self.output.pause(false);
        }
        if self.source.eof && self.source.pending.is_empty() && self.output.queued() == 0 {
            if self.output.consumed() == self.start_frame && self.base_ms == 0 {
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
        let mut save_eq_at: Option<Instant> = None;
        let mut health = health::Health::new();
        loop {
            let timeout = match &self.session {
                None => Duration::from_secs(60),
                Some(_) if self.state.status == Status::Paused => Duration::from_millis(100),
                Some(s)
                    if s.landing.is_some()
                        || s.output.free() > 0
                            && (!s.source.eof || !s.source.pending.is_empty()) =>
                {
                    Duration::ZERO
                }
                Some(_) => Duration::from_millis(5),
            };
            let timeout = save_eq_at.map_or(timeout, |at| {
                timeout.min(at.saturating_duration_since(Instant::now()))
            });
            let received = rx.recv_timeout(timeout);
            health.wake();
            let mut event = match received {
                Ok(Command::Eq(edit, reply)) => {
                    let live = matches!(&edit, Edit::Curve(_) | Edit::Enabled(_));
                    let profiles =
                        matches!(&edit, Edit::Save(_) | Edit::Delete(_) | Edit::Rename(..));
                    let result = self.state.eq.apply(&self.library, edit);
                    let success = result.is_ok();
                    let _ = reply.send(result);
                    if success {
                        save_eq_at = live.then(|| Instant::now() + Duration::from_millis(350));
                        if !live {
                            // Replaces an older live state that still waits to be saved.
                            self.store.equalizer(&self.state.eq);
                        }
                        if profiles {
                            // End-of-track and device events below can supersede
                            // a state update, but must never hide a profile edit.
                            self.state.revision = self.state.revision.wrapping_add(1);
                            publish(Event::Profiles, &self.state, &self.queue);
                            None
                        } else {
                            Some(Event::Equalizer)
                        }
                    } else {
                        None
                    }
                }
                Ok(Command::Flush(done)) => {
                    if save_eq_at.take().is_some() {
                        self.store.equalizer(&self.state.eq);
                    }
                    if let Some(session) = &self.session {
                        self.state.position_ms = session.position();
                    }
                    if let Err(e) = self.save(saved_revision != Some(self.state.queue_revision)) {
                        tracing::error!(%e,"Session flush failed");
                    }
                    self.store.flush(done);
                    continue;
                }
                Ok(cmd) => Some(self.apply(cmd)),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => {
                    if save_eq_at.is_some() {
                        self.store.equalizer(&self.state.eq);
                    }
                    return;
                }
            };
            if save_eq_at.is_some_and(|at| Instant::now() >= at) {
                save_eq_at = None;
                self.store.equalizer(&self.state.eq);
            }
            if self.store.lost_equalizer() {
                save_eq_at = Some(Instant::now() + Duration::from_secs(5));
                self.state.error = Some("Couldn’t save live EQ settings.".into());
                event = Some(Event::Error);
            }
            if self.store.lost_session() {
                saved_revision = None;
                self.state.error = Some("Couldn’t save the playback session.".into());
                event = Some(Event::Error);
            }
            health.lap("command");
            if self.session.as_ref().is_some_and(|s| s.output.failed()) {
                event = Some(self.reconnect());
                health.lap("reconnect");
            }
            if let Some(session) = &mut self.session {
                let playing = self.state.status == Status::Playing;
                let next = self.queue.next(true);
                let result = session
                    .prepare(
                        &self.worker,
                        next.map(|i| self.queue.entries()[i]),
                        &self.state.eq,
                    )
                    .and_then(|_| session.pump(playing, &self.state.eq));
                health.lap("decode");
                health.check(&session.output);
                if let Some(track) = session.transition() {
                    self.state.track = Some(track);
                    self.queue.cursor = next.expect("preloaded entry");
                    event = Some(Event::TrackChanged);
                }
                self.state.underruns = session.output.underruns() + session.output.late();
                let position = session.position();
                self.state.position_ms = self
                    .state
                    .track
                    .as_ref()
                    .and_then(|t| t.duration_ms)
                    .map_or(position, |duration| position.min(duration));
                if playing
                    && let Some(entry) = self.queue.current()
                    && self.listen.update(
                        entry.key,
                        self.state.position_ms,
                        self.state.track.as_ref().and_then(|t| t.duration_ms),
                    )
                {
                    self.store.play(entry.track);
                }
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
            let clipping = self.state.eq.enabled
                && self.state.status == Status::Playing
                && self
                    .session
                    .as_ref()
                    .and_then(|s| s.clipped_at)
                    .is_some_and(|at| at.elapsed() < Duration::from_millis(850));
            if clipping != self.state.eq_clipping {
                self.state.eq_clipping = clipping;
                event.get_or_insert(Event::Equalizer);
            }
            if let Some(event) = event {
                if self.session.is_none() {
                    self.state.active_device = None;
                }
                self.state.queue_len = self.queue.entries().len() as u32;
                self.state.queue_index = self.queue.cursor as u32;
                self.state.playlist = self.queue.playlist();
                self.state.shuffle = self.queue.shuffled();
                self.state.repeat = self.queue.repeat;
                if !matches!(event, Event::Position | Event::Equalizer | Event::Profiles)
                    || checkpoint.elapsed() >= Duration::from_secs(5)
                {
                    if let Err(e) = self.save(saved_revision != Some(self.state.queue_revision)) {
                        tracing::error!(%e, "Could not store the queue");
                    } else {
                        saved_revision = Some(self.state.queue_revision);
                    }
                    checkpoint = Instant::now();
                }
                health.lap("save");
                self.state.revision = self.state.revision.wrapping_add(1);
                publish(event, &self.state, &self.queue);
                health.lap("events");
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

    fn reconnect(&mut self) -> Event {
        let paused = self.state.status == Status::Paused && !self.disconnected;
        if let Some(session) = self.session.take() {
            self.state.position_ms = session.position();
        }
        let ms = self.state.position_ms;
        let previous = self.state.track.clone();
        let event = self.start_current(false, ms);
        if self.session.is_none() {
            self.disconnected = !paused;
            self.state.track = previous;
            self.state.status = Status::Paused;
            self.state.position_ms = ms;
        } else if paused {
            self.state.status = Status::Paused;
        }
        event
    }

    fn apply(&mut self, command: Command) -> Event {
        if matches!(
            command,
            Command::Stop | Command::Pause | Command::Remove(_) | Command::Next | Command::Previous
        ) {
            self.disconnected = false;
        }
        self.state.error = None;
        match command {
            Command::OpenError(message) => {
                self.state.error = Some(message);
                return Event::Error;
            }
            Command::Files(tracks) => {
                self.queue.replace(tracks, Some(0));
                self.changed();
                return self.start_current(false, 0);
            }
            Command::Device(name) => {
                self.state.preferred_device = name;
                if self.session.is_some() || self.disconnected {
                    return self.reconnect();
                }
            }
            Command::RefreshDevice(names, default) => {
                let desired = self
                    .state
                    .preferred_device
                    .clone()
                    .filter(|d| names.contains(d))
                    .or(default);
                // No device at all is no reason to stop one that still plays. If
                // it is really gone, its stream reports that itself.
                if self.disconnected
                    || (self.session.is_some()
                        && desired.is_some()
                        && desired != self.state.active_device)
                {
                    return self.reconnect();
                }
            }
            Command::Play(track) => {
                self.queue.replace(vec![track], Some(0));
                self.changed();
                return self.start_current(false, 0);
            }
            Command::Context(context) => {
                let current = self.queue.current().filter(|_| self.session.is_some());
                let mut carry_on = false;
                let playlist = match &context {
                    Context::Playlist { id, .. } => Some(*id),
                    _ => None,
                };
                let tracks = match context {
                    Context::View { view, start } => self.library.selection(&view).map(|items| {
                        let index = start
                            .and_then(|id| items.iter().position(|t| *t == TrackRef::Local(id)));
                        (items, index)
                    }),
                    Context::Album(id) => self.library.album(id).map(|items| (items, None)),
                    Context::Playlist { id, entry } => self.library.playlist_context(id, entry),
                    Context::Songs { ids, start } => Ok((
                        ids.into_iter().map(TrackRef::Local).collect(),
                        start.map(|i| i as usize),
                    )),
                    Context::Mix(ids) => {
                        carry_on =
                            current.is_some_and(|entry| ids.first() == Some(&entry.track.id()));
                        Ok((ids.into_iter().map(TrackRef::Local).collect(), Some(0)))
                    }
                };
                match tracks {
                    Ok((items, start)) if !items.is_empty() => {
                        self.queue.replace(items, start);
                        if let Some(id) = playlist {
                            self.queue.mark_playlist(id);
                        }
                        self.changed();
                        if !carry_on {
                            return self.start_current(false, 0);
                        }
                        // It is still the same listen, under another queue key.
                        if self.listen.entry == current.map(|entry| entry.key) {
                            self.listen.entry = self.queue.current().map(|entry| entry.key);
                        }
                        self.play_on();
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
            Command::Add(tracks, next) => {
                let empty = self.queue.current().is_none();
                self.queue.add(&tracks, next);
                self.changed();
                if let Some(first) = tracks.first().filter(|_| empty) {
                    self.state.track = metadata(&self.library, *first);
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
            Command::Flush(_) | Command::Eq(..) => unreachable!(),
            Command::Pause => {
                if let Some(s) = &self.session {
                    s.output.pause(true);
                    self.spectrum.clear();
                    self.state.status = Status::Paused;
                }
            }
            Command::Resume => {
                if self.session.is_some() {
                    self.play_on();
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
                self.state.sought = Some(ms);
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
            Command::Refresh => {
                if let Some(track) = &mut self.state.track
                    && let Some(fresh) = metadata(&self.library, TrackRef::Local(track.id))
                {
                    *track = fresh;
                }
            }
        }
        Event::State
    }

    fn play_on(&mut self) {
        if let Some(s) = &self.session {
            self.state.status = Status::Playing;
            // A device switch or seek while paused may need a fresh preroll.
            if s.landing.is_none() && s.output.queued() > 0 {
                s.output.pause(false);
            }
        }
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
        self.disconnected = false;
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
                None => {
                    match Output::open(self.state.volume, self.state.preferred_device.as_deref()) {
                        Ok(device) => device,
                        Err(e) => return self.fail("Couldn’t open audio output", e),
                    }
                }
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
                    self.state.output_rate = Some(device.rate);
                    self.state.active_device = Some(device.name.clone());
                    self.session = Some(Session {
                        next: None,
                        start_frame: 0,
                        eq: Equalizer::new(device.rate, &self.state.eq),
                        analyzer: spectrum::Analyzer::new(device.rate, self.spectrum.clone()),
                        clipped_at: None,
                        source,
                        output: device,
                        base_ms: offset,
                        landing: None,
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

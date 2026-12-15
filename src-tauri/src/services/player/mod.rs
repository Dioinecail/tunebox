mod decoder;
mod output;
#[cfg(test)]
mod tests;

use super::library::Library;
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

pub enum TrackRef {
    Local(u32),
}
pub enum Command {
    Play(TrackRef),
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
    error: Option<String>,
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
}

impl Player {
    pub fn start(
        library: Arc<Library>,
        volume: u8,
        emit: impl Fn(Event, &PlayerState) + Send + 'static,
    ) -> std::io::Result<Self> {
        let (tx, rx) = mpsc::channel();
        let state = PlayerState {
            revision: 0,
            status: Status::Stopped,
            track: None,
            position_ms: 0,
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
                };
                engine.run(rx, |event, state| {
                    *shared.lock().unwrap() = state.clone();
                    emit(event, state);
                });
            })?;
        Ok(Self { tx, snapshot })
    }

    pub fn send(&self, cmd: Command) -> bool {
        self.tx.send(cmd).is_ok()
    }
    pub fn snapshot(&self) -> PlayerState {
        self.snapshot.lock().unwrap().clone()
    }
}

struct Engine {
    library: Arc<Library>,
    state: PlayerState,
    session: Option<Session>,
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
    fn run(&mut self, rx: Receiver<Command>, publish: impl Fn(Event, &PlayerState)) {
        let mut last = Instant::now();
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
                        event = Some(Event::State);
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
                self.state.revision = self.state.revision.wrapping_add(1);
                publish(event, &self.state);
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
                self.session = None;
                self.state.track = None;
                return match self.play(track) {
                    Ok(()) => Event::TrackChanged,
                    Err(e) => self.fail("Couldn’t play this song", e),
                };
            }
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
                } else if let Some(t) = &self.state.track {
                    return self.apply(Command::Play(TrackRef::Local(t.id)));
                }
            }
            Command::Stop => {
                self.session = None;
                self.state.status = Status::Stopped;
                self.state.position_ms = 0;
            }
            Command::Seek(ms) => {
                if let Some(s) = &mut self.session {
                    let duration = self.state.track.as_ref().and_then(|t| t.duration_ms);
                    if duration.is_some_and(|end| ms >= end) {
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

    fn play(&mut self, track: TrackRef) -> Result<()> {
        let TrackRef::Local(id) = track;
        let detail = self
            .library
            .detail(id)?
            .ok_or("Song is no longer in the library")?;
        if detail.track.missing {
            return Err("File missing. Reconnect the drive and rescan.".into());
        }
        let output = Output::open(self.state.volume)?;
        let source = Source::open(detail.path.as_ref(), output.rate)?;
        self.state.track = Some(CurrentTrack {
            id,
            title: detail.track.title,
            artist: detail.track.artist,
            duration_ms: source.duration_ms.or(detail.track.duration_ms),
        });
        self.state.position_ms = 0;
        self.state.status = Status::Playing;
        self.session = Some(Session {
            source,
            output,
            base_ms: 0,
            draining: None,
        });
        Ok(())
    }
}

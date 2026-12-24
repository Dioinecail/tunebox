//! Notes in the log why playback stuttered, so a dropout can be explained later.
use super::Output;
use std::time::{Duration, Instant};

pub(super) struct Health {
    mark: Instant,
    /// The slowest step since the last report. A turn that took long enough to
    /// drain the buffer is over before the dropout is noticed.
    worst: (Duration, &'static str),
    seen: (u32, u32),
    told: Option<Instant>,
}

impl Health {
    pub fn new() -> Self {
        Self {
            mark: Instant::now(),
            worst: (Duration::ZERO, "nothing"),
            seen: (0, 0),
            told: None,
        }
    }

    /// Start timing after waiting for work.
    pub fn wake(&mut self) {
        self.mark = Instant::now();
    }

    pub fn lap(&mut self, step: &'static str) {
        let now = Instant::now();
        self.worst = self.worst.max((now - self.mark, step));
        self.mark = now;
    }

    pub fn check(&mut self, output: &Output) {
        let now = (output.underruns(), output.late());
        if now == self.seen {
            return;
        }
        // A new stream counts from zero again.
        let (empty, late) = (
            now.0.saturating_sub(self.seen.0),
            now.1.saturating_sub(self.seen.1),
        );
        if empty + late > 0 {
            if self
                .told
                .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
            {
                return;
            }
            self.told = Some(Instant::now());
            tracing::warn!(
                empty,
                late,
                slowest = self.worst.1,
                ms = self.worst.0.as_millis() as u64,
                "Playback ran dry"
            );
            self.worst = (Duration::ZERO, "nothing");
        }
        self.seen = now;
    }
}

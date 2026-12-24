//! Band levels and a waveform for the visualizers, timed to what is audible.
use super::Frame;
use realfft::{RealFftPlanner, RealToComplex, num_complex::Complex};
use serde::Serialize;
use std::{
    collections::VecDeque,
    sync::{Arc, Mutex},
    time::{Duration, Instant},
};

pub const BANDS: usize = 32;
pub const WAVE: usize = 128;
const WINDOW: usize = 2048;
const FLOOR_DB: f32 = -66.;
const RANGE_DB: f32 = 54.;
const SILENCE: u8 = 128;
type Levels = [u8; BANDS];

#[derive(Clone, Copy)]
struct Reading {
    levels: Levels,
    wave: [u8; WAVE],
}

impl Default for Reading {
    fn default() -> Self {
        Self {
            levels: [0; BANDS],
            wave: [SILENCE; WAVE],
        }
    }
}

/// What is audible right now.
#[derive(Serialize, specta::Type)]
pub struct Sound {
    /// Loudness from bass to treble, 0 to 255.
    pub levels: Vec<u8>,
    /// About 16 ms of samples around 128, starting where the signal rises.
    pub wave: Vec<u8>,
}

#[derive(Default)]
struct Shared {
    reading: Reading,
    polled: Option<Instant>,
}

/// Written by the player thread and polled by the interface.
#[derive(Clone, Default)]
pub struct Spectrum(Arc<Mutex<Shared>>);

impl Spectrum {
    pub fn poll(&self) -> Sound {
        let mut shared = self.0.lock().unwrap();
        shared.polled = Some(Instant::now());
        Sound {
            levels: shared.reading.levels.to_vec(),
            wave: shared.reading.wave.to_vec(),
        }
    }

    // Skip the transform entirely while nothing is drawing it.
    fn wanted(&self) -> bool {
        self.0
            .lock()
            .unwrap()
            .polled
            .is_some_and(|at| at.elapsed() < Duration::from_secs(1))
    }

    fn set(&self, reading: Reading) {
        self.0.lock().unwrap().reading = reading;
    }

    pub fn clear(&self) {
        self.set(Reading::default());
    }
}

pub(super) struct Analyzer {
    shared: Spectrum,
    fft: Arc<dyn RealToComplex<f32>>,
    input: Vec<f32>,
    output: Vec<Complex<f32>>,
    scratch: Vec<Complex<f32>>,
    shape: Vec<f32>,
    history: VecDeque<f32>,
    edges: [usize; BANDS + 1],
    // Samples averaged into each point of the waveform.
    stride: usize,
    hop: usize,
    since: usize,
    // The ring holds up to 500 ms, so results wait here until they are heard.
    pending: VecDeque<(u64, Reading)>,
}

impl Analyzer {
    pub fn new(rate: u32, shared: Spectrum) -> Self {
        let fft = RealFftPlanner::new().plan_fft_forward(WINDOW);
        let nyquist = WINDOW / 2;
        let top = 16_000f32.min(rate as f32 * 0.45);
        let mut edges = [0; BANDS + 1];
        for (i, edge) in edges.iter_mut().enumerate() {
            let hz = 32. * (top / 32.).powf(i as f32 / BANDS as f32);
            *edge = (hz * WINDOW as f32 / rate as f32).round() as usize;
        }
        // Low bands are narrower than one bin. Give each at least its own.
        for i in 1..edges.len() {
            edges[i] = edges[i].max(edges[i - 1] + 1).min(nyquist);
        }
        Self {
            shared,
            input: fft.make_input_vec(),
            output: fft.make_output_vec(),
            scratch: fft.make_scratch_vec(),
            fft,
            shape: (0..WINDOW)
                .map(|i| {
                    let phase = std::f32::consts::TAU * i as f32 / WINDOW as f32;
                    0.5 - 0.5 * phase.cos()
                })
                .collect(),
            history: VecDeque::from(vec![0.; WINDOW]),
            edges,
            stride: (rate as usize / 8000).clamp(1, WINDOW / WAVE / 2),
            hop: (rate as usize / 60).max(1),
            since: 0,
            pending: VecDeque::new(),
        }
    }

    pub fn push(&mut self, frame: Frame, index: u64) {
        self.history.pop_front();
        self.history.push_back((frame[0] + frame[1]) * 0.5);
        self.since += 1;
        if self.since >= self.hop {
            self.since = 0;
            if self.shared.wanted() {
                let reading = Reading {
                    levels: self.levels(),
                    wave: self.wave(),
                };
                self.pending.push_back((index, reading));
            }
        }
    }

    // Start on a rising zero crossing, like an oscilloscope, so a steady tone
    // stands still.
    fn wave(&self) -> [u8; WAVE] {
        let latest = WINDOW - WAVE * self.stride;
        let start = (1..latest)
            .rev()
            .find(|&i| self.history[i - 1] <= 0. && self.history[i] > 0.)
            .unwrap_or(latest);
        std::array::from_fn(|i| {
            let from = start + i * self.stride;
            let sum: f32 = self.history.range(from..from + self.stride).sum();
            (128. + sum / self.stride as f32 * 127.).clamp(0., 255.) as u8
        })
    }

    fn levels(&mut self) -> Levels {
        for ((out, sample), shape) in self.input.iter_mut().zip(&self.history).zip(&self.shape) {
            *out = sample * shape;
        }
        let mut levels = [0; BANDS];
        if self
            .fft
            .process_with_scratch(&mut self.input, &mut self.output, &mut self.scratch)
            .is_err()
        {
            return levels;
        }
        for (i, level) in levels.iter_mut().enumerate() {
            let bins = &self.output[self.edges[i]..self.edges[i + 1].max(self.edges[i] + 1)];
            let peak = bins.iter().map(|c| c.norm()).fold(0f32, f32::max);
            // A full-scale sine peaks at a quarter of the window length. Music
            // falls away towards the treble, so lift each band a little more.
            let db = 20. * (peak / (WINDOW as f32 / 4.)).max(1e-6).log10() + i as f32 * 0.55;
            *level = ((db - FLOOR_DB) / RANGE_DB * 255.).clamp(0., 255.) as u8;
        }
        levels
    }

    pub fn publish(&mut self, consumed: u64) {
        let mut latest = None;
        while self.pending.front().is_some_and(|(at, _)| *at <= consumed) {
            latest = self.pending.pop_front();
        }
        if let Some((_, reading)) = latest {
            self.shared.set(reading);
        }
    }

    /// The sound goes on somewhere else, counted from zero. What shows now stays
    /// until then, so the visualizers don't go blank for a moment.
    pub fn restart(&mut self) {
        self.pending.clear();
        self.since = 0;
    }
}

impl Drop for Analyzer {
    fn drop(&mut self) {
        self.shared.clear();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tone(hz: f32, rate: u32) -> (Spectrum, Analyzer) {
        let shared = Spectrum::default();
        shared.poll();
        let mut analyzer = Analyzer::new(rate, shared.clone());
        for i in 0..WINDOW as u64 * 2 {
            let sample = (std::f32::consts::TAU * hz * i as f32 / rate as f32).sin();
            analyzer.push([sample; 2], i + 1);
        }
        (shared, analyzer)
    }

    #[test]
    fn tones_land_in_rising_bands_and_wait_until_heard() {
        let mut last = 0;
        for (hz, rate) in [(60., 44100), (440., 48000), (3000., 96000), (9000., 48000)] {
            let (shared, mut analyzer) = tone(hz, rate);
            analyzer.publish(0);
            assert_eq!(shared.poll().levels, [0; BANDS]);
            analyzer.publish(u64::MAX);
            let levels = shared.poll().levels;
            let loudest = (0..BANDS).max_by_key(|&i| levels[i]).unwrap();
            assert!(levels[loudest] > 200);
            assert!(loudest > last || last == 0, "{hz} Hz in band {loudest}");
            last = loudest;
        }
    }

    #[test]
    fn a_jump_does_not_blank_the_visualizers() {
        let (shared, mut analyzer) = tone(440., 48000);
        analyzer.publish(u64::MAX);
        let before = shared.poll().levels;
        analyzer.restart();
        for i in 0..=800 {
            analyzer.publish(i);
            assert!(shared.poll().levels.iter().max() >= before.iter().max());
            analyzer.push([(i as f32 * 0.3).sin(); 2], i + 1);
        }
        assert_ne!(shared.poll().levels, before);
    }

    #[test]
    fn idle_visualizers_cost_nothing_and_stopping_clears_the_levels() {
        let shared = Spectrum::default();
        let mut analyzer = Analyzer::new(48000, shared.clone());
        (0..4096).for_each(|i| analyzer.push([1.; 2], i));
        assert!(analyzer.pending.is_empty());
        let (shared, mut analyzer) = tone(440., 48000);
        analyzer.publish(u64::MAX);
        assert_ne!(shared.poll().levels, [0; BANDS]);
        drop(analyzer);
        assert_eq!(shared.poll().levels, [0; BANDS]);
        assert_eq!(shared.poll().wave, [SILENCE; WAVE]);
    }

    #[test]
    fn waveforms_start_on_a_rise_at_every_rate() {
        for rate in [8000, 44100, 48000, 192000] {
            let (shared, mut analyzer) = tone(200., rate);
            analyzer.publish(u64::MAX);
            let wave = shared.poll().wave;
            assert_eq!(wave.len(), WAVE);
            assert!((128..190).contains(&wave[0]), "{} at {rate}", wave[0]);
            assert!(wave[4] > wave[0], "{rate}");
            assert!(wave.iter().any(|&v| v > 235) && wave.iter().any(|&v| v < 20));
        }
    }
}

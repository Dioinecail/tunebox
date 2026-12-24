//! Describes how a song sounds in a few numbers, so that songs can be compared.
use super::{Result, decoder::Source};
use realfft::{RealFftPlanner, RealToComplex, num_complex::Complex};
use std::{f32::consts::PI, path::Path, sync::Arc};

/// Raise this when the numbers change their meaning. Songs are then heard again.
pub const VERSION: u32 = 1;
pub const SIZE: usize = 32;

/// Where each quality of the sound sits in a sketch.
pub mod at {
    use std::ops::Range;
    /// The color of the sound: which instruments and voices, and how they blend.
    pub const TIMBRE: Range<usize> = 0..12;
    /// How much that color changes.
    pub const MOTION: Range<usize> = 12..25;
    pub const LOUDNESS: usize = 25;
    pub const BRIGHTNESS: usize = 26;
    pub const SHIMMER: usize = 27;
    pub const NOISE: usize = 28;
    pub const ATTACK: usize = 29;
    /// How steady the beat is, from 0 to 1.
    pub const PULSE: usize = 30;
    /// Beats per minute, as a power of two.
    pub const TEMPO: usize = 31;
}

pub type Sketch = [f32; SIZE];

const RATE: u32 = 22_050;
const WINDOW: usize = 2048;
const HOP: usize = 512;
const BANDS: usize = 40;
const CEPSTRA: usize = 13;
/// Two excerpts say more than one: the start of a chorus and a later part.
const PARTS: [f32; 2] = [0.3, 0.62];
const EXCERPT: usize = 15 * RATE as usize;

/// Keeps the prepared transforms between songs.
pub struct Listener {
    fft: Arc<dyn RealToComplex<f32>>,
    window: Vec<f32>,
    /// First bin and weights of each mel band.
    bands: Vec<(usize, Vec<f32>)>,
}

impl Default for Listener {
    fn default() -> Self {
        let mel = |hz: f32| 1127. * (1. + hz / 700.).ln();
        let hz = |mel: f32| 700. * ((mel / 1127.).exp() - 1.);
        let (low, high) = (mel(40.), mel(10_000.));
        let edge = |i: usize| {
            hz(low + (high - low) * i as f32 / (BANDS + 1) as f32) * WINDOW as f32 / RATE as f32
        };
        let bands = (0..BANDS)
            .map(|band| {
                let (from, peak, to) = (edge(band), edge(band + 1), edge(band + 2));
                let first = from.ceil() as usize;
                let mut weights: Vec<f32> = (first..=to.floor() as usize)
                    .map(|bin| {
                        let bin = bin as f32;
                        ((bin - from) / (peak - from)).min((to - bin) / (to - peak))
                    })
                    .collect();
                // The lowest bands can fall between two bins.
                if weights.iter().sum::<f32>() < 0.2 {
                    return (peak.round() as usize, vec![1.]);
                }
                let sum: f32 = weights.iter().sum();
                weights.iter_mut().for_each(|w| *w /= sum);
                (first, weights)
            })
            .collect();
        Self {
            fft: RealFftPlanner::new().plan_fft_forward(WINDOW),
            window: (0..WINDOW)
                .map(|i| 0.5 - 0.5 * (2. * PI * i as f32 / WINDOW as f32).cos())
                .collect(),
            bands,
        }
    }
}

/// Mean and spread of everything it is given.
#[derive(Default, Clone, Copy)]
struct Tally {
    n: f32,
    sum: f32,
    squares: f32,
}

impl Tally {
    fn add(&mut self, value: f32) {
        self.n += 1.;
        self.sum += value;
        self.squares += value * value;
    }
    fn mean(&self) -> f32 {
        self.sum / self.n.max(1.)
    }
    fn spread(&self) -> f32 {
        (self.squares / self.n.max(1.) - self.mean().powi(2))
            .max(0.)
            .sqrt()
    }
}

/// Mono samples from one place in the song, or from its start.
fn excerpt(path: &Path, part: Option<f32>) -> Result<(Vec<f32>, Option<u32>)> {
    let mut source = Source::open(path, RATE)?;
    let duration = source.duration_ms;
    if let Some(ms) = duration.zip(part).map(|(ms, part)| ms as f32 * part) {
        source.skip(ms as u32)?;
    }
    let mut samples = Vec::with_capacity(EXCERPT);
    while samples.len() < EXCERPT && !source.eof {
        source.decode_packet()?;
        samples.extend(source.pending.drain(..).map(|[l, r]| (l + r) * 0.5));
    }
    samples.truncate(EXCERPT);
    Ok((samples, duration))
}

impl Listener {
    /// `None` when the file has nothing to hear, such as silence.
    pub fn listen(&self, path: &Path) -> Result<Option<Sketch>> {
        let (first, duration) = excerpt(path, Some(PARTS[0])).or_else(|_| excerpt(path, None))?;
        let mut parts = vec![first];
        if duration.is_some_and(|ms| ms > 50_000)
            && let Ok((second, _)) = excerpt(path, Some(PARTS[1]))
        {
            parts.push(second);
        }
        Ok(self.describe(&parts))
    }

    fn describe(&self, parts: &[Vec<f32>]) -> Option<Sketch> {
        let mut cepstra = [Tally::default(); CEPSTRA];
        let [mut loudness, mut brightness, mut noise, mut attack] = [Tally::default(); 4];
        let mut rhythm = Rhythm {
            echo: [0.; Rhythm::LONGEST + 2],
        };
        let mut input = self.fft.make_input_vec();
        let mut output = self.fft.make_output_vec();
        let mut scratch = self.fft.make_scratch_vec();
        for part in parts {
            let mut previous: Option<[f32; BANDS]> = None;
            let mut onsets = Vec::new();
            for frame in part.windows(WINDOW).step_by(HOP) {
                let energy = frame.iter().map(|s| s * s).sum::<f32>() / WINDOW as f32;
                if energy < 1e-8 {
                    onsets.push(0.);
                    previous = None;
                    continue;
                }
                for ((out, sample), weight) in input.iter_mut().zip(frame).zip(&self.window) {
                    *out = sample * weight;
                }
                self.fft
                    .process_with_scratch(&mut input, &mut output, &mut scratch)
                    .ok()?;
                let power: Vec<f32> = output.iter().map(Complex::norm_sqr).collect();
                let mut levels = [0.; BANDS];
                for (level, (first, weights)) in levels.iter_mut().zip(&self.bands) {
                    let sum: f32 = weights
                        .iter()
                        .zip(&power[*first..])
                        .map(|(w, p)| w * p)
                        .sum();
                    *level = (sum + 1e-6).ln();
                }
                for (k, tally) in cepstra.iter_mut().enumerate() {
                    let sum: f32 = levels
                        .iter()
                        .enumerate()
                        .map(|(i, level)| {
                            level * (PI * k as f32 * (i as f32 + 0.5) / BANDS as f32).cos()
                        })
                        .sum();
                    tally.add(sum / BANDS as f32);
                }
                loudness.add(energy.ln());
                let total: f32 = power.iter().sum::<f32>() + 1e-9;
                let center = power
                    .iter()
                    .enumerate()
                    .map(|(bin, p)| bin as f32 * p)
                    .sum::<f32>()
                    / total;
                brightness.add((center + 1.).log2());
                // Tones leave most bands empty, noise fills all of them.
                let mean = levels.iter().sum::<f32>() / BANDS as f32;
                let peak = levels.iter().copied().fold(f32::MIN, f32::max);
                noise.add(mean - peak);
                let onset = previous.map_or(0., |before| {
                    levels
                        .iter()
                        .zip(&before)
                        .map(|(now, then)| (now - then).max(0.))
                        .sum::<f32>()
                        / BANDS as f32
                });
                attack.add(onset);
                onsets.push(onset);
                previous = Some(levels);
            }
            rhythm.add(&onsets);
        }
        // Less than a second of sound says nothing.
        if loudness.n < 40. {
            return None;
        }
        let (tempo, pulse) = rhythm.beat();
        let mut sketch = [0.; SIZE];
        for (out, tally) in sketch[at::TIMBRE].iter_mut().zip(&cepstra[1..]) {
            *out = tally.mean();
        }
        for (out, tally) in sketch[at::MOTION].iter_mut().zip(&cepstra) {
            *out = tally.spread();
        }
        sketch[at::LOUDNESS] = loudness.mean();
        sketch[at::BRIGHTNESS] = brightness.mean();
        sketch[at::SHIMMER] = brightness.spread();
        sketch[at::NOISE] = noise.mean();
        sketch[at::ATTACK] = attack.mean();
        sketch[at::PULSE] = pulse;
        sketch[at::TEMPO] = tempo.log2();
        sketch.iter().all(|n| n.is_finite()).then_some(sketch)
    }
}

/// Finds the beat by comparing the onsets with themselves a moment later.
struct Rhythm {
    echo: [f32; Rhythm::LONGEST + 2],
}

impl Rhythm {
    const FRAMES_A_MINUTE: f32 = 60. * RATE as f32 / HOP as f32;
    // From 200 down to 55 beats a minute.
    const SHORTEST: usize = 13;
    const LONGEST: usize = 47;

    fn add(&mut self, onsets: &[f32]) {
        let mean = onsets.iter().sum::<f32>() / onsets.len().max(1) as f32;
        for (lag, sum) in self.echo.iter_mut().enumerate() {
            *sum += onsets
                .iter()
                .zip(onsets.iter().skip(lag))
                .map(|(a, b)| (a - mean) * (b - mean))
                .sum::<f32>();
        }
    }

    fn beat(&self) -> (f32, f32) {
        let whole = self.echo[0].max(1e-9);
        // People tap along at around 120, so prefer that over its half or double.
        let likely = |lag: usize| {
            let octaves = (Self::FRAMES_A_MINUTE / lag as f32 / 120.).log2();
            self.echo[lag] * (-0.5 * (octaves / 0.8).powi(2)).exp()
        };
        let best = (Self::SHORTEST..=Self::LONGEST)
            .max_by(|a, b| likely(*a).total_cmp(&likely(*b)))
            .unwrap_or(22);
        let [before, peak, after] = [best - 1, best, best + 1].map(|lag| self.echo[lag]);
        let bend = before - 2. * peak + after;
        let shift = if bend < -1e-9 {
            (0.5 * (before - after) / bend).clamp(-0.5, 0.5)
        } else {
            0.
        };
        (
            Self::FRAMES_A_MINUTE / (best as f32 + shift),
            (peak / whole).clamp(0., 1.),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Clicks at a tempo over a tone.
    fn song(bpm: f32, tone: f32, seconds: usize) -> Vec<f32> {
        let beat = 60. * RATE as f32 / bpm;
        (0..seconds * RATE as usize)
            .map(|i| {
                let since = i as f32 % beat / RATE as f32;
                let at = i as f32 / RATE as f32;
                0.2 * (2. * PI * tone * at).sin()
                    + 0.6 * (-since * 60.).exp() * (2. * PI * 1800. * at).sin()
            })
            .collect()
    }

    #[test]
    fn tempo_and_tone_are_heard() {
        let listener = Listener::default();
        let hear = |bpm, tone| listener.describe(&[song(bpm, tone, 12)]).unwrap();
        for bpm in [90., 120., 150.] {
            let found = hear(bpm, 220.);
            assert!((found[at::TEMPO].exp2() - bpm).abs() < 3., "{bpm}");
            assert!(found[at::PULSE] > 0.5);
        }
        let (dark, close, bright) = (hear(120., 220.), hear(120., 240.), hear(120., 5000.));
        assert!(bright[at::BRIGHTNESS] > dark[at::BRIGHTNESS] + 1.);
        let apart = |a: &Sketch, b: &Sketch| {
            a[at::TIMBRE]
                .iter()
                .zip(&b[at::TIMBRE])
                .map(|(a, b)| (a - b).powi(2))
                .sum::<f32>()
        };
        assert!(apart(&dark, &close) < apart(&dark, &bright) / 4.);
        // The same song mastered louder still sounds the same.
        let loud: Vec<_> = song(120., 220., 12).iter().map(|s| s * 1.5).collect();
        assert!(apart(&dark, &listener.describe(&[loud]).unwrap()) < 0.05);
    }

    #[test]
    fn silence_and_scraps_have_no_sketch() {
        let listener = Listener::default();
        assert!(listener.describe(&[vec![0.; EXCERPT]]).is_none());
        assert!(
            listener
                .describe(&[song(120., 220., 1)[..9000].to_vec()])
                .is_none()
        );
        assert!(listener.describe(&[]).is_none());
    }
}

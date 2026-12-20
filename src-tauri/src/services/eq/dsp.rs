use super::{EqCurve, EqState};
use std::f64::consts::{SQRT_2, TAU};

// Peaking EQ, transposed direct form II. Stereo shares coefficients only.
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    history: [[f64; 2]; 2],
}

impl Biquad {
    fn new(rate: u32, frequency: u32, db: f64) -> Self {
        let omega = TAU * frequency as f64 / rate as f64;
        let amplitude = 10f64.powf(db / 40.);
        let alpha = omega.sin() / (2. * SQRT_2);
        let a0 = 1. + alpha / amplitude;
        let a1 = -2. * omega.cos() / a0;
        Self {
            b: [
                (1. + alpha * amplitude) / a0,
                a1,
                (1. - alpha * amplitude) / a0,
            ],
            a: [a1, (1. - alpha / amplitude) / a0],
            history: [[0.; 2]; 2],
        }
    }

    fn filter(&mut self, frame: &mut [f64; 2]) {
        for (x, z) in frame.iter_mut().zip(&mut self.history) {
            let y = self.b[0] * *x + z[0];
            z[0] = self.b[1] * *x - self.a[0] * y + z[1];
            z[1] = self.b[2] * *x - self.a[1] * y;
            *x = y;
        }
    }
}

struct Bank {
    gain: f64,
    filters: Vec<Biquad>,
}

impl Bank {
    fn new(rate: u32, curve: EqCurve) -> Self {
        let filters = curve
            .frequencies
            .into_iter()
            .zip(curve.bands)
            .filter(|(hz, db)| 2 * hz < rate && *db != 0.)
            .map(|(hz, db)| Biquad::new(rate, hz, db))
            .collect();
        Self {
            gain: 10f64.powf(curve.preamp / 20.),
            filters,
        }
    }

    fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        if self.filters.is_empty() && self.gain == 1. {
            return input;
        }
        let mut frame = input.map(|x| f64::from(x) * self.gain);
        for filter in &mut self.filters {
            filter.filter(&mut frame);
        }
        frame.map(|x| x as f32)
    }
}

pub struct Equalizer {
    rate: u32,
    current: Bank,
    target: EqCurve,
    next: Option<Bank>,
    fade_frame: u32,
    fade_len: u32,
}

impl EqState {
    fn effective(&self) -> EqCurve {
        if self.enabled {
            self.curve
        } else {
            EqCurve::default()
        }
    }
}

impl Equalizer {
    pub fn new(rate: u32, settings: &EqState) -> Self {
        let target = settings.effective();
        Self {
            rate,
            current: Bank::new(rate, target),
            target,
            next: None,
            fade_frame: 0,
            fade_len: (rate / 50).max(1),
        }
    }

    // Called once per block on the player thread. Let a 20 ms fade finish
    // before taking the latest edit instead of accumulating intermediate paths.
    pub fn update(&mut self, settings: &EqState) {
        let target = settings.effective();
        if self.next.is_none() && self.target != target {
            self.target = target;
            self.next = Some(Bank::new(self.rate, target));
            self.fade_frame = 0;
        }
    }

    pub fn process(&mut self, input: [f32; 2]) -> [f32; 2] {
        let old = self.current.process(input);
        let Some(next) = &mut self.next else {
            return old;
        };
        let new = next.process(input);
        self.fade_frame += 1;
        if self.fade_frame >= self.fade_len {
            self.current = self.next.take().unwrap();
            return new;
        }
        let mix = self.fade_frame as f32 / self.fade_len as f32;
        std::array::from_fn(|ch| old[ch] + (new[ch] - old[ch]) * mix)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn center_gains_match_and_channels_are_independent() {
        for rate in [44100, 48000] {
            let mut frequencies = EqCurve::default().frequencies;
            frequencies[5] = 1473;
            for (band, hz) in frequencies.into_iter().enumerate() {
                for db in [-6., 6.] {
                    let mut settings = EqState {
                        enabled: true,
                        ..Default::default()
                    };
                    settings.curve.bands[band] = db;
                    settings.curve.frequencies = frequencies;
                    let mut eq = Equalizer::new(rate, &settings);
                    let mut input = 0.;
                    let mut output = 0.;
                    for i in 0..rate {
                        let x = (TAU * hz as f64 * i as f64 / rate as f64).sin() * 0.1;
                        let [left, right] = eq.process([x as f32, 0.]);
                        assert_eq!(right, 0.);
                        if i >= rate / 2 {
                            input += x * x;
                            output += f64::from(left).powi(2);
                        }
                    }
                    let measured = 10. * (output / input).log10();
                    assert!(
                        (measured - db).abs() < 0.02,
                        "{rate}Hz: {hz}Hz, {measured}dB"
                    );
                }
            }
        }
    }

    #[test]
    fn switching_curves_keeps_a_continuous_tone() {
        let mut settings = EqState {
            enabled: true,
            ..Default::default()
        };
        settings.curve.bands[5] = -6.;
        let mut eq = Equalizer::new(48000, &settings);
        let mut previous = 0.;
        for i in 0..24000 {
            if i % 2400 == 600 {
                settings.curve.bands[5] *= -1.;
                eq.update(&settings);
            }
            // Quadrature channels expose a dropout even at a zero crossing.
            let (s, c) = (TAU * i as f64 / 48.).sin_cos();
            let [l, r] = eq.process([s as f32 * 0.2, c as f32 * 0.2]);
            if i > 480 {
                assert!((0.095..0.41).contains(&l.hypot(r)));
                assert!((l - previous).abs() < 0.055);
            }
            previous = l;
        }
    }

    #[test]
    fn bypass_crossfades_and_skips_nyquist() {
        let mut settings = EqState {
            enabled: true,
            ..Default::default()
        };
        settings.curve.bands[9] = 12.;
        let mut eq = Equalizer::new(32000, &settings);
        let input = [0.25, -0.5];
        assert_eq!(eq.process(input), input);
        settings.curve.preamp = 6.;
        eq.update(&settings);
        let mut prev = input[0];
        for _ in 0..640 {
            let value = eq.process(input)[0];
            assert!((prev - value).abs() < 0.001);
            prev = value;
        }
        assert!((prev - 0.4988).abs() < 0.001);
        settings.enabled = false;
        eq.update(&settings);
        for _ in 0..640 {
            eq.process(input);
        }
        assert_eq!(eq.process(input), input);
    }
}

use super::{EqCurve, EqState, PassFilter};
use std::f64::consts::TAU;

// Transposed direct form II. Stereo shares coefficients only.
struct Biquad {
    b: [f64; 3],
    a: [f64; 2],
    history: [[f64; 2]; 2],
}

impl Biquad {
    fn new(rate: u32, frequency: u32, db: f64, q: f64) -> Self {
        let omega = TAU * frequency as f64 / rate as f64;
        let amplitude = 10f64.powf(db / 40.);
        let alpha = omega.sin() / (2. * q);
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

    fn pass(rate: u32, filter: PassFilter, highpass: bool) -> Self {
        let omega = TAU * filter.frequency as f64 / rate as f64;
        let (sin, cos) = omega.sin_cos();
        // Web Audio expresses Q in dB for lowpass and highpass only.
        let alpha = sin / (2. * 10f64.powf(filter.q / 20.));
        let a0 = 1. + alpha;
        let sign = if highpass { -1. } else { 1. };
        let b0 = (1. - sign * cos) / (2. * a0);
        Self {
            b: [b0, sign * 2. * b0, b0],
            a: [-2. * cos / a0, (1. - alpha) / a0],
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
        let pass = |filter: PassFilter, highpass| {
            (filter.enabled && 2 * filter.frequency < rate)
                .then(|| Biquad::pass(rate, filter, highpass))
        };
        let peaks = curve
            .frequencies
            .into_iter()
            .zip(curve.bands)
            .zip(curve.q)
            .filter(|((hz, db), _)| 2 * hz < rate && *db != 0.)
            .map(|((hz, db), q)| Biquad::new(rate, hz, db, q));
        let filters = pass(curve.highpass, true)
            .into_iter()
            .chain(peaks)
            .chain(pass(curve.lowpass, false))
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
    fn pass_filters_reject_opposite_ends_and_match_web_audio_resonance() {
        for highpass in [true, false] {
            let mut curve = EqCurve::default();
            let filter = if highpass {
                &mut curve.highpass
            } else {
                &mut curve.lowpass
            };
            filter.enabled = true;
            filter.frequency = 1000;
            filter.q = 3.;
            let measure = |hz: f64| {
                let mut bank = Bank::new(48000, curve);
                let mut power = 0.;
                for i in 0..9600 {
                    let x = (TAU * hz * i as f64 / 48000.).sin();
                    let [y, right] = bank.process([x as f32, 0.]);
                    assert_eq!(right, 0.);
                    if i >= 4800 {
                        power += f64::from(y).powi(2);
                    }
                }
                10. * (power / 2400.).log10()
            };
            assert!((measure(1000.) - 3.).abs() < 0.01);
            assert!(measure(if highpass { 100. } else { 10000. }) < -39.);
            assert!(measure(if highpass { 10000. } else { 100. }).abs() < 0.1);
        }
    }

    #[test]
    fn cutoff_filters_follow_bypass_and_nyquist() {
        let mut settings = EqState::default();
        settings.curve.highpass.enabled = true;
        settings.curve.lowpass.enabled = true;
        let input = [0.25, -0.5];
        assert_eq!(Equalizer::new(48000, &settings).process(input), input);
        settings.enabled = true;
        assert_eq!(Equalizer::new(48000, &settings).current.filters.len(), 2);
        assert_eq!(Equalizer::new(32000, &settings).current.filters.len(), 1);
    }

    #[test]
    fn higher_q_narrows_the_boost_without_changing_center_gain() {
        let measure = |q, hz: f64| {
            let mut curve = EqCurve::default();
            curve.bands[5] = 6.;
            curve.q[5] = q;
            let mut bank = Bank::new(48000, curve);
            let mut power = 0.;
            for i in 0..9600 {
                let x = (TAU * hz * i as f64 / 48000.).sin();
                let [y, _] = bank.process([x as f32, 0.]);
                if i >= 4800 {
                    power += f64::from(y).powi(2);
                }
            }
            10. * (power / 2400.).log10()
        };
        for q in [0.1, 10.] {
            assert!((measure(q, 1000.) - 6.).abs() < 0.01);
        }
        assert!(measure(0.1, 1500.) > 5.);
        assert!(measure(10., 1500.) < 0.2);
    }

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

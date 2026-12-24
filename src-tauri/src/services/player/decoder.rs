use super::{Frame, Result};
use rubato::{FftFixedIn, Resampler};
use std::{collections::VecDeque, fs::File, io::ErrorKind, path::Path};
use symphonia::core::{
    audio::{Channels, SampleBuffer},
    codecs::Decoder,
    errors::Error,
    formats::{FormatOptions, FormatReader, SeekMode, SeekTo},
    io::MediaSourceStream,
    probe::Hint,
    units::{Time, TimeBase},
};

pub(super) struct Source {
    format: Box<dyn FormatReader>,
    codec: Box<dyn Decoder>,
    id: u32,
    timebase: Option<TimeBase>,
    pub duration_ms: Option<u32>,
    output_rate: u32,
    convert: Option<Converter>,
    skip_seconds: f64,
    pub pending: VecDeque<Frame>,
    pub eof: bool,
    /// Packets in a row that could not be decoded.
    damaged: u32,
    readable: bool,
}

/// About ten seconds of MP3. A file with more than that in a row is broken.
const MOST_DAMAGED: u32 = 400;

impl Source {
    pub fn open(path: &Path, output_rate: u32) -> Result<Self> {
        let mut hint = Hint::new();
        if let Some(ext) = path.extension().and_then(|s| s.to_str()) {
            hint.with_extension(ext);
        }
        let stream = MediaSourceStream::new(Box::new(File::open(path)?), Default::default());
        let options = FormatOptions {
            enable_gapless: true,
            ..Default::default()
        };
        let format = symphonia::default::get_probe()
            .format(&hint, stream, &options, &Default::default())?
            .format;
        let track = format.default_track().ok_or("No audio track")?;
        let params = &track.codec_params;
        let codec = symphonia::default::get_codecs().make(params, &Default::default())?;
        let timebase = params
            .time_base
            .or_else(|| params.sample_rate.map(|r| TimeBase::new(1, r)));
        let duration_ms = timebase
            .zip(params.n_frames)
            .map(|(base, frames)| {
                let t = base.calc_time(frames);
                ((t.seconds as f64 + t.frac) * 1000.).round() as u32
            })
            .filter(|n| *n > 0);
        Ok(Self {
            id: track.id,
            format,
            codec,
            timebase,
            duration_ms,
            output_rate,
            convert: None,
            skip_seconds: 0.,
            pending: VecDeque::new(),
            eof: false,
            damaged: 0,
            readable: false,
        })
    }

    pub fn seek(&mut self, ms: u32) -> Result<()> {
        self.go(ms, SeekMode::Accurate)
    }

    /// Jump to about this time. An accurate seek can read the file up to there.
    pub fn skip(&mut self, ms: u32) -> Result<()> {
        self.go(ms, SeekMode::Coarse)?;
        self.skip_seconds = 0.;
        Ok(())
    }

    fn go(&mut self, ms: u32, mode: SeekMode) -> Result<()> {
        // Decode a short preroll to rebuild codec history (MP3 reservoir, Vorbis overlap).
        let target = ms as f64 / 1000.;
        let pos = self.format.seek(
            mode,
            SeekTo::Time {
                time: Time::from((target - 0.25).max(0.)),
                track_id: Some(self.id),
            },
        )?;
        self.codec.reset();
        let actual = self
            .timebase
            .ok_or("No seek timebase")?
            .calc_time(pos.actual_ts);
        self.skip_seconds = (target - actual.seconds as f64 - actual.frac).max(0.);
        self.pending.clear();
        self.convert = None;
        self.eof = false;
        Ok(())
    }

    pub fn decode_packet(&mut self) -> Result<()> {
        let packet = match self.format.next_packet() {
            Ok(p) => p,
            Err(Error::IoError(e)) if e.kind() == ErrorKind::UnexpectedEof => {
                if self.damaged > 0 && !self.readable {
                    return Err("Nothing in this file can be played".into());
                }
                if let Some(c) = &mut self.convert {
                    c.finish(&mut self.pending)?;
                }
                self.eof = true;
                return Ok(());
            }
            Err(e) => return Err(e.into()),
        };
        if packet.track_id() != self.id {
            return Ok(());
        }
        let audio = match self.codec.decode(&packet) {
            Ok(audio) => audio,
            // A damaged spot. The next packet usually plays fine again. Codecs
            // describe damage in many ways, even as an unsupported feature.
            Err(e) if self.damaged < MOST_DAMAGED => {
                self.damaged += 1;
                if self.damaged == 1 {
                    tracing::warn!(%e, "Skipping damaged audio");
                }
                return Ok(());
            }
            Err(e) => return Err(e.into()),
        };
        self.damaged = 0;
        self.readable = true;
        let spec = *audio.spec();
        let mut buffer = SampleBuffer::<f32>::new(audio.capacity() as u64, spec);
        buffer.copy_interleaved_ref(audio);
        let channels = spec.channels.count();
        let frames = buffer.samples().chunks_exact(channels);
        let skip = ((self.skip_seconds * spec.rate as f64).round() as usize).min(frames.len());
        self.skip_seconds = (self.skip_seconds - skip as f64 / spec.rate as f64).max(0.);
        if spec.rate != self.output_rate && self.convert.is_none() {
            self.convert = Some(Converter::new(spec.rate, self.output_rate)?);
        }
        for samples in frames.skip(skip) {
            let frame = stereo(samples, spec.channels);
            if let Some(c) = &mut self.convert {
                c.push(frame, &mut self.pending)?;
            } else {
                self.pending.push_back(frame);
            }
        }
        Ok(())
    }
}

fn stereo(samples: &[f32], layout: Channels) -> Frame {
    match samples {
        [mono] => [*mono; 2],
        [l, r] => [*l, *r],
        _ => {
            let mut mix = [0.; 2];
            for (ch, &sample) in layout.iter().zip(samples) {
                let weights = match ch {
                    Channels::FRONT_LEFT => [1., 0.],
                    Channels::FRONT_RIGHT => [0., 1.],
                    Channels::REAR_LEFT | Channels::SIDE_LEFT => [0.7, 0.],
                    Channels::REAR_RIGHT | Channels::SIDE_RIGHT => [0., 0.7],
                    Channels::LFE1 | Channels::LFE2 => [0., 0.],
                    _ => [0.7, 0.7],
                };
                for i in 0..2 {
                    mix[i] += weights[i] * sample * 0.5;
                }
            }
            mix
        }
    }
}

// Preserve FFT history across packet boundaries. Strip the initial filter delay
// and flush the final partial block without extending the song with padding.
struct Converter {
    fft: FftFixedIn<f32>,
    input: [Vec<f32>; 2],
    delay: usize,
    ratio: f64,
    received: u64,
    written: u64,
}

impl Converter {
    fn new(from: u32, to: u32) -> Result<Self> {
        let fft = FftFixedIn::new(from as usize, to as usize, 1024, 2, 2)?;
        Ok(Self {
            delay: fft.output_delay(),
            fft,
            input: [Vec::new(), Vec::new()],
            ratio: to as f64 / from as f64,
            received: 0,
            written: 0,
        })
    }

    fn push(&mut self, frame: Frame, out: &mut VecDeque<Frame>) -> Result<()> {
        self.received += 1;
        self.input[0].push(frame[0]);
        self.input[1].push(frame[1]);
        if self.input[0].len() == self.fft.input_frames_next() {
            self.block(out)?;
        }
        Ok(())
    }

    fn target(&self) -> u64 {
        (self.received as f64 * self.ratio).round() as u64
    }

    fn block(&mut self, out: &mut VecDeque<Frame>) -> Result<()> {
        let data = self.fft.process(&self.input, None)?;
        for input in &mut self.input {
            input.clear();
        }
        let skip = self.delay.min(data[0].len());
        self.delay -= skip;
        let n = (data[0].len() - skip).min((self.target() - self.written) as usize);
        out.extend((skip..skip + n).map(|i| [data[0][i], data[1][i]]));
        self.written += n as u64;
        Ok(())
    }

    fn finish(&mut self, out: &mut VecDeque<Frame>) -> Result<()> {
        while self.written < self.target() {
            for input in &mut self.input {
                input.resize(self.fft.input_frames_next(), 0.);
            }
            self.block(out)?;
        }
        Ok(())
    }
}

use super::{Frame, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering},
};

type Tagged = (u32, Frame);

struct Control {
    epoch: AtomicU32,
    paused: AtomicBool,
    failed: AtomicBool,
    volume: AtomicU8,
    underruns: AtomicU32,
    ending: AtomicBool,
}

pub(super) struct Output {
    _stream: Option<cpal::Stream>,
    tx: Producer<Tagged>,
    control: Arc<Control>,
    pub rate: u32,
    pub name: String,
    epoch: u32,
    pub sent: u64,
}

pub(super) struct Render {
    rx: Consumer<Tagged>,
    control: Arc<Control>,
    epoch: u32,
    gain: f32,
}

impl Output {
    pub(super) fn pair(rate: u32, volume: u8) -> (Self, Render) {
        let (tx, rx) = RingBuffer::new(rate as usize / 5);
        let control = Arc::new(Control {
            epoch: AtomicU32::new(0),
            paused: AtomicBool::new(true),
            failed: AtomicBool::new(false),
            volume: AtomicU8::new(volume),
            underruns: AtomicU32::new(0),
            ending: AtomicBool::new(false),
        });
        (
            Self {
                _stream: None,
                tx,
                control: control.clone(),
                rate,
                name: String::new(),
                epoch: 0,
                sent: 0,
            },
            Render {
                rx,
                control,
                epoch: 0,
                gain: 0.,
            },
        )
    }

    pub fn devices() -> Result<Vec<String>> {
        Ok(cpal::default_host()
            .output_devices()?
            .filter_map(|device| device.name().ok())
            .collect())
    }

    pub fn default_name() -> Option<String> {
        cpal::default_host().default_output_device()?.name().ok()
    }

    pub fn open(volume: u8, preferred: Option<&str>) -> Result<Self> {
        let host = cpal::default_host();
        if let Some(name) = preferred
            && let Ok(mut devices) = host.output_devices()
            && let Some(device) = devices.find(|d| d.name().ok().as_deref() == Some(name))
        {
            match Self::connect(volume, device) {
                Ok(output) => return Ok(output),
                Err(e) => tracing::warn!(%e,"Selected device unavailable; using Windows default"),
            }
        }
        let device = host
            .default_output_device()
            .ok_or("No default output device")?;
        Self::connect(volume, device)
    }

    fn connect(volume: u8, device: cpal::Device) -> Result<Self> {
        let config = device.default_output_config()?;
        let (mut output, render) = Self::pair(config.sample_rate().0, volume);
        output.name = device.name()?;
        let stream = match config.sample_format() {
            cpal::SampleFormat::F32 => render.stream::<f32>(&device, &config.config())?,
            cpal::SampleFormat::I16 => render.stream::<i16>(&device, &config.config())?,
            cpal::SampleFormat::U16 => render.stream::<u16>(&device, &config.config())?,
            cpal::SampleFormat::I32 => render.stream::<i32>(&device, &config.config())?,
            format => return Err(format!("Unsupported output format: {format:?}").into()),
        };
        stream.play()?;
        output._stream = Some(stream);
        Ok(output)
    }

    pub fn volume(&self, volume: u8) {
        self.control.volume.store(volume, Ordering::Relaxed);
    }
    pub fn pause(&self, paused: bool) {
        self.control.paused.store(paused, Ordering::Release);
    }
    pub fn failed(&self) -> bool {
        self.control.failed.load(Ordering::Acquire)
    }
    pub fn underruns(&self) -> u32 {
        self.control.underruns.load(Ordering::Relaxed)
    }
    pub fn ending(&self, value: bool) {
        self.control.ending.store(value, Ordering::Release);
    }
    pub fn free(&self) -> usize {
        self.tx.slots()
    }
    pub fn queued(&self) -> usize {
        self.tx.buffer().capacity() - self.free()
    }

    pub fn reset(&mut self) {
        self.pause(true);
        self.ending(false);
        self.epoch = self.epoch.wrapping_add(1);
        self.control.epoch.store(self.epoch, Ordering::Release);
        self.sent = 0;
    }

    pub fn consumed(&self) -> u64 {
        // Stale frames precede all new frames until the consumer discards them.
        self.sent.saturating_sub(self.queued() as u64)
    }

    pub fn write(&mut self, frames: impl Iterator<Item = Frame>) {
        for frame in frames {
            // Single producer: the caller reserved at most free() frames.
            self.tx
                .push((self.epoch, frame))
                .expect("ring capacity exceeded");
            self.sent += 1;
        }
    }
}

impl Render {
    fn stream<T: cpal::SizedSample + cpal::FromSample<f32>>(
        mut self,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
    ) -> Result<cpal::Stream> {
        let channels = config.channels as usize;
        let control = self.control.clone();
        Ok(device.build_output_stream(
            config,
            move |data: &mut [T], _| self.fill(data, channels),
            move |_| control.failed.store(true, Ordering::Release),
            None,
        )?)
    }

    // WASAPI callback: only atomics, bounded ring reads, gain and sample conversion.
    pub(super) fn fill<T: cpal::SizedSample + cpal::FromSample<f32>>(
        &mut self,
        data: &mut [T],
        channels: usize,
    ) {
        let target = self.control.volume.load(Ordering::Relaxed) as f32 / 100.;
        let mut discard_budget = self.rx.buffer().capacity();
        let mut starved = false;
        for frame in data.chunks_exact_mut(channels) {
            let mut stereo = [0.; 2];
            if self.rx.is_empty()
                && !self.control.paused.load(Ordering::Acquire)
                && !self.control.ending.load(Ordering::Acquire)
            {
                starved = true;
            }
            while let Ok(&(epoch, _)) = self.rx.peek() {
                if epoch != self.control.epoch.load(Ordering::Acquire) {
                    if discard_budget == 0 {
                        break;
                    }
                    discard_budget -= 1;
                    let _ = self.rx.pop();
                    continue;
                }
                if self.control.paused.load(Ordering::Acquire) {
                    break;
                }
                if epoch != self.epoch {
                    self.epoch = epoch;
                    self.gain = 0.;
                }
                if let Ok((_, samples)) = self.rx.pop() {
                    self.gain += (target - self.gain).clamp(-0.005, 0.005);
                    stereo = samples.map(|s| (s * self.gain).clamp(-1., 1.));
                }
                break;
            }
            if channels == 1 {
                frame[0] = T::from_sample((stereo[0] + stereo[1]) * 0.5);
            } else {
                frame[0] = T::from_sample(stereo[0]);
                frame[1] = T::from_sample(stereo[1]);
                frame[2..].fill(T::from_sample(0.));
            }
        }
        if starved {
            self.control.underruns.fetch_add(1, Ordering::Relaxed);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fake_device_counts_consumption_and_drops_stale_audio_even_when_paused() {
        let (mut out, mut device) = Output::pair(48000, 100);
        out.write(std::iter::repeat_n([1.; 2], 600));
        let mut samples = [0.; 512];
        device.fill(&mut samples, 2);
        assert_eq!(out.consumed(), 0);
        assert!(samples.iter().all(|&s| s == 0.));
        out.pause(false);
        device.fill(&mut samples, 2);
        assert_eq!(out.consumed(), 256);
        assert_eq!(samples[511], 1.);
        for _ in 0..3 {
            out.reset();
            out.write(std::iter::repeat_n([-1.; 2], 128));
        }
        device.fill(&mut samples, 2);
        assert_eq!(out.queued(), 128);
        assert_eq!(out.consumed(), 0);
        out.pause(false);
        device.fill(&mut samples, 2);
        assert!(samples[..256].iter().all(|&s| s < 0.));
        assert!(samples[256..].iter().all(|&s| s == 0.));
        assert_eq!(out.consumed(), 128);
        assert_eq!(out.underruns(), 1);
    }
}

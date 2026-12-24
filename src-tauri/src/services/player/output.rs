use super::{Frame, Result};
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::{
    Arc,
    atomic::{AtomicBool, AtomicU8, AtomicU32, Ordering},
};

type Tagged = (u32, Frame);

/// How much louder or quieter one frame can be than the one before.
const STEP: f32 = 0.005;

/// The outputs Windows has right now, by id.
#[derive(Clone, Default, PartialEq)]
pub(super) struct Endpoints {
    pub default: Option<String>,
    active: Vec<String>,
}

/// Look at the outputs without opening any of them. This runs all the time, and
/// opening a device can disturb what it is playing.
#[cfg(windows)]
pub(super) fn endpoints() -> Endpoints {
    use windows::{
        Win32::{
            Media::Audio::{
                DEVICE_STATE_ACTIVE, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, eConsole,
                eRender,
            },
            System::Com::{
                CLSCTX_ALL, COINIT_MULTITHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree,
            },
        },
        core::Result,
    };
    // SAFETY: plain COM calls. The id is copied before its memory is released.
    unsafe {
        let id = |device: IMMDevice| -> Result<String> {
            let raw = device.GetId()?;
            let text = raw.to_string().unwrap_or_default();
            CoTaskMemFree(Some(raw.0 as _));
            Ok(text)
        };
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
        let list = || -> Result<Endpoints> {
            let all: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
            let outputs = all.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
            let mut active = (0..outputs.GetCount()?)
                .filter_map(|i| outputs.Item(i).and_then(id).ok())
                .collect::<Vec<_>>();
            active.sort();
            Ok(Endpoints {
                default: all
                    .GetDefaultAudioEndpoint(eRender, eConsole)
                    .and_then(id)
                    .ok(),
                active,
            })
        };
        list().unwrap_or_default()
    }
}

#[cfg(not(windows))]
pub(super) fn endpoints() -> Endpoints {
    Endpoints {
        default: Output::default_name(),
        active: Output::devices().unwrap_or_default(),
    }
}

/// Windows briefly reports no or other outputs while it rearranges them. A
/// change counts once it is seen twice in a row.
pub(super) struct Changes {
    known: Endpoints,
    seen: Endpoints,
}

impl Changes {
    pub fn new(now: Endpoints) -> Self {
        Self {
            known: now.clone(),
            seen: now,
        }
    }

    pub fn settled(&mut self, now: Endpoints) -> bool {
        let steady = now == self.seen;
        self.seen = now;
        if !steady || self.seen == self.known {
            return false;
        }
        self.known = self.seen.clone();
        true
    }
}

/// Let the calling thread go first when the processor is busy. The player only
/// works for a moment at a time, so nothing else has to wait for it.
pub(super) fn hurry() {
    #[cfg(windows)]
    // SAFETY: the pseudo handle always refers to the calling thread.
    unsafe {
        use windows::Win32::System::Threading::{
            GetCurrentThread, SetThreadPriority, THREAD_PRIORITY_HIGHEST,
        };
        let _ = SetThreadPriority(GetCurrentThread(), THREAD_PRIORITY_HIGHEST);
    }
}

pub(super) fn reserve_frames(rate: u32) -> usize {
    rate as usize / 2
}

#[cfg(windows)]
mod scheduling {
    use windows::{
        Win32::{
            Foundation::HANDLE,
            System::Threading::{
                AVRT_PRIORITY_HIGH, AvRevertMmThreadCharacteristics, AvSetMmThreadCharacteristicsW,
                AvSetMmThreadPriority,
            },
        },
        core::w,
    };

    struct AudioTask(HANDLE);

    impl AudioTask {
        fn register() -> Option<Self> {
            let mut index = 0;
            // SAFETY: the task name is static and the task index is writable.
            // MMCSS may be disabled; the stream can still run normally.
            unsafe {
                let handle = AvSetMmThreadCharacteristicsW(w!("Audio"), &mut index).ok()?;
                let _ = AvSetMmThreadPriority(handle, AVRT_PRIORITY_HIGH);
                Some(Self(handle))
            }
        }
    }

    impl Drop for AudioTask {
        fn drop(&mut self) {
            // SAFETY: TLS releases the registration on the same WASAPI thread.
            unsafe {
                let _ = AvRevertMmThreadCharacteristics(self.0);
            }
        }
    }

    thread_local! {
        static TASK: Option<AudioTask> = AudioTask::register();
    }

    pub(super) fn register() -> bool {
        TASK.with(Option::is_some)
    }
}

struct Control {
    epoch: AtomicU32,
    paused: AtomicBool,
    failed: AtomicBool,
    volume: AtomicU8,
    underruns: AtomicU32,
    /// Times Windows had already played everything when it asked for more.
    late: AtomicU32,
    ending: AtomicBool,
    #[cfg(test)]
    mmcss: AtomicBool,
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
    /// The latest sound, which fades out when it is paused.
    last: Frame,
}

impl Output {
    pub(super) fn pair(rate: u32, volume: u8) -> (Self, Render) {
        // Room for new sound next to a full reserve that is about to be thrown
        // away, so a jump doesn't wait for the device to get rid of it.
        let (tx, rx) = RingBuffer::new(reserve_frames(rate) * 2);
        let control = Arc::new(Control {
            epoch: AtomicU32::new(0),
            paused: AtomicBool::new(true),
            failed: AtomicBool::new(false),
            volume: AtomicU8::new(volume),
            underruns: AtomicU32::new(0),
            late: AtomicU32::new(0),
            ending: AtomicBool::new(false),
            #[cfg(test)]
            mmcss: AtomicBool::new(false),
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
                last: [0.; 2],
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
        let mut stream_config = config.config();
        // The decoder reserve cannot help if Windows schedules the callback
        // late. Give the shared-mode endpoint its own scheduling margin.
        #[cfg(windows)]
        {
            stream_config.buffer_size =
                cpal::BufferSize::Fixed(stream_config.sample_rate.0 * 60 / 1000);
            match Self::start(volume, &device, &stream_config, config.sample_format()) {
                Ok(output) => return Ok(output),
                Err(e) => tracing::warn!(%e, "Retrying with default device buffer"),
            }
            stream_config.buffer_size = cpal::BufferSize::Default;
        }
        Self::start(volume, &device, &stream_config, config.sample_format())
    }

    fn start(
        volume: u8,
        device: &cpal::Device,
        config: &cpal::StreamConfig,
        format: cpal::SampleFormat,
    ) -> Result<Self> {
        let (mut output, render) = Self::pair(config.sample_rate.0, volume);
        output.name = device.name()?;
        let stream = match format {
            cpal::SampleFormat::F32 => render.stream::<f32>(device, config)?,
            cpal::SampleFormat::I16 => render.stream::<i16>(device, config)?,
            cpal::SampleFormat::U16 => render.stream::<u16>(device, config)?,
            cpal::SampleFormat::I32 => render.stream::<i32>(device, config)?,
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
    pub fn late(&self) -> u32 {
        self.control.late.load(Ordering::Relaxed)
    }
    pub fn ending(&self, value: bool) {
        self.control.ending.store(value, Ordering::Release);
    }
    pub fn free(&self) -> usize {
        let fresh = self.queued().min(self.sent as usize);
        self.tx
            .slots()
            .min(reserve_frames(self.rate).saturating_sub(fresh))
    }
    pub fn queued(&self) -> usize {
        self.tx.buffer().capacity() - self.tx.slots()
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
        #[cfg(windows)]
        let mut first = true;
        // The first request fills the whole device buffer. A later one that
        // large means the device ran dry before this thread got its turn.
        let mut whole = 0;
        Ok(device.build_output_stream(
            config,
            move |data: &mut [T], _| {
                #[cfg(windows)]
                if first {
                    first = false;
                    let _registered = scheduling::register();
                    #[cfg(test)]
                    self.control.mmcss.store(_registered, Ordering::Relaxed);
                }
                if whole == 0 {
                    whole = data.len();
                } else if data.len() >= whole {
                    self.control.late.fetch_add(1, Ordering::Relaxed);
                }
                self.fill(data, channels);
            },
            move |_| control.failed.store(true, Ordering::Release),
            None,
        )?)
    }

    /// A sudden end of the sound would click, so it takes a few milliseconds.
    fn fade(&mut self) -> Frame {
        self.gain = (self.gain - STEP).max(0.);
        self.last.map(|s| (s * self.gain).clamp(-1., 1.))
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
                    if self.gain > 0. && epoch == self.epoch {
                        if let Ok((_, samples)) = self.rx.pop() {
                            self.last = samples;
                        }
                        stereo = self.fade();
                        break;
                    }
                    if discard_budget == 0 {
                        break;
                    }
                    discard_budget -= 1;
                    let _ = self.rx.pop();
                    continue;
                }
                if self.control.paused.load(Ordering::Acquire) {
                    stereo = self.fade();
                    break;
                }
                if epoch != self.epoch {
                    self.epoch = epoch;
                    self.gain = 0.;
                }
                if let Ok((_, samples)) = self.rx.pop() {
                    self.last = samples;
                    self.gain += (target - self.gain).clamp(-STEP, STEP);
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
    fn a_flickering_device_list_is_not_a_change() {
        let list = |default: Option<&str>| Endpoints {
            default: default.map(Into::into),
            active: default.into_iter().map(Into::into).collect(),
        };
        let mut changes = Changes::new(list(Some("speakers")));
        // Gone for one look, then back.
        assert!(!changes.settled(list(None)));
        assert!(!changes.settled(list(Some("speakers"))));
        assert!(!changes.settled(list(Some("speakers"))));
        // Really switched: told once.
        assert!(!changes.settled(list(Some("headset"))));
        assert!(changes.settled(list(Some("headset"))));
        assert!(!changes.settled(list(Some("headset"))));
    }

    #[test]
    fn decoder_stall_does_not_interrupt_buffered_playback() {
        for rate in [44100, 48000, 96000] {
            let (mut out, mut device) = Output::pair(rate, 100);
            out.write(std::iter::repeat_n([0.5; 2], out.free()));
            out.pause(false);
            let mut block = vec![0f32; rate as usize / 100 * 2];
            // Forty 10 ms device periods without a single producer turn.
            for _ in 0..40 {
                device.fill(&mut block, 2);
                assert!(block.iter().all(|sample| *sample > 0.));
            }
            assert_eq!(out.underruns(), 0);
            out.reset();
            device.fill(&mut block, 2);
            assert_eq!(out.queued(), 0);
            // It fades out within 200 frames instead of clicking.
            assert!(block[400..].iter().all(|sample| *sample == 0.));
        }
    }

    #[test]
    fn jumps_and_pauses_have_no_gap_and_never_click() {
        let (mut out, mut device) = Output::pair(48000, 100);
        let mut heard = vec![0f32];
        let mut play = |device: &mut Render| {
            let mut block = [0f32; 960];
            device.fill(&mut block, 2);
            heard.extend(block.as_chunks::<2>().0.iter().map(|frame| frame[0]));
            heard.split_off(1)
        };
        out.write(std::iter::repeat_n([0.8; 2], out.free()));
        assert_eq!(out.free(), 0);
        out.pause(false);
        play(&mut device);
        // Clicks faster than the device asks for sound: a jump finds room even
        // though nothing was thrown away yet, and only the last one is heard.
        for level in [0.2, 0.4, -0.6] {
            out.reset();
            assert!(out.free() >= 6000, "{}", out.free());
            out.write(std::iter::repeat_n([level; 2], 6000));
            assert_eq!(out.consumed(), 0);
        }
        out.pause(false);
        let jump = play(&mut device);
        assert!(jump[0] > 0.7 && jump[479] == -0.6);
        assert!(jump.iter().filter(|s| s.abs() < 0.1).count() < 60);
        out.pause(true);
        let at = out.consumed();
        let pause = play(&mut device);
        assert!(pause[0] < -0.5 && pause[479] == 0.);
        assert_eq!(out.consumed(), at);
        out.pause(false);
        let resume = play(&mut device);
        assert_eq!(resume[479], -0.6);
        for sound in [jump, pause, resume] {
            assert!(sound.windows(2).all(|s| (s[0] - s[1]).abs() < 0.0051));
        }
        assert_eq!(out.underruns(), 0);
    }

    #[cfg(windows)]
    #[test]
    #[ignore = "Requires a Windows audio endpoint; renders silence"]
    fn windows_silent_buffer_test() {
        use std::time::{Duration, Instant};
        let mut out = Output::open(0, None).unwrap();
        out.write(std::iter::repeat_n([0.; 2], out.free()));
        out.pause(false);
        let start = Instant::now();
        for _ in 0..20 {
            std::thread::sleep(Duration::from_millis(300));
            out.write(std::iter::repeat_n([0.; 2], out.free()));
            assert!(!out.failed());
        }
        println!(
            "{} Hz, MMCSS: {}, consumed: {} frames in {:?}, underruns: {}",
            out.rate,
            out.control.mmcss.load(Ordering::Relaxed),
            out.consumed(),
            start.elapsed(),
            out.underruns()
        );
        assert!(out.consumed() > u64::from(out.rate) * 5);
        assert_eq!(out.underruns(), 0);
    }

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

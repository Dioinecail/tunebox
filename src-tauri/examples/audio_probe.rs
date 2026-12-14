//! Phase 0 only: predecode short clips so the callback only copies samples.
use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use rubato::{FftFixedIn, Resampler};
use std::{
    error::Error,
    fs::File,
    path::Path,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    time::{Duration, Instant},
};
use symphonia::core::{
    audio::SampleBuffer,
    formats::{SeekMode, SeekTo},
    io::MediaSourceStream,
    probe::Hint,
    units::Time,
};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

fn decode(path: &Path, seek: bool, output_rate: usize) -> Result<Vec<[f32; 2]>> {
    let source = MediaSourceStream::new(Box::new(File::open(path)?), Default::default());
    let mut hint = Hint::new();
    if let Some(ext) = path.extension().and_then(|e| e.to_str()) {
        hint.with_extension(ext);
    }
    let mut reader = symphonia::default::get_probe()
        .format(&hint, source, &Default::default(), &Default::default())?
        .format;
    let track = reader.default_track().ok_or("No audio track")?;
    let id = track.id;
    let mut decoder =
        symphonia::default::get_codecs().make(&track.codec_params, &Default::default())?;
    let mut skip = if seek {
        let pos = reader.seek(
            SeekMode::Accurate,
            SeekTo::Time {
                time: Time::new(1, 0.),
                track_id: Some(id),
            },
        )?;
        decoder.reset();
        // In the probe's audio-only fixtures one timestamp tick is one frame.
        pos.required_ts.saturating_sub(pos.actual_ts) as usize
    } else {
        0
    };
    let mut input = [Vec::new(), Vec::new()];
    let rate = loop {
        let packet = reader.next_packet()?;
        if packet.track_id() != id {
            continue;
        }
        let decoded = decoder.decode(&packet)?;
        let spec = *decoded.spec();
        let rate = spec.rate as usize;
        let channels = spec.channels.count();
        let mut buf = SampleBuffer::<f32>::new(decoded.capacity() as u64, spec);
        buf.copy_interleaved_ref(decoded);
        for frame in buf.samples().chunks_exact(channels) {
            if skip > 0 {
                skip -= 1;
                continue;
            }
            input[0].push(frame[0]);
            input[1].push(frame[1.min(channels - 1)]);
        }
        if input[0].len() >= rate / 2 {
            break rate;
        }
    };
    let count = output_rate / 2;
    let mut output = Vec::new();
    if rate == output_rate {
        output.extend(input[0].iter().zip(&input[1]).map(|(&l, &r)| [l, r]));
    } else {
        let mut converter = FftFixedIn::<f32>::new(rate, output_rate, 1024, 2, 2)?;
        let delay = converter.output_delay();
        let mut offset = 0;
        while output.len() < count + delay {
            let end = offset + converter.input_frames_next();
            for channel in &mut input {
                if channel.len() < end {
                    channel.resize(end, 0.);
                }
            }
            let block =
                converter.process(&[&input[0][offset..end], &input[1][offset..end]], None)?;
            output.extend(block[0].iter().zip(&block[1]).map(|(&l, &r)| [l, r]));
            offset = end;
        }
        output.drain(..delay);
    }
    output.truncate(count);
    let peak = output.iter().flatten().map(|x| x.abs()).fold(0., f32::max);
    println!(
        "{}: {} -> {} Hz, seek={} s, {} frames, peak={peak:.4}",
        path.display(),
        rate,
        output_rate,
        u8::from(seek),
        output.len()
    );
    if output.len() != count || peak == 0. || output.iter().flatten().any(|x| !x.is_finite()) {
        return Err("Invalid or silent test segment".into());
    }
    Ok(output)
}

fn play<T: cpal::SizedSample + cpal::FromSample<f32>>(
    device: &cpal::Device,
    config: &cpal::StreamConfig,
    clip: Vec<[f32; 2]>,
) -> Result<()> {
    let channels = config.channels as usize;
    let done = Arc::new(AtomicBool::new(false));
    let finished = done.clone();
    let mut cursor = 0;
    let stream = device.build_output_stream(
        config,
        move |data: &mut [T], _| {
            for frame in data.chunks_exact_mut(channels) {
                let stereo = clip.get(cursor).copied().unwrap_or_default();
                for (index, sample) in frame.iter_mut().enumerate() {
                    *sample = T::from_sample(stereo.get(index).copied().unwrap_or_default() * 0.15);
                }
                cursor += 1;
            }
            if cursor >= clip.len() {
                finished.store(true, Ordering::Release);
            }
        },
        |err| eprintln!("Output error: {err}"),
        None,
    )?;
    stream.play()?;
    let deadline = Instant::now() + Duration::from_secs(4);
    while !done.load(Ordering::Acquire) {
        if Instant::now() > deadline {
            return Err("Output timed out".into());
        }
        std::thread::sleep(Duration::from_millis(10));
    }
    std::thread::sleep(Duration::from_millis(100));
    Ok(())
}

fn main() -> Result<()> {
    let mut args = std::env::args_os().skip(1).peekable();
    let offline = args.next_if(|a| a == "--offline").is_some();
    if args.peek().is_none() {
        return Err("Usage: audio_probe [--offline] FILE ...".into());
    }
    for path in args {
        for seek in [false, true] {
            if offline {
                decode(Path::new(&path), seek, 48000)?;
                continue;
            }
            // Deliberately reopen the default endpoint for the second clip.
            let device = cpal::default_host()
                .default_output_device()
                .ok_or("No output device")?;
            let config = device.default_output_config()?;
            println!("{}: {config:?}", device.name()?);
            let clip = decode(Path::new(&path), seek, config.sample_rate().0 as usize)?;
            match config.sample_format() {
                cpal::SampleFormat::F32 => play::<f32>(&device, &config.into(), clip)?,
                cpal::SampleFormat::I16 => play::<i16>(&device, &config.into(), clip)?,
                cpal::SampleFormat::U16 => play::<u16>(&device, &config.into(), clip)?,
                other => return Err(format!("Unsupported output: {other:?}").into()),
            }
        }
    }
    Ok(())
}

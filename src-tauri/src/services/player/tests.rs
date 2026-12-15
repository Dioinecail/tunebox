use super::*;
use std::{fs, path::Path};

fn render(source: &mut Source) -> Vec<Frame> {
    let mut result = Vec::new();
    while !source.eof {
        source.decode_packet().unwrap();
        result.extend(source.pending.drain(..));
    }
    result
}

#[test]
fn mono_pcm_resamples_without_padding_and_seeks_both_ways() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("音.wav");
    let mut data=b"RIFF\x24\x7d\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x80\x3e\0\0\x80\x3e\0\0\x01\0\x08\0data\0\x7d\0\0".to_vec();
    data.extend(std::iter::repeat_n(192, 16000));
    data.extend(std::iter::repeat_n(64, 16000));
    fs::write(&path, data).unwrap();
    let mut source = Source::open(&path, 48000).unwrap();
    let all = render(&mut source);
    assert_eq!(all.len(), 96000);
    assert!(all[24000][0] > 0.4 && all[24000][0] == all[24000][1]);
    assert!(all[72000][1] < -0.4);
    source.seek(1500).unwrap();
    let tail = render(&mut source);
    assert_eq!(tail.len(), 24000);
    assert!(tail[400][0] < -0.4);
    source.seek(0).unwrap();
    assert_eq!(render(&mut source), all);
}

const FORMATS: [&str; 6] = [
    "tone.mp3",
    "tone.flac",
    "aac.m4a",
    "tone.ogg",
    "tone.wav",
    "alac.m4a",
];

#[test]
#[ignore = "Run scripts/audio-fixtures.ps1 first"]
fn seek_fixtures() {
    for name in FORMATS {
        let mut source = Source::open(&Path::new("target/fixtures").join(name), 48000).unwrap();
        for (ms, hz) in [(0, 440), (1520, 660), (100, 440), (1990, 660), (0, 440)] {
            source.seek(ms).unwrap();
            let frames = render(&mut source);
            let duration = frames.len() as f64 / 48.;
            assert!(
                (duration - (3000 - ms) as f64).abs() < 100.,
                "{name}: {ms} -> {duration}ms remaining"
            );
            let crossings = frames[4800..28800]
                .windows(2)
                .filter(|w| w[0][0] < 0. && w[1][0] >= 0.)
                .count();
            assert!(
                (crossings as i32 * 2 - hz).abs() < 5,
                "{name}: {ms} -> {crossings} crossings"
            );
        }
        println!("Decoded and sought: {name}");
    }
}

#[test]
#[ignore = "Requires the audio fixtures and a Windows output device. Plays short quiet tones."]
fn windows_playback() {
    let dir = tempfile::tempdir().unwrap();
    let music = dir.path().join("music");
    fs::create_dir(&music).unwrap();
    for name in FORMATS {
        fs::copy(Path::new("target/fixtures").join(name), music.join(name)).unwrap();
    }
    fs::write(music.join("bad.wav"), b"broken").unwrap();
    let db = Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap()));
    let library = Arc::new(Library::new(dir.path(), db.clone()).unwrap());
    library.add(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let (tx, rx) = mpsc::channel();
    let player = Player::start(library.clone(), 5, move |_, s| {
        let _ = tx.send(s.clone());
    })
    .unwrap();
    let wait = |check: &dyn Fn(&PlayerState) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(5);
        loop {
            let s = rx
                .recv_timeout(deadline.saturating_duration_since(Instant::now()))
                .unwrap();
            if check(&s) {
                return s;
            }
            assert!(s.error.is_none(), "{:?}", s.error);
        }
    };
    let id = |name: &str| {
        db.lock()
            .unwrap()
            .query_row(
                "SELECT id FROM tracks WHERE path=?",
                [music.join(name).to_str().unwrap()],
                |r| r.get::<_, u32>(0),
            )
            .unwrap()
    };
    player.send(Command::Play(TrackRef::Local(id("bad.wav"))));
    wait(&|s| s.error.is_some());
    for name in FORMATS {
        let track = id(name);
        player.send(Command::Play(TrackRef::Local(track)));
        wait(&|s| s.status == Status::Playing && s.position_ms > 80);
        player.send(Command::Seek(1200));
        wait(&|s| s.status == Status::Playing && s.position_ms > 1300);
        player.send(Command::Seek(100));
        wait(&|s| s.status == Status::Playing && (150..800).contains(&s.position_ms));
        player.send(Command::Pause);
        let paused = wait(&|s| s.status == Status::Paused);
        player.send(Command::Volume(4));
        let quiet = wait(&|s| s.volume == 4);
        assert_eq!(quiet.position_ms, paused.position_ms);
        assert_eq!(player.snapshot().position_ms, paused.position_ms);
        player.send(Command::Seek(400));
        player.send(Command::Seek(2450));
        wait(&|s| s.status == Status::Paused && s.position_ms == 2450);
        player.send(Command::Resume);
        wait(&|s| s.status == Status::Playing && s.position_ms > 2500);
        wait(&|s| s.status == Status::Stopped && s.position_ms > 2700);
        println!("Played to end: {name}");
    }
    player.send(Command::Resume);
    wait(&|s| s.status == Status::Playing);
    player.send(Command::Stop);
    wait(&|s| s.status == Status::Stopped && s.position_ms == 0);
}

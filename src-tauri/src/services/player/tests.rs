use super::*;
use std::{fs, path::Path};

#[test]
fn split_pcm_crosses_ring_without_gap_and_queue_edits_cancel_preload() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap()));
    let library = Arc::new(Library::new(dir.path(), db).unwrap());
    let samples: Vec<_> = (0..1600)
        .map(|i| (128. + 70. * (i as f64 * 0.217).sin()) as u8)
        .collect();
    let mut paths = Vec::new();
    for (index, part) in samples.chunks(800).enumerate() {
        let mut data=b"RIFF\x44\x03\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x20\x03\0\0".to_vec();
        data.extend_from_slice(part);
        let path = dir.path().join(format!("part{index}.wav"));
        fs::write(&path, data).unwrap();
        paths.push(path);
    }
    let items = library.open_files(&paths).unwrap();
    assert_eq!(library.count(&Browse::default()).unwrap(), 0);
    let worker = preload::Worker::start(library).unwrap();
    let settings = EqState::default();
    for cancel in [false, true] {
        let (output, mut device) = Output::pair(8000, 100);
        let mut s = Session {
            next: None,
            start_frame: 0,
            eq: Equalizer::new(8000, &settings),
            analyzer: spectrum::Analyzer::new(8000, Spectrum::default()),
            clipped_at: None,
            source: Source::open(&paths[0], 8000).unwrap(),
            output,
            base_ms: 0,
            landing: None,
            draining: None,
        };
        let entry = Entry {
            key: 2,
            track: items[1],
        };
        let deadline = Instant::now() + Duration::from_secs(5);
        while s.output.queued() < 1600 {
            assert!(Instant::now() < deadline);
            s.prepare(&worker, Some(entry), &settings).unwrap();
            s.pump(true, &settings).unwrap();
            std::thread::yield_now();
        }
        let mut head = [0f32; 1200];
        device.fill(&mut head, 2);
        assert!(s.transition().is_none());
        if cancel {
            s.prepare(&worker, None, &settings).unwrap();
            assert!(s.next.is_none());
            let mut discarded = [1f32; 2000];
            device.fill(&mut discarded, 2);
            // What still played fades out, and nothing of the next song is heard.
            assert!(discarded[402..].iter().all(|x| *x == 0.));
            // Then it goes on where it was. A later jump lets it play until the
            // new place is ready, and counts from there right away.
            while !s.source.eof {
                s.pump(true, &settings).unwrap();
            }
            device.fill(&mut [0f32; 20], 2);
            assert_eq!(s.position(), 76);
            s.seek(20).unwrap();
            assert_eq!((s.position(), s.landing), (20, Some(20)));
            let mut meanwhile = [0f32; 20];
            device.fill(&mut meanwhile, 2);
            assert!(meanwhile[18] != 0.);
            assert_eq!(s.position(), 20);
            while s.landing.is_some() {
                s.pump(true, &settings).unwrap();
            }
            assert_eq!(s.position(), 20);
            continue;
        }
        let mut tail = [0f32; 2000];
        device.fill(&mut tail, 2);
        assert!(s.transition().is_some());
        assert_eq!(s.position(), 100);
        assert_eq!(s.output.underruns(), 0);
        for (&frame, &sample) in tail.as_chunks::<2>().0.iter().zip(&samples[600..]) {
            assert_eq!(frame, [(sample as f32 - 128.) / 128.; 2]);
        }
    }
}

#[test]
fn listens_count_once_and_ignore_skips_and_seeks() {
    let mut listen = Listen::default();
    let mut play = |entry, from: u32, to: u32, duration| {
        (from..=to)
            .step_by(125)
            .filter(|&at| listen.update(entry, at, duration))
            .count()
    };
    // Half of a short song is enough, and the rest of it adds nothing.
    assert_eq!(play(1, 0, 9_000, Some(20_000)), 0);
    assert_eq!(play(1, 9_000, 20_000, Some(20_000)), 1);
    // Repeat-one starts a second listen of the same entry.
    assert_eq!(play(1, 0, 20_000, Some(20_000)), 1);
    // Seeking to the end of a long song does not count as hearing it.
    assert_eq!(play(2, 0, 5_000, Some(300_000)), 0);
    assert_eq!(play(2, 280_000, 300_000, Some(300_000)), 0);
    // Seeking back within one listen keeps what was already heard.
    assert_eq!(play(3, 0, 20_000, None), 0);
    assert_eq!(play(3, 5_000, 16_000, None), 1);
}

#[test]
fn full_context_album_and_session_restore() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap()));
    let library = Arc::new(Library::new(dir.path(), db.clone()).unwrap());
    library.add(dir.path()).unwrap();
    {
        let mut connection = db.lock().unwrap();
        let tx = connection.transaction().unwrap();
        tx.execute("WITH RECURSIVE ids(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM ids WHERE n<305)
            INSERT INTO tracks(id,path,path_key,title,artist,album,album_artist,disc_no,track_no,duration_ms,size,mtime)
            SELECT n,'gone',prefix || n,printf('Song %03d',n),'Artist',
            CASE WHEN n<=3 THEN 'Album' END,CASE WHEN n=3 THEN 'Other' ELSE 'Artist' END,
            1,306-n,60000,42,42 FROM ids,folders",[]).unwrap();
        tx.commit().unwrap();
    }
    let folder = library.folders().unwrap()[0].id;
    let ids = library
        .selection(&Browse {
            folder: Some(folder),
            query: "Song".into(),
            ..Default::default()
        })
        .unwrap();
    assert_eq!(ids.len(), 305);
    assert_eq!(ids[300], TrackRef::Local(301));
    assert_eq!(
        library
            .selection(&Browse {
                query: "Song 305".into(),
                ..Default::default()
            })
            .unwrap(),
        [TrackRef::Local(305)]
    );
    assert_eq!(
        library.album(1).unwrap(),
        [TrackRef::Local(3), TrackRef::Local(2), TrackRef::Local(1)]
    );

    let player = Player::start(library.clone(), 30, |_, _| {}).unwrap();
    for id in [1, 2, 1, 3] {
        player.send(Command::Add(vec![TrackRef::Local(id)], false));
    }
    player.send(Command::Shuffle(true));
    player.send(Command::Repeat(Repeat::All));
    player.send(Command::Volume(12));
    player.flush();
    let shuffled = player.entries(0, 10);
    let duplicate = shuffled.iter().position(|e| e.key == 3).unwrap();
    assert_ne!(duplicate, 0);
    drop(player);
    // Simulate the persisted checkpoint of the second occurrence.
    db.lock()
        .unwrap()
        .execute(
            "UPDATE queue_state SET cursor=?,position_ms=21500",
            [duplicate],
        )
        .unwrap();
    let player = Player::start(library, 30, |_, _| {}).unwrap();
    let state = player.snapshot();
    assert!(state.status == Status::Paused && state.shuffle);
    assert_eq!(state.volume, 12);
    assert_eq!(state.position_ms, 21500);
    assert_eq!(state.repeat, Repeat::All);
    assert_eq!(player.entries(0, 10), shuffled);
    assert_eq!(state.queue_index, duplicate as u32);
    player.send(Command::Shuffle(false));
    player.flush();
    assert_eq!(player.snapshot().queue_index, 2);
    player.send(Command::Resume);
    player.flush();
    assert!(player.snapshot().error.is_some());
    assert!(player.snapshot().status == Status::Stopped);
}

#[test]
#[ignore = "Requires the WAV fixture and a Windows output device"]
fn queue_playback() {
    let dir = tempfile::tempdir().unwrap();
    let library = Arc::new(
        Library::new(
            dir.path(),
            Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap())),
        )
        .unwrap(),
    );
    for name in ["a", "b", "c"] {
        fs::copy(
            "target/fixtures/tone.wav",
            dir.path().join(format!("{name}.wav")),
        )
        .unwrap();
    }
    library.add(dir.path()).unwrap();
    library.scan(|_| {}).unwrap();
    fs::remove_file(dir.path().join("b.wav")).unwrap();
    let (tx, rx) = mpsc::channel();
    let player = Player::start(library.clone(), 2, move |event, state| {
        if matches!(event, Event::TrackChanged | Event::Error) {
            let _ = tx.send(state.clone());
        }
    })
    .unwrap();
    let expect = |index| {
        let s = rx.recv_timeout(Duration::from_secs(5)).unwrap();
        assert!(s.error.is_none(), "{:?}", s.error);
        assert_eq!(s.queue_index, index);
    };
    player.send(Command::Context(Context::View {
        view: Browse::default(),
        start: None,
    }));
    expect(0);
    player.send(Command::Seek(2600));
    expect(2);
    player.send(Command::Repeat(Repeat::One));
    player.send(Command::Seek(2600));
    expect(2);
    player.send(Command::Repeat(Repeat::All));
    player.send(Command::Seek(2600));
    expect(0);
    let track = player.entries(0, 1)[0].track;
    player.send(Command::Add(vec![track], true));
    player.send(Command::Next);
    expect(1);
    player.send(Command::Pause);
    player.send(Command::Seek(1000));
    player.send(Command::Shuffle(true));
    player.flush();
    let before = player.entries(0, 4);
    drop(player);
    let restored = Player::start(library, 20, |_, _| {}).unwrap();
    assert_eq!(restored.entries(0, 4), before);
    assert_eq!(restored.snapshot().position_ms, 1000);
    assert!(restored.snapshot().status == Status::Paused);
    restored.send(Command::Shuffle(false));
    restored.send(Command::Resume);
    restored.flush();
    let state = restored.snapshot();
    assert_eq!(state.queue_index, 1);
    assert!(state.status == Status::Playing);
    assert!(state.position_ms >= 1000);
    restored.send(Command::Remove(restored.entries(1, 1)[0].key));
    restored.flush();
    assert_eq!(restored.snapshot().queue_index, 2);
    restored.send(Command::Stop);
    restored.flush();
}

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
    player.send(Command::Play(TrackRef::Local(id("tone.wav"))));
    wait(&|s| s.position_ms > 100);
    player.send(Command::Pause);
    let paused = wait(&|s| s.status == Status::Paused);
    for device in Player::devices()
        .into_iter()
        .chain(["Soulgem missing device".into()])
    {
        player.send(Command::Device(Some(device.clone())));
        let switched = wait(&|s| s.preferred_device.as_ref() == Some(&device));
        assert!(switched.status == Status::Paused);
        assert_eq!(switched.position_ms, paused.position_ms);
        assert!(switched.active_device.is_some());
        println!("Requested {device}, active {:?}", switched.active_device);
    }
    player.send(Command::Device(None));
    wait(&|s| s.preferred_device.is_none());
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

#[test]
fn saving_never_waits_for_a_busy_database() {
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap()));
    let library = Arc::new(Library::new(dir.path(), db.clone()).unwrap());
    let engine = |queue| Engine {
        worker: preload::Worker::start(library.clone()).unwrap(),
        store: persistence::Store::start(library.clone()).unwrap(),
        disconnected: false,
        library: library.clone(),
        state: Player::start(library.clone(), 20, |_, _| {})
            .unwrap()
            .snapshot(),
        session: None,
        queue,
        listen: Listen::default(),
        spectrum: Spectrum::default(),
    };
    let mut queue = Queue::default();
    queue.replace((1..=5).map(TrackRef::Local).collect(), Some(2));
    let mut player = engine(queue);
    player.state.status = Status::Paused;
    let (tx, rx) = mpsc::channel();
    {
        let busy = db.lock().unwrap();
        let start = Instant::now();
        player.save(true).unwrap();
        player.state.eq.enabled = true;
        player.store.equalizer(&player.state.eq);
        for position in 1..=100 {
            player.state.position_ms = position;
            player.save(false).unwrap();
        }
        player.store.flush(tx);
        assert!(start.elapsed() < Duration::from_millis(500));
        assert!(rx.recv_timeout(Duration::from_millis(50)).is_err());
        drop(busy);
    }
    rx.recv_timeout(Duration::from_secs(5)).unwrap();
    // The queue came with the first note, the position with the last.
    let (saved, position, _) = persistence::load(&library, 20).unwrap();
    assert_eq!(saved.entries().len(), 5);
    assert_eq!(saved.current(), player.queue.current());
    assert_eq!(position, 100);
    assert!(EqState::restore(&library).unwrap().enabled);
    // Closing right after a change still keeps it.
    player.state.position_ms = 4242;
    player.save(false).unwrap();
    drop(player);
    assert_eq!(persistence::load(&library, 20).unwrap().1, 4242);
}

/// Plays silently under different kinds of stress. The sound may never run out.
/// Point SOAK_MUSIC at a folder with a few hundred songs.
#[test]
#[ignore = "Requires SOAK_MUSIC and a Windows output device. Renders silence for 40 seconds."]
fn soak() {
    use std::sync::atomic::{AtomicBool, Ordering};
    let _ = tracing_subscriber::fmt()
        .with_max_level(tracing::Level::WARN)
        .try_init();
    let music = std::path::PathBuf::from(std::env::var("SOAK_MUSIC").unwrap());
    let dir = tempfile::tempdir().unwrap();
    let db = Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap()));
    let library = Arc::new(Library::new(dir.path(), db.clone()).unwrap());
    library.add(&music).unwrap();
    library.scan(|_| {}).unwrap();
    let started = Instant::now();
    output::endpoints();
    println!("Looked at the outputs in {:?}", started.elapsed());

    let until = |stop: &AtomicBool, step: &dyn Fn()| {
        while !stop.load(Ordering::Relaxed) {
            step();
        }
    };
    let calm = |_: &AtomicBool| {};
    let devices = |stop: &AtomicBool| {
        until(stop, &|| {
            output::endpoints();
        });
    };
    let processor = |stop: &AtomicBool| until(stop, &std::hint::spin_loop);
    let database = |stop: &AtomicBool| {
        until(stop, &|| {
            let held = db.lock().unwrap();
            std::thread::sleep(Duration::from_millis(1500));
            drop(held);
            std::thread::sleep(Duration::from_millis(300));
        });
    };
    let scan = |stop: &AtomicBool| {
        until(stop, &|| {
            library
                .write()
                .unwrap()
                .execute("UPDATE tracks SET mtime=0, content_hash=NULL", [])
                .unwrap();
            library.scan(|_| {}).unwrap();
        });
    };
    type Stress<'a> = &'a (dyn Fn(&AtomicBool) + Sync);
    let cases: [(&str, usize, Stress); 5] = [
        ("calm", 1, &calm),
        ("looking at devices", 1, &devices),
        ("busy processor", 48, &processor),
        ("busy database", 1, &database),
        ("scanning", 1, &scan),
    ];
    let mut total = 0;
    for (name, threads, stress) in cases {
        let player = Player::start(library.clone(), 0, |_, _| {}).unwrap();
        player.send(Command::Context(Context::View {
            view: Browse::default(),
            start: None,
        }));
        std::thread::sleep(Duration::from_secs(1));
        let before = player.snapshot();
        let stop = AtomicBool::new(false);
        let after = std::thread::scope(|scope| {
            for _ in 0..threads {
                scope.spawn(|| stress(&stop));
            }
            std::thread::sleep(Duration::from_secs(7));
            let state = player.snapshot();
            stop.store(true, Ordering::Relaxed);
            state
        });
        let dry = after.underruns - before.underruns;
        println!(
            "{name}: ran dry {dry} times, played {} of 7000 ms",
            after.position_ms - before.position_ms
        );
        assert!(after.status == Status::Playing, "{:?}", after.error);
        total += dry;
        player.send(Command::Stop);
        player.flush();
    }
    assert_eq!(total, 0);
}

/// One second of silent MP3 is about 38 frames of 417 bytes.
fn silent_mp3(frames: usize) -> Vec<u8> {
    let mut frame = vec![0; 417];
    frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x64]);
    frame.repeat(frames)
}

fn decoded_seconds(path: &std::path::Path) -> std::result::Result<f64, String> {
    let mut source = decoder::Source::open(path, 44100).map_err(|e| e.to_string())?;
    let mut frames = 0;
    while !source.eof {
        source.decode_packet().map_err(|e| e.to_string())?;
        frames += source.pending.len();
        source.pending.clear();
    }
    Ok(frames as f64 / 44100.)
}

#[test]
fn a_damaged_spot_does_not_end_the_song() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("song.mp3");
    let mut song = silent_mp3(800);
    std::fs::write(&path, &song).unwrap();
    let whole = decoded_seconds(&path).unwrap();
    assert!(whole > 20., "{whole}");
    // Ten frames whose contents make no sense, in the middle of the song.
    for frame in song.chunks_mut(417).skip(300).take(10) {
        frame[4..].fill(0xff);
    }
    std::fs::write(&path, &song).unwrap();
    let damaged = decoded_seconds(&path).unwrap();
    assert!(damaged > whole - 1., "{damaged} of {whole}");
    // A song without a single good frame is an error, not a silent skip.
    for frame in song.chunks_mut(417) {
        frame[4..].fill(0xff);
    }
    std::fs::write(&path, &song[..417 * 100]).unwrap();
    assert!(decoded_seconds(&path).is_err());
}

/// Point DAMAGED_MUSIC at a folder with whole and damaged songs.
#[test]
#[ignore = "Requires DAMAGED_MUSIC"]
fn damaged_songs() {
    let folder = std::env::var("DAMAGED_MUSIC").unwrap();
    let mut files: Vec<_> = std::fs::read_dir(folder)
        .unwrap()
        .map(|f| f.unwrap().path())
        .collect();
    files.sort_by_key(|f| f.extension().map(|e| e.to_owned()));
    for file in files {
        println!(
            "{:20} {:?}",
            file.file_name().unwrap().to_string_lossy(),
            decoded_seconds(&file)
        );
    }
}

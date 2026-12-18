use super::*;
use std::{fs, path::Path};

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
        [TrackRef::Local(2), TrackRef::Local(1)]
    );

    let player = Player::start(library.clone(), 30, |_, _| {}).unwrap();
    for id in [1, 2, 1, 3] {
        player.send(Command::Add(TrackRef::Local(id), false));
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
    player.send(Command::Add(track, true));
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

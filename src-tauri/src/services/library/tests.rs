use super::*;
use std::{fs, time::Instant};
use tempfile::tempdir;

pub(super) fn open(dir: &Path) -> Library {
    Library::new(dir, Arc::new(Mutex::new(crate::db::open(dir).unwrap()))).unwrap()
}

// 100 ms of mono, 8 kHz, unsigned 8-bit PCM.
pub(super) fn wav() -> Vec<u8> {
    let mut data=b"RIFF\x44\x03\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x20\x03\0\0".to_vec();
    data.resize(844, 128);
    data
}

#[test]
fn excluded_subtree_stays_out_until_added_again() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("Music");
    let child = root.join("Live");
    let nested = child.join("Disc 1");
    let sibling = root.join("Live Albums");
    fs::create_dir_all(&nested).unwrap();
    fs::create_dir(&sibling).unwrap();
    for path in [&child, &nested, &sibling] {
        fs::write(path.join("song.wav"), wav()).unwrap();
    }
    let lib = open(dir.path());
    lib.add(&root).unwrap();
    lib.scan(|_| {}).unwrap();
    let id = lib.folders().unwrap()[0].id;
    let view = Browse {
        folder: Some(id),
        subfolder: "Live".into(),
        ..Default::default()
    };
    assert_eq!(lib.selection(&view).unwrap().len(), 2);
    lib.stop_scanning(id, "Live").unwrap();
    drop(lib);
    fs::write(nested.join("new.wav"), wav()).unwrap();
    let lib = open(dir.path());
    assert!(lib.scan(|_| {}).unwrap().is_empty());
    assert_eq!(lib.progress().unwrap().scanned, 1);
    assert_eq!(lib.children(id, "").unwrap(), ["Live Albums"]);
    assert!(lib.selection(&view).unwrap().is_empty());
    assert_eq!(lib.add(&child).unwrap().added, 1);
    lib.scan(|_| {}).unwrap();
    assert_eq!(lib.selection(&view).unwrap().len(), 3);
    assert_eq!(lib.folders().unwrap().len(), 1);
}

#[test]
fn missing_cleanup_is_reversible_and_skips_offline_or_restored_songs() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("Music");
    fs::create_dir(&root).unwrap();
    let file = root.join("old.wav");
    fs::write(&file, wav()).unwrap();
    let lib = open(dir.path());
    lib.add(&root).unwrap();
    lib.scan(|_| {}).unwrap();
    let view = Browse::default();
    let id = lib.tracks(&view, 0, 1).unwrap()[0].id;
    fs::rename(&file, root.join("new.wav")).unwrap();
    assert!(lib.scan(|_| {}).unwrap().is_empty());
    fs::remove_file(root.join("new.wav")).unwrap();
    assert_eq!(lib.scan(|_| {}).unwrap(), [id]);
    fs::remove_dir(&root).unwrap();
    assert!(lib.scan(|_| {}).unwrap().is_empty());
    fs::create_dir(&root).unwrap();
    let missing = lib.scan(|_| {}).unwrap();
    assert_eq!(missing, [id]);
    lib.remove_missing(&missing).unwrap();
    assert_eq!(lib.count(&view).unwrap(), 0);
    assert!(lib.scan(|_| {}).unwrap().is_empty());
    fs::write(root.join("new.wav"), wav()).unwrap();
    lib.scan(|_| {}).unwrap();
    lib.remove_missing(&missing).unwrap();
    assert_eq!(lib.tracks(&view, 0, 1).unwrap()[0].id, id);
}

#[test]
fn folder_drop_filters_duplicates_descendants_and_files_in_one_batch() {
    let dir = tempdir().unwrap();
    let lib = open(dir.path());
    let root = dir.path().join("Music");
    let child = root.join("Jazz").join("Live");
    let sibling = dir.path().join("Music Live");
    fs::create_dir_all(&child).unwrap();
    fs::create_dir(&sibling).unwrap();
    let song = child.join("track.wav");
    fs::write(&song, wav()).unwrap();
    let result = lib
        .add_folders(&[
            child.clone(),
            root.clone(),
            sibling,
            root.clone(),
            song,
            dir.path().join("missing"),
        ])
        .unwrap();
    assert_eq!(
        (
            result.added,
            result.duplicate,
            result.nested,
            result.invalid
        ),
        (2, 1, 1, 2)
    );
    let before = lib.folders().unwrap();
    assert_eq!(before.len(), 2);
    assert_eq!(lib.add(&root.join("")).unwrap().duplicate, 1);
    assert_eq!(lib.add(&child).unwrap().nested, 1);
    #[cfg(windows)]
    assert_eq!(lib.add(&dir.path().join("MUSIC")).unwrap().duplicate, 1);
    assert_eq!(lib.folders().unwrap()[0].id, before[0].id);
    lib.scan(|_| {}).unwrap();
    assert_eq!(lib.count(&Browse::default()).unwrap(), 1);
}

#[test]
fn watcher_reconciles_rename_burst_and_recovers_after_rearm() {
    use std::{sync::mpsc, time::Duration};
    let dir = tempdir().unwrap();
    let root = dir.path().join("songs");
    fs::create_dir(&root).unwrap();
    for n in 0..100 {
        let mut audio = wav();
        audio[100] = n;
        fs::write(root.join(format!("song{n}.wav")), audio).unwrap();
    }
    let lib = Arc::new(open(dir.path()));
    lib.add(&root).unwrap();
    let (tx, rx) = mpsc::channel();
    let watcher = watch::LiveUpdates::start(lib.clone(), vec![], move |p| {
        if !p.running {
            let _ = tx.send(p.clone());
        }
    })
    .unwrap();
    let done = || rx.recv_timeout(Duration::from_secs(15)).unwrap();
    assert_eq!(done().hashed, 100);
    let ids = || lib.selection(&Browse::default()).unwrap();
    let before = ids();
    for n in 0..100 {
        fs::rename(
            root.join(format!("song{n}.wav")),
            root.join(format!("new{n}.wav")),
        )
        .unwrap();
    }
    assert_eq!(done().relinked, 100);
    assert_eq!(before, ids());
    assert_eq!(
        lib.count(&Browse {
            query: "new".into(),
            ..Default::default()
        })
        .unwrap(),
        100
    );
    lib.scan(|_| {}).unwrap();
    assert_eq!(lib.progress().unwrap().updated, 0);
    assert_eq!(before, ids());
    watcher.refresh();
    assert_eq!(done().scanned, 100);
    fs::remove_file(root.join("new1.wav")).unwrap();
    assert_eq!(done().scanned, 99);
    let rows = lib.tracks(&Browse::default(), 0, 100).unwrap();
    assert_eq!(rows.iter().filter(|row| row.missing).count(), 1);
    assert!(rows.iter().any(|row| row.missing && row.title == "new1"));
}

#[test]
fn only_music_that_changes_starts_a_scan() {
    use std::{sync::mpsc, time::Duration};
    let dir = tempdir().unwrap();
    let root = dir.path().join("songs");
    let out = root.join("Taken out");
    fs::create_dir_all(&out).unwrap();
    fs::write(root.join("one.wav"), wav()).unwrap();
    fs::write(out.join("two.wav"), wav()).unwrap();
    let lib = Arc::new(open(dir.path()));
    lib.add(&root).unwrap();
    lib.stop_scanning(lib.folders().unwrap()[0].id, "Taken out")
        .unwrap();
    let (tx, rx) = mpsc::channel();
    let watcher = watch::LiveUpdates::start(lib.clone(), vec![], move |p| {
        if !p.running {
            let _ = tx.send(p.scanned);
        }
    })
    .unwrap();
    let scanned = || rx.recv_timeout(Duration::from_secs(15)).ok();
    let quiet = || rx.recv_timeout(Duration::from_millis(3500)).is_err();
    assert_eq!(scanned(), Some(1), "at launch");

    // None of this has to do with the songs in the library.
    fs::write(root.join("notes.txt"), "a").unwrap();
    fs::write(root.join("notes.txt"), "more").unwrap();
    fs::rename(root.join("notes.txt"), root.join("list.db")).unwrap();
    fs::remove_file(root.join("list.db")).unwrap();
    fs::write(out.join("three.wav"), wav()).unwrap();
    watcher.renew();
    assert!(quiet(), "other files, folders taken out and new watches");

    // Several changes in a row end in a single scan.
    let away = dir.path().join("Album");
    fs::create_dir(&away).unwrap();
    fs::write(away.join("four.wav"), wav()).unwrap();
    fs::rename(&away, root.join("Album")).unwrap();
    fs::write(root.join("cover.jpg"), "not really").unwrap();
    assert_eq!(scanned(), Some(2), "a folder moved in");
    assert!(quiet(), "one scan is enough");
    fs::rename(root.join("Album"), &away).unwrap();
    assert_eq!(scanned(), Some(1), "a folder moved out");
    assert!(quiet(), "nothing runs on its own");
}

#[test]
fn custom_tags_preserve_audio_and_playlist_order_across_moves() {
    use tags::{TagChanges, TagInfo, TagTarget};
    let dir = tempdir().unwrap();
    let root = dir.path().join("Music");
    let old = root.join("Old");
    let moved = root.join("New");
    fs::create_dir_all(&old).unwrap();
    let mut originals = Vec::new();
    for i in 0..101 {
        let mut data = wav();
        data[200] = i;
        fs::write(old.join(format!("Song{i:03}.wav")), &data).unwrap();
        originals.push(data);
    }
    let lib = open(dir.path());
    lib.add(&root).unwrap();
    lib.scan(|_| {}).unwrap();
    let ids: Vec<_> = lib
        .tracks(&Browse::default(), 0, 101)
        .unwrap()
        .iter()
        .map(|t| t.id)
        .collect();
    let list = lib
        .create_playlist("Mix", &[ids[99], ids[0], ids[99], ids[100]])
        .unwrap();
    let before = lib.playlist_context(list, None).unwrap();
    let info = |name: &str| TagInfo {
        name: name.into(),
        color: Some("#123456".into()),
    };
    let a = lib.save_tag(None, &info("Workout")).unwrap();
    let b = lib.save_tag(None, &info("Afternoon")).unwrap();
    assert!(lib.save_tag(None, &info(" workout ")).is_err());
    let changes = |add, remove| TagChanges {
        add,
        remove,
        create: vec![],
    };
    let target = TagTarget::Tracks(ids[..100].to_vec());
    lib.edit_tags(&target, changes(vec![a], vec![])).unwrap();
    lib.edit_tags(
        &TagTarget::Tracks(ids[..40].to_vec()),
        changes(vec![b], vec![]),
    )
    .unwrap();
    lib.edit_tags(&TagTarget::Playlist(list), changes(vec![a, b], vec![]))
        .unwrap();
    let assignments = lib.tags(&target).unwrap();
    assert_eq!(
        (assignments[0].assigned, assignments[1].assigned),
        (40, 100)
    );
    let mut view = Browse {
        tag_ids: vec![a, b],
        ..Default::default()
    };
    assert_eq!(lib.count(&view).unwrap(), 100);
    view.match_all = true;
    assert_eq!(lib.count(&view).unwrap(), 40);
    let mut sorted = Browse {
        sort: browse::Sort::Tag,
        ..Default::default()
    };
    assert_eq!(lib.tracks(&sorted, 0, 1).unwrap()[0].id, ids[0]);
    sorted.descending = true;
    assert_eq!(lib.tracks(&sorted, 0, 1).unwrap()[0].id, ids[40]);
    assert_eq!(lib.tracks(&sorted, 100, 1).unwrap()[0].id, ids[100]);
    let search = |q: &str| {
        lib.count(&Browse {
            query: q.into(),
            ..Default::default()
        })
        .unwrap()
    };
    assert_eq!(search("song afternoon"), 40);
    lib.save_tag(Some(a), &info("Morning")).unwrap();
    assert_eq!(search("workout"), 0);
    assert_eq!(search("morning"), 100);
    assert!(
        lib.edit_tags(&target, changes(vec![9999], vec![a]))
            .is_err()
    );
    assert_eq!(search("morning"), 100);
    lib.merge_tags(a, b).unwrap();
    assert_eq!(search("afternoon"), 100);
    assert_eq!(search("morning"), 0);
    fs::rename(&old, &moved).unwrap();
    lib.scan(|_| {}).unwrap();
    assert_eq!(lib.progress().unwrap().relinked, 101);
    drop(lib);
    let lib = open(dir.path());
    assert_eq!(lib.playlist_context(list, None).unwrap(), before);
    assert_eq!(lib.playlists().unwrap()[0].tag_ids, [b]);
    assert_eq!(lib.tags(&target).unwrap()[0].assigned, 100);
    view.tag_ids = vec![b];
    assert_eq!(
        lib.selection(&view).unwrap(),
        ids[..100]
            .iter()
            .copied()
            .map(TrackRef::Local)
            .collect::<Vec<_>>()
    );
    lib.edit_tags(
        &TagTarget::Tracks(ids[..20].to_vec()),
        changes(vec![], vec![b]),
    )
    .unwrap();
    assert_eq!(lib.count(&view).unwrap(), 80);
    lib.delete_tag(b).unwrap();
    assert_eq!(
        lib.count(&Browse {
            query: "Afternoon".into(),
            ..Default::default()
        })
        .unwrap(),
        0
    );
    assert!(lib.playlists().unwrap()[0].tag_ids.is_empty());
    for (i, data) in originals.into_iter().enumerate() {
        assert_eq!(
            fs::read(moved.join(format!("Song{i:03}.wav"))).unwrap(),
            data
        );
    }
}

#[test]
fn recursive_overlap_incremental_and_cached_queries() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("音楽");
    let mut nested = root.clone();
    for _ in 0..10 {
        nested.push("long-folder-name-for-testing");
    }
    fs::create_dir_all(&nested).unwrap();
    let song = nested.join("Étude.WAV");
    fs::write(&song, wav()).unwrap();
    fs::write(root.join("bad.mp3"), b"not audio").unwrap();
    fs::write(root.join("ignore.txt"), b"notes").unwrap();
    let library = open(dir.path());
    library.add(&nested).unwrap();
    library.add(&root).unwrap();
    library.add(&root).unwrap();
    library.scan(|_| {}).unwrap();
    let progress = library.progress().unwrap();
    assert_eq!(
        (
            progress.scanned,
            progress.updated,
            progress.hashed,
            progress.warnings
        ),
        (2, 2, 2, 1)
    );
    let folders = library.folders().unwrap();
    assert_eq!(folders.len(), 2);
    let child = Some(folders[1].id);
    assert_eq!(
        library
            .count(&Browse {
                folder: child,
                ..Default::default()
            })
            .unwrap(),
        1
    );
    let view = Browse::default();
    assert_eq!(
        library.children(folders[0].id, "").unwrap(),
        ["long-folder-name-for-testing"]
    );
    assert_eq!(
        library
            .count(&Browse {
                folder: Some(folders[0].id),
                subfolder: "long-folder-name-for-testing".into(),
                ..Default::default()
            })
            .unwrap(),
        1
    );
    let rows = library.tracks(&view, 0, 2).unwrap();
    assert_eq!(rows[0].title, "bad");
    assert!(rows[0].tag_error.is_some());
    let id = rows[1].id;
    assert_eq!(rows[1].artist, "Unknown Artist");
    assert_eq!(rows[1].duration_ms, Some(100));
    assert_eq!(
        library.detail(id).unwrap().unwrap().path,
        song.to_str().unwrap()
    );
    drop(library);
    let library = open(dir.path());
    assert_eq!(
        library
            .count(&Browse {
                query: "tude".into(),
                ..Default::default()
            })
            .unwrap(),
        1
    );
    assert_eq!(library.tracks(&view, 1, 1).unwrap()[0].id, id);
    library.scan(|_| {}).unwrap();
    assert_eq!(library.progress().unwrap().updated, 0);
    assert_eq!(library.progress().unwrap().hashed, 0);
    fs::write(&song, b"bad").unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(library.progress().unwrap().updated, 1);
    assert!(
        library
            .detail(id)
            .unwrap()
            .unwrap()
            .track
            .tag_error
            .is_some()
    );
    library.stop_scanning(folders[0].id, "").unwrap();
    assert_eq!(library.count(&view).unwrap(), 1);
    library.stop_scanning(folders[1].id, "").unwrap();
    assert_eq!(library.count(&view).unwrap(), 0);
    assert!(song.exists());
    library.add(&nested).unwrap();
    assert_eq!(library.tracks(&view, 0, 1).unwrap()[0].id, id);
}

#[test]
fn offline_and_cancelled_scans_do_not_infer_deletion() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("drive");
    fs::create_dir(&root).unwrap();
    let song = root.join("song.wav");
    fs::write(&song, wav()).unwrap();
    let library = open(dir.path());
    library.add(&root).unwrap();
    library.scan(|_| {}).unwrap();
    let row = || library.tracks(&Browse::default(), 0, 1).unwrap().remove(0);
    let id = row().id;
    fs::remove_dir_all(&root).unwrap();
    library.scan(|_| {}).unwrap();
    assert!(library.progress().unwrap().warnings > 0);
    assert!(!row().missing);
    fs::create_dir(&root).unwrap();
    library
        .scan(|p| {
            if p.running {
                assert!(matches!(library.scan(|_| {}), Err(AppError::ScanBusy)));
                library.cancel();
            }
        })
        .unwrap();
    assert!(library.progress().unwrap().cancelled);
    assert!(!row().missing);
    library.scan(|_| {}).unwrap();
    assert!(row().missing);
    fs::write(song, wav()).unwrap();
    library.scan(|_| {}).unwrap();
    assert_eq!(row().id, id);
    assert!(!row().missing);
}

#[test]
fn comparison_handles_windows_prefixes() {
    assert_eq!(key(r"\\?\C:\Музыка\FILE.WAV"), key("c:/музыка/file.wav"));
    assert_eq!(key(r"\\?\UNC\Server\Music"), key(r"\\server\music"));
}

#[test]
fn m3u_relative_unicode_duplicates_and_unavailable_round_trip() {
    let dir = tempdir().unwrap();
    let folder = dir.path().join("Lists");
    fs::create_dir(&folder).unwrap();
    fs::write(dir.path().join("音.wav"), wav()).unwrap();
    fs::write(folder.join("#Intro.wav"), wav()).unwrap();
    let source = folder.join("mix.m3u8");
    fs::write(&source,"\u{feff}#EXTM3U\r\n#EXTINF:1,Example\r\n../音.wav\r\n.\\#Intro.wav\nmissing.wav\n../音.wav\n").unwrap();
    let lib = open(dir.path());
    let first = lib.import_playlist(&source).unwrap();
    let entries = lib.playlist_entries(first).unwrap();
    assert_eq!(entries.len(), 4);
    assert_eq!(entries[0].track_id, entries[3].track_id);
    assert_eq!(
        entries.iter().map(|e| e.unavailable).collect::<Vec<_>>(),
        [false, false, true, false]
    );
    assert_eq!(
        lib.detail(entries[1].track_id)
            .unwrap()
            .unwrap()
            .track
            .title,
        "#Intro"
    );
    let output = folder.join("mix.m3u");
    lib.export_playlist(first, &output).unwrap();
    let second = lib.import_playlist(&output).unwrap();
    assert_ne!(first, second);
    assert_eq!(
        lib.playlist_context(first, None).unwrap(),
        lib.playlist_context(second, None).unwrap()
    );
}

#[test]
fn renamed_root_matches_only_identical_audio() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("Before");
    fs::create_dir(&root).unwrap();
    fs::write(root.join("a.wav"), wav()).unwrap();
    let lib = open(dir.path());
    lib.add(&root).unwrap();
    lib.scan(|_| {}).unwrap();
    let id = lib.tracks(&Browse::default(), 0, 1).unwrap()[0].id;
    let moved = dir.path().join("After");
    fs::rename(&root, &moved).unwrap();
    let mut other = wav();
    other[200] = 50;
    fs::write(moved.join("other.wav"), other).unwrap();
    lib.add(&moved).unwrap();
    lib.scan(|_| {}).unwrap();
    assert_eq!(lib.progress().unwrap().relinked, 1);
    assert_eq!(
        lib.detail(id).unwrap().unwrap().path,
        moved.join("a.wav").to_str().unwrap()
    );
}

#[test]
fn playlist_restart_duplicate_order_and_folder_move() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("Music");
    let old = root.join("Old");
    fs::create_dir_all(&old).unwrap();
    fs::write(old.join("A.wav"), wav()).unwrap();
    let mut other = wav();
    other[200] = 50;
    fs::write(old.join("B.wav"), other).unwrap();
    let lib = open(dir.path());
    lib.add(&root).unwrap();
    lib.scan(|_| {}).unwrap();
    let rows = lib.tracks(&Browse::default(), 0, 10).unwrap();
    let tracks: Vec<_> = (0..200).map(|i| rows[i % 2].id).collect();
    let id = lib.create_playlist("Mix", &tracks[..100]).unwrap();
    lib.add_tracks_to_playlist(id, &tracks[100..]).unwrap();
    lib.rename_playlist(id, "Drive").unwrap();
    assert!(lib.create_playlist(" drive ", &[]).is_err());
    let mut order: Vec<_> = lib
        .playlist_entries(id)
        .unwrap()
        .iter()
        .map(|e| e.id)
        .collect();
    order.swap(0, 199);
    lib.reorder_playlist(id, &order).unwrap();
    assert!(lib.reorder_playlist(id, &[order[0]; 200]).is_err());
    drop(lib);
    fs::rename(old, root.join("New")).unwrap();
    let lib = open(dir.path());
    lib.scan(|_| {}).unwrap();
    assert_eq!(lib.progress().unwrap().relinked, 2);
    assert_eq!(lib.playlists().unwrap()[0].name, "Drive");
    let items = lib.playlist_entries(id).unwrap();
    assert_eq!(items.iter().map(|e| e.id).collect::<Vec<_>>(), order);
    assert!(
        items
            .iter()
            .all(|e| !e.unavailable && e.path.contains("New"))
    );
    let (refs, index) = lib.playlist_context(id, Some(order[198])).unwrap();
    assert_eq!(index, Some(198));
    let mut expected = tracks;
    expected.swap(0, 199);
    assert_eq!(
        refs,
        expected
            .into_iter()
            .map(TrackRef::Local)
            .collect::<Vec<_>>()
    );
    lib.remove_entries(id, &order[..2]).unwrap();
    assert_eq!(lib.playlists().unwrap()[0].count, 198);
    lib.delete_playlist(id).unwrap();
    assert!(lib.playlist_entries(id).unwrap().is_empty());
    assert_eq!(lib.count(&Browse::default()).unwrap(), 2);
}

#[test]
fn ambiguous_and_unhashed_moves_require_manual_confirmation() {
    for copies in [1, 2] {
        let dir = tempdir().unwrap();
        let root = dir.path().join("music");
        fs::create_dir(&root).unwrap();
        let file = root.join("old.wav");
        fs::write(&file, wav()).unwrap();
        let lib = open(dir.path());
        lib.add(&root).unwrap();
        lib.scan(|_| {}).unwrap();
        let track = lib.tracks(&Browse::default(), 0, 1).unwrap()[0].id;
        let id = lib.create_playlist("List", &[track, track]).unwrap();
        if copies == 1 {
            lib.write()
                .unwrap()
                .execute("UPDATE tracks SET content_hash=NULL", [])
                .unwrap();
        }
        fs::remove_file(file).unwrap();
        for i in 0..copies {
            fs::write(root.join(format!("{i}.wav")), wav()).unwrap();
        }
        lib.scan(|_| {}).unwrap();
        assert_eq!(lib.progress().unwrap().relinked, 0);
        assert!(lib.playlist_entries(id).unwrap()[0].unavailable);
        let new = lib.tracks(&Browse::default(), 0, 1).unwrap()[0].id;
        for (song, name) in [(track, "Original"), (new, "Replacement")] {
            lib.edit_tags(
                &tags::TagTarget::Tracks(vec![song]),
                tags::TagChanges {
                    add: vec![],
                    remove: vec![],
                    create: vec![tags::TagInfo {
                        name: name.into(),
                        color: None,
                    }],
                },
            )
            .unwrap();
        }
        lib.relink(track, &root.join("0.wav")).unwrap();
        assert_eq!(
            lib.detail(track).unwrap().unwrap().track.custom_tags,
            "Original\nReplacement"
        );
        assert!(
            lib.tags(&tags::TagTarget::Tracks(vec![track]))
                .unwrap()
                .iter()
                .all(|t| t.assigned == 1 && t.songs == 1)
        );
        assert_eq!(
            lib.count(&Browse {
                query: "original replacement".into(),
                ..Default::default()
            })
            .unwrap(),
            1
        );
        assert!(
            lib.playlist_entries(id)
                .unwrap()
                .iter()
                .all(|e| e.track_id == track && !e.unavailable)
        );
        assert_eq!(lib.detail(new).unwrap().unwrap().track.id, track);
        lib.scan(|_| {}).unwrap();
        assert_eq!(lib.count(&Browse::default()).unwrap(), copies);
    }
}

#[test]
#[ignore = "Creates 10,000 files for the Phase 1 performance check"]
fn large_library() {
    let dir = tempdir().unwrap();
    let root = dir.path().join("music");
    fs::create_dir(&root).unwrap();
    let bytes = wav();
    for i in 0..10000 {
        fs::write(root.join(format!("{i:05}.wav")), &bytes).unwrap();
    }
    let library = open(dir.path());
    library.add(&root).unwrap();
    let start = Instant::now();
    library
        .scan(|p| {
            if p.running && p.updated > 0 {
                assert!(
                    !library
                        .tracks(&Browse::default(), 0, 100)
                        .unwrap()
                        .is_empty()
                );
            }
        })
        .unwrap();
    assert_eq!(library.progress().unwrap().hashed, 10000);
    println!("Import and hash: {:?}", start.elapsed());
    drop(library);
    let start = Instant::now();
    let library = open(dir.path());
    assert_eq!(library.count(&Browse::default()).unwrap(), 10000);
    assert_eq!(
        library.tracks(&Browse::default(), 9900, 100).unwrap()[99].title,
        "09999"
    );
    println!("Reopen, count and last page: {:?}", start.elapsed());
    let start = Instant::now();
    library.scan(|_| {}).unwrap();
    assert_eq!(library.progress().unwrap().updated, 0);
    println!("Unchanged rescan: {:?}", start.elapsed());
}

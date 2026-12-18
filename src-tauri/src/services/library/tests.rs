use super::*;
use std::{fs, time::Instant};
use tempfile::tempdir;

fn open(dir: &Path) -> Library {
    Library::new(dir, Arc::new(Mutex::new(crate::db::open(dir).unwrap()))).unwrap()
}

// 100 ms of mono, 8 kHz, unsigned 8-bit PCM.
fn wav() -> Vec<u8> {
    let mut data=b"RIFF\x44\x03\0\0WAVEfmt \x10\0\0\0\x01\0\x01\0\x40\x1f\0\0\x40\x1f\0\0\x01\0\x08\0data\x20\x03\0\0".to_vec();
    data.resize(844, 128);
    data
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
    library.remove(folders[0].id).unwrap();
    assert_eq!(library.count(&view).unwrap(), 1);
    library.remove(folders[1].id).unwrap();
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

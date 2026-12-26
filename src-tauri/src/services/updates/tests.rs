//! A pretend GitHub on 127.0.0.1 with one release, and an installer that is only
//! written down instead of started.
use super::*;
use rusqlite::Connection;
use sha2::{Digest, Sha256};
use std::{
    io::{BufRead, BufReader, Write},
    net::TcpListener,
    process::Command,
    time::Instant,
};

const FILE: &[u8] = &[7; 900_000];

#[derive(Default)]
struct Shelf {
    answer: String,
    file: Vec<u8>,
    /// Sends the file so slowly that somebody can stop it.
    slow: bool,
    asked: usize,
}

struct GitHub {
    port: u16,
    shelf: Arc<Mutex<Shelf>>,
}

impl GitHub {
    fn open() -> Self {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = server.local_addr().unwrap().port();
        let shelf = Arc::new(Mutex::new(Shelf::default()));
        let all = shelf.clone();
        thread::spawn(move || {
            for stream in server.incoming().flatten() {
                let shelf = all.clone();
                thread::spawn(move || {
                    let mut lines = BufReader::new(&stream).lines();
                    let first = lines.next().unwrap().unwrap();
                    while !lines.next().unwrap().unwrap().is_empty() {}
                    let (body, slow) = {
                        let mut shelf = shelf.lock().unwrap();
                        shelf.asked += 1;
                        if first.contains("/latest") {
                            (shelf.answer.clone().into_bytes(), false)
                        } else {
                            (shelf.file.clone(), shelf.slow)
                        }
                    };
                    let status = if body.is_empty() { "404 No" } else { "200 OK" };
                    let mut stream = &stream;
                    let _ = write!(
                        stream,
                        "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                        body.len()
                    );
                    for piece in body.chunks(20_000) {
                        if stream.write_all(piece).is_err() {
                            return;
                        }
                        if slow {
                            thread::sleep(Duration::from_millis(50));
                        }
                    }
                });
            }
        });
        Self { port, shelf }
    }

    /// Put a release on the shelf that promises `sha256` for both files.
    fn publish(&self, tag: &str, file: &[u8]) {
        let sum: String = Sha256::digest(file)
            .iter()
            .map(|b| format!("{b:02x}"))
            .collect();
        let version = tag.trim_start_matches('v');
        let asset = |name: String| {
            serde_json::json!({
                "name": name,
                "size": file.len(),
                "digest": format!("sha256:{sum}"),
                "browser_download_url": format!("http://127.0.0.1:{}/{name}", self.port),
            })
        };
        self.announce(serde_json::json!({
            "tag_name": tag,
            "body": "## What's new\n\n- Something",
            "assets": [
                asset(format!("Soulgem_{version}_x64-portable.zip")),
                asset(format!("Soulgem_{version}_x64-setup.exe")),
            ],
        }));
        self.shelf.lock().unwrap().file = file.to_vec();
    }
    fn announce(&self, release: serde_json::Value) {
        self.shelf.lock().unwrap().answer = release.to_string();
    }
}

/// A computer with Soulgem on it. It keeps its settings from one run to the next.
struct Computer {
    dir: tempfile::TempDir,
    db: Arc<Mutex<Connection>>,
    port: u16,
    kind: Kind,
    started: Arc<Mutex<Vec<String>>>,
}

impl Computer {
    fn new(github: &GitHub, kind: Kind) -> Self {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE settings(key TEXT PRIMARY KEY, value TEXT NOT NULL)")
            .unwrap();
        Self {
            dir: tempfile::tempdir().unwrap(),
            db: Arc::new(Mutex::new(db)),
            port: github.port,
            kind,
            started: Arc::default(),
        }
    }
    fn run(&self, version: &str) -> Updates {
        let started = self.started.clone();
        let updates = Updates::new(Setup {
            settings: Settings(self.db.clone()),
            home: self.home(),
            source: format!("http://127.0.0.1:{}/latest", self.port),
            version: version.into(),
            kind: self.kind,
            exe: self.dir.path().join("soulgem.exe"),
            launch: Box::new(move |file, options| {
                let name = file.file_name().unwrap().to_string_lossy();
                let line = format!("{name} {}", options.join(" "));
                started.lock().unwrap().push(line);
                Ok(())
            }),
            tell: Box::new(|| {}),
        });
        updates.compare();
        updates.recover();
        updates
    }
    fn home(&self) -> PathBuf {
        self.dir.path().join("updates")
    }
    fn waiting(&self) -> usize {
        fs::read_dir(self.home()).map_or(0, |all| all.count())
    }
    fn started(&self) -> Vec<String> {
        self.started.lock().unwrap().clone()
    }
}

#[track_caller]
fn until(updates: &Updates, stage: UpdateStage) -> UpdateState {
    let end = Instant::now() + Duration::from_secs(10);
    loop {
        let state = updates.state();
        if state.stage == stage {
            return state;
        }
        assert!(Instant::now() < end, "Still {state:?}");
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn only_finished_versions_count() {
    assert_eq!(number("v1.10.2"), Some([1, 10, 2]));
    assert_eq!(number("1.2.3"), Some([1, 2, 3]));
    assert!(number("v1.10.0") > number("v1.9.9"));
    for odd in ["", "v1.2", "1.2.3.4", "1.2.3-beta", "latest", "vv1.2.3"] {
        assert_eq!(number(odd), None, "{odd}");
    }
}

#[test]
fn a_new_version_is_offered_fetched_and_started() {
    let github = GitHub::open();
    github.publish("v1.2.0", FILE);
    let computer = Computer::new(&github, Kind::Installed);
    let updates = computer.run("1.1.2");
    assert_eq!(updates.way(), UpdateWay::Ask);

    updates.look(false);
    let state = updates.state();
    assert_eq!(state.stage, UpdateStage::Found);
    assert!(state.looked.is_some());
    let next = state.next.unwrap();
    assert_eq!(next.version, "1.2.0");
    assert_eq!(next.megabytes, 1);
    assert!(next.installs && next.notes.contains("Something"));
    // Nothing is downloaded before somebody says yes.
    assert_eq!(computer.waiting(), 0);

    updates.fetch();
    assert_eq!(until(&updates, UpdateStage::Ready).problem, None);
    assert_eq!(updates.install(true), Ok(false));
    assert_eq!(
        computer.started(),
        ["Soulgem_1.2.0_x64-setup.exe /P /UPDATE /R"]
    );
    // It is on its way out: closing must not start a second one.
    updates.closing();
    assert_eq!(computer.started().len(), 1);

    let updated = computer.run("1.2.0");
    assert_eq!(updated.arrived().as_deref(), Some("1.1.2"));
    assert_eq!(updated.arrived(), None);
    assert_eq!(updated.state().stage, UpdateStage::Nothing);
    assert_eq!(computer.waiting(), 0);
    updated.look(true);
    assert_eq!(updated.state().stage, UpdateStage::Nothing);
}

#[test]
fn an_update_that_is_ready_waits_for_the_end() {
    let github = GitHub::open();
    github.publish("v1.2.0", FILE);
    let computer = Computer::new(&github, Kind::Installed);
    let updates = computer.run("1.1.2");
    updates.look(false);
    updates.fetch();
    until(&updates, UpdateStage::Ready);

    // The next start still has it, without another download.
    let asked = github.shelf.lock().unwrap().asked;
    let updates = computer.run("1.1.2");
    assert_eq!(updates.state().stage, UpdateStage::Ready);
    assert_eq!(updates.arrived(), None);
    assert_eq!(github.shelf.lock().unwrap().asked, asked);

    updates.set_way(UpdateWay::Off);
    updates.closing();
    assert!(computer.started().is_empty());
    updates.set_way(UpdateWay::Ask);
    updates.closing();
    assert_eq!(
        computer.started(),
        ["Soulgem_1.2.0_x64-setup.exe /S /UPDATE"]
    );

    // It didn't work. Say so, and don't try again behind anybody's back.
    let updates = computer.run("1.1.2");
    assert_eq!(updates.state().problem, Some(UpdateProblem::Install));
    updates.closing();
    assert_eq!(computer.started().len(), 1);
    assert_eq!(updates.install(true), Ok(false));
    assert_eq!(computer.started().len(), 2);
}

#[test]
fn automatic_updates_only_ask_before_starting_again() {
    let github = GitHub::open();
    github.publish("v1.2.0", FILE);
    let computer = Computer::new(&github, Kind::Installed);
    let updates = computer.run("1.1.2");
    updates.look(false);
    updates.set_way(UpdateWay::Auto);
    until(&updates, UpdateStage::Ready);
    assert!(computer.started().is_empty());

    // Something newer takes its place, and a release that was taken back goes.
    github.publish("v1.3.0", FILE);
    updates.look(false);
    assert_eq!(
        until(&updates, UpdateStage::Ready).next.unwrap().version,
        "1.3.0"
    );
    github.publish("v1.1.2", FILE);
    updates.look(false);
    assert_eq!(updates.state().stage, UpdateStage::Nothing);
    updates.closing();
    assert!(computer.started().is_empty());
    computer.run("1.1.2");
    assert_eq!(computer.waiting(), 0);
}

#[test]
fn a_wrong_file_is_never_started() {
    let github = GitHub::open();
    github.publish("v1.2.0", FILE);
    github.shelf.lock().unwrap().file[5] = 8;
    let computer = Computer::new(&github, Kind::Installed);
    let updates = computer.run("1.1.2");
    updates.look(false);
    updates.fetch();
    let end = Instant::now() + Duration::from_secs(10);
    while updates.state().problem.is_none() && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(updates.state().problem, Some(UpdateProblem::Damaged));
    assert_eq!(updates.state().stage, UpdateStage::Found);
    assert_eq!(computer.waiting(), 0);
    assert!(updates.install(true).is_err());

    // Right when it arrived, and changed afterwards.
    github.publish("v1.2.0", FILE);
    updates.fetch();
    until(&updates, UpdateStage::Ready);
    fs::write(
        computer.home().join("Soulgem_1.2.0_x64-setup.exe"),
        "Something else",
    )
    .unwrap();
    assert_eq!(updates.install(true), Err(UpdateProblem::Damaged));
    assert!(computer.started().is_empty());
    // It can be fetched again.
    updates.fetch();
    until(&updates, UpdateStage::Ready);
    assert_eq!(updates.install(true), Ok(false));
}

#[test]
fn a_download_can_be_stopped() {
    let github = GitHub::open();
    github.publish("v1.2.0", FILE);
    github.shelf.lock().unwrap().slow = true;
    let computer = Computer::new(&github, Kind::Installed);
    let updates = computer.run("1.1.2");
    updates.look(false);
    updates.fetch();
    let end = Instant::now() + Duration::from_secs(10);
    while updates.state().percent < 10 && Instant::now() < end {
        thread::sleep(Duration::from_millis(5));
    }
    assert_eq!(updates.state().stage, UpdateStage::Fetching);
    updates.stop();
    assert_eq!(until(&updates, UpdateStage::Found).problem, None);
    assert_eq!(computer.waiting(), 0);
}

#[test]
fn releases_that_are_not_for_this_copy() {
    let github = GitHub::open();
    let computer = Computer::new(&github, Kind::Installed);
    let updates = computer.run("1.1.2");
    let look = || {
        updates.look(false);
        updates.state().stage
    };

    // GitHub doesn't answer. Only somebody who asked hears about it.
    assert_eq!(look(), UpdateStage::Nothing);
    assert_eq!(updates.state().problem, None);
    updates.look(true);
    assert_eq!(updates.state().problem, Some(UpdateProblem::Offline));

    for tag in ["v1.1.2", "v1.0.9", "v2.0.0-beta", "nightly"] {
        github.publish(tag, FILE);
        assert_eq!(look(), UpdateStage::Nothing, "{tag}");
    }
    for key in ["draft", "prerelease"] {
        github.announce(serde_json::json!({ "tag_name": "v1.2.0", key: true, "assets": [] }));
        assert_eq!(look(), UpdateStage::Nothing, "{key}");
    }
    // Its files are still being uploaded.
    github.announce(serde_json::json!({ "tag_name": "v1.2.0", "assets": [] }));
    assert_eq!(look(), UpdateStage::Nothing);

    // Without a checksum it is only mentioned.
    github.announce(
        serde_json::json!({ "tag_name": "v1.2.0", "body": null, "assets": [{
        "name": "Soulgem_1.2.0_x64-setup.exe", "size": 1, "digest": null,
        "browser_download_url": "http://127.0.0.1:1/x",
    }] }),
    );
    assert_eq!(look(), UpdateStage::Found);
    assert!(!updates.state().next.unwrap().installs);
    updates.fetch();
    assert_eq!(updates.state().stage, UpdateStage::Found);

    // The same goes for a copy that somebody built.
    github.publish("v1.2.0", FILE);
    let updates = Computer::new(&github, Kind::Unknown).run("1.1.2");
    updates.look(false);
    assert_eq!(updates.state().stage, UpdateStage::Found);
    assert!(!updates.state().next.unwrap().installs);
}

#[test]
fn it_knows_what_kind_of_copy_it_is() {
    let dir = tempfile::tempdir().unwrap();
    let exe = dir.path().join("soulgem.exe");
    assert_eq!(Kind::of("com.example", &exe), Kind::Unknown);
    assert_eq!(Kind::of("com.example.portable", &exe), Kind::Portable);
    fs::write(dir.path().join("uninstall.exe"), "").unwrap();
    assert_eq!(Kind::of("com.example", &exe), Kind::Installed);
}

/// With a real ZIP, and while the old program is running.
#[cfg(windows)]
#[test]
fn a_portable_copy_replaces_itself() {
    let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
    let pack = tempfile::tempdir().unwrap();
    fs::create_dir(pack.path().join("Soulgem")).unwrap();
    fs::copy(
        system.join("whoami.exe"),
        pack.path().join("Soulgem/soulgem.exe"),
    )
    .unwrap();
    let zip = |name: &str, content: &str| {
        let status = Command::new(system.join("tar.exe"))
            .current_dir(pack.path())
            .args(["-a", "-cf", name, content])
            .status()
            .unwrap();
        assert!(status.success());
        fs::read(pack.path().join(name)).unwrap()
    };

    let github = GitHub::open();
    github.publish("v1.2.0", &zip("good.zip", "Soulgem"));
    let computer = Computer::new(&github, Kind::Portable);
    let exe = computer.dir.path().join("soulgem.exe");
    fs::copy(system.join("ping.exe"), &exe).unwrap();
    let mut running = Command::new(&exe)
        .args(["-n", "30", "127.0.0.1"])
        .stdout(std::process::Stdio::null())
        .spawn()
        .unwrap();

    let updates = computer.run("1.1.2");
    updates.look(false);
    updates.fetch();
    until(&updates, UpdateStage::Ready);
    let result = updates.install(true);
    let alive = running.try_wait().unwrap().is_none();
    let _ = running.kill();
    let _ = running.wait();
    assert_eq!(result, Ok(true));
    assert!(alive);
    let new = fs::read(system.join("whoami.exe")).unwrap();
    assert_eq!(fs::read(&exe).unwrap(), new);
    assert!(computer.started().is_empty());
    place::tidy(&exe);
    assert!(!exe.with_extension("old").exists());

    // A ZIP without the program leaves everything as it is.
    fs::write(pack.path().join("other.txt"), "x").unwrap();
    fs::write(pack.path().join("bad.zip"), zip("bad.zip", "other.txt")).unwrap();
    assert!(place::swap(&pack.path().join("bad.zip"), &exe).is_err());
    assert_eq!(fs::read(&exe).unwrap(), new);
    assert!(!exe.with_extension("new").exists());
}

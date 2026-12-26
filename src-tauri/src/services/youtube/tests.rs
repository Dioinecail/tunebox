//! These run against a made-up yt-dlp, which is this test program started
//! again, and against a server on this computer. The ones that need the real
//! programs or the internet only run when asked for.
use super::*;
use lofty::{file::TaggedFileExt, prelude::*, probe::Probe};
use std::{
    collections::HashMap,
    io::{BufRead, BufReader, Read, Write},
    net::{TcpListener, TcpStream},
    path::Path,
    sync::mpsc::{Receiver, Sender},
};

const PATIENCE: Duration = Duration::from_secs(60);

/// Make a command start this test program as if it were yt-dlp.
pub fn disguise(command: &mut Command) {
    if command.get_program() == std::env::current_exe().unwrap() {
        command.env("SOULGEM_PRETEND", "1").args([
            "services::youtube::tests::pretend",
            "--exact",
            "--nocapture",
            "--test-threads=1",
            "--",
        ]);
    }
}

/// Not a test, but the made-up yt-dlp.
#[test]
fn pretend() {
    if std::env::var_os("SOULGEM_PRETEND").is_none() {
        return;
    }
    let args: Vec<String> = std::env::args().skip_while(|arg| arg != "--").collect();
    let after = |name: &str| {
        let at = args.iter().position(|arg| arg == name)?;
        args.get(at + 1).cloned()
    };
    let target = args.last().unwrap();
    // The test harness left its line unfinished.
    println!();
    if args.contains(&"--dump-single-json".into()) {
        assert_eq!(args[args.len() - 2], "--");
        if target.ends_with(":nothing") {
            eprintln!(
                "ERROR: query \"nothing\" page 1: getaddrinfo failed; please report this issue"
            );
            println!("null");
            std::process::exit(1);
        }
        let title = target.replace("https://www.youtube.com/", "");
        let list = serde_json::json!({ "title": "Some Älbum", "id": "OLAK5uy_x", "entries": [
            { "id": "aaaaaaaaaaa", "title": title, "channel": "Band - Topic", "duration": 61 },
            { "id": "bbbbbbbbbbb", "title": "[Deleted video]" },
        ]});
        println!("{list}");
        std::process::exit(0);
    }
    let folder = PathBuf::from(after("--paths").unwrap());
    let format = after("--audio-format").unwrap_or("mp4".into());
    match target.trim_start_matches("https://www.youtube.com/watch?v=") {
        "aaaaaaaaaaa" => {
            println!(
                r#"SGI{{"title":"Band - S\u00f6ng? (Official Video)","channel":"Band","filesize":4000}}"#
            );
            for done in [1000, 3000] {
                println!(
                    r#"SGP{{"status":"downloading","downloaded_bytes":{done},"total_bytes":4000,"speed":1000.5}}"#
                );
            }
            println!(r#"SGP{{"status":"finished","downloaded_bytes":4000,"total_bytes":4000}}"#);
            println!("SGF");
            fs::write(folder.join(format!("file.{format}")), mp3()).unwrap();
        }
        "private_vid" => {
            eprintln!("WARNING: [youtube] HTTP Error 403: Forbidden. Retrying");
            eprintln!(
                "ERROR: [youtube] private_vid: Private video. Sign in if you've been granted access"
            );
            std::process::exit(1);
        }
        "live_stream" => {}
        "second_time" if fs::File::create_new("tried").is_ok() => std::process::exit(1),
        "second_time" => fs::write(folder.join(format!("file.{format}")), mp3()).unwrap(),
        "hangs_there" => {
            let _line = call();
            let mut child = Command::new(std::env::current_exe().unwrap());
            disguise(&mut child);
            child.args(["--paths", ".", "its_program"]);
            child.spawn().unwrap().wait().unwrap();
        }
        "its_program" => {
            let _line = call();
            thread::sleep(PATIENCE * 2);
        }
        other => panic!("{other}"),
    }
    std::process::exit(0);
}

/// Connect to the test, which notices when this program ends.
fn call() -> TcpStream {
    let port = fs::read_to_string("port").unwrap();
    TcpStream::connect(("127.0.0.1", port.parse().unwrap())).unwrap()
}

/// A second of silence.
fn mp3() -> Vec<u8> {
    let mut frame = vec![0; 417];
    frame[..4].copy_from_slice(&[0xff, 0xfb, 0x90, 0x00]);
    frame.repeat(39)
}

struct Watcher {
    news: Sender<Snapshot>,
    folder: PathBuf,
}

impl Host for Mutex<Watcher> {
    fn changed(&self, now: &Snapshot) {
        let _ = self.lock().unwrap().news.send(now.clone());
    }

    fn folder(&self, video: bool) -> Option<PathBuf> {
        let folder = &self.lock().unwrap().folder;
        Some(folder.join(if video { "Videos" } else { "Music" }))
    }

    fn landed(&self) {}
}

struct Bench {
    youtube: YouTube,
    news: Receiver<Snapshot>,
    dir: tempfile::TempDir,
}

impl Bench {
    fn new(origin: Origin) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (news, wait) = mpsc::channel();
        let host = Mutex::new(Watcher {
            news,
            folder: dir.path().into(),
        });
        let youtube = YouTube::with(
            Box::new(host),
            dir.path().join("cache"),
            dir.path().join("tools"),
            origin,
        )
        .unwrap();
        fs::create_dir_all(dir.path().join("tools")).unwrap();
        Self {
            youtube,
            news: wait,
            dir,
        }
    }

    /// With the made-up yt-dlp, and nobody to ask for pictures.
    fn pretend() -> Self {
        let bench = Self::new(Origin {
            github: String::new(),
            pictures: Server::start(HashMap::new()).address,
            videos: None,
        });
        let tools = Tools::pretend(&bench.dir.path().join("tools"));
        bench.youtube.0.state().tools = Some(Arc::new(tools));
        bench
    }

    fn until(&self, mut ready: impl FnMut(&Snapshot) -> bool) -> Snapshot {
        loop {
            let now = self.news.recv_timeout(PATIENCE).expect("Nothing happened");
            if ready(&now) {
                return now;
            }
        }
    }

    fn get(&self, ids: &[&str], formats: &[Format]) {
        let videos = ids.iter().map(|id| Video {
            id: (*id).into(),
            title: "Title".into(),
            ..Default::default()
        });
        self.youtube.download(videos.collect(), formats);
    }

    fn list(&self, folder: &str) -> Vec<String> {
        let mut names: Vec<_> = fs::read_dir(self.dir.path().join(folder))
            .into_iter()
            .flatten()
            .map(|item| item.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }
}

fn over(job: &Job) -> bool {
    matches!(job.stage, Stage::Done | Stage::Failed)
}

fn all_over(now: &Snapshot) -> bool {
    !now.jobs.is_empty() && now.jobs.iter().all(over)
}

#[test]
fn a_song_arrives_with_its_tags() {
    let bench = Bench::pretend();
    bench.get(
        &["aaaaaaaaaaa", "not/a/video", "short"],
        &[Format::Mp3, Format::P720],
    );
    let done = bench.until(all_over);
    assert_eq!(done.jobs.len(), 2);
    for job in &done.jobs {
        assert_eq!((job.stage, job.percent), (Stage::Done, 100), "{job:?}");
    }
    assert_eq!(bench.list("Music"), ["Band - Söng_.mp3"]);
    assert_eq!(bench.list("Videos"), ["Band - Söng_ (Official Video).mp4"]);
    assert!(bench.list("cache").is_empty());
    let song = bench.youtube.file(done.jobs[0].id).unwrap();
    let audio = Probe::open(&song).unwrap().read().unwrap();
    let tag = audio.primary_tag().unwrap();
    assert_eq!(tag.title().as_deref(), Some("Söng?"));
    assert_eq!(tag.artist().as_deref(), Some("Band"));
    // The same one again gets a number, and only the list forgets the first.
    bench.youtube.clear();
    assert!(bench.youtube.snapshot().jobs.is_empty() && song.is_file());
    bench.get(&["aaaaaaaaaaa"], &[Format::Mp3]);
    bench.until(|now| now.jobs.iter().any(|job| job.id == 3 && over(job)));
    assert_eq!(bench.list("Music").len(), 2);
}

#[test]
fn every_failure_has_a_plain_reason() {
    let bench = Bench::pretend();
    bench.get(&["private_vid", "live_stream"], &[Format::M4a]);
    let done = bench.until(all_over);
    let problems: Vec<_> = done.jobs.iter().map(|job| job.problem).collect();
    assert_eq!(problems, [Some(Problem::Private), Some(Problem::Live)]);
    assert!(bench.list("Music").is_empty() && bench.list("cache").is_empty());
    bench.get(&["second_time"], &[Format::Mp3]);
    let failed = |job: &Job| job.id == 3 && job.stage == Stage::Failed;
    bench.until(|now| now.jobs.iter().any(failed));
    bench.youtube.retry(3);
    bench.until(|now| now.jobs[2].stage == Stage::Done && now.jobs[2].problem.is_none());

    for (text, problem) in [
        (
            "ERROR: [youtube] x: Sign in to confirm your age. This video may be inappropriate for some users.",
            Problem::Age,
        ),
        (
            "ERROR: [youtube] x: Sign in to confirm you’re not a bot. Use --cookies-from-browser",
            Problem::Busy,
        ),
        (
            "ERROR: [youtube] x: Video unavailable. The uploader has not made this video available in your country",
            Problem::Region,
        ),
        (
            "ERROR: [youtube] x: This video is unavailable",
            Problem::Removed,
        ),
        ("ERROR: [youtube] x: Premieres in 3 hours", Problem::Live),
        (
            "ERROR: [youtube] x: Join this channel to get access to members-only content like this video",
            Problem::Members,
        ),
        (
            "ERROR: Unable to download API page: [WinError 10061] No connection could be made; please report this issue on  https://github.com/yt-dlp/yt-dlp",
            Problem::Offline,
        ),
        (
            "ERROR: [youtube] x: Requested format is not available. Use --list-formats",
            Problem::Changed,
        ),
        (
            "ERROR: unable to download video data: HTTP Error 403: Forbidden",
            Problem::Changed,
        ),
        (
            "ERROR: x: Something new; please report this issue on  https://github.com/yt-dlp/yt-dlp/issues",
            Problem::Changed,
        ),
        (
            "ERROR: unable to write data: [Errno 28] No space left on device",
            Problem::Disk,
        ),
        ("ERROR: Postprocessing: Conversion failed!", Problem::Failed),
        ("Traceback: private video", Problem::Failed),
    ] {
        assert_eq!(Problem::read(text), problem, "{text}");
    }
}

#[test]
fn stopping_a_download_ends_everything_it_started() {
    let bench = Bench::pretend();
    let line = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = line.local_addr().unwrap().port().to_string();
    fs::write(bench.dir.path().join("tools").join("port"), port).unwrap();
    // The third has to wait for one of the first two.
    bench.get(&["hangs_there"], &[Format::M4a, Format::Mp3]);
    bench.get(&["aaaaaaaaaaa"], &[Format::Mp3]);
    let calls: Vec<_> = (0..4).map(|_| line.accept().unwrap().0).collect();
    let now = bench.youtube.snapshot();
    assert_eq!(now.jobs[2].stage, Stage::Waiting);
    // Asking twice for the same doesn't get it twice.
    bench.get(&["hangs_there"], &[Format::M4a]);
    assert_eq!(bench.youtube.snapshot().jobs.len(), 3);
    for job in &now.jobs[..2] {
        bench.youtube.remove(job.id);
    }
    for mut call in calls {
        call.set_read_timeout(Some(PATIENCE)).unwrap();
        let ended = call.read(&mut [0]);
        assert!(
            !ended.is_err_and(|e| matches!(e.kind(), ErrorKind::TimedOut | ErrorKind::WouldBlock))
        );
    }
    let done = bench.until(all_over);
    assert_eq!((done.jobs.len(), done.jobs[0].stage), (1, Stage::Done));
    assert!(bench.list("cache").is_empty());
}

#[test]
fn searches_and_lists_come_back_as_videos() {
    let bench = Bench::pretend();
    let found = bench.youtube.find("some & words").unwrap();
    assert_eq!((found.list, found.videos.len()), (None, 1));
    assert_eq!(found.videos[0].title, "ytsearch20:some & words");
    assert_eq!(
        (&*found.videos[0].by, found.videos[0].track),
        ("Band", None)
    );
    let found = bench
        .youtube
        .find("https://youtube.com/playlist?list=OLAK5uy_x")
        .unwrap();
    assert_eq!(found.list.as_deref(), Some("Some Älbum"));
    assert_eq!(found.videos[0].track, Some(1));
    assert_eq!(bench.youtube.find("nothing").unwrap_err(), Problem::Offline);
    assert!(bench.youtube.find("  ").unwrap().videos.is_empty());
}

#[test]
fn progress_counts_both_halves_of_a_video() {
    let bench = Bench::pretend();
    bench.get(&["live_stream"], &[Format::Best]);
    let mut job = bench.until(|_| true).jobs.remove(0);
    let mut tally = Tally {
        total: 1000.,
        before: 0.,
    };
    let mut add = |status: &str, done: u32, size: u32| {
        let progress = serde_json::json!({
            "status": status, "downloaded_bytes": done, "total_bytes": size, "speed": 100,
        });
        tally.add(&mut job, &progress);
        (job.percent, job.seconds_left.unwrap())
    };
    assert_eq!(add("downloading", 400, 800), (39, 6));
    assert_eq!(add("finished", 800, 800), (79, 2));
    assert_eq!(add("downloading", 0, 200), (79, 2));
    assert_eq!(add("finished", 200, 200), (99, 0));
}

type Answer = Box<dyn Fn(&mut TcpStream) + Send>;

/// A few files on this computer, behind the same detour that GitHub makes.
struct Server {
    address: String,
    asked: Arc<Mutex<Vec<String>>>,
}

impl Server {
    fn start(mut files: HashMap<String, Answer>) -> Self {
        let door = TcpListener::bind("127.0.0.1:0").unwrap();
        let address = format!("http://{}", door.local_addr().unwrap());
        let asked: Arc<Mutex<Vec<String>>> = Default::default();
        let list = asked.clone();
        thread::spawn(move || {
            for mut stream in door.incoming().flatten() {
                let mut lines = BufReader::new(stream.try_clone().unwrap()).lines();
                let first = lines.next().and_then(Result::ok).unwrap_or_default();
                for line in lines.by_ref().map_while(Result::ok) {
                    if line.is_empty() {
                        break;
                    }
                }
                let path = first.split(' ').nth(1).unwrap_or_default().to_owned();
                match path.strip_prefix("/files") {
                    Some(name) => {
                        list.lock().unwrap().push(name.into());
                        match files.get_mut(name) {
                            Some(answer) => answer(&mut stream),
                            None => say(&mut stream, "404 Not Found", "", b""),
                        }
                    }
                    None => say(
                        &mut stream,
                        "302 Found",
                        &format!("Location: /files{path}\r\n"),
                        b"",
                    ),
                }
            }
        });
        Self { address, asked }
    }

    fn origin(&self) -> Origin {
        Origin {
            github: self.address.clone(),
            pictures: self.address.clone(),
            videos: None,
        }
    }
}

fn say(stream: &mut TcpStream, status: &str, headers: &str, body: &[u8]) {
    let head = format!(
        "HTTP/1.1 {status}\r\nConnection: close\r\n{headers}Content-Length: {}\r\n\r\n",
        body.len()
    );
    let _ = stream.write_all(head.as_bytes());
    let _ = stream.write_all(body);
}

fn send(body: impl Into<Vec<u8>>) -> Answer {
    let body = body.into();
    Box::new(move |stream| say(stream, "200 OK", "", &body))
}

/// Promises more than it sends, and hangs up or goes quiet.
fn part(promise: u64, body: Vec<u8>, quiet: bool) -> Answer {
    Box::new(move |stream| {
        let head = format!("HTTP/1.1 200 OK\r\nContent-Length: {promise}\r\n\r\n");
        let _ = stream.write_all(head.as_bytes());
        let _ = stream.write_all(&body);
        if quiet {
            // Until the other side hangs up.
            let _ = stream.read(&mut [0; 16]);
        }
    })
}

fn sum(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    let hash = Sha256::digest(bytes);
    hash.iter().map(|b| format!("{b:02X}")).collect()
}

#[cfg(windows)]
mod installing {
    use super::*;

    const YTDLP: &str = "/yt-dlp/yt-dlp/releases/latest/download/";
    const FFMPEG: &str = "/yt-dlp/FFmpeg-Builds/releases/latest/download/";
    const DENO: &str = "/denoland/deno/releases/latest/download/";
    const PROGRAM: &[u8] = b"MZ This is the new yt-dlp";

    fn files(list: Vec<(&str, &str, Answer)>) -> HashMap<String, Answer> {
        list.into_iter()
            .map(|(folder, name, answer)| (format!("{folder}{name}"), answer))
            .collect()
    }

    fn sums(program: &[u8]) -> Answer {
        let other = sum(b"another file");
        send(format!(
            "{other}  yt-dlp\n{}  yt-dlp.exe\n{other}  yt-dlp.exe.zip\n",
            sum(program)
        ))
    }

    /// A ZIP with some files in it.
    fn zip(files: &[(&str, &[u8])]) -> Vec<u8> {
        let dir = tempfile::tempdir().unwrap();
        for (name, bytes) in files {
            let path = dir.path().join(name);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(path, bytes).unwrap();
        }
        let tar = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32/tar.exe");
        let names: Vec<_> = files.iter().map(|(name, _)| name).collect();
        let mut command = Command::new(tar);
        command.args(["-a", "-cf", "made.zip"]).args(names);
        assert!(command.current_dir(dir.path()).status().unwrap().success());
        fs::read(dir.path().join("made.zip")).unwrap()
    }

    /// Try one part. Returns the result, what is in the folder afterwards and
    /// what the server was asked for.
    fn attempt(
        part: Part,
        server: HashMap<String, Answer>,
        home: &Path,
        leash: &Leash,
        step: impl FnMut(setup::Step),
    ) -> (Result<bool, Problem>, Vec<String>, usize) {
        let server = Server::start(server);
        let result = setup::install(&server.address, home, part, leash, step);
        let mut left: Vec<_> = fs::read_dir(home)
            .unwrap()
            .map(|item| item.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        let asked = server.asked.lock().unwrap().len();
        (result, left, asked)
    }

    #[test]
    fn a_program_is_only_used_once_its_checksum_is_right() {
        let dir = tempfile::tempdir().unwrap();
        let home = dir.path();
        let old = home.join("yt-dlp.exe");
        fs::write(&old, "the old one").unwrap();
        let server = |sums, program| {
            files(vec![
                (YTDLP, "SHA2-256SUMS", sums),
                (YTDLP, "yt-dlp.exe", program),
            ])
        };
        let huge = 5 << 30;
        for (name, files, problem) in [
            ("wrong", server(sums(b"x"), send(PROGRAM)), Problem::Damaged),
            (
                "cut off",
                server(sums(PROGRAM), part(99, PROGRAM[..9].into(), false)),
                Problem::Offline,
            ),
            (
                "too big",
                server(sums(PROGRAM), part(huge, PROGRAM.into(), true)),
                Problem::Damaged,
            ),
            (
                "not listed",
                server(send("nothing"), send(PROGRAM)),
                Problem::Damaged,
            ),
            (
                "gone",
                server(
                    sums(PROGRAM),
                    Box::new(|s| say(s, "404 Not Found", "", b"")),
                ),
                Problem::Removed,
            ),
            (
                "elsewhere",
                server(
                    sums(PROGRAM),
                    Box::new(|s| say(s, "302 Found", "Location: http://localhost/x\r\n", b"")),
                ),
                Problem::Failed,
            ),
        ] {
            let (result, left, _) = attempt(Part::YtDlp, files, home, &Leash::default(), |_| {});
            assert_eq!(result, Err(problem), "{name}");
            assert_eq!(left, ["yt-dlp.exe"], "{name}");
            assert_eq!(fs::read(&old).unwrap(), b"the old one", "{name}");
        }

        let mut steps = Vec::new();
        let leash = Leash::default();
        let good = || server(sums(PROGRAM), send(PROGRAM));
        let (result, left, asked) = attempt(Part::YtDlp, good(), home, &leash, |s| steps.push(s));
        assert_eq!((result, asked), (Ok(true), 2));
        assert_eq!(left, ["yt-dlp.exe"]);
        assert_eq!(fs::read(&old).unwrap(), PROGRAM);
        let all = PROGRAM.len() as u64;
        assert_eq!(
            steps.last(),
            Some(&setup::Step::Downloading {
                done: all,
                total: all
            })
        );
        // The newest is there already, so only the list is fetched.
        let (result, _, asked) = attempt(Part::YtDlp, good(), home, &leash, |_| {});
        assert_eq!((result, asked), (Ok(false), 1));
    }

    #[test]
    fn a_stopped_setup_leaves_nothing_behind() {
        let dir = tempfile::tempdir().unwrap();
        let leash = Leash::default();
        // The rest never comes.
        let server = files(vec![
            (YTDLP, "SHA2-256SUMS", sums(PROGRAM)),
            (YTDLP, "yt-dlp.exe", send(PROGRAM.repeat(100_000))),
        ]);
        let (result, left, _) = attempt(Part::YtDlp, server, dir.path(), &leash, |_| leash.cut());
        assert!(result.is_err() && left.is_empty(), "{result:?} {left:?}");
        // What a crash left is cleared at the next start.
        fs::create_dir(dir.path().join(".setup-abc")).unwrap();
        fs::write(dir.path().join(".setup-abc/x"), "x").unwrap();
        setup::tidy(dir.path());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 0);
    }

    #[test]
    fn a_running_program_can_be_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let system = PathBuf::from(std::env::var_os("SystemRoot").unwrap()).join("System32");
        let old = dir.path().join("yt-dlp.exe");
        fs::copy(system.join("PING.EXE"), &old).unwrap();
        let running = Leash::default();
        let mut child = running
            .start(
                Command::new(&old)
                    .args(["-n", "60", "127.0.0.1"])
                    .stdout(std::process::Stdio::null()),
            )
            .unwrap();
        let server = files(vec![
            (YTDLP, "SHA2-256SUMS", sums(PROGRAM)),
            (YTDLP, "yt-dlp.exe", send(PROGRAM)),
        ]);
        let (result, ..) = attempt(Part::YtDlp, server, dir.path(), &Leash::default(), |_| {});
        assert_eq!(result, Ok(true));
        assert_eq!(fs::read(&old).unwrap(), PROGRAM);
        assert!(child.try_wait().unwrap().is_none());
        running.cut();
        child.wait().unwrap();
    }

    #[test]
    fn only_the_programs_come_out_of_an_archive() {
        let ffmpeg = zip(&[
            (
                "ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe",
                b"MZ\r\n\x1a ffmpeg\n",
            ),
            (
                "ffmpeg-master-latest-win64-gpl/bin/ffplay.exe",
                b"MZ ffplay",
            ),
            (
                "ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe",
                b"MZ ffprobe",
            ),
            ("other/ffmpeg.exe", b"MZ somebody else's"),
        ]);
        let list = format!("{}  ffmpeg-master-latest-win64-gpl.zip\n", sum(&ffmpeg));
        let dir = tempfile::tempdir().unwrap();
        let server = files(vec![
            (FFMPEG, "checksums.sha256", send(list)),
            (FFMPEG, "ffmpeg-master-latest-win64-gpl.zip", send(ffmpeg)),
        ]);
        let mut unpacked = false;
        let (result, left, _) = attempt(Part::Ffmpeg, server, dir.path(), &Leash::default(), |s| {
            unpacked |= s == setup::Step::Unpacking;
        });
        assert_eq!((result, unpacked), (Ok(true), true));
        assert_eq!(left, ["ffmpeg.exe", "ffprobe.exe"]);
        let bytes = fs::read(dir.path().join("ffmpeg.exe")).unwrap();
        assert_eq!(bytes, b"MZ\r\n\x1a ffmpeg\n");

        // The right checksum, but not what was expected inside.
        let strange = zip(&[("bin/deno.exe", b"MZ")]);
        let server = files(vec![
            (
                DENO,
                "deno-x86_64-pc-windows-msvc.zip.sha256sum",
                powershell(&strange),
            ),
            (DENO, "deno-x86_64-pc-windows-msvc.zip", send(strange)),
        ]);
        let (result, left, _) = attempt(Part::Deno, server, dir.path(), &Leash::default(), |_| {});
        assert_eq!((result, left.len()), (Err(Problem::Damaged), 2));
    }

    /// The way Deno writes its checksums.
    fn powershell(zip: &[u8]) -> Answer {
        send(format!(
            "\r\nAlgorithm : SHA256\r\nHash      : {}\r\nPath      : \
             C:\\a\\deno\\target\\release\\deno-x86_64-pc-windows-msvc.zip\r\n\r\n",
            sum(zip)
        ))
    }

    #[test]
    fn one_click_gets_everything_that_is_missing() {
        let ffmpeg = zip(&[
            ("ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe", b"ffmpeg"),
            ("ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe", b"ffprobe"),
        ]);
        let deno = zip(&[("deno.exe", b"deno")]);
        let list = format!("{}  ffmpeg-master-latest-win64-gpl.zip\n", sum(&ffmpeg));
        let server = Server::start(files(vec![
            (YTDLP, "SHA2-256SUMS", sums(PROGRAM)),
            (YTDLP, "yt-dlp.exe", send(PROGRAM)),
            (FFMPEG, "checksums.sha256", send(list)),
            (FFMPEG, "ffmpeg-master-latest-win64-gpl.zip", send(ffmpeg)),
            (
                DENO,
                "deno-x86_64-pc-windows-msvc.zip.sha256sum",
                powershell(&deno),
            ),
            (DENO, "deno-x86_64-pc-windows-msvc.zip", send(deno)),
        ]));
        let bench = Bench::new(server.origin());
        // As if this computer had none of them.
        bench.youtube.0.state().tools = Some(Default::default());
        let missing = bench.youtube.snapshot().installed.unwrap().missing;
        assert_eq!(missing.iter().map(|need| need.megabytes).sum::<u32>(), 276);
        // Nothing can be downloaded yet, and it says why.
        bench.get(&["aaaaaaaaaaa"], &[Format::Mp3]);
        let now = bench.until(|now| now.jobs.iter().any(over));
        assert_eq!(now.jobs[0].problem, Some(Problem::Setup));

        assert!(bench.youtube.set_up(false));
        let done = bench.youtube.snapshot();
        assert!(done.setup.is_none() && done.setup_problem.is_none());
        let all = ["deno.exe", "ffmpeg.exe", "ffprobe.exe", "yt-dlp.exe"];
        assert_eq!(bench.list("tools"), all);
    }

    #[test]
    fn an_update_that_did_not_finish_never_says_it_did() {
        // It promises more than it sends, and then stays quiet.
        let quiet = Server::start(files(vec![
            (YTDLP, "SHA2-256SUMS", sums(PROGRAM)),
            (YTDLP, "yt-dlp.exe", part(1000, PROGRAM.to_vec(), true)),
        ]));
        let bench = Bench::new(quiet.origin());
        thread::scope(|scope| {
            let update = scope.spawn(|| bench.youtube.set_up(true));
            bench.until(|now| now.setup.is_some_and(|progress| progress.of == 24));
            bench.youtube.stop_setup();
            assert!(!update.join().unwrap());
        });
        // The listener knows that they stopped it.
        let now = bench.youtube.snapshot();
        assert!(now.setup.is_none() && now.setup_problem.is_none());

        let empty = Server::start(files(vec![]));
        let bench = Bench::new(empty.origin());
        assert!(!bench.youtube.set_up(true));
        assert!(bench.youtube.snapshot().setup_problem.is_some());
    }
}

/// Needs yt-dlp, ffmpeg and ffprobe. Everything comes from this computer.
#[test]
#[ignore = "needs yt-dlp and ffmpeg"]
fn real_programs_make_files_that_play() {
    let dir = tempfile::tempdir().unwrap();
    let media = dir.path();
    let make = |args: &str, name: &str| {
        let mut command = Command::new("ffmpeg");
        command.args(["-v", "error"]).args(args.split(' '));
        assert!(command.arg(media.join(name)).status().unwrap().success());
        fs::read(media.join(name)).unwrap()
    };
    // Cut into pieces, the way YouTube sends them.
    let dash = "-movflags +dash+frag_keyframe+empty_moov+default_base_moof";
    let picture = |size: &str| format!("-f lavfi -i testsrc2=s={size}:r=30:d=6 -pix_fmt yuv420p");
    let aac = make(
        &format!("-f lavfi -i sine=440:d=6 -ac 2 -c:a aac -b:a 128k {dash}"),
        "a.m4a",
    );
    let opus = make(
        "-f lavfi -i sine=440:d=6 -ac 2 -c:a libopus -b:a 128k",
        "a.webm",
    );
    let hd = make(
        &format!("{} -c:v libx264 {dash}", picture("1280x720")),
        "hd.mp4",
    );
    let full = make(
        &format!("{} -c:v libx264 {dash}", picture("1920x1080")),
        "full.mp4",
    );
    let large = make(
        &format!(
            "{} -c:v libvpx-vp9 -deadline realtime -cpu-used 8",
            picture("2560x1440")
        ),
        "large.webm",
    );
    let mut cover = io::Cursor::new(Vec::new());
    image::RgbImage::from_pixel(1280, 720, image::Rgb([200, 90, 20]))
        .write_to(&mut cover, image::ImageFormat::Jpeg)
        .unwrap();
    let sizes = [&aac, &opus, &hd, &full, &large].map(Vec::len);
    let server = Server::start(HashMap::from([
        ("/a.m4a".into(), send(aac)),
        ("/a.webm".into(), send(opus)),
        ("/hd.mp4".into(), send(hd)),
        ("/full.mp4".into(), send(full)),
        ("/large.webm".into(), send(large)),
        ("/vi/aaaaaaaaaaa/hq720.jpg".into(), send(cover.into_inner())),
    ]));
    let address = &server.address;
    let sound = |id: &str, ext: &str, codec: &str, channels: u8, name: &str, size: usize| {
        serde_json::json!({
            "format_id": id, "ext": ext, "container": format!("{ext}_dash"), "vcodec": "none",
            "acodec": codec, "audio_channels": channels, "abr": 128, "protocol": "https",
            "url": format!("{address}/files/{name}"), "filesize": size,
        })
    };
    let sight = |id: &str, codec: &str, height: u32, range: &str, name: &str, size: usize| {
        serde_json::json!({
            "format_id": id, "ext": name.rsplit('.').next(), "vcodec": codec, "acodec": "none",
            "height": height, "width": height * 16 / 9, "fps": 30, "dynamic_range": range,
            "protocol": "https", "url": format!("{address}/files/{name}"), "filesize": size,
        })
    };
    let info = serde_json::json!({
        "id": "aaaaaaaaaaa", "title": "Bänd - Söng: 100% \"夜\" (Official Video)", "channel": "Bänd",
        "duration": 6, "extractor": "youtube", "extractor_key": "Youtube", "_type": "video",
        "webpage_url": "https://www.youtube.com/watch?v=aaaaaaaaaaa", "live_status": "not_live",
        "formats": [
            sound("251", "webm", "opus", 2, "a.webm", sizes[1]),
            sound("258", "m4a", "mp4a.40.2", 6, "surround", 999_999),
            sound("140", "m4a", "mp4a.40.2", 2, "a.m4a", sizes[0]),
            sight("136", "avc1.4D401F", 720, "SDR", "hd.mp4", sizes[2]),
            sight("137", "avc1.640028", 1080, "SDR", "full.mp4", sizes[3]),
            sight("248", "vp9", 1080, "SDR", "other", 999_999),
            sight("308", "vp9", 1440, "SDR", "large.webm", sizes[4]),
            sight("336", "vp9.2", 1440, "HDR10", "hdr", 999_999),
        ],
    });
    fs::write(media.join("aaaaaaaaaaa.info.json"), info.to_string()).unwrap();

    let mut origin = server.origin();
    origin.videos = Some(media.into());
    let bench = Bench::new(origin);
    bench.youtube.check();
    let formats = [
        Format::M4a,
        Format::Mp3,
        Format::Best,
        Format::P1080,
        Format::P720,
    ];
    bench.get(&["aaaaaaaaaaa", "bbbbbbbbbbb"], &formats);
    let mut seen = Vec::new();
    let done = bench.until(|now| {
        seen.extend(now.jobs.iter().map(|job| (job.id, job.stage, job.percent)));
        all_over(now)
    });
    println!("asked for {:?}", server.asked.lock().unwrap());
    // The second one isn't among the made-up videos, so it's never looked for.
    assert!(
        done.jobs[5..]
            .iter()
            .all(|job| job.problem == Some(Problem::Removed))
    );
    let look = |id: u32| {
        let path = bench.youtube.file(id).unwrap();
        let mut command = Command::new("ffprobe");
        command.args(["-v", "error", "-show_entries"]);
        command.args([
            "stream=codec_name,height,channels:format=duration",
            "-of",
            "csv=p=0",
        ]);
        let answer = command.arg(&path).output().unwrap();
        let answer = String::from_utf8(answer.stdout).unwrap();
        println!("{}\n{answer}", path.display());
        (path, answer.replace("\r\n", " "))
    };
    for (job, expected) in done.jobs.iter().zip([
        &["aac,2"][..],
        &["mp3,2"],
        &["vp9,1440", "aac,2"],
        &["h264,1080", "aac,2"],
        &["h264,720", "aac,2"],
    ]) {
        assert_eq!(job.stage, Stage::Done, "{job:?}");
        let (path, answer) = look(job.id);
        assert!(
            expected.iter().all(|part| answer.contains(part)),
            "{answer}"
        );
        assert!(answer.contains("6.0"), "{answer}");
        if job.format.video() {
            continue;
        }
        assert!(path.to_str().unwrap().contains("Bänd - Söng_ 100% _夜_"));
        let audio = Probe::open(&path).unwrap().read().unwrap();
        assert_eq!(audio.properties().duration().as_secs(), 6);
        let tag = audio.primary_tag().unwrap();
        assert_eq!(tag.title().as_deref(), Some("Söng: 100% \"夜\""));
        assert_eq!(tag.artist().as_deref(), Some("Bänd"));
        let cover = image::load_from_memory(tag.pictures()[0].data()).unwrap();
        assert_eq!((cover.width(), cover.height()), (720, 720));
    }
    assert!(
        seen.iter()
            .any(|(_, stage, percent)| *stage == Stage::Downloading && *percent > 0)
    );
    assert!(bench.list("cache").is_empty());
}

/// Asks YouTube for a few names and one picture, but downloads no video.
#[test]
#[ignore = "uses the internet"]
fn youtube_still_answers() {
    let bench = Bench::new(Origin::default());
    let now = bench.youtube.check();
    println!("{:?}", now.installed);
    for text in ["big buck bunny", "https://youtu.be/aqz-KE-bpKQ?list=PL1"] {
        let found = bench.youtube.find(text).unwrap();
        println!("{text}: {:#?}", &found.videos[..found.videos.len().min(3)]);
        assert!(!found.videos.is_empty());
    }
    assert_eq!(
        bench
            .youtube
            .find("https://youtu.be/aaaaaaaaaaa")
            .unwrap_err(),
        Problem::Removed
    );
    let small = bench.youtube.picture("aqz-KE-bpKQ").unwrap();
    let cover = bench
        .youtube
        .0
        .cover("aqz-KE-bpKQ", &Leash::default())
        .unwrap();
    let cover = image::load_from_memory(&cover).unwrap();
    println!(
        "small {} bytes, cover {}×{}",
        small.len(),
        cover.width(),
        cover.height()
    );
}

//! Search and downloads from YouTube through yt-dlp, a program of its own.
//! Nothing here uses the internet by itself: every call follows a search, a
//! link, a download or a click on the setup button. Whatever yt-dlp prints was
//! written by strangers, so it is only ever read as text.
mod leash;
mod look;
mod setup;
mod song;
#[cfg(test)]
mod tests;
mod tools;

use super::{downloads, web};
use leash::Leash;
pub use look::{Found, Video};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use song::Song;
use specta::Type;
use std::{
    fs,
    io::{self, ErrorKind},
    panic::{AssertUnwindSafe, catch_unwind},
    path::PathBuf,
    process::Command,
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        mpsc::{self, SyncSender},
    },
    thread,
    time::Duration,
};
use tools::{Part, Tools};

const AT_ONCE: usize = 2;
const GITHUB: &str = "https://github.com";
const PICTURES: &str = "https://i.ytimg.com";
const MOST_PICTURE: u64 = 8 * 1024 * 1024;
/// How often the page hears about progress.
const PAUSE: Duration = Duration::from_millis(200);

/// AAC in stereo, which Soulgem plays as it is. The others need converting.
const AUDIO: &str = "ba[acodec=mp4a.40.2][audio_channels<=?2]";
const STILL_ON_AIR: &str = "!is_live & live_status!=?is_upcoming & live_status!=?post_live";
const FIELDS: &str = "title,channel,track,artist,artists,album,release_year,release_date,\
    filesize,filesize_approx";

/// A setting for tests, which finished builds don't have.
fn door(name: &str) -> Option<String> {
    #[cfg(debug_assertions)]
    return std::env::var(name).ok().filter(|value| !value.is_empty());
    #[cfg(not(debug_assertions))]
    {
        let _ = name;
        None
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
#[serde(rename = "YouTubeProblem")]
pub enum Problem {
    /// yt-dlp or something it needs isn't there.
    Setup,
    Private,
    Removed,
    Age,
    Members,
    Paid,
    Live,
    Region,
    /// YouTube wants fewer requests, or proof of a person.
    Busy,
    Offline,
    /// Usually an old yt-dlp.
    Changed,
    Disk,
    Folder,
    /// A checksum or an archive was wrong.
    Damaged,
    Slow,
    Failed,
}

impl From<io::Error> for Problem {
    fn from(error: io::Error) -> Self {
        tracing::warn!(%error, "YouTube download");
        match error.kind() {
            ErrorKind::StorageFull | ErrorKind::QuotaExceeded => Self::Disk,
            ErrorKind::TimedOut => Self::Slow,
            _ => Self::Failed,
        }
    }
}

impl From<web::Trouble> for Problem {
    fn from(trouble: web::Trouble) -> Self {
        use web::Trouble::*;
        match trouble {
            Offline => Self::Offline,
            Missing => Self::Removed,
            Damaged => Self::Damaged,
            Stopped | Refused => Self::Failed,
            Disk(error) => error.into(),
        }
    }
}

impl Problem {
    /// What yt-dlp's complaints come down to. The first match counts, so the
    /// ones that say more come first.
    fn read(complaints: &str) -> Self {
        const SIGNS: [(Problem, &[&str]); 13] = [
            (
                Problem::Disk,
                &["no space left", "not enough space", "errno 28"],
            ),
            (
                Problem::Offline,
                &[
                    "getaddrinfo",
                    "failed to establish",
                    "unable to connect",
                    "failed to resolve",
                    "connection aborted",
                    "connection reset",
                    "network is unreachable",
                    "timed out",
                    "winerror 100",
                    "ssl:",
                ],
            ),
            (
                Problem::Members,
                &["members-only", "members only", "join this channel"],
            ),
            (
                Problem::Region,
                &[
                    "in your country",
                    "your location",
                    "geo restriction",
                    "geo-restricted",
                ],
            ),
            (
                Problem::Age,
                &[
                    "confirm your age",
                    "age-restricted",
                    "inappropriate for some",
                ],
            ),
            (
                Problem::Paid,
                &["requires payment", "purchase", "rent this", "music premium"],
            ),
            (
                Problem::Live,
                &[
                    "live event will begin",
                    "premieres in",
                    "premiere will begin",
                    "is offline",
                ],
            ),
            (
                Problem::Busy,
                &[
                    "not a bot",
                    "captcha",
                    "http error 429",
                    "too many requests",
                    "try again later",
                ],
            ),
            (
                Problem::Private,
                &[
                    "private video",
                    "video is private",
                    "playlist is private",
                    "sign in",
                ],
            ),
            (
                Problem::Changed,
                &[
                    "requested format is not available",
                    "only images are available",
                    "http error 403",
                    "unable to extract",
                    "failed to extract",
                    "failed to parse",
                    "challenge solving failed",
                    "nsig",
                ],
            ),
            (
                Problem::Removed,
                &[
                    "unavailable",
                    "not available",
                    "been removed",
                    "no longer available",
                    "been terminated",
                    "does not exist",
                    "http error 404",
                ],
            ),
            (
                Problem::Failed,
                &["postprocessing", "ffmpeg", "conversion failed"],
            ),
            (
                Problem::Changed,
                &["please report this issue", "confirm you are on the latest"],
            ),
        ];
        // The warnings before it also name things that didn't matter in the end.
        let error = complaints.find("ERROR:").map_or("", |at| &complaints[at..]);
        let text = error.to_lowercase();
        tracing::warn!(complaints = %complaints.trim(), "yt-dlp failed");
        SIGNS
            .iter()
            .find(|(_, signs)| signs.iter().any(|sign| text.contains(sign)))
            .map_or(Self::Failed, |(problem, _)| *problem)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Type)]
#[serde(rename = "YouTubeFormat")]
pub enum Format {
    M4a,
    Mp3,
    Best,
    P1080,
    P720,
}

impl Format {
    fn video(self) -> bool {
        matches!(self, Self::Best | Self::P1080 | Self::P720)
    }

    fn extension(self) -> &'static str {
        match self {
            Self::M4a => "m4a",
            Self::Mp3 => "mp3",
            _ => "mp4",
        }
    }

    fn choose(self, command: &mut Command) {
        let audio = format!("{AUDIO}/ba");
        match self {
            Self::M4a => command.args(["-f", &audio, "-x", "--audio-format", "m4a"]),
            Self::Mp3 => command
                .args(["-f", "ba[audio_channels<=?2]/ba", "-x"])
                .args(["--audio-format", "mp3", "--audio-quality", "0"]),
            video => {
                // H.264 plays everywhere. Above 1080p YouTube only has newer kinds.
                let size = match video {
                    Self::P720 => "res:720",
                    Self::P1080 => "res:1080",
                    _ => "res",
                };
                command
                    .args(["-f", &format!("bv+{AUDIO}/bv+ba/b")])
                    .args(["-S", &format!("{size},vcodec:h264,hdr:SDR,acodec:aac")])
                    .args(["--merge-output-format", "mp4", "--remux-video", "mp4"])
            }
        };
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
#[serde(rename = "YouTubeStage")]
pub enum Stage {
    Waiting,
    Preparing,
    Downloading,
    Finishing,
    Done,
    Failed,
}

#[derive(Clone, Debug, Serialize, Type)]
#[serde(rename = "YouTubeJob")]
pub struct Job {
    pub id: u32,
    pub video: String,
    pub title: String,
    pub by: String,
    pub format: Format,
    pub stage: Stage,
    pub percent: u8,
    /// Bytes per second.
    pub speed: Option<u32>,
    pub seconds_left: Option<u32>,
    pub problem: Option<Problem>,
}

/// What yt-dlp says while it works, one line each.
enum Word<'a> {
    About(&'a str),
    Progress(&'a str),
    Finishing,
}

impl<'a> Word<'a> {
    fn read(line: &'a str) -> Option<Self> {
        Some(match line.split_at_checked(3)? {
            ("SGI", about) => Self::About(about),
            ("SGP", progress) => Self::Progress(progress),
            ("SGF", _) => Self::Finishing,
            _ => return None,
        })
    }
}

/// Adds up the files of one download: a video comes in two.
#[derive(Default)]
struct Tally {
    /// Bytes in all, if yt-dlp knew that beforehand.
    total: f64,
    before: f64,
}

impl Tally {
    fn add(&mut self, job: &mut Job, progress: &Value) {
        let number = |key: &str| progress[key].as_f64().filter(|n| *n > 0.);
        let done = number("downloaded_bytes").unwrap_or(0.);
        let size = number("total_bytes").or(number("total_bytes_estimate"));
        let total = self.total.max(self.before + size.unwrap_or(0.)).max(1.);
        let sum = self.before + done;
        job.stage = Stage::Downloading;
        // It never runs backwards, and 100 is for when it's really done.
        job.percent = job.percent.max((sum / total * 99.) as u8);
        job.speed = number("speed").map(|n| n as u32);
        job.seconds_left = number("speed").map(|speed| ((total - sum) / speed).ceil() as u32);
        if progress["status"] == "finished" {
            self.before += size.unwrap_or(done);
        }
    }
}

struct Entry {
    job: Job,
    track: Option<u32>,
    leash: Arc<Leash>,
    /// Where the finished file went.
    file: Option<PathBuf>,
}

#[derive(Clone, Copy, Debug, Serialize, Type)]
#[serde(rename = "YouTubeNeed")]
pub struct Need {
    pub part: Part,
    pub megabytes: u32,
}

#[derive(Clone, Debug, Serialize, Type)]
#[serde(rename = "YouTubeInstalled")]
pub struct Installed {
    /// yt-dlp's version, which is the day it was made.
    pub version: Option<String>,
    /// Soulgem installed this yt-dlp, so it may also replace it.
    pub own: bool,
    pub missing: Vec<Need>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
#[serde(rename = "YouTubeSetup")]
pub struct Progress {
    pub part: Part,
    pub unpacking: bool,
    pub megabytes: u32,
    pub of: u32,
}

/// Everything the page shows.
#[derive(Clone, Debug, Serialize, Type)]
#[serde(rename = "YouTubeState")]
pub struct Snapshot {
    /// Missing until somebody opened the page.
    pub installed: Option<Installed>,
    /// Soulgem can get what is missing.
    pub automatic: bool,
    pub setup: Option<Progress>,
    pub setup_problem: Option<Problem>,
    pub jobs: Vec<Job>,
}

/// What downloads need from the rest of Soulgem.
pub trait Host: Send + Sync + 'static {
    fn changed(&self, now: &Snapshot);
    fn folder(&self, video: bool) -> Option<PathBuf>;
    /// A song is in its folder.
    fn landed(&self);
}

#[derive(Default)]
struct State {
    tools: Option<Arc<Tools>>,
    setup: Option<(Arc<Leash>, Progress)>,
    setup_problem: Option<Problem>,
    look: Arc<Leash>,
    entries: Vec<Entry>,
    last: u32,
    running: usize,
}

/// Where everything comes from. Only tests ever change it.
struct Origin {
    github: String,
    pictures: String,
    /// Made-up videos to download instead of real ones.
    #[cfg(any(test, debug_assertions))]
    videos: Option<PathBuf>,
}

impl Default for Origin {
    fn default() -> Self {
        Self {
            github: door("SOULGEM_GITHUB").unwrap_or_else(|| GITHUB.into()),
            pictures: door("SOULGEM_PICTURES").unwrap_or_else(|| PICTURES.into()),
            #[cfg(any(test, debug_assertions))]
            videos: door("SOULGEM_VIDEOS_FROM").map(PathBuf::from),
        }
    }
}

struct Inner {
    host: Box<dyn Host>,
    /// Unfinished files.
    cache: PathBuf,
    /// Programs that Soulgem installed for itself.
    home: PathBuf,
    origin: Origin,
    state: Mutex<State>,
    news: SyncSender<()>,
}

#[derive(Clone)]
pub struct YouTube(Arc<Inner>);

impl YouTube {
    pub fn start(host: Box<dyn Host>, cache: PathBuf, home: PathBuf) -> io::Result<Self> {
        Self::with(host, cache, home, Origin::default())
    }

    fn with(
        host: Box<dyn Host>,
        cache: PathBuf,
        home: PathBuf,
        origin: Origin,
    ) -> io::Result<Self> {
        // Whatever is left there belongs to a run that ended early.
        if let Err(error) = fs::remove_dir_all(&cache)
            && error.kind() != ErrorKind::NotFound
        {
            tracing::warn!(%error, "Can't clear unfinished YouTube downloads");
        }
        setup::tidy(&home);
        let (news, wait) = mpsc::sync_channel(1);
        let inner = Arc::new(Inner {
            host,
            cache,
            home,
            origin,
            state: Default::default(),
            news,
        });
        let weak = Arc::downgrade(&inner);
        thread::Builder::new()
            .name("youtube-news".into())
            .spawn(move || {
                while wait.recv().is_ok() {
                    let Some(inner) = weak.upgrade() else { return };
                    inner.host.changed(&inner.snapshot());
                    drop(inner);
                    // Changes until then go out together.
                    thread::sleep(PAUSE);
                }
            })?;
        Ok(Self(inner))
    }

    pub fn snapshot(&self) -> Snapshot {
        self.0.snapshot()
    }

    /// Look again at what is installed.
    pub fn check(&self) -> Snapshot {
        self.0.check();
        self.0.snapshot()
    }

    /// Get what is missing, or the newest yt-dlp for Soulgem itself. Takes as
    /// long as that takes, and tells whether everything is there now.
    pub fn set_up(&self, update: bool) -> bool {
        self.0.set_up(update)
    }

    pub fn stop_setup(&self) {
        let setup = self.0.state().setup.take();
        if let Some((leash, _)) = setup {
            leash.cut();
        }
        self.0.tell();
    }

    /// A new search ends the one before it.
    pub fn find(&self, text: &str) -> Result<Found, Problem> {
        let leash = Arc::new(Leash::default());
        let before = std::mem::replace(&mut self.0.state().look, leash.clone());
        before.cut();
        let tools = self.0.tools();
        look::find(&tools, text, &leash)
    }

    /// The small picture of a video.
    pub fn picture(&self, id: &str) -> Result<Vec<u8>, Problem> {
        if !look::valid(id) {
            return Err(Problem::Removed);
        }
        self.0.picture(id, "mqdefault", &Leash::default())
    }

    pub fn download(&self, videos: Vec<Video>, formats: &[Format]) {
        let mut state = self.0.state();
        for video in videos.into_iter().filter(|video| look::valid(&video.id)) {
            for &format in formats {
                let busy = state.entries.iter().any(|entry| {
                    entry.job.video == video.id
                        && entry.job.format == format
                        && !matches!(entry.job.stage, Stage::Done | Stage::Failed)
                });
                if busy {
                    continue;
                }
                state.last += 1;
                let job = Job {
                    id: state.last,
                    video: video.id.clone(),
                    title: video.title.clone(),
                    by: video.by.clone(),
                    format,
                    stage: Stage::Waiting,
                    percent: 0,
                    speed: None,
                    seconds_left: None,
                    problem: None,
                };
                state.entries.push(Entry {
                    job,
                    track: video.track,
                    leash: Default::default(),
                    file: None,
                });
            }
        }
        drop(state);
        self.0.next();
    }

    pub fn retry(&self, id: u32) {
        self.0.change(id, |entry| {
            if entry.job.stage == Stage::Failed {
                entry.leash = Default::default();
                entry.job.stage = Stage::Waiting;
                entry.job.percent = 0;
                entry.job.problem = None;
            }
        });
        self.0.next();
    }

    /// Stop a download, or take a finished one off the list.
    pub fn remove(&self, id: u32) {
        self.0.remove(|job| job.id == id);
    }

    pub fn clear(&self) {
        self.0
            .remove(|job| matches!(job.stage, Stage::Done | Stage::Failed));
    }

    pub fn stop_all(&self) {
        self.0
            .remove(|job| !matches!(job.stage, Stage::Done | Stage::Failed));
    }

    /// Where a finished download went, if it's still there.
    pub fn file(&self, id: u32) -> Option<PathBuf> {
        let state = self.0.state();
        let entry = state.entries.iter().find(|entry| entry.job.id == id)?;
        entry.file.clone().filter(|path| path.is_file())
    }
}

impl Inner {
    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Tell the page. A message that is already on its way will do.
    fn tell(&self) {
        let _ = self.news.try_send(());
    }

    fn snapshot(&self) -> Snapshot {
        let state = self.state();
        Snapshot {
            installed: state.tools.as_ref().map(|tools| Installed {
                version: tools.version().map(str::to_owned),
                own: tools.own(),
                missing: tools
                    .missing()
                    .into_iter()
                    .map(|part| Need {
                        part,
                        megabytes: setup::megabytes(part),
                    })
                    .collect(),
            }),
            automatic: setup::AUTOMATIC,
            setup: state.setup.as_ref().map(|(_, progress)| *progress),
            setup_problem: state.setup_problem,
            jobs: state.entries.iter().map(|e| e.job.clone()).collect(),
        }
    }

    fn check(&self) -> Arc<Tools> {
        let tools = Arc::new(Tools::find(&self.home));
        self.state().tools = Some(tools.clone());
        self.tell();
        tools
    }

    fn tools(&self) -> Arc<Tools> {
        let known = self.state().tools.clone();
        known.unwrap_or_else(|| self.check())
    }

    fn set_up(&self, update: bool) -> bool {
        let parts = if update {
            vec![Part::YtDlp]
        } else {
            self.tools().missing()
        };
        let sizes = parts.iter().map(|part| setup::megabytes(*part)).sum();
        let Some(&part) = parts.first().filter(|_| setup::AUTOMATIC) else {
            return false;
        };
        let leash = Arc::new(Leash::default());
        {
            let mut state = self.state();
            if state.setup.is_some() {
                return false;
            }
            state.setup_problem = None;
            let progress = Progress {
                part,
                unpacking: false,
                megabytes: 0,
                of: sizes,
            };
            state.setup = Some((leash.clone(), progress));
        }
        self.tell();
        let result = self.install(&parts, sizes, &leash);
        if leash.is_cut() {
            return false;
        }
        let ready = result.is_ok();
        if ready {
            // The page goes from the last step straight to a ready search.
            self.check();
        }
        let mut state = self.state();
        state.setup = None;
        state.setup_problem = result.err();
        drop(state);
        self.tell();
        ready
    }

    fn install(&self, parts: &[Part], of: u32, leash: &Arc<Leash>) -> Result<(), Problem> {
        let mut before = 0;
        for &part in parts {
            let size = setup::megabytes(part);
            setup::install(&self.origin.github, &self.home, part, leash, |step| {
                let progress = Progress {
                    part,
                    unpacking: step == setup::Step::Unpacking,
                    megabytes: before
                        + match step {
                            setup::Step::Downloading { done, total } => {
                                // Out of the size that was promised.
                                let share = done as f64 / total.max(done).max(1) as f64;
                                (share * f64::from(size)) as u32
                            }
                            setup::Step::Unpacking => size,
                        },
                    of,
                };
                let mut state = self.state();
                if let Some((current, shown)) = &mut state.setup
                    && Arc::ptr_eq(current, leash)
                    && *shown != progress
                {
                    *shown = progress;
                    drop(state);
                    self.tell();
                }
            })?;
            before += size;
        }
        Ok(())
    }

    fn change(&self, id: u32, change: impl FnOnce(&mut Entry)) {
        let mut state = self.state();
        if let Some(entry) = state.entries.iter_mut().find(|e| e.job.id == id) {
            change(entry);
        }
        drop(state);
        self.tell();
    }

    fn remove(&self, which: impl Fn(&Job) -> bool) {
        let mut state = self.state();
        let gone: Vec<_> = state.entries.extract_if(.., |e| which(&e.job)).collect();
        drop(state);
        for entry in gone {
            entry.leash.cut();
        }
        self.tell();
    }

    /// Start whatever may start now.
    fn next(self: &Arc<Self>) {
        let mut state = self.state();
        while state.running < AT_ONCE
            && let Some(entry) = state
                .entries
                .iter_mut()
                .find(|entry| entry.job.stage == Stage::Waiting)
        {
            entry.job.stage = Stage::Preparing;
            let (job, track, leash) = (entry.job.clone(), entry.track, entry.leash.clone());
            state.running += 1;
            let inner = self.clone();
            thread::spawn(move || {
                let work = AssertUnwindSafe(|| inner.run(&job, track, &leash));
                let result = catch_unwind(work).unwrap_or(Err(Problem::Failed));
                inner.change(job.id, |entry| {
                    // Stopped and started again in the meantime.
                    if !Arc::ptr_eq(&entry.leash, &leash) {
                        return;
                    }
                    entry.job.speed = None;
                    entry.job.seconds_left = None;
                    match result {
                        Ok(file) => {
                            entry.job.stage = Stage::Done;
                            entry.job.percent = 100;
                            entry.file = Some(file);
                        }
                        Err(problem) => {
                            entry.job.stage = Stage::Failed;
                            entry.job.problem = Some(problem);
                        }
                    }
                });
                inner.state().running -= 1;
                inner.next();
            });
        }
        drop(state);
        self.tell();
    }

    fn run(&self, job: &Job, track: Option<u32>, leash: &Leash) -> Result<PathBuf, Problem> {
        let tools = self.tools();
        if !tools.missing().is_empty() {
            return Err(Problem::Setup);
        }
        let mut command = tools.command().ok_or(Problem::Setup)?;
        fs::create_dir_all(&self.cache)?;
        // Deleted at the end, whatever happens.
        let stage = tempfile::tempdir_in(&self.cache)?;
        job.format.choose(&mut command);
        command
            .args(["--quiet", "--newline", "--progress", "--no-mtime"])
            .args(["--progress-delta", "0.2", "--match-filters", STILL_ON_AIR])
            .arg("--print")
            .arg(format!("before_dl:SGI%(.{{{FIELDS}}})j"))
            .args([
                "--progress-template",
                "download:SGP%(progress.{status,downloaded_bytes,total_bytes,total_bytes_estimate,speed})j",
                "--progress-template",
                "postprocess:SGF",
            ])
            .arg("--paths")
            .arg(stage.path())
            // Its name comes later, so that nobody else has a say in where it goes.
            .args(["--output", "file.%(ext)s"]);
        self.aim(&mut command, &job.video)?;

        let mut about = Value::Null;
        let mut tally = Tally::default();
        let (status, complaints) = leash
            .run(&mut command, |line| match Word::read(line) {
                Some(Word::About(text)) => {
                    about = serde_json::from_str(text).unwrap_or_default();
                    tally.total = ["filesize", "filesize_approx"]
                        .iter()
                        .find_map(|key| about[key].as_f64())
                        .unwrap_or(0.);
                }
                Some(Word::Progress(text)) => {
                    if let Ok(progress) = serde_json::from_str(text) {
                        self.change(job.id, |entry| tally.add(&mut entry.job, &progress));
                    }
                }
                Some(Word::Finishing) => self.finishing(job.id),
                None => {}
            })
            .map_err(|error| match error.kind() {
                ErrorKind::NotFound => {
                    // Uninstalled since the last look.
                    self.state().tools = None;
                    Problem::Setup
                }
                _ => error.into(),
            })?;
        if !status.success() {
            return Err(Problem::read(&complaints));
        }
        let file = stage
            .path()
            .join(format!("file.{}", job.format.extension()));
        if !file.is_file() {
            // Only the filter ends well without a file.
            return Err(if about.is_null() {
                Problem::Live
            } else {
                tracing::warn!(%complaints, "yt-dlp left no file");
                Problem::Failed
            });
        }
        self.finishing(job.id);
        if about["title"].as_str().is_none_or(str::is_empty) {
            about["title"] = job.title.clone().into();
        }
        let song = Song::read(&about, track);
        if !job.format.video()
            && let Err(error) = song.dress(&file, self.cover(&job.video, leash))
        {
            tracing::warn!(%error, "This song goes without tags");
        }
        let folder = self
            .host
            .folder(job.format.video())
            .ok_or(Problem::Folder)?;
        if leash.is_cut() {
            return Err(Problem::Failed);
        }
        let name = if job.format.video() {
            // Videos keep the title they have on YouTube.
            format!("{}.mp4", about["title"].as_str().unwrap_or_default())
        } else {
            song.file_name(job.format.extension())
        };
        let path =
            downloads::settle(&file, &folder, &name).map_err(|error| {
                match Problem::from(error) {
                    Problem::Disk => Problem::Disk,
                    _ => Problem::Folder,
                }
            })?;
        if !job.format.video() {
            self.host.landed();
        }
        Ok(path)
    }

    fn finishing(&self, id: u32) {
        self.change(id, |entry| {
            entry.job.stage = Stage::Finishing;
            entry.job.speed = None;
            entry.job.seconds_left = None;
        });
    }

    fn aim(&self, command: &mut Command, id: &str) -> Result<(), Problem> {
        #[cfg(any(test, debug_assertions))]
        if let Some(videos) = &self.origin.videos {
            // With made-up videos around, the real ones are off limits.
            let info = videos.join(format!("{id}.info.json"));
            if !info.is_file() {
                return Err(Problem::Removed);
            }
            command.arg("--load-info-json").arg(info);
            return Ok(());
        }
        command.arg("--").arg(look::address(id));
        Ok(())
    }

    fn picture(&self, id: &str, size: &str, leash: &Leash) -> Result<Vec<u8>, Problem> {
        let address = format!("{}/vi/{id}/{size}.jpg", self.origin.pictures);
        Ok(web::read(&address, MOST_PICTURE, &|| leash.is_cut())?)
    }

    /// The largest picture there is. Old videos only have small ones.
    fn cover(&self, id: &str, leash: &Leash) -> Option<Vec<u8>> {
        for size in ["maxresdefault", "hq720", "sddefault", "hqdefault"] {
            match self.picture(id, size, leash) {
                Ok(bytes) => return song::square(&bytes),
                Err(Problem::Removed) => {}
                Err(_) => return None,
            }
        }
        None
    }
}

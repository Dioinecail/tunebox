//! Keeps Soulgem itself up to date. It asks GitHub for the newest release, fetches
//! the file that fits this copy, and puts it in place once the listener agrees or
//! closes Soulgem. Nothing is started unless its checksum is right.
mod place;
#[cfg(test)]
mod tests;

use super::{
    settings::Settings,
    web::{self, Trouble},
};
pub use place::{Kind, launch};
use serde::{Deserialize, Serialize};
use specta::Type;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard,
        atomic::{AtomicBool, Ordering::Relaxed},
    },
    thread,
    time::{Duration, SystemTime},
};

pub const LATEST: &str = "https://api.github.com/repos/Dioinecail/tunebox/releases/latest";
/// For people. It leads to the same release.
pub const PAGE: &str = "https://github.com/Dioinecail/tunebox/releases/latest";
const MOST_ANSWER: u64 = 1024 * 1024;
/// Many times what a release needs today.
const MOST_FILE: u64 = 500 * 1024 * 1024;
/// Starting up has better things to do at first.
const PAUSE: Duration = Duration::from_secs(8);
/// For those who never close Soulgem.
const DAY: Duration = Duration::from_secs(24 * 60 * 60);

const WAY: &str = "update_way";
const SEEN: &str = "update_seen";
const READY: &str = "update_ready";
const TRIED: &str = "update_tried";

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize, Type)]
pub enum UpdateWay {
    /// Look, and ask before anything is downloaded.
    Ask,
    /// Look and download, and ask before starting again.
    Auto,
    /// Only look when the listener wants to know.
    Off,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub enum UpdateStage {
    Nothing,
    Found,
    Fetching,
    Ready,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub enum UpdateProblem {
    Offline,
    Damaged,
    Disk,
    /// It was started, but this is still the old version.
    Install,
}

/// A newer version, as the page shows it.
#[derive(Clone, Debug, PartialEq, Serialize, Type)]
pub struct NextVersion {
    pub version: String,
    /// The release notes, as Markdown.
    pub notes: String,
    pub megabytes: u32,
    /// False if the listener has to get it from the web page.
    pub installs: bool,
}

#[derive(Clone, Debug, Serialize, Type)]
pub struct UpdateState {
    pub version: String,
    pub way: UpdateWay,
    pub stage: UpdateStage,
    pub looking: bool,
    pub next: Option<NextVersion>,
    /// How much of it is here, while it is being fetched.
    pub percent: u8,
    pub problem: Option<UpdateProblem>,
    /// When GitHub last answered, in seconds since 1970.
    pub looked: Option<u32>,
}

/// What is worth knowing about a release. A finished download is remembered with
/// it, so that the next start doesn't fetch it again.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Offer {
    version: String,
    notes: String,
    size: u64,
    /// Missing if this copy can't be replaced from here.
    source: Option<Source>,
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
struct Source {
    file: String,
    address: String,
    sha256: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    #[serde(default)]
    body: Option<String>,
    #[serde(default)]
    draft: bool,
    #[serde(default)]
    prerelease: bool,
    #[serde(default)]
    assets: Vec<Asset>,
}
#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
    browser_download_url: String,
}

/// Starts a program with these arguments, without waiting for it.
type Launch = dyn Fn(&Path, &[&str]) -> std::io::Result<()> + Send + Sync;

pub struct Setup {
    pub settings: Settings,
    /// Where downloads wait. Nothing else may be in this folder.
    pub home: PathBuf,
    /// Who to ask for the newest release.
    pub source: String,
    /// The version that is running.
    pub version: String,
    pub kind: Kind,
    pub exe: PathBuf,
    /// Starts an installer.
    pub launch: Box<Launch>,
    pub tell: Box<dyn Fn() + Send + Sync>,
}

struct Now {
    stage: UpdateStage,
    offer: Option<Offer>,
    looking: bool,
    percent: u8,
    problem: Option<UpdateProblem>,
    looked: Option<u32>,
    came_from: Option<String>,
    /// Stops the download that is running.
    stop: Arc<AtomicBool>,
    /// The new version is taking over, so nothing may change any more.
    leaving: bool,
}

struct Inner {
    setup: Setup,
    now: Mutex<Now>,
}

#[derive(Clone)]
pub struct Updates(Arc<Inner>);

/// Finished versions only: three numbers, with or without a "v".
fn number(version: &str) -> Option<[u32; 3]> {
    let mut parts = version.strip_prefix('v').unwrap_or(version).split('.');
    let mut next = || parts.next()?.parse().ok();
    let all = [next()?, next()?, next()?];
    parts.next().is_none().then_some(all)
}

impl From<Trouble> for UpdateProblem {
    fn from(trouble: Trouble) -> Self {
        match trouble {
            Trouble::Damaged | Trouble::Refused => Self::Damaged,
            Trouble::Disk(error) => {
                tracing::warn!(%error, "Can't save the update");
                Self::Disk
            }
            Trouble::Offline | Trouble::Missing | Trouble::Stopped => Self::Offline,
        }
    }
}

impl Updates {
    pub fn new(setup: Setup) -> Self {
        Self(Arc::new(Inner {
            setup,
            now: Mutex::new(Now {
                stage: UpdateStage::Nothing,
                offer: None,
                looking: false,
                percent: 0,
                problem: None,
                looked: None,
                came_from: None,
                stop: Arc::default(),
                leaving: false,
            }),
        }))
    }

    /// Pick up where the last run ended, and then look now and once a day.
    pub fn begin(&self) {
        // The page asks for this as soon as it is there.
        self.compare();
        let this = self.clone();
        let _ = thread::Builder::new()
            .name("updates".into())
            .spawn(move || {
                this.recover();
                thread::sleep(PAUSE);
                place::tidy(&this.0.setup.exe);
                loop {
                    if this.way() != UpdateWay::Off {
                        this.look(false);
                    }
                    thread::sleep(DAY);
                }
            });
    }

    fn now(&self) -> MutexGuard<'_, Now> {
        self.0.now.lock().unwrap_or_else(|e| e.into_inner())
    }
    fn tell(&self) {
        (self.0.setup.tell)();
    }
    fn setting(&self, key: &str) -> Option<String> {
        self.0.setup.settings.get(key).ok().flatten()
    }
    fn save(&self, key: &str, value: Option<&str>) -> bool {
        let saved = self.0.setup.settings.set(key, value);
        saved
            .inspect_err(|e| tracing::warn!(%e, key, "Can't save this setting"))
            .is_ok()
    }

    pub fn way(&self) -> UpdateWay {
        match self.setting(WAY).as_deref() {
            Some("auto") => UpdateWay::Auto,
            Some("off") => UpdateWay::Off,
            _ => UpdateWay::Ask,
        }
    }

    pub fn set_way(&self, way: UpdateWay) -> bool {
        let saved = self.save(
            WAY,
            Some(match way {
                UpdateWay::Ask => "ask",
                UpdateWay::Auto => "auto",
                UpdateWay::Off => "off",
            }),
        );
        self.tell();
        // Whoever turns this on has agreed to what is waiting.
        if saved && way == UpdateWay::Auto {
            self.fetch();
        }
        saved
    }

    pub fn state(&self) -> UpdateState {
        let way = self.way();
        let now = self.now();
        UpdateState {
            version: self.0.setup.version.clone(),
            way,
            stage: now.stage,
            looking: now.looking,
            next: now.offer.as_ref().map(|offer| NextVersion {
                version: offer.version.clone(),
                notes: offer.notes.clone(),
                megabytes: (offer.size.div_ceil(1_000_000)).try_into().unwrap_or(0),
                installs: offer.source.is_some(),
            }),
            percent: now.percent,
            problem: now.problem,
            looked: now.looked,
        }
    }

    /// The version before this one, the first time anybody asks after an update.
    pub fn arrived(&self) -> Option<String> {
        self.now().came_from.take()
    }

    /// Notice when this version runs for the first time after an older one.
    fn compare(&self) {
        let version = &self.0.setup.version;
        let seen = self.setting(SEEN);
        if seen.as_ref() != Some(version) {
            self.save(SEEN, Some(version));
            self.now().came_from = seen.filter(|old| number(old) < number(version));
        }
    }

    /// Keep a download that is still good, and remove everything else.
    fn recover(&self) {
        let setup = &self.0.setup;
        let running = number(&setup.version);
        let waiting = self
            .setting(READY)
            .and_then(|text| serde_json::from_str::<Offer>(&text).ok())
            .filter(|offer| number(&offer.version) > running && self.intact(offer));
        if waiting.is_none() {
            self.save(READY, None);
        }
        let keep = waiting
            .as_ref()
            .and_then(|offer| Some(offer.source.as_ref()?.file.clone()));
        for item in fs::read_dir(&setup.home).into_iter().flatten().flatten() {
            if Some(item.file_name().to_string_lossy().as_ref()) != keep.as_deref() {
                let _ = fs::remove_file(item.path());
            }
        }
        if let Some(offer) = waiting {
            let tried = self.setting(TRIED).as_ref() == Some(&offer.version);
            let mut now = self.now();
            now.problem = tried.then_some(UpdateProblem::Install);
            now.stage = UpdateStage::Ready;
            now.offer = Some(offer);
        }
        self.tell();
    }

    fn path(&self, offer: &Offer) -> Option<PathBuf> {
        // The name was made here, not taken from the answer.
        Some(self.0.setup.home.join(&offer.source.as_ref()?.file))
    }
    /// Whether the file is still exactly what GitHub announced.
    fn intact(&self, offer: &Offer) -> bool {
        let sum = self.path(offer).and_then(|path| web::checksum(&path).ok());
        sum.is_some() && sum == offer.source.as_ref().map(|s| s.sha256.clone())
    }

    /// Ask for the newest release. Takes as long as GitHub does. Only somebody who
    /// asked wants to hear that it didn't work.
    pub fn look(&self, by_hand: bool) {
        {
            let mut now = self.now();
            if now.looking || now.leaving || now.stage == UpdateStage::Fetching {
                return;
            }
            now.looking = true;
            if by_hand {
                now.problem = None;
            }
        }
        self.tell();
        let found = self.newest();
        {
            let mut now = self.now();
            now.looking = false;
            match found {
                Err(problem) => {
                    // With one ready, there is nothing they could do about it.
                    if by_hand && now.stage != UpdateStage::Ready {
                        now.problem = Some(problem);
                    }
                }
                Ok(offer) => {
                    let since = SystemTime::now().duration_since(SystemTime::UNIX_EPOCH);
                    now.looked = since.ok().and_then(|d| d.as_secs().try_into().ok());
                    let newer = match (&offer, &now.offer) {
                        (Some(new), Some(old)) => number(&new.version) > number(&old.version),
                        (new, _) => new.is_some(),
                    };
                    // What is ready stays ready, unless there is something newer or
                    // the release was taken back.
                    if newer || offer.is_none() || now.stage == UpdateStage::Found {
                        if now.stage == UpdateStage::Ready {
                            self.save(READY, None);
                        }
                        now.stage = match offer {
                            Some(_) => UpdateStage::Found,
                            None => UpdateStage::Nothing,
                        };
                        now.offer = offer;
                        now.problem = None;
                    }
                }
            }
        }
        self.tell();
        if self.way() == UpdateWay::Auto {
            self.fetch();
        }
    }

    fn newest(&self) -> Result<Option<Offer>, UpdateProblem> {
        let setup = &self.0.setup;
        let answer = web::read(&setup.source, MOST_ANSWER, &|| false)?;
        let release: Release = serde_json::from_slice(&answer).map_err(|error| {
            tracing::warn!(%error, "Can't read the newest release");
            UpdateProblem::Offline
        })?;
        let Some(new) = number(&release.tag_name) else {
            return Ok(None);
        };
        if release.draft || release.prerelease || Some(new) <= number(&setup.version) {
            return Ok(None);
        }
        let version = new.map(|n| n.to_string()).join(".");
        let mut offer = Offer {
            notes: release.body.unwrap_or_default(),
            size: 0,
            source: None,
            version,
        };
        let Some(file) = setup.kind.file(&offer.version) else {
            return Ok(Some(offer));
        };
        // The files of a new release may still be on their way.
        let Some(asset) = release.assets.into_iter().find(|a| a.name == file) else {
            tracing::info!(file, "The newest release has no such file yet");
            return Ok(None);
        };
        offer.size = asset.size;
        let sum = asset.digest.as_deref().and_then(|d| {
            let sum = d.strip_prefix("sha256:")?.to_ascii_lowercase();
            (sum.len() == 64 && sum.bytes().all(|b| b.is_ascii_hexdigit())).then_some(sum)
        });
        offer.source = sum.map(|sha256| Source {
            file,
            address: asset.browser_download_url,
            sha256,
        });
        Ok(Some(offer))
    }

    /// Download what was found. Returns at once.
    pub fn fetch(&self) {
        let (offer, source, stop) = {
            let mut now = self.now();
            let Some(offer) = now.offer.clone() else {
                return;
            };
            let Some(source) = offer.source.clone() else {
                return;
            };
            if now.stage != UpdateStage::Found || now.leaving {
                return;
            }
            now.stage = UpdateStage::Fetching;
            now.percent = 0;
            now.problem = None;
            now.stop = Arc::default();
            (offer, source, now.stop.clone())
        };
        self.tell();
        let this = self.clone();
        thread::spawn(move || {
            let got = this.download(&offer, &source, &stop);
            {
                let mut now = this.now();
                now.stage = if got.is_ok() {
                    UpdateStage::Ready
                } else {
                    UpdateStage::Found
                };
                now.problem = match got {
                    Ok(()) | Err(Trouble::Stopped) => None,
                    Err(trouble) => Some(trouble.into()),
                };
            }
            this.tell();
        });
    }

    fn download(&self, offer: &Offer, source: &Source, stop: &AtomicBool) -> Result<(), Trouble> {
        fs::create_dir_all(&self.0.setup.home)?;
        let path = self.0.setup.home.join(&source.file);
        let mut shown = 0;
        web::save(
            &source.address,
            MOST_FILE,
            &source.sha256,
            &path,
            &|| stop.load(Relaxed),
            |done, _| {
                let percent = done * 100 / offer.size.max(1);
                if percent > shown {
                    shown = percent;
                    self.now().percent = percent.min(100) as u8;
                    self.tell();
                }
            },
        )?;
        self.save(TRIED, None);
        self.save(READY, serde_json::to_string(offer).ok().as_deref());
        Ok(())
    }

    pub fn stop(&self) {
        self.now().stop.store(true, Relaxed);
    }

    /// Put the new version in place. Soulgem has to end right after this. True if it
    /// also has to start itself again.
    pub fn install(&self, again: bool) -> Result<bool, UpdateProblem> {
        let offer = {
            let mut now = self.now();
            let ready = now.stage == UpdateStage::Ready && !now.leaving;
            let offer = now.offer.clone().filter(|_| ready);
            now.leaving |= offer.is_some();
            offer.ok_or(UpdateProblem::Install)?
        };
        let result = self.replace(&offer, again);
        if let Err(problem) = result {
            let mut now = self.now();
            now.leaving = false;
            now.problem = Some(problem);
            if problem == UpdateProblem::Damaged {
                now.stage = UpdateStage::Found;
                drop(now);
                self.save(READY, None);
            }
        }
        self.tell();
        result
    }

    fn replace(&self, offer: &Offer, again: bool) -> Result<bool, UpdateProblem> {
        let setup = &self.0.setup;
        if !self.intact(offer) {
            tracing::warn!("The downloaded update has changed");
            return Err(UpdateProblem::Damaged);
        }
        let path = self.path(offer).ok_or(UpdateProblem::Install)?;
        tracing::info!(version = offer.version, again, "Updating Soulgem");
        self.save(TRIED, Some(&offer.version));
        let done = match setup.kind {
            // It knows where Soulgem is, closes it if need be and opens it again.
            Kind::Installed => {
                let options: &[&str] = if again {
                    &["/P", "/UPDATE", "/R"]
                } else {
                    &["/S", "/UPDATE"]
                };
                (setup.launch)(&path, options).map(|()| false)
            }
            Kind::Portable => place::swap(&path, &setup.exe).map(|()| again),
            Kind::Unknown => return Err(UpdateProblem::Install),
        };
        done.map_err(|error| {
            tracing::error!(%error, "Can't put the update in place");
            UpdateProblem::Install
        })
    }

    /// Soulgem is closing anyway: the best moment for an update that is ready. One
    /// that didn't work before waits until somebody asks for it.
    pub fn closing(&self) {
        let waits = {
            let now = self.now();
            now.stage == UpdateStage::Ready && !now.leaving
        };
        if !waits || self.way() == UpdateWay::Off || place::shutting_down() {
            return;
        }
        let version = self.now().offer.as_ref().map(|o| o.version.clone());
        if version != self.setting(TRIED) {
            let _ = self.install(false);
        }
    }
}

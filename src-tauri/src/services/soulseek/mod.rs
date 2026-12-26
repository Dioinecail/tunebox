//! Soulseek: search what other people share and download songs from them.
//! `soulseek-rs-lib` speaks to the network. This keeps the account, the list of
//! downloads and everything strangers send in check.
mod account;
mod results;
#[cfg(test)]
mod tests;

use crate::services::{
    downloads::{safe_name, settle},
    settings::Settings,
};
use account::Account;
pub use results::{FoundFile, FoundFolder};
use serde::{Deserialize, Serialize};
use soulseek_rs::{
    CancelHandle, Client, ClientSettings, ClientVersion, DownloadStatus, PeerAddress, SessionLoss,
    SoulseekRs, UploadStatus,
};
use specta::Type;
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{
        Arc, Mutex, MutexGuard, PoisonError,
        atomic::{AtomicBool, Ordering},
        mpsc::Receiver,
    },
    thread,
    time::{Duration, Instant},
};

const TICK: Duration = Duration::from_millis(250);
/// Answers keep trickling in. The good ones come early.
const SEARCH: Duration = Duration::from_secs(25);
const FOLDER_ANSWER: Duration = Duration::from_secs(20);
/// Every answer is a connection of its own. More would only add work while music plays.
const PEOPLE: usize = 256;
const PORT: u16 = 2234;
const DOWNLOADS: &str = "soulseek_downloads";
const SHARES: &str = "soulseek_shares";
const AT_START: &str = "soulseek_start";

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Type)]
pub enum SoulseekConnection {
    #[default]
    SignedOut,
    Connecting,
    Online,
    Reconnecting,
    /// Another program signed in with this account, which ends this one.
    Elsewhere,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
pub enum SoulseekProblem {
    Password,
    Name,
    Full,
    Refused,
    NoAnswer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Type)]
pub enum TransferState {
    /// For Soulgem to be signed in.
    Waiting,
    /// For the other person to have a free place.
    Queued,
    Active,
    Done,
    Failed,
}

#[derive(Clone, Serialize, Type)]
pub struct SoulseekDownload {
    pub id: u32,
    pub user: String,
    /// The whole path at the other person, which tells it apart in the results.
    pub path: String,
    pub name: String,
    pub album: String,
    pub size: f64,
    pub done: f64,
    pub speed: f64,
    pub state: TransferState,
    pub place: Option<u32>,
    /// In the words of the other person's program.
    pub reason: Option<String>,
}

#[derive(Clone, Serialize, Type)]
pub struct SoulseekSearch {
    pub text: String,
    pub done: bool,
    pub answers: u32,
}

#[derive(Clone, Serialize, Type)]
pub struct SoulseekState {
    pub connection: SoulseekConnection,
    pub name: String,
    pub remembered: bool,
    pub at_start: bool,
    pub problem: Option<SoulseekProblem>,
    pub search: Option<SoulseekSearch>,
    pub downloads: Vec<SoulseekDownload>,
    pub shared: Vec<String>,
    pub shared_files: u32,
    pub sending: u32,
}

pub enum Event {
    Changed,
    Results,
    /// A song is in the music folder.
    Landed,
}

pub struct Setup {
    pub settings: Settings,
    /// Unfinished files wait here, each in a folder of its own.
    pub staging: PathBuf,
    /// What the account is called in Windows' Credential Manager.
    pub entry: String,
    /// A pretend network to test with, instead of the real one.
    pub server: Option<(String, u16)>,
    pub music: Box<dyn Fn() -> Option<PathBuf> + Send + Sync>,
    pub tell: Box<dyn Fn(Event) + Send + Sync>,
}

/// What it takes to ask for a file again after a restart.
#[derive(Clone, Serialize, Deserialize)]
struct Wanted {
    id: u32,
    user: String,
    path: String,
    size: u64,
}

struct Job {
    wanted: Wanted,
    state: TransferState,
    done: u64,
    speed: f64,
    place: Option<u32>,
    reason: Option<String>,
    updates: Option<Receiver<DownloadStatus>>,
}

impl Job {
    fn new(wanted: Wanted) -> Self {
        Self {
            wanted,
            state: TransferState::Waiting,
            done: 0,
            speed: 0.0,
            place: None,
            reason: None,
            updates: None,
        }
    }

    fn running(&self) -> bool {
        matches!(self.state, TransferState::Queued | TransferState::Active)
    }

    fn wait(&mut self) {
        *self = Self::new(self.wanted.clone());
    }

    fn fail(&mut self, reason: Option<String>) {
        self.state = TransferState::Failed;
        self.speed = 0.0;
        self.updates = None;
        self.reason = reason.map(|r| r.chars().take(120).collect());
    }

    fn view(&self) -> SoulseekDownload {
        let (folder, name) = results::split(&self.wanted.path);
        SoulseekDownload {
            id: self.wanted.id,
            user: self.wanted.user.clone(),
            path: self.wanted.path.clone(),
            name: name.to_owned(),
            album: results::album(folder).0,
            size: self.wanted.size as f64,
            done: self.done as f64,
            speed: self.speed,
            state: self.state,
            place: self.place,
            reason: self.reason.clone(),
        }
    }
}

struct Search {
    text: String,
    words: String,
    stop: Arc<AtomicBool>,
    done: bool,
    answers: usize,
}

#[derive(Default)]
struct Inner {
    connection: SoulseekConnection,
    problem: Option<SoulseekProblem>,
    account: Option<Account>,
    remembered: bool,
    /// Rises with every sign in or out, so that an older attempt knows it is over.
    attempt: u64,
    cancel: Option<CancelHandle>,
    client: Option<Arc<Client>>,
    search: Option<Search>,
    jobs: Vec<Job>,
    last_id: u32,
    shares: Vec<PathBuf>,
    shared_files: u32,
    sending: u32,
    at_start: bool,
    /// Folders of cancelled downloads. The transfer may hold its file a moment longer.
    trash: Vec<PathBuf>,
}

struct Shared {
    setup: Setup,
    inner: Mutex<Inner>,
    /// Held while folders are read for sharing, so that the newest list wins.
    sharing: Mutex<()>,
}

pub struct Soulseek(Arc<Shared>);

impl Soulseek {
    pub fn new(setup: Setup) -> Self {
        let read = |key| setup.settings.get(key).ok().flatten();
        let list = |key| read(key).unwrap_or_else(|| "[]".into());
        let wanted: Vec<Wanted> = serde_json::from_str(&list(DOWNLOADS)).unwrap_or_default();
        let inner = Inner {
            last_id: wanted.iter().map(|w| w.id).max().unwrap_or_default(),
            jobs: wanted.into_iter().map(Job::new).collect(),
            shares: serde_json::from_str(&list(SHARES)).unwrap_or_default(),
            at_start: read(AT_START).is_some(),
            account: account::load(&setup.entry),
            ..Default::default()
        };
        let inner = Inner {
            remembered: inner.account.is_some(),
            ..inner
        };
        sweep(&setup.staging, &inner.jobs);
        let start = inner.at_start && inner.remembered;
        let soulseek = Self(Arc::new(Shared {
            setup,
            inner: Mutex::new(inner),
            sharing: Mutex::new(()),
        }));
        if start {
            soulseek.open();
        }
        soulseek
    }

    pub fn state(&self) -> SoulseekState {
        let inner = self.0.lock();
        SoulseekState {
            connection: inner.connection,
            name: inner
                .account
                .as_ref()
                .map_or_else(String::new, |a| a.name.clone()),
            remembered: inner.remembered,
            at_start: inner.at_start,
            problem: inner.problem,
            search: inner.search.as_ref().map(|s| SoulseekSearch {
                text: s.text.clone(),
                done: s.done,
                answers: s.answers as u32,
            }),
            downloads: inner.jobs.iter().map(Job::view).collect(),
            shared: inner
                .shares
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect(),
            shared_files: inner.shared_files,
            sending: inner.sending,
        }
    }

    /// Sign in with the account Windows remembers, unless that is under way.
    pub fn open(&self) {
        let account = {
            let inner = self.0.lock();
            let idle = matches!(
                inner.connection,
                SoulseekConnection::SignedOut | SoulseekConnection::Elsewhere
            );
            inner.account.clone().filter(|_| idle)
        };
        if let Some(account) = account {
            self.0.sign_in(account, None);
        }
    }

    /// False when Soulseek could never accept the name or the password.
    pub fn sign_in(&self, name: &str, password: &str, remember: bool) -> bool {
        let account = Account::new(name, password);
        let fits = account.is_some();
        if let Some(account) = account {
            self.0.sign_in(account, Some(remember));
        }
        fits
    }

    /// Ends the connection. Unfinished downloads wait for the next one.
    pub fn sign_out(&self) {
        let client = {
            let mut inner = self.0.lock();
            inner.leave(SoulseekConnection::SignedOut);
            inner.account = None;
            inner.remembered = false;
            inner.problem = None;
            inner.client.take()
        };
        account::forget(&self.0.setup.entry);
        self.0.tell(Event::Changed);
        // Closing every connection can take a moment.
        thread::spawn(move || drop(client));
    }

    pub fn at_start(&self, enabled: bool) -> bool {
        let saved = self
            .0
            .setup
            .settings
            .set(AT_START, enabled.then_some("1"))
            .is_ok();
        if saved {
            self.0.lock().at_start = enabled;
            self.0.tell(Event::Changed);
        }
        saved
    }

    /// False without a connection.
    pub fn search(&self, text: &str) -> bool {
        let words = results::terms(text);
        let stop = Arc::new(AtomicBool::new(false));
        let client = {
            let mut inner = self.0.lock();
            let Some(client) = inner.client.clone() else {
                return false;
            };
            if let Some(old) = inner.search.take() {
                old.stop.store(true, Ordering::Relaxed);
                let _ = client.forget_search(&old.words);
            }
            if !words.is_empty() {
                inner.search = Some(Search {
                    text: text.trim().chars().take(200).collect(),
                    words: words.clone(),
                    stop: stop.clone(),
                    done: false,
                    answers: 0,
                });
            }
            client
        };
        self.0.tell(Event::Changed);
        if words.is_empty() {
            return true;
        }
        let shared = self.0.clone();
        thread::spawn(move || {
            let _ = client.search_with_cancel(&words, SEARCH, Some(stop.clone()));
            let current = {
                let mut inner = shared.lock();
                let search = inner.search.as_mut();
                let search = search.filter(|s| Arc::ptr_eq(&s.stop, &stop));
                search.map(|s| s.done = true).is_some()
            };
            if current {
                shared.tell(Event::Results);
                shared.tell(Event::Changed);
            }
        });
        true
    }

    pub fn stop_search(&self) {
        if let Some(search) = &self.0.lock().search {
            search.stop.store(true, Ordering::Relaxed);
        }
    }

    pub fn results(&self) -> Vec<FoundFolder> {
        let (client, words) = {
            let inner = self.0.lock();
            let (Some(client), Some(search)) = (&inner.client, &inner.search) else {
                return vec![];
            };
            (client.clone(), search.words.clone())
        };
        results::folders(&client.get_search_results(&words))
    }

    /// All songs in someone's folder, also the ones the search didn't match.
    /// `None` when they don't answer.
    pub fn whole_folder(&self, user: &str, folder: &str) -> Option<Vec<FoundFile>> {
        let client = self.0.lock().client.clone()?;
        let folder = folder.trim_end_matches(['\\', '/']);
        client.request_folder_contents(user, folder).ok()?;
        let end = Instant::now() + FOLDER_ANSWER;
        while Instant::now() < end && client.session_loss().is_none() {
            if let Some(found) = client.take_folder_contents(user, folder) {
                return Some(results::whole_folder(&found, folder));
            }
            thread::sleep(TICK / 2);
        }
        None
    }

    pub fn download(&self, user: &str, folder: &str, files: &[FoundFile]) {
        let mut inner = self.0.lock();
        for file in files {
            let path = format!("{folder}{}", file.name);
            // The names went through the page and come from a stranger.
            if results::split(&path).1 != file.name || !results::wanted(&file.name) {
                continue;
            }
            let same = |job: &Job| job.wanted.user == user && job.wanted.path == path;
            if let Some(job) = inner.jobs.iter_mut().find(|job| same(job)) {
                if matches!(job.state, TransferState::Done | TransferState::Failed) {
                    job.wait();
                }
                continue;
            }
            inner.last_id += 1;
            let wanted = Wanted {
                id: inner.last_id,
                user: user.to_owned(),
                path,
                size: file.size.max(0.0) as u64,
            };
            inner.jobs.push(Job::new(wanted));
        }
        self.0.remember(&inner);
        drop(inner);
        self.0.tell(Event::Changed);
    }

    /// Stop a download and forget it.
    pub fn cancel(&self, ids: &[u32]) {
        let mut inner = self.0.lock();
        let client = inner.client.clone();
        let (gone, kept) = std::mem::take(&mut inner.jobs)
            .into_iter()
            .partition(|job| ids.contains(&job.wanted.id));
        inner.jobs = kept;
        for job in gone {
            if let Some(client) = client.as_ref().filter(|_| job.running()) {
                let _ = client.cancel_download(&job.wanted.user, &job.wanted.path);
            }
            if job.state != TransferState::Done {
                inner.trash.push(self.0.folder_of(job.wanted.id));
            }
        }
        inner.empty_trash();
        self.0.remember(&inner);
        drop(inner);
        self.0.tell(Event::Changed);
    }

    /// Ask again, continuing where the file broke off.
    pub fn retry(&self, ids: &[u32]) {
        let mut inner = self.0.lock();
        for job in &mut inner.jobs {
            if job.state == TransferState::Failed && ids.contains(&job.wanted.id) {
                job.wait();
            }
        }
        drop(inner);
        self.0.tell(Event::Changed);
    }

    pub fn clear_finished(&self) {
        self.0
            .lock()
            .jobs
            .retain(|job| job.state != TransferState::Done);
        self.0.tell(Event::Changed);
    }

    /// Let other people search and download everything in these folders.
    pub fn share(&self, folders: Vec<PathBuf>) -> bool {
        let Ok(list) = serde_json::to_string(&folders) else {
            return false;
        };
        let list = (!folders.is_empty()).then_some(&*list);
        if self.0.setup.settings.set(SHARES, list).is_err() {
            return false;
        }
        self.0.lock().shares = folders;
        self.0.tell(Event::Changed);
        self.0.share();
        true
    }

    pub fn shares(&self) -> Vec<PathBuf> {
        self.0.lock().shares.clone()
    }
}

/// Whether a folder may be offered to strangers. Everything in it would be, so a
/// whole drive, the home folder and the places where programs keep things are out.
pub fn shareable(folder: &Path, home: &Path) -> bool {
    let (Ok(folder), Ok(home)) = (fs::canonicalize(folder), fs::canonicalize(home)) else {
        return false;
    };
    let hidden = |path: &Path| {
        path.components().any(|part| {
            let part = part.as_os_str().to_string_lossy().to_lowercase();
            part.starts_with('.') || part == "appdata"
        })
    };
    let system = ["windir", "ProgramFiles", "ProgramFiles(x86)", "ProgramData"]
        .iter()
        .filter_map(std::env::var_os)
        .filter_map(|path| fs::canonicalize(path).ok())
        .any(|path| folder.starts_with(path));
    folder.is_dir()
        && folder.parent().is_some()
        && !home.starts_with(&folder)
        && !system
        && !hidden(folder.strip_prefix(&home).unwrap_or(&folder))
}

/// Remove what earlier downloads left behind.
fn sweep(staging: &Path, jobs: &[Job]) {
    for entry in fs::read_dir(staging).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        if !jobs.iter().any(|job| job.wanted.id.to_string() == name) {
            let _ = fs::remove_dir_all(entry.path());
        }
    }
}

impl Inner {
    /// Give up the current connection. The caller drops the client.
    fn leave(&mut self, connection: SoulseekConnection) {
        self.attempt += 1;
        self.connection = connection;
        if let Some(cancel) = self.cancel.take() {
            cancel.cancel();
        }
        self.lost();
    }

    fn lost(&mut self) {
        if let Some(search) = self.search.take() {
            search.stop.store(true, Ordering::Relaxed);
        }
        self.sending = 0;
        self.shared_files = 0;
        for job in &mut self.jobs {
            if job.running() {
                job.wait();
            }
        }
    }

    fn empty_trash(&mut self) {
        self.trash
            .retain(|folder| folder.exists() && fs::remove_dir_all(folder).is_err());
    }
}

impl Shared {
    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn tell(&self, event: Event) {
        (self.setup.tell)(event);
    }

    fn folder_of(&self, id: u32) -> PathBuf {
        self.setup.staging.join(id.to_string())
    }

    /// Unfinished downloads survive a restart: a place in a queue can take hours.
    fn remember(&self, inner: &Inner) {
        let open: Vec<_> = inner
            .jobs
            .iter()
            .filter(|job| job.state != TransferState::Done)
            .map(|job| &job.wanted)
            .collect();
        let list = serde_json::to_string(&open).ok();
        let list = list.filter(|_| !open.is_empty());
        if let Err(e) = self.setup.settings.set(DOWNLOADS, list.as_deref()) {
            tracing::warn!(%e, "Couldn't save the Soulseek downloads");
        }
    }

    /// `remember` is `None` when the account came from Windows.
    fn sign_in(self: &Arc<Self>, account: Account, remember: Option<bool>) {
        let (attempt, old) = {
            let mut inner = self.lock();
            inner.leave(SoulseekConnection::Connecting);
            inner.problem = None;
            inner.account = Some(account.clone());
            (inner.attempt, inner.client.take())
        };
        self.tell(Event::Changed);
        let shared = self.clone();
        thread::spawn(move || {
            drop(old);
            shared.stay_online(attempt, &account, remember);
        });
    }

    /// Whether this is still the attempt that counts, while doing something with it.
    fn during<T>(&self, attempt: u64, act: impl FnOnce(&mut Inner) -> T) -> Option<T> {
        let mut inner = self.lock();
        (inner.attempt == attempt).then(|| act(&mut inner))
    }

    fn stay_online(self: &Arc<Self>, attempt: u64, account: &Account, remember: Option<bool>) {
        let mut pause = Duration::from_secs(5);
        let mut first = true;
        loop {
            match self.connect(attempt, account) {
                Ok(client) => {
                    let current = self.during(attempt, |inner| {
                        inner.connection = SoulseekConnection::Online;
                        inner.problem = None;
                        inner.client = Some(client.clone());
                    });
                    if current.is_none() {
                        return;
                    }
                    if first && let Some(remember) = remember {
                        self.keep_account(attempt, account, remember);
                    }
                    self.tell(Event::Changed);
                    self.share();
                    first = false;
                    pause = Duration::from_secs(5);
                    let loss = self.watch(attempt, &client);
                    let next = match loss {
                        None => return,
                        Some(SessionLoss::Displaced) => SoulseekConnection::Elsewhere,
                        Some(SessionLoss::Disconnected) => SoulseekConnection::Reconnecting,
                    };
                    let gone = self.during(attempt, |inner| {
                        inner.lost();
                        inner.connection = next;
                        inner.client.take()
                    });
                    drop((client, gone));
                    self.tell(Event::Changed);
                    if next == SoulseekConnection::Elsewhere {
                        return;
                    }
                }
                Err(problem) if first || problem != SoulseekProblem::NoAnswer => {
                    let current = self.during(attempt, |inner| {
                        inner.connection = SoulseekConnection::SignedOut;
                        inner.problem = Some(problem);
                    });
                    if current.is_some() {
                        self.tell(Event::Changed);
                    }
                    return;
                }
                Err(_) => {}
            }
            let end = Instant::now() + pause;
            while Instant::now() < end {
                thread::sleep(TICK);
                if self.during(attempt, |_| ()).is_none() {
                    return;
                }
            }
            pause = (pause * 2).min(Duration::from_secs(300));
        }
    }

    fn keep_account(&self, attempt: u64, account: &Account, remember: bool) {
        let kept = remember && account::save(&self.setup.entry, account);
        if !kept {
            account::forget(&self.setup.entry);
        }
        self.during(attempt, |inner| inner.remembered = kept);
    }

    fn connect(&self, attempt: u64, account: &Account) -> Result<Arc<Client>, SoulseekProblem> {
        let real = ClientSettings::default();
        let test = self.setup.server.clone();
        let mut client = Client::with_settings(ClientSettings {
            username: account.name.clone(),
            password: account.password.clone(),
            enable_listen: test.is_none(),
            listen_port: PORT,
            server_address: test.map_or(real.server_address, |(host, port)| {
                PeerAddress::new(host, port)
            }),
            // Folders are read once the connection stands: that can take a while.
            shared_directories: vec![],
            accept_children: false,
            version: ClientVersion {
                major: ClientVersion::MAJOR,
                minor: 9900,
            },
        });
        self.during(attempt, |inner| inner.cancel = Some(client.cancel_handle()))
            .ok_or(SoulseekProblem::NoAnswer)?;
        client.set_max_peers(PEOPLE);
        let answer = client.connect().and_then(|()| client.login());
        match answer {
            Ok(true) => Ok(Arc::new(client)),
            Ok(false) | Err(SoulseekRs::AuthenticationFailed) => Err(SoulseekProblem::Password),
            Err(SoulseekRs::LoginRejected { reason, .. }) => Err(match &*reason {
                "INVALIDPASS" | "EMPTYPASSWORD" => SoulseekProblem::Password,
                "INVALIDUSERNAME" => SoulseekProblem::Name,
                "SVRFULL" => SoulseekProblem::Full,
                _ => SoulseekProblem::Refused,
            }),
            Err(e) => {
                tracing::warn!(%e, "Soulseek didn't answer");
                Err(SoulseekProblem::NoAnswer)
            }
        }
    }

    /// Read the shared folders and offer them.
    fn share(self: &Arc<Self>) {
        let shared = self.clone();
        thread::spawn(move || {
            let _turn = shared.sharing.lock();
            let (client, folders) = {
                let inner = shared.lock();
                let folders = inner.shares.iter();
                let folders: Vec<_> = folders.map(|p| p.to_string_lossy().into_owned()).collect();
                (inner.client.clone(), folders)
            };
            let Some(client) = client else { return };
            if client.shared_directories() == folders {
                return;
            }
            if let Err(e) = client.set_shared_directories(folders) {
                return tracing::warn!(%e, "Couldn't share folders");
            }
            shared.lock().shared_files = client.shared_counts().1;
            shared.tell(Event::Changed);
        });
    }

    /// Follow the downloads and the search until the connection ends. `None` means
    /// that someone signed in or out here.
    fn watch(&self, attempt: u64, client: &Arc<Client>) -> Option<SessionLoss> {
        let mut told = Instant::now();
        for tick in 0_u32.. {
            if let Some(loss) = client.session_loss() {
                return Some(loss);
            }
            let (changed, finished) = self.during(attempt, |inner| {
                inner.empty_trash();
                self.follow(inner, client, tick)
            })?;
            for wanted in finished {
                self.finish(client, &wanted);
            }
            if changed {
                self.tell(Event::Changed);
            }
            // Sorting hundreds of answers four times a second would be wasted work.
            if told.elapsed() >= Duration::from_secs(1) && self.new_answers(client) {
                told = Instant::now();
                self.tell(Event::Results);
            }
            thread::sleep(TICK);
        }
        None
    }

    fn new_answers(&self, client: &Client) -> bool {
        let mut inner = self.lock();
        let Some(search) = &mut inner.search else {
            return false;
        };
        let answers = client.get_search_results_count(&search.words);
        !search.done && std::mem::replace(&mut search.answers, answers) != answers
    }

    /// One look at every download: whether something changed, and what arrived.
    fn follow(&self, inner: &mut Inner, client: &Client, tick: u32) -> (bool, Vec<Wanted>) {
        let mut changed = false;
        let mut finished = vec![];
        for job in &mut inner.jobs {
            if job.state == TransferState::Waiting {
                let folder = self.folder_of(job.wanted.id);
                let asked = client.download(
                    job.wanted.path.clone(),
                    job.wanted.user.clone(),
                    job.wanted.size,
                    folder.to_string_lossy().into_owned(),
                );
                match asked {
                    Ok((_, updates)) => {
                        job.updates = Some(updates);
                        job.state = TransferState::Queued;
                    }
                    Err(_) => job.fail(None),
                }
                changed = true;
            }
            let Some(updates) = &job.updates else {
                continue;
            };
            let news: Vec<_> = updates.try_iter().collect();
            changed |= !news.is_empty();
            for status in news {
                match status {
                    DownloadStatus::InProgress {
                        bytes_downloaded,
                        speed_bytes_per_sec,
                        ..
                    } => {
                        job.state = TransferState::Active;
                        job.done = bytes_downloaded;
                        job.speed = speed_bytes_per_sec;
                        job.place = None;
                    }
                    DownloadStatus::Completed => finished.push(job.wanted.clone()),
                    DownloadStatus::Failed(reason) => job.fail(reason),
                    DownloadStatus::TimedOut | DownloadStatus::Cancelled => job.fail(None),
                    DownloadStatus::Queued | DownloadStatus::Paused { .. } => {}
                }
            }
        }
        if tick.is_multiple_of(8) {
            let sending = client.uploads();
            let sending = sending.iter();
            let sending = sending
                .filter(|u| matches!(u.status, UploadStatus::InProgress))
                .count() as u32;
            changed |= std::mem::replace(&mut inner.sending, sending) != sending;
            changed |= places(&mut inner.jobs, client);
        }
        (changed, finished)
    }

    /// Move a finished song out of its waiting folder and into the music folder.
    fn finish(&self, client: &Client, wanted: &Wanted) {
        let _ = client.remove_download(&wanted.user, &wanted.path);
        let (folder, name) = results::split(&wanted.path);
        let staging = self.folder_of(wanted.id);
        let saved = (self.setup.music)().and_then(|mut target| {
            let (album, _) = results::album(folder);
            target.extend(album.split('\\').map(safe_name));
            settle(&staging.join(name), &target, name)
                .inspect_err(|e| tracing::warn!(%e, "Couldn't keep a downloaded song"))
                .ok()
        });
        let mut inner = self.lock();
        if saved.is_some() {
            inner.trash.push(staging);
        }
        if let Some(job) = inner.jobs.iter_mut().find(|j| j.wanted.id == wanted.id) {
            if saved.is_some() {
                job.state = TransferState::Done;
                job.done = wanted.size;
                job.speed = 0.0;
                job.updates = None;
            } else {
                job.fail(Some("Couldn't save it to the music folder".into()));
            }
        }
        inner.empty_trash();
        self.remember(&inner);
        drop(inner);
        if saved.is_some() {
            self.tell(Event::Landed);
        }
    }
}

/// How many are ahead in the other person's queue. True when that changed.
fn places(jobs: &mut [Job], client: &Client) -> bool {
    let mut changed = false;
    if jobs.iter().any(|job| job.state == TransferState::Queued) {
        let all = client.get_all_downloads();
        for job in jobs.iter_mut().filter(|j| j.state == TransferState::Queued) {
            let place = all
                .iter()
                .find(|d| d.username == job.wanted.user && d.filename == job.wanted.path)
                .and_then(|d| d.queue_position);
            changed |= std::mem::replace(&mut job.place, place) != place;
        }
    }
    changed
}

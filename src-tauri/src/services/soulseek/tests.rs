//! A pretend Soulseek on 127.0.0.1: a server that knows a few people, and one
//! listener that answers for all of them. Soulgem dials out for everything here,
//! so no test opens a port that Windows would ask about.
use super::*;
use soulseek_rs::message::{
    Message,
    peer::{FileEntry, build_file_search_response, build_folder_contents},
};
use std::{
    collections::HashMap,
    io::{Read, Write},
    net::{TcpListener, TcpStream},
};

const PASSWORD: &str = "right";
const ALBUM: &str = "@@abc\\Pretend Band\\First Album\\";
const LONG: Duration = Duration::from_secs(15);

/// How somebody treats a request for one of their files.
#[derive(Clone, Copy, PartialEq)]
enum Manner {
    Sends,
    /// Takes long enough to watch.
    Slowly,
    /// Breaks off halfway the first time.
    Breaks,
    /// Sends a little and then nothing until the test ends.
    Stalls,
    Refuses,
    Queues,
}

struct Person {
    name: &'static str,
    files: Vec<(String, Manner)>,
}

enum Call {
    Answer {
        person: usize,
        token: u32,
        words: String,
    },
    File {
        person: usize,
        path: String,
    },
}

#[derive(Default)]
struct World {
    people: Vec<Person>,
    listener: u16,
    /// Who we asked to call back, by the number they will quote.
    calls: HashMap<u32, Call>,
    online: HashMap<String, TcpStream>,
    tokens: u32,
    shared: Vec<(u32, u32)>,
    offsets: Vec<u64>,
    /// What every file holds, when something should really play.
    sample: Vec<u8>,
}

#[derive(Clone)]
pub struct Pretend {
    world: Arc<Mutex<World>>,
    pub port: u16,
}

fn content(path: &str) -> Vec<u8> {
    path.bytes().cycle().take(300_000).collect()
}

fn read(stream: &mut TcpStream) -> Option<Vec<u8>> {
    let mut size = [0; 4];
    stream.read_exact(&mut size).ok()?;
    let mut data = vec![0; u32::from_le_bytes(size) as usize];
    stream.read_exact(&mut data).ok()?;
    Some([&size[..], &data].concat())
}

/// The message, ready to read what follows its number.
fn open(data: Vec<u8>) -> (u32, Message) {
    let mut message = Message::new_with_data(data);
    message.set_pointer(8);
    (message.get_message_code(), message)
}

fn send(stream: &mut TcpStream, message: &Message) {
    let _ = stream.write_all(&message.get_buffer());
}

impl Pretend {
    fn start(people: Vec<Person>) -> Self {
        let server = TcpListener::bind("127.0.0.1:0").unwrap();
        Self::serve(server, people)
    }

    fn serve(server: TcpListener, people: Vec<Person>) -> Self {
        let homes = TcpListener::bind("127.0.0.1:0").unwrap();
        let pretend = Self {
            world: Arc::new(Mutex::new(World {
                people,
                listener: homes.local_addr().unwrap().port(),
                ..Default::default()
            })),
            port: server.local_addr().unwrap().port(),
        };
        for (listener, answer) in [
            (server, Self::server as fn(&Self, TcpStream)),
            (homes, Self::home),
        ] {
            let pretend = pretend.clone();
            thread::spawn(move || {
                for stream in listener.incoming().flatten() {
                    let pretend = pretend.clone();
                    thread::spawn(move || answer(&pretend, stream));
                }
            });
        }
        pretend
    }

    fn world(&self) -> MutexGuard<'_, World> {
        self.world.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn bytes(&self, path: &str) -> Vec<u8> {
        let sample = self.world().sample.clone();
        if sample.is_empty() {
            content(path)
        } else {
            sample
        }
    }

    /// Everybody loses the server, as when the internet goes away.
    fn drop_everyone(&self) {
        for (_, stream) in self.world().online.drain() {
            let _ = stream.shutdown(std::net::Shutdown::Both);
        }
    }

    fn address(message: &mut Message, port: u16) {
        message.write_raw_bytes(vec![1, 0, 0, 127]);
        message.write_int32(u32::from(port));
    }

    /// Ask the listener to connect to one of the people, as the server does for
    /// somebody whose router lets nothing in.
    fn call(&self, listener: &str, person: usize, kind: &str, call: Call) {
        let mut world = self.world();
        world.tokens += 1;
        let token = world.tokens;
        world.calls.insert(token, call);
        let mut message = Message::new();
        message
            .write_int32(18)
            .write_string(world.people[person].name)
            .write_string(kind);
        Self::address(&mut message, world.listener);
        message.write_int32(token).write_raw_bytes(vec![0, 0, 0]);
        if let Some(stream) = world.online.get_mut(listener) {
            send(stream, &message);
        }
    }

    fn server(&self, mut stream: TcpStream) {
        let mut me = String::new();
        while let Some(data) = read(&mut stream) {
            let (code, mut message) = open(data);
            match code {
                1 => {
                    let name = message.read_string();
                    let right = message.read_string() == PASSWORD;
                    let mut answer = Message::new();
                    answer.write_int32(1).write_int8(u8::from(right));
                    if right {
                        let old = self
                            .world()
                            .online
                            .insert(name.clone(), stream.try_clone().unwrap());
                        if let Some(mut old) = old {
                            send(&mut old, Message::new().write_int32(41));
                        }
                        answer
                            .write_string("Welcome")
                            .write_int32(0)
                            .write_string("")
                            .write_int8(0);
                        me = name;
                    } else {
                        answer.write_string("INVALIDPASS");
                    }
                    send(&mut stream, &answer);
                }
                3 => {
                    let name = message.read_string();
                    let world = self.world();
                    let known = world.people.iter().any(|p| p.name == name);
                    let mut answer = Message::new();
                    answer.write_int32(3).write_string(&name);
                    if known {
                        Self::address(&mut answer, world.listener);
                    } else {
                        answer.write_raw_bytes(vec![0; 8]);
                    }
                    answer.write_raw_bytes(vec![0; 8]);
                    drop(world);
                    send(&mut stream, &answer);
                }
                26 => {
                    let token = message.read_int32();
                    let words = message.read_string();
                    let people = self.world().people.len();
                    let who: Vec<usize> = (0..people)
                        .filter(|p| !self.matching(*p, &words).is_empty())
                        .collect();
                    for person in who {
                        let words = words.clone();
                        let call = Call::Answer {
                            person,
                            token,
                            words,
                        };
                        self.call(&me, person, "P", call);
                    }
                }
                35 => {
                    let counts = (message.read_int32(), message.read_int32());
                    self.world().shared.push(counts);
                }
                _ => {}
            }
        }
    }

    fn matching(&self, person: usize, words: &str) -> Vec<String> {
        let world = self.world();
        world.people[person]
            .files
            .iter()
            .map(|(path, _)| path.clone())
            .filter(|path| words.split(' ').all(|w| path.to_lowercase().contains(w)))
            .collect()
    }

    /// Somebody's own computer answering a connection.
    fn home(&self, mut stream: TcpStream) {
        let Some(first) = read(&mut stream) else {
            return;
        };
        let mut message = Message::new_with_data(first.clone());
        message.set_pointer(5);
        let person = if first[4] == 0 {
            let token = message.read_int32();
            let call = self.world().calls.remove(&token);
            match call {
                Some(Call::Answer {
                    person,
                    token,
                    words,
                }) => {
                    self.answer(&mut stream, person, token, &words);
                    person
                }
                Some(Call::File { person, path }) => {
                    return self.send_file(stream, person, &path);
                }
                None => return,
            }
        } else {
            0
        };
        while let Some(data) = read(&mut stream) {
            let (code, mut message) = open(data);
            match code {
                // Somebody wants a file.
                43 => {
                    let path = message.read_string();
                    // A direct call doesn't say whom it is for: all live at one address.
                    let person = self.owner(&path).unwrap_or(person);
                    self.asked(&mut stream, person, path);
                }
                // They accept it, quoting the number of the offer.
                41 => {}
                36 => {
                    let token = message.read_int32();
                    let folder = message.read_string();
                    let answer = self.folder(person, token, &folder);
                    send(&mut stream, &answer);
                }
                51 => {
                    let path = message.read_string();
                    let mut answer = Message::new();
                    answer.write_int32(44).write_string(&path).write_int32(7);
                    send(&mut stream, &answer);
                }
                _ => {}
            }
        }
    }

    fn answer(&self, stream: &mut TcpStream, person: usize, token: u32, words: &str) {
        let files = self.matching(person, words);
        let files: Vec<_> = files
            .iter()
            .map(|path| FileEntry {
                name: path,
                size: self.bytes(path).len() as u64,
                attribs: &[(0, 320), (1, 215)],
            })
            .collect();
        let name = self.world().people[person].name;
        if name.starts_with("late") {
            thread::sleep(Duration::from_secs(5));
        }
        let answer = build_file_search_response(name, token, &files, 1, 2_000_000, 0);
        send(stream, &answer);
    }

    fn folder(&self, person: usize, token: u32, folder: &str) -> Message {
        let world = self.world();
        let files = world.people[person].files.iter();
        let files = files
            .filter_map(|(path, _)| path.strip_prefix(&format!("{folder}\\")))
            .filter(|name| !name.contains('\\'))
            .map(|name| soulseek_rs::SharedFileEntry {
                name: name.into(),
                size: 300_000,
                attributes: vec![(0, 320)],
            })
            .collect();
        let directory = soulseek_rs::SharedDirectory {
            name: folder.into(),
            files,
        };
        build_folder_contents(token, folder, &[directory])
    }

    fn asked(&self, stream: &mut TcpStream, person: usize, path: String) {
        let manner = self.manner(person, &path);
        let mut answer = Message::new();
        match manner {
            Some(Manner::Queues) => return,
            None | Some(Manner::Refuses) => {
                answer
                    .write_int32(50)
                    .write_string(&path)
                    .write_string("Not for you");
                return send(stream, &answer);
            }
            _ => {}
        }
        let token = 1000 + self.number(person, &path);
        answer
            .write_int32(40)
            .write_int32(1)
            .write_int32(token)
            .write_string(&path)
            .write_int64(self.bytes(&path).len() as u64);
        send(stream, &answer);
        // Leaves time for the offer to be accepted.
        thread::sleep(Duration::from_millis(100));
        let listener = self.world().online.keys().next().cloned();
        if let Some(listener) = listener {
            self.call(&listener, person, "F", Call::File { person, path });
        }
    }

    fn owner(&self, path: &str) -> Option<usize> {
        let world = self.world();
        let has = |p: &Person| p.files.iter().any(|(file, _)| file == path);
        world.people.iter().position(has)
    }

    fn manner(&self, person: usize, path: &str) -> Option<Manner> {
        let world = self.world();
        let mut files = world.people[person].files.iter();
        files.find(|(p, _)| p == path).map(|(_, manner)| *manner)
    }

    fn number(&self, person: usize, path: &str) -> u32 {
        let world = self.world();
        let mut files = world.people[person].files.iter();
        files.position(|(p, _)| p == path).unwrap() as u32
    }

    fn send_file(&self, mut stream: TcpStream, person: usize, path: &str) {
        let token = 1000 + self.number(person, path);
        let _ = stream.write_all(&token.to_le_bytes());
        let mut offset = [0; 8];
        if stream.read_exact(&mut offset).is_err() {
            return;
        }
        let offset = u64::from_le_bytes(offset);
        self.world().offsets.push(offset);
        let content = self.bytes(path);
        let rest = &content[offset as usize..];
        match self.manner(person, path) {
            Some(Manner::Breaks) if offset == 0 => {
                let _ = stream.write_all(&rest[..rest.len() / 2]);
            }
            Some(Manner::Slowly) => {
                for piece in rest.chunks(64 * 1024) {
                    let _ = stream.write_all(piece);
                    thread::sleep(Duration::from_millis(40));
                }
                let _ = stream.read(&mut [0]);
            }
            Some(Manner::Stalls) => {
                let _ = stream.write_all(&rest[..rest.len() / 2]);
                let _ = stream.read(&mut [0]);
            }
            _ => {
                let _ = stream.write_all(rest);
                let _ = stream.read(&mut [0]);
            }
        }
    }
}

/// Soulgem's side of a test.
struct Listener {
    soulseek: Soulseek,
    landed: Arc<Mutex<u32>>,
    dir: tempfile::TempDir,
}

fn soulseek(port: u16, dir: &Path, landed: &Arc<Mutex<u32>>) -> Soulseek {
    let db = crate::db::open(dir).unwrap();
    let music = dir.join("Music");
    let landed = landed.clone();
    Soulseek::new(Setup {
        settings: Settings(Arc::new(Mutex::new(db))),
        staging: dir.join("incoming"),
        entry: format!("Soulgem test {}", dir.display()),
        server: Some(("127.0.0.1".into(), port)),
        music: Box::new(move || Some(music.clone())),
        tell: Box::new(move |event| {
            if matches!(event, Event::Landed) {
                *landed.lock().unwrap() += 1;
            }
        }),
    })
}

impl Listener {
    fn new(port: u16) -> Self {
        let dir = tempfile::tempdir().unwrap();
        let landed = Arc::default();
        Self {
            soulseek: soulseek(port, dir.path(), &landed),
            landed,
            dir,
        }
    }

    fn online(port: u16) -> Self {
        let listener = Self::new(port);
        assert!(listener.soulseek.sign_in("listener", PASSWORD, false));
        listener.until("online", |s| s.connection == SoulseekConnection::Online);
        listener
    }

    fn until(&self, what: &str, done: impl Fn(&SoulseekState) -> bool) -> SoulseekState {
        let end = Instant::now() + LONG;
        loop {
            let state = self.soulseek.state();
            if done(&state) {
                return state;
            }
            let downloads: Vec<_> = state
                .downloads
                .iter()
                .map(|d| (d.state, &d.reason))
                .collect();
            assert!(
                Instant::now() < end,
                "never {what}: {:?} {:?} {downloads:?}",
                state.connection,
                state.problem
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn found(&self, text: &str, folders: usize) -> Vec<FoundFolder> {
        assert!(self.soulseek.search(text));
        let end = Instant::now() + LONG;
        loop {
            let found = self.soulseek.results();
            if found.len() >= folders {
                return found;
            }
            assert!(
                Instant::now() < end,
                "{} of {folders} answered",
                found.len()
            );
            thread::sleep(Duration::from_millis(20));
        }
    }

    fn get(&self, folder: &FoundFolder) {
        self.soulseek
            .download(&folder.user, &folder.path, &folder.files);
    }

    fn state_of(&self, state: TransferState) -> SoulseekState {
        self.until(&format!("{state:?}"), |s| {
            !s.downloads.is_empty() && s.downloads.iter().all(|d| d.state == state)
        })
    }

    fn saved(&self, path: &str) -> PathBuf {
        self.dir.path().join("Music").join(path)
    }

    fn waiting_files(&self) -> usize {
        fs::read_dir(self.dir.path().join("incoming")).map_or(0, Iterator::count)
    }
}

fn person(name: &'static str, files: &[(&str, Manner)]) -> Person {
    let files = files.iter();
    Person {
        name,
        files: files
            .map(|(file, manner)| (format!("{ALBUM}{file}"), *manner))
            .collect(),
    }
}

#[test]
fn an_album_is_found_downloaded_and_put_away() {
    let pretend = Pretend::start(vec![
        person(
            "friend",
            &[
                ("01 Opening.mp3", Manner::Sends),
                ("02 Middle.mp3", Manner::Sends),
                ("cover.jpg", Manner::Sends),
            ],
        ),
        person("stranger", &[("other.exe", Manner::Sends)]),
    ]);
    let listener = Listener::online(pretend.port);
    let found = listener.found("Opening", 1);
    assert_eq!((found.len(), found[0].files.len()), (1, 1));
    // The search matched one song. The rest of its folder is one question away.
    let whole = listener
        .soulseek
        .whole_folder(&found[0].user, &found[0].path)
        .unwrap();
    let names: Vec<_> = whole.iter().map(|f| &*f.name).collect();
    assert_eq!(names, ["01 Opening.mp3", "02 Middle.mp3"]);

    listener.soulseek.download("friend", &found[0].path, &whole);
    listener.state_of(TransferState::Done);
    for name in names {
        let song = fs::read(listener.saved("First Album").join(name)).unwrap();
        assert_eq!(song, content(&format!("{ALBUM}{name}")), "{name}");
    }
    assert_eq!(*listener.landed.lock().unwrap(), 2);
    listener.soulseek.clear_finished();
    assert!(listener.soulseek.state().downloads.is_empty());
    let end = Instant::now() + LONG;
    while listener.waiting_files() > 0 {
        assert!(Instant::now() < end, "leftovers stay");
        thread::sleep(TICK);
    }
}

#[test]
fn a_broken_download_goes_on_where_it_stopped() {
    let pretend = Pretend::start(vec![person("friend", &[("song.mp3", Manner::Breaks)])]);
    let listener = Listener::online(pretend.port);
    listener.get(&listener.found("song", 1)[0]);
    let failed = listener.state_of(TransferState::Failed);
    listener.soulseek.retry(&[failed.downloads[0].id]);
    listener.state_of(TransferState::Done);
    let song = fs::read(listener.saved("First Album\\song.mp3")).unwrap();
    assert_eq!(song, content(&format!("{ALBUM}song.mp3")));
    assert_eq!(pretend.world().offsets, [0, 150_000]);
}

#[test]
fn refusals_queues_and_cancelling() {
    let pretend = Pretend::start(vec![person(
        "friend",
        &[
            ("no.mp3", Manner::Refuses),
            ("later.mp3", Manner::Queues),
            ("slow.mp3", Manner::Stalls),
        ],
    )]);
    let listener = Listener::online(pretend.port);
    listener.get(&listener.found("first album", 1)[0]);
    let state = listener.until("settled", |s| {
        let states: Vec<_> = s.downloads.iter().map(|d| d.state).collect();
        states
            == [
                TransferState::Queued,
                TransferState::Failed,
                TransferState::Active,
            ]
    });
    let refused = &state.downloads[1];
    assert_eq!(refused.reason.as_deref(), Some("Not for you"));
    // Asking twice for the same songs changes nothing.
    listener.get(&FoundFolder {
        files: listener.soulseek.results()[0].files[..1].to_vec(),
        ..listener.soulseek.results().remove(0)
    });
    assert_eq!(listener.soulseek.state().downloads.len(), 3);
    let ids: Vec<_> = state.downloads.iter().map(|d| d.id).collect();
    listener.soulseek.cancel(&ids);
    assert!(listener.soulseek.state().downloads.is_empty());
    let end = Instant::now() + LONG;
    while listener.waiting_files() > 0 {
        assert!(Instant::now() < end, "leftovers stay");
        thread::sleep(TICK);
    }
    assert!(!listener.saved("").exists());
}

#[test]
fn a_wrong_password_and_no_server_say_so() {
    let pretend = Pretend::start(vec![]);
    let listener = Listener::new(pretend.port);
    assert!(!listener.soulseek.sign_in("", PASSWORD, true));
    assert!(!listener.soulseek.search("song"));
    assert!(listener.soulseek.sign_in("listener", "wrong", true));
    let state = listener.until("refused", |s| s.problem.is_some());
    assert_eq!(state.problem, Some(SoulseekProblem::Password));
    assert_eq!(state.connection, SoulseekConnection::SignedOut);
    assert!(!state.remembered);
    listener.soulseek.sign_in("listener", PASSWORD, false);
    let state = listener.until("online", |s| s.connection == SoulseekConnection::Online);
    assert_eq!((state.problem, &*state.name), (None, "listener"));
    listener.soulseek.sign_out();
    let state = listener.soulseek.state();
    assert_eq!(state.connection, SoulseekConnection::SignedOut);
    assert_eq!(state.name, "");
}

#[test]
fn another_program_with_the_same_account_ends_this_one() {
    let pretend = Pretend::start(vec![]);
    let first = Listener::online(pretend.port);
    let second = Listener::online(pretend.port);
    first.until("replaced", |s| {
        s.connection == SoulseekConnection::Elsewhere
    });
    // It must not come back by itself, or the two would push each other out forever.
    thread::sleep(Duration::from_secs(1));
    let state = |l: &Listener| l.soulseek.state().connection;
    assert_eq!(state(&first), SoulseekConnection::Elsewhere);
    assert_eq!(state(&second), SoulseekConnection::Online);
}

#[test]
fn downloads_outlast_a_lost_connection_and_a_restart() {
    let pretend = Pretend::start(vec![person("friend", &[("song.mp3", Manner::Queues)])]);
    let listener = Listener::online(pretend.port);
    listener.get(&listener.found("song", 1)[0]);
    listener.state_of(TransferState::Queued);
    pretend.drop_everyone();
    listener.until("reconnecting", |s| {
        s.connection == SoulseekConnection::Reconnecting
    });
    listener.state_of(TransferState::Waiting);
    listener.until("back", |s| s.connection == SoulseekConnection::Online);
    listener.state_of(TransferState::Queued);
    let Listener {
        soulseek: old,
        landed,
        dir,
    } = listener;
    old.sign_out();
    drop(old);

    fs::create_dir_all(dir.path().join("incoming/999")).unwrap();
    pretend.world().people[0].files[0].1 = Manner::Sends;
    let listener = Listener {
        soulseek: soulseek(pretend.port, dir.path(), &landed),
        landed,
        dir,
    };
    listener.state_of(TransferState::Waiting);
    assert!(!listener.dir.path().join("incoming/999").exists());
    listener.soulseek.sign_in("listener", PASSWORD, false);
    listener.state_of(TransferState::Done);
}

#[test]
fn only_chosen_folders_are_shared() {
    let pretend = Pretend::start(vec![]);
    let listener = Listener::online(pretend.port);
    let folder = listener.dir.path().join("Mine");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join("song.mp3"), "not really").unwrap();
    assert_eq!(listener.soulseek.state().shared_files, 0);
    assert!(listener.soulseek.share(vec![folder.clone()]));
    listener.until("shared", |s| s.shared_files == 1);
    assert!(listener.soulseek.share(vec![]));
    listener.until("stopped sharing", |s| s.shared_files == 0);
    let end = Instant::now() + LONG;
    while pretend.world().shared.last() != Some(&(0, 0)) || pretend.world().shared.len() < 3 {
        assert!(Instant::now() < end, "{:?}", pretend.world().shared);
        thread::sleep(TICK);
    }

    let home = listener.dir.path().join("home");
    for path in ["home/Music", "home/AppData/Roaming/x", "home/.ssh"] {
        fs::create_dir_all(listener.dir.path().join(path)).unwrap();
    }
    assert!(shareable(&home.join("Music"), &home));
    let root = home.ancestors().last().unwrap();
    for no in [
        &home,
        listener.dir.path(),
        root,
        &home.join("AppData/Roaming/x"),
        &home.join(".ssh"),
        &home.join("missing"),
    ] {
        assert!(!shareable(no, &home), "{}", no.display());
    }
}

/// Not a test: a pretend Soulseek to try the page with. Start it with
/// `cargo test pretend_soulseek -- --ignored`, then Soulgem with
/// `SOULGEM_PRETEND_SOULSEEK=22420`. `SOULGEM_PRETEND_SONG` names the song that every
/// download turns out to be. Any name works, with the password "right".
#[test]
#[ignore = "runs until it is stopped"]
fn pretend_soulseek() {
    let mut people = vec![];
    let homes = [
        ("quiet_fan", "flac", Manner::Slowly),
        ("tape_trader_92", "mp3", Manner::Slowly),
        ("Vinyl Ripper", "flac", Manner::Queues),
        ("nightowl", "mp3", Manner::Refuses),
        ("late_riser", "mp3", Manner::Slowly),
    ];
    let albums = [
        ("Pretend Band", "First Album (2001)", 11),
        ("Pretend Band", "Second Album (2004)", 9),
        ("Pretend Band", "Live Somewhere (2007)\\CD1", 8),
        (
            "Other Pretenders",
            "A Rather Long Album Name That Hardly Fits Anywhere (Deluxe Edition)",
            14,
        ),
    ];
    for (i, (name, ext, manner)) in homes.into_iter().enumerate() {
        let mut files = vec![];
        for (artist, album, songs) in &albums[..albums.len() - i % 3] {
            for n in 1..=*songs {
                files.push((
                    format!("@@{i}\\Music\\{artist}\\{album}\\{n:02} Pretend Song {n}.{ext}"),
                    manner,
                ));
            }
        }
        people.push(Person { name, files });
    }
    let server = TcpListener::bind("127.0.0.1:22420").unwrap();
    let pretend = Pretend::serve(server, people);
    if let Some(song) = std::env::var_os("SOULGEM_PRETEND_SONG") {
        pretend.world().sample = fs::read(song).unwrap();
    }
    loop {
        thread::park();
    }
}

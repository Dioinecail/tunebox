//! Finds yt-dlp and the programs it leans on: ffmpeg, and Deno or Node.js to
//! run YouTube's own scripts.
use super::{door, leash::Leash};
use serde::Serialize;
use specta::Type;
use std::{
    collections::HashSet,
    env::consts::EXE_SUFFIX,
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Arc,
    thread,
    time::Duration,
};

/// The first start after an installation can take this long.
const PATIENCE: Duration = Duration::from_secs(30);

/// Where installers put these programs when they aren't on the PATH, or when
/// they were added to it after Soulgem started.
const USUAL: [(&str, &str); 17] = [
    ("LOCALAPPDATA", "Microsoft/WinGet/Links"),
    ("LOCALAPPDATA", "Microsoft/WinGet/Packages/yt-dlp.yt-dlp*"),
    (
        "LOCALAPPDATA",
        "Microsoft/WinGet/Packages/yt-dlp.FFmpeg*/ffmpeg*/bin",
    ),
    (
        "LOCALAPPDATA",
        "Microsoft/WinGet/Packages/Gyan.FFmpeg*/ffmpeg*/bin",
    ),
    ("LOCALAPPDATA", "Microsoft/WinGet/Packages/DenoLand.Deno*"),
    ("LOCALAPPDATA", "Programs/Python/Python3*/Scripts"),
    ("APPDATA", "Python/Python3*/Scripts"),
    ("ProgramFiles", "WinGet/Links"),
    ("ProgramFiles", "Python3*/Scripts"),
    ("ProgramFiles", "nodejs"),
    ("ProgramData", "chocolatey/bin"),
    ("ProgramData", "scoop/shims"),
    ("USERPROFILE", "scoop/shims"),
    ("USERPROFILE", ".deno/bin"),
    ("USERPROFILE", ".local/bin"),
    ("HOME", ".local/bin"),
    ("HOME", ".deno/bin"),
];

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
#[serde(rename = "YouTubePart")]
pub enum Part {
    YtDlp,
    Ffmpeg,
    Deno,
}

#[derive(Clone, Debug)]
struct Program {
    path: PathBuf,
    version: String,
}

/// What is on this computer.
#[derive(Clone, Debug, Default)]
pub struct Tools {
    ytdlp: Option<Program>,
    ffmpeg: Option<Program>,
    /// What yt-dlp calls it, and where it is.
    scripts: Option<(&'static str, Program)>,
    /// Soulgem's own folder for these programs.
    home: PathBuf,
}

/// Folders that match, with a `*` at the end of a name standing for the rest.
fn expand(base: PathBuf, pattern: &str) -> Vec<PathBuf> {
    pattern
        .split('/')
        .fold(vec![base], |found, part| match part.strip_suffix('*') {
            None => found.iter().map(|dir| dir.join(part)).collect(),
            Some(start) => found
                .iter()
                .filter_map(|dir| fs::read_dir(dir).ok())
                .flatten()
                .flatten()
                .filter(|item| item.file_name().to_string_lossy().starts_with(start))
                .map(|item| item.path())
                .collect(),
        })
}

/// Soulgem's own copy comes first. It is only there if nothing else was, or if
/// the listener preferred it.
fn folders(home: &Path) -> Vec<PathBuf> {
    let mut all = vec![home.to_owned()];
    if door("SOULGEM_NO_TOOLS").is_some() {
        return all;
    }
    let beside = std::env::current_exe().ok();
    all.extend(beside.and_then(|exe| Some(exe.parent()?.to_owned())));
    all.extend(std::env::split_paths(
        &std::env::var_os("PATH").unwrap_or_default(),
    ));
    for (name, pattern) in USUAL {
        if let Some(base) = std::env::var_os(name) {
            all.extend(expand(base.into(), pattern));
        }
    }
    // A relative folder would depend on where Soulgem was started from.
    let mut seen = HashSet::new();
    all.retain(|dir| dir.is_absolute() && seen.insert(dir.clone()));
    all
}

/// The first copy that runs and says a version that will do.
fn first(folders: &[PathBuf], name: &str, ask: &[&str], least: [u32; 2]) -> Option<Program> {
    folders
        .iter()
        .map(|dir| dir.join(format!("{name}{EXE_SUFFIX}")))
        .filter(|path| path.is_file())
        .find_map(|path| {
            let mut command = Command::new(&path);
            command.args(ask).current_dir(path.parent()?);
            let version = match Arc::new(Leash::default()).ask(&mut command, PATIENCE) {
                Ok((status, text, _)) if status.success() => version(&text)?,
                answer => {
                    tracing::warn!(?path, ?answer, "Can't use this program");
                    return None;
                }
            };
            (numbers(&version) >= least).then_some(Program { path, version })
        })
}

/// "deno 2.9.10 (stable…", "v24.22.1", "2026.12.12" and
/// "ffmpeg version 9.0.1-full…" all say it in the first line.
fn version(text: &str) -> Option<String> {
    let line = text.lines().find(|line| !line.trim().is_empty())?;
    let words = line.split_whitespace().take(3);
    let word = words
        .clone()
        .find(|word| {
            word.trim_start_matches('v')
                .starts_with(|c: char| c.is_ascii_digit())
        })
        // Builds straight from the source are named after a commit.
        .or_else(|| words.last())?;
    Some(word.trim_start_matches('v').chars().take(40).collect())
}

fn numbers(version: &str) -> [u32; 2] {
    let mut parts = version.split('.').map(|n| n.parse().unwrap_or(0));
    [(); 2].map(|()| parts.next().unwrap_or(0))
}

impl Tools {
    /// Takes a second or two, since it starts every program once.
    pub fn find(home: &Path) -> Self {
        let _ = fs::create_dir_all(home);
        let folders = folders(home);
        thread::scope(|scope| {
            let ytdlp = scope.spawn(|| {
                let ask = ["--ignore-config", "--version"];
                first(&folders, "yt-dlp", &ask, [2025, 11])
                    // An old one can still search, and the page says it is old.
                    .or_else(|| first(&folders, "yt-dlp", &ask, [0, 0]))
            });
            let ffmpeg = scope.spawn(|| first(&folders, "ffmpeg", &["-version"], [0, 0]));
            // The oldest versions that yt-dlp accepts.
            let scripts = first(&folders, "deno", &["--version"], [2, 3])
                .map(|program| ("deno", program))
                .or_else(|| {
                    first(&folders, "node", &["--version"], [22, 0])
                        .map(|program| ("node", program))
                });
            Self {
                ytdlp: ytdlp.join().ok().flatten(),
                ffmpeg: ffmpeg.join().ok().flatten(),
                scripts,
                home: home.to_owned(),
            }
        })
    }

    pub fn version(&self) -> Option<&str> {
        self.ytdlp.as_ref().map(|program| &*program.version)
    }

    /// Soulgem installed this yt-dlp, so it may also replace it.
    pub fn own(&self) -> bool {
        self.ytdlp
            .as_ref()
            .is_some_and(|program| program.path.starts_with(&self.home))
    }

    pub fn missing(&self) -> Vec<Part> {
        [
            (Part::YtDlp, self.ytdlp.is_none()),
            (Part::Ffmpeg, self.ffmpeg.is_none()),
            (Part::Deno, self.scripts.is_none()),
        ]
        .into_iter()
        .filter_map(|(part, gone)| gone.then_some(part))
        .collect()
    }

    /// yt-dlp with everything that is the same for a search and a download.
    pub fn command(&self) -> Option<Command> {
        let mut command = Command::new(&self.ytdlp.as_ref()?.path);
        #[cfg(test)]
        super::tests::disguise(&mut command);
        command
            // It looks for other programs in the folder it is started in.
            .current_dir(&self.home)
            .env("PYTHONUTF8", "1")
            .env("PYTHONIOENCODING", "utf-8")
            .args(["--ignore-config", "--encoding", "utf-8"])
            .args(["--color", "never", "--no-playlist"])
            .args(["--socket-timeout", "20", "--no-js-runtimes"]);
        if let Some((name, program)) = &self.scripts {
            command
                .arg("--js-runtimes")
                .arg(format!("{name}:{}", program.path.display()));
        }
        if let Some(program) = &self.ffmpeg {
            command.arg("--ffmpeg-location").arg(&program.path);
        }
        Some(command)
    }

    #[cfg(test)]
    pub fn pretend(home: &Path) -> Self {
        let program = Program {
            path: std::env::current_exe().unwrap(),
            version: "2026.01.01".into(),
        };
        Self {
            ytdlp: Some(program.clone()),
            ffmpeg: Some(program.clone()),
            scripts: Some(("deno", program)),
            home: home.to_owned(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn versions_are_read_from_what_the_programs_say() {
        for (text, expected, parts) in [
            ("2026.12.12\n", "2026.12.12", [2026, 12]),
            ("v24.22.1\n", "24.22.1", [24, 22]),
            ("deno 2.9.10 (stable, release)\nv8 14\n", "2.9.10", [2, 9]),
            (
                "ffmpeg version 9.0.1-full_build-www.gyan.dev Copyright (c)\n",
                "9.0.1-full_build-www.gyan.dev",
                [9, 0],
            ),
            (
                "ffmpeg version N-121000-gabcdef Copyright (c)\n",
                "N-121000-gabcdef",
                [0, 0],
            ),
        ] {
            let found = version(text).unwrap();
            assert_eq!(found, expected);
            assert_eq!(numbers(&found), parts);
        }
        assert_eq!(version("\n"), None);
    }

    #[test]
    fn programs_are_found_in_folders_with_a_version_in_their_name() {
        let dir = tempfile::tempdir().unwrap();
        for name in ["Python313/Scripts", "Python39/Scripts", "Launcher"] {
            fs::create_dir_all(dir.path().join(name)).unwrap();
        }
        let mut found = expand(dir.path().into(), "Python3*/Scripts");
        found.sort();
        let expected = ["Python313", "Python39"].map(|n| dir.path().join(n).join("Scripts"));
        assert_eq!(found, expected);
        assert!(expand(dir.path().into(), "Gone/Python3*/Scripts").is_empty());
        // Something else with the right name doesn't stop the search.
        fs::write(dir.path().join(format!("yt-dlp{EXE_SUFFIX}")), "no program").unwrap();
        assert!(first(&[dir.path().into()], "yt-dlp", &["--version"], [0, 0]).is_none());
    }

    #[test]
    #[ignore = "needs yt-dlp"]
    fn what_is_installed_here_is_found() {
        let home = tempfile::tempdir().unwrap();
        let tools = Tools::find(home.path());
        println!("{tools:#?}\nmissing {:?}", tools.missing());
        assert!(tools.version().is_some() && !tools.own());
    }
}

//! Gets yt-dlp, ffmpeg and Deno from the people who make them, for Soulgem
//! alone. Nothing is unpacked or started before its checksum is right.
use super::{super::web, Problem, leash::Leash, tools::Part};
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Only these are ever fetched, and only for 64-bit Windows.
pub const AUTOMATIC: bool = cfg!(all(windows, target_arch = "x86_64"));

const MOST_SUMS: u64 = 256 * 1024;
/// Several times what they need today.
const MOST_FILE: u64 = 600 * 1024 * 1024;
const MOST_PROGRAM: u64 = 800 * 1024 * 1024;
const LEFTOVER: &str = ".setup-";

struct Source {
    /// The project's address on GitHub.
    project: &'static str,
    file: &'static str,
    sums: &'static str,
    /// What to take from a ZIP, and what to call it.
    programs: &'static [(&'static str, &'static str)],
    /// What to say before asking anyone.
    megabytes: u32,
}

const YTDLP: Source = Source {
    project: "yt-dlp/yt-dlp",
    file: "yt-dlp.exe",
    sums: "SHA2-256SUMS",
    programs: &[],
    megabytes: 24,
};
const FFMPEG: Source = Source {
    project: "yt-dlp/FFmpeg-Builds",
    file: "ffmpeg-master-latest-win64-gpl.zip",
    sums: "checksums.sha256",
    programs: &[
        (
            "ffmpeg-master-latest-win64-gpl/bin/ffmpeg.exe",
            "ffmpeg.exe",
        ),
        (
            "ffmpeg-master-latest-win64-gpl/bin/ffprobe.exe",
            "ffprobe.exe",
        ),
    ],
    megabytes: 208,
};
const DENO: Source = Source {
    project: "denoland/deno",
    file: "deno-x86_64-pc-windows-msvc.zip",
    sums: "deno-x86_64-pc-windows-msvc.zip.sha256sum",
    programs: &[("deno.exe", "deno.exe")],
    megabytes: 44,
};

fn source(part: Part) -> &'static Source {
    match part {
        Part::YtDlp => &YTDLP,
        Part::Ffmpeg => &FFMPEG,
        Part::Deno => &DENO,
    }
}

pub fn megabytes(part: Part) -> u32 {
    source(part).megabytes
}

/// How far a part is, in bytes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    Downloading { done: u64, total: u64 },
    Unpacking,
}

/// Remove what an interrupted setup left behind, and old copies that were
/// still in use when they were replaced.
pub fn tidy(home: &Path) {
    for item in fs::read_dir(home).into_iter().flatten().flatten() {
        if item.file_name().to_string_lossy().starts_with(LEFTOVER) {
            let _ = fs::remove_dir_all(item.path());
        }
    }
}

/// Fetch one part and put it into `home`. False if the newest version was
/// already there.
pub fn install(
    github: &str,
    home: &Path,
    part: Part,
    leash: &Leash,
    mut step: impl FnMut(Step),
) -> Result<bool, Problem> {
    let source = source(part);
    let address = |file| {
        format!(
            "{github}/{}/releases/latest/download/{file}",
            source.project
        )
    };
    let stopped = || leash.is_cut();
    let sums = web::read(&address(source.sums), MOST_SUMS, &stopped)?;
    let sums = String::from_utf8_lossy(&sums);
    let expected = listed(&sums, source.file).ok_or(Problem::Damaged)?;
    if source.programs.is_empty()
        && web::checksum(&home.join(source.file)).is_ok_and(|sum| sum == expected)
    {
        return Ok(false);
    }

    fs::create_dir_all(home)?;
    // Deleted at the end, whatever happens.
    let stage = tempfile::Builder::new().prefix(LEFTOVER).tempdir_in(home)?;
    let path = stage.path().join("download.part");
    web::save(
        &address(source.file),
        MOST_FILE,
        &expected,
        &path,
        &stopped,
        |done, total| step(Step::Downloading { done, total }),
    )?;

    if source.programs.is_empty() {
        replace(&path, home, source.file, stage.path())?;
        return Ok(true);
    }
    step(Step::Unpacking);
    for (member, name) in source.programs {
        unpack(&path, member, &stage.path().join(name), leash)?;
    }
    for (_, name) in source.programs {
        replace(&stage.path().join(name), home, name, stage.path())?;
    }
    Ok(true)
}

/// Swap in a new program. Windows lets one that is running move away, but not
/// be replaced.
fn replace(new: &Path, home: &Path, name: &str, stage: &Path) -> io::Result<()> {
    let target = home.join(name);
    let old = stage.join(format!("{name}.old"));
    let had = target.exists();
    if had {
        fs::rename(&target, &old)?;
    }
    fs::rename(new, &target).inspect_err(|_| {
        if had {
            let _ = fs::rename(&old, &target);
        }
    })
}

/// Take a single program out of a ZIP with the tar that Windows has. It only
/// prints the bytes, so nothing in the archive decides where they go.
fn unpack(archive: &Path, member: &str, target: &Path, leash: &Leash) -> Result<(), Problem> {
    let system = std::env::var_os("SystemRoot").ok_or(Problem::Failed)?;
    let mut child = leash.start(
        Command::new(PathBuf::from(system).join("System32").join("tar.exe"))
            .arg("-xOf")
            .arg(archive)
            .arg(member)
            .stdin(Stdio::null())
            .stdout(Stdio::piped())
            .stderr(Stdio::null()),
    )?;
    let pipe = child.stdout.take().ok_or(Problem::Failed)?;
    let mut file = fs::File::create_new(target)?;
    let size = io::copy(&mut pipe.take(MOST_PROGRAM + 1), &mut file)?;
    let status = child.wait()?;
    if leash.is_cut() {
        return Err(Problem::Failed);
    }
    if !status.success() || size == 0 || size > MOST_PROGRAM {
        tracing::warn!(member, size, %status, "Can't unpack this program");
        return Err(Problem::Damaged);
    }
    Ok(file.sync_all()?)
}

/// The checksum that a list gives for a file.
fn listed(sums: &str, file: &str) -> Option<String> {
    let sum = |word: &str| {
        (word.len() == 64 && word.bytes().all(|b| b.is_ascii_hexdigit()))
            .then(|| word.to_ascii_lowercase())
    };
    let plain = sums.lines().find_map(|line| {
        let (first, name) = line.trim().split_once(char::is_whitespace)?;
        (name.trim_start().trim_start_matches('*') == file).then(|| sum(first))?
    });
    // Deno's comes from PowerShell, as "Hash : …" and "Path : C:\…\file".
    let field = |name: &str| {
        sums.lines().find_map(|line| {
            let (key, value) = line.split_once(':')?;
            (key.trim() == name).then(|| value.trim())
        })
    };
    plain.or_else(|| {
        let path = field("Path")?;
        (path.rsplit(['\\', '/']).next() == Some(file)).then(|| sum(field("Hash")?))?
    })
}

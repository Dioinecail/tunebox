//! How a new version takes the place of the one that is running.
use std::{
    fs,
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Command, Stdio},
};

/// Only 64-bit Windows has releases.
const RELEASED: bool = cfg!(all(windows, target_arch = "x86_64"));
/// Where the program is in the portable ZIP.
const MEMBER: &str = "Soulgem/soulgem.exe";
const MOST_PROGRAM: u64 = 500 * 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Installed,
    Portable,
    /// Built from source, or copied out of its folder. It can't replace itself.
    Unknown,
}

impl Kind {
    pub fn of(identifier: &str, exe: &Path) -> Self {
        if !RELEASED {
            Self::Unknown
        } else if identifier.ends_with(".portable") {
            Self::Portable
        } else if exe.with_file_name("uninstall.exe").is_file() {
            Self::Installed
        } else {
            Self::Unknown
        }
    }

    /// What a release calls the file for this kind of copy.
    pub fn file(self, version: &str) -> Option<String> {
        match self {
            Self::Installed => Some(format!("Soulgem_{version}_x64-setup.exe")),
            Self::Portable => Some(format!("Soulgem_{version}_x64-portable.zip")),
            Self::Unknown => None,
        }
    }
}

/// Start an installer that outlives Soulgem.
pub fn launch(installer: &Path, options: &[&str]) -> io::Result<()> {
    Command::new(installer)
        .args(options)
        .current_dir(std::env::temp_dir())
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(drop)
}

fn beside(exe: &Path, ending: &str) -> PathBuf {
    exe.with_extension(ending)
}

/// Take the program out of the ZIP and swap it in. Windows lets a running program
/// move away, but not be replaced.
pub fn swap(zip: &Path, exe: &Path) -> io::Result<()> {
    let (new, old) = (beside(exe, "new"), beside(exe, "old"));
    unpack(zip, &new).inspect_err(|_| {
        let _ = fs::remove_file(&new);
    })?;
    if old.exists() {
        fs::remove_file(&old)?;
    }
    fs::rename(exe, &old)?;
    fs::rename(&new, exe).inspect_err(|_| {
        let _ = fs::rename(&old, exe);
    })
}

/// Remove the program that `swap` moved away.
pub fn tidy(exe: &Path) {
    for ending in ["old", "new"] {
        let _ = fs::remove_file(beside(exe, ending));
    }
}

/// Windows has a tar that reads ZIPs. It only prints the bytes, so nothing in the
/// archive decides where they go.
fn unpack(zip: &Path, target: &Path) -> io::Result<()> {
    let system = std::env::var_os("SystemRoot").ok_or(io::ErrorKind::NotFound)?;
    let mut command = Command::new(PathBuf::from(system).join("System32").join("tar.exe"));
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        command.creation_flags(CREATE_NO_WINDOW);
    }
    let mut child = command
        .arg("-xOf")
        .arg(zip)
        .arg(MEMBER)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()?;
    let pipe = child.stdout.take().ok_or(io::ErrorKind::BrokenPipe)?;
    let mut file = fs::File::create(target)?;
    let size = io::copy(&mut pipe.take(MOST_PROGRAM + 1), &mut file)?;
    let status = child.wait()?;
    file.sync_all()?;
    drop(file);
    let mut start = [0; 2];
    fs::File::open(target)?.read_exact(&mut start)?;
    if status.success() && size <= MOST_PROGRAM && &start == b"MZ" {
        Ok(())
    } else {
        Err(io::ErrorKind::InvalidData.into())
    }
}

/// Windows ends every program soon, so nothing long may start now.
pub fn shutting_down() -> bool {
    #[cfg(windows)]
    {
        use windows::Win32::UI::WindowsAndMessaging::{GetSystemMetrics, SM_SHUTTINGDOWN};
        unsafe { GetSystemMetrics(SM_SHUTTINGDOWN) != 0 }
    }
    #[cfg(not(windows))]
    false
}

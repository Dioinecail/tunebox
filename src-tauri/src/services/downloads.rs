//! What every download source shares: where files go and what they may be called.
//! Names come from strangers, so nothing here trusts them.
use crate::{error::AppError, services::settings::Settings};
use std::{
    fs,
    io::{self, ErrorKind},
    path::{Path, PathBuf},
};

pub const MUSIC: &str = "download_folder";
pub const VIDEOS: &str = "video_folder";
/// Leaves room for the folders before it within what Windows allows.
const LONGEST: usize = 120;

/// The folder the listener chose for `kind`, or one of our own in `usual`.
pub fn folder(settings: &Settings, kind: &str, usual: &Path) -> Result<PathBuf, AppError> {
    Ok(settings
        .get(kind)?
        .map_or_else(|| usual.join("Soulgem"), PathBuf::from))
}

pub fn choose_folder(settings: &Settings, kind: &str, folder: &Path) -> Result<(), AppError> {
    let path = folder
        .to_str()
        .filter(|_| folder.is_absolute())
        .ok_or(AppError::InvalidFolder)?;
    settings.set(kind, Some(path))
}

/// One file or folder name that Windows accepts and that can't lead anywhere else.
pub fn safe_name(name: &str) -> String {
    let clean: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let clean = clean.trim().trim_end_matches(['.', ' ']);
    let (stem, ext) = match clean.rsplit_once('.') {
        Some((stem, ext)) if !stem.is_empty() && ext.len() <= 5 => (stem, Some(ext)),
        _ => (clean, None),
    };
    let mut stem: String = stem.chars().take(LONGEST).collect();
    stem.truncate(stem.trim_end_matches(['.', ' ']).len());
    let device = stem.split('.').next().unwrap_or_default().trim_end();
    let device = device.to_ascii_uppercase();
    let numbered = |kind: &str| {
        device
            .strip_prefix(kind)
            .is_some_and(|n| n.chars().count() == 1 && n != "0")
    };
    if ["CON", "PRN", "AUX", "NUL"].contains(&&*device) || numbered("COM") || numbered("LPT") {
        stem.insert(0, '_');
    }
    if stem.is_empty() {
        stem.push_str("Untitled");
    }
    match ext {
        Some(ext) => format!("{stem}.{ext}"),
        None => stem,
    }
}

/// Move a finished file to where it belongs. Never replaces a file that is there:
/// the new one gets a number.
pub fn settle(finished: &Path, folder: &Path, name: &str) -> io::Result<PathBuf> {
    fs::create_dir_all(folder)?;
    let name = safe_name(name);
    let (stem, ext) = match name.rsplit_once('.') {
        Some((stem, ext)) => (stem, format!(".{ext}")),
        None => (&*name, String::new()),
    };
    for n in 1..1000 {
        let target = folder.join(match n {
            1 => name.clone(),
            n => format!("{stem} ({n}){ext}"),
        });
        // Claims the name, so that two downloads can't pick the same one.
        match fs::File::create_new(&target) {
            Ok(_) => {}
            Err(e) if e.kind() == ErrorKind::AlreadyExists => continue,
            Err(e) => return Err(e),
        }
        let moved = fs::rename(finished, &target).or_else(|_| {
            // Another drive. The library ignores the copy until it is complete.
            let part = target.with_file_name(format!("{name}.{n}.part"));
            fs::copy(finished, &part)
                .and_then(|_| fs::rename(&part, &target))
                .inspect_err(|_| drop(fs::remove_file(&part)))?;
            let _ = fs::remove_file(finished);
            Ok(())
        });
        if let Err(e) = moved {
            let _ = fs::remove_file(&target);
            return Err(e);
        }
        return Ok(target);
    }
    Err(ErrorKind::AlreadyExists.into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_from_strangers_stay_in_their_folder() {
        for (name, safe) in [
            ("01 - Song.flac", "01 - Song.flac"),
            ("..\\..\\evil.mp3", ".._.._evil.mp3"),
            ("C:evil.mp3", "C_evil.mp3"),
            ("song.mp3:stream", "song.mp3_stream"),
            ("Why? \"Because\".mp3", "Why_ _Because_.mp3"),
            ("con.mp3", "_con.mp3"),
            ("LPT1", "_LPT1"),
            ("Company.mp3", "Company.mp3"),
            ("..", "Untitled"),
            ("  ", "Untitled"),
            ("Album. . .", "Album"),
            ("a\0b\n.ogg", "a_b_.ogg"),
        ] {
            assert_eq!(safe_name(name), safe, "{name:?}");
            let path = Path::new("C:\\Music").join(safe_name(name));
            assert_eq!(path.parent(), Some(Path::new("C:\\Music")));
        }
        let long = safe_name(&format!("{}.flac", "ü".repeat(400)));
        assert!(long.chars().count() <= LONGEST + 5 && long.ends_with(".flac"));
    }

    #[test]
    fn a_finished_file_never_replaces_another() {
        let dir = tempfile::tempdir().unwrap();
        let folder = dir.path().join("Music").join("Album");
        for (i, name) in ["Song.mp3", "Song (2).mp3", "Song (3).mp3"]
            .iter()
            .enumerate()
        {
            let finished = dir.path().join("finished");
            fs::write(&finished, [i as u8]).unwrap();
            let path = settle(&finished, &folder, "Song.mp3").unwrap();
            assert_eq!(path, folder.join(name));
            assert_eq!(fs::read(path).unwrap(), [i as u8]);
            assert!(!finished.exists());
        }
        assert!(settle(&dir.path().join("gone"), &folder, "New.mp3").is_err());
        assert_eq!(fs::read_dir(folder).unwrap().count(), 3);
    }
}

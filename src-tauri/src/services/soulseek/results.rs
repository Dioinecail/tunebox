//! Turns what strangers answer into folders of songs Soulgem can play and save.
use crate::services::{downloads::safe_name, library::is_audio};
use serde::{Deserialize, Serialize};
use soulseek_rs::{SearchResult, SharedDirectory};
use specta::Type;
use std::{
    collections::{HashMap, HashSet},
    path::Path,
};

/// Plenty to pick from, and still quick to show.
const FOLDERS: usize = 300;
const FILES: usize = 4000;

/// Songs that one person keeps in one folder, usually an album.
#[derive(Clone, Serialize, Type)]
pub struct FoundFolder {
    pub user: String,
    /// Their folder as they wrote it, with the last separator.
    pub path: String,
    pub name: String,
    /// The folder around it, often the artist.
    pub parent: String,
    pub files: Vec<FoundFile>,
    /// They can send something right away.
    pub free: bool,
    /// Bytes per second they usually send.
    pub speed: f64,
}

#[derive(Clone, Serialize, Deserialize, Type)]
pub struct FoundFile {
    pub name: String,
    pub size: f64,
    pub seconds: Option<u32>,
    /// In kbps. Lossless files often don't say.
    pub bitrate: Option<u32>,
    pub rate: Option<u32>,
    pub depth: Option<u32>,
    pub lossless: bool,
}

/// Soulseek looks for whole words and is confused by punctuation. A leading `-`
/// still leaves a word out.
pub fn terms(query: &str) -> String {
    query
        .split_whitespace()
        .flat_map(|word| {
            let (minus, rest) = match word.strip_prefix('-') {
                Some(rest) if rest.starts_with(char::is_alphanumeric) => ("-", rest),
                _ => ("", word),
            };
            rest.split(|c: char| !c.is_alphanumeric())
                .filter(|w| !w.is_empty())
                .map(move |w| format!("{minus}{w}"))
        })
        .take(24)
        .collect::<Vec<_>>()
        .join(" ")
        .to_lowercase()
}

/// Their full path as (folder with its last separator, file name).
pub fn split(path: &str) -> (&str, &str) {
    path.split_at(path.rfind(['\\', '/']).map_or(0, |i| i + 1))
}

/// Only songs, and only under a name that can be saved here exactly as it is:
/// a name like `C:song.mp3` would otherwise end up somewhere else.
pub fn wanted(name: &str) -> bool {
    is_audio(Path::new(name)) && safe_name(name) == name
}

fn parts(folder: &str) -> Vec<&str> {
    folder
        .split(['\\', '/'])
        .map(str::trim)
        .filter(|part| !part.is_empty())
        .collect()
}

fn is_disc(name: &str) -> bool {
    let name = name.to_lowercase();
    ["cd", "disc", "disk"].iter().any(|kind| {
        name.strip_prefix(kind).is_some_and(|rest| {
            let rest = rest.trim_matches([' ', '-', '_', '.']);
            !rest.is_empty() && rest.len() <= 2 && rest.bytes().all(|b| b.is_ascii_digit())
        })
    })
}

/// The names to show for a folder, and the folder its songs get here. The discs
/// of an album stay together.
pub fn album(folder: &str) -> (String, String) {
    let parts = parts(folder);
    let name = parts.last().copied().unwrap_or_default();
    let above = |n: usize| {
        parts
            .len()
            .checked_sub(n)
            .map(|i| parts[i])
            .filter(|part| !part.starts_with("@@"))
            .unwrap_or_default()
    };
    if is_disc(name) && !above(2).is_empty() {
        (format!("{}\\{name}", above(2)), above(3).to_owned())
    } else {
        (name.to_owned(), above(2).to_owned())
    }
}

fn found(name: &str, size: u64, attribute: impl Fn(u32) -> Option<u32>) -> FoundFile {
    let ext = name.rsplit('.').next().unwrap_or_default();
    let lossless = ["flac", "wav", "alac"].contains(&ext.to_lowercase().as_str());
    let some = |code| attribute(code).filter(|v| *v > 0);
    FoundFile {
        name: name.to_owned(),
        size: size as f64,
        seconds: some(1),
        bitrate: some(0),
        rate: some(4),
        depth: some(5),
        lossless,
    }
}

/// Everyone's answers as folders, with the ones that can start now and sound best first.
pub fn folders(results: &[SearchResult]) -> Vec<FoundFolder> {
    let mut folders: Vec<FoundFolder> = vec![];
    let mut known: HashMap<(&str, &str), usize> = HashMap::new();
    let mut seen = HashSet::new();
    for result in results {
        for file in &result.files {
            let (path, name) = split(&file.name);
            if !wanted(name) || !seen.insert((&*result.username, &*file.name)) {
                continue;
            }
            let at = *known.entry((&result.username, path)).or_insert_with(|| {
                let (name, parent) = album(path);
                folders.push(FoundFolder {
                    user: result.username.clone(),
                    path: path.to_owned(),
                    name,
                    parent,
                    files: vec![],
                    free: result.slots > 0,
                    speed: f64::from(result.speed),
                });
                folders.len() - 1
            });
            folders[at].files.push(found(name, file.size, |code| {
                file.attribs.get(&code).copied()
            }));
        }
    }
    let quality = |folder: &FoundFolder| {
        let good = |f: &FoundFile| f.lossless || f.bitrate.is_some_and(|b| b >= 256);
        if folder.files.iter().all(|f| f.lossless) {
            2
        } else {
            i32::from(folder.files.iter().all(good))
        }
    };
    folders.sort_by(|a, b| {
        (b.free, quality(b))
            .cmp(&(a.free, quality(a)))
            .then(b.speed.total_cmp(&a.speed))
    });
    folders.truncate(FOLDERS);
    let mut left = FILES;
    folders.retain_mut(|folder| {
        folder.files.sort_by_cached_key(|f| f.name.to_lowercase());
        folder.files.truncate(left);
        left -= folder.files.len();
        !folder.files.is_empty()
    });
    folders
}

/// The songs of one folder, from the list its owner sent.
pub fn whole_folder(directories: &[SharedDirectory], folder: &str) -> Vec<FoundFile> {
    let folder = folder.trim_end_matches(['\\', '/']);
    let mut files: Vec<_> = directories
        .iter()
        .filter(|d| d.name.trim_end_matches(['\\', '/']) == folder)
        .flat_map(|d| &d.files)
        .filter(|f| wanted(&f.name))
        .take(FILES)
        .map(|f| {
            found(&f.name, f.size, |code| {
                f.attributes
                    .iter()
                    .find(|(c, _)| *c == code)
                    .map(|(_, value)| *value)
            })
        })
        .collect();
    files.sort_by_cached_key(|f| f.name.to_lowercase());
    files
}

#[cfg(test)]
mod tests {
    use super::*;
    use soulseek_rs::File;

    fn result(user: &str, slots: u8, speed: u32, files: &[(&str, &[(u32, u32)])]) -> SearchResult {
        SearchResult {
            token: 1,
            files: files
                .iter()
                .map(|(name, attribs)| File {
                    username: user.into(),
                    name: (*name).into(),
                    size: 1000,
                    attribs: attribs.iter().copied().collect(),
                })
                .collect(),
            slots,
            speed,
            username: user.into(),
        }
    }

    #[test]
    fn words_reach_soulseek_without_punctuation() {
        for (typed, sent) in [
            ("AC/DC - Back in Black!", "ac dc back in black"),
            ("Jay-Z  (live)", "jay z live"),
            ("don't -live -(demo)", "don t -live demo"),
            ("Sigur Rós ágætis", "sigur rós ágætis"),
            ("— ... -", ""),
        ] {
            assert_eq!(terms(typed), sent, "{typed}");
        }
    }

    #[test]
    fn songs_become_albums_and_nothing_else_gets_through() {
        let found = folders(&[
            result(
                "slow",
                0,
                9_000_000,
                &[("Music\\Band\\Album\\01 Song.flac", &[(1, 200)])],
            ),
            result(
                "quick",
                1,
                500,
                &[
                    ("@@abc\\Band\\Album\\02 Two.mp3", &[(0, 320), (1, 180)]),
                    ("@@abc\\Band\\Album\\01 One.mp3", &[(0, 320), (1, 200)]),
                    ("@@abc\\Band\\Album\\01 One.mp3", &[(0, 320)]),
                    ("@@abc\\Band\\Album\\cover.jpg", &[]),
                    ("@@abc\\Band\\Album\\setup.exe", &[]),
                    ("@@abc\\Band\\Album\\song.mp3.exe", &[]),
                    ("@@abc\\Band\\Album\\C:03 Three.mp3", &[]),
                    ("@@abc\\Band\\Album\\Why?.mp3", &[]),
                    ("@@abc\\Band\\Album\\CD1\\01 One.mp3", &[(0, 128)]),
                ],
            ),
        ]);
        let shown: Vec<_> = found
            .iter()
            .map(|f| (&*f.user, &*f.parent, &*f.name, f.files.len(), f.free))
            .collect();
        assert_eq!(
            shown,
            [
                ("quick", "Band", "Album", 2, true),
                ("quick", "Band", "Album\\CD1", 1, true),
                ("slow", "Band", "Album", 1, false),
            ]
        );
        assert_eq!(found[0].files[0].name, "01 One.mp3");
        assert_eq!(found[0].files[0].bitrate, Some(320));
        assert_eq!(
            format!("{}{}", found[0].path, found[0].files[0].name),
            "@@abc\\Band\\Album\\01 One.mp3"
        );
        assert!(found[2].files[0].lossless);
    }

    #[test]
    fn a_folder_without_folders_around_it_still_has_a_name() {
        assert_eq!(album("@@abc\\Album\\"), ("Album".into(), String::new()));
        assert_eq!(album("CD 2\\"), ("CD 2".into(), String::new()));
        assert_eq!(album(""), (String::new(), String::new()));
        assert_eq!(split("song.mp3"), ("", "song.mp3"));
    }
}

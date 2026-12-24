//! MusicBee keeps each playlist in a small .mbp file: a version, a line of
//! settings, a few numbers, then the path of every song.
use super::{AppError, Library, Result};
use crate::services::library::metadata;
use serde::Serialize;
use specta::Type;
use std::{fs, path::Path};

const MAX_BYTES: u64 = 16 * 1024 * 1024;

#[derive(Debug, Serialize, Type)]
pub struct MusicBeePlaylist {
    pub path: String,
    pub name: String,
    pub songs: u32,
    /// Songs whose file is where the playlist says.
    pub found: u32,
    /// Filled by rules that only MusicBee can follow.
    pub automatic: bool,
    /// A playlist with this name exists already.
    pub exists: bool,
}

struct Reader<'a>(&'a [u8]);

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Option<&'a [u8]> {
        let (head, rest) = self.0.split_at_checked(n)?;
        self.0 = rest;
        Some(head)
    }

    fn int(&mut self) -> Option<i32> {
        Some(i32::from_le_bytes(self.take(4)?.try_into().ok()?))
    }

    /// Text led by its length, seven bits to a byte.
    fn text(&mut self) -> Option<&'a str> {
        let mut length = 0usize;
        for shift in (0..28).step_by(7) {
            let byte = self.take(1)?[0];
            length |= usize::from(byte & 127) << shift;
            if byte < 128 {
                return std::str::from_utf8(self.take(length)?).ok();
            }
        }
        None
    }
}

fn exact(bytes: &[u8]) -> Option<Vec<String>> {
    let mut file = Reader(bytes);
    (1..=99).contains(&file.int()?).then_some(())?;
    file.text()?;
    file.take(2 + 12)?;
    let count = usize::try_from(file.int()?).ok()?;
    let mut songs = Vec::new();
    for _ in 0..count {
        songs.push(file.text()?.to_owned());
        file.int()?;
    }
    file.0.is_empty().then_some(songs)
}

/// Other versions may arrange the start differently. The paths still stand out.
fn search(bytes: &[u8]) -> Vec<String> {
    let mut songs = Vec::new();
    let mut at = 0;
    while at < bytes.len() {
        let mut rest = Reader(&bytes[at..]);
        match rest.text() {
            Some(text)
                if text.get(1..3) == Some(":\\")
                    && metadata::supported(Path::new(text))
                    && !text.chars().any(char::is_control) =>
            {
                songs.push(text.to_owned());
                at = bytes.len() - rest.0.len();
            }
            _ => at += 1,
        }
    }
    songs
}

pub(super) fn songs(file: &Path) -> Result<Vec<String>> {
    if fs::metadata(file)?.len() > MAX_BYTES {
        return Err(AppError::InvalidFile);
    }
    let bytes = fs::read(file)?;
    Ok(exact(&bytes).unwrap_or_else(|| search(&bytes)))
}

fn collect(dir: &Path, depth: u32, found: &mut Vec<MusicBeePlaylist>) {
    let mut items: Vec<_> = fs::read_dir(dir)
        .into_iter()
        .flatten()
        .flatten()
        .map(|item| item.path())
        .collect();
    items.sort();
    for path in items {
        if path.is_dir() {
            if depth > 0 {
                collect(&path, depth - 1, found);
            }
            continue;
        }
        let kind = path.extension().and_then(|e| e.to_str()).unwrap_or("");
        let automatic = kind.eq_ignore_ascii_case("xautopf");
        if !automatic && !kind.eq_ignore_ascii_case("mbp") {
            continue;
        }
        let name = path.file_stem().unwrap_or_default().to_string_lossy();
        // The queue, which MusicBee keeps beside its playlists.
        if name.eq_ignore_ascii_case("NowPlaying") {
            continue;
        }
        let list = if automatic {
            Vec::new()
        } else {
            songs(&path).unwrap_or_default()
        };
        found.push(MusicBeePlaylist {
            name: name.into_owned(),
            songs: list.len() as u32,
            found: list.iter().filter(|song| Path::new(song).is_file()).count() as u32,
            automatic,
            exists: false,
            path: path.to_string_lossy().into_owned(),
        });
    }
}

impl Library {
    pub fn musicbee_playlists(&self, dir: &Path) -> Result<Vec<MusicBeePlaylist>> {
        let mut found = Vec::new();
        collect(dir, 3, &mut found);
        let known: Vec<String> = self
            .playlists()?
            .into_iter()
            .map(|playlist| playlist.name.to_lowercase())
            .collect();
        for playlist in &mut found {
            playlist.exists = known.contains(&playlist.name.trim().to_lowercase());
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::library::tests::{open, wav};

    fn text(value: &str) -> Vec<u8> {
        let mut out = Vec::new();
        let mut length = value.len();
        while length > 127 {
            out.push(length as u8 & 127 | 128);
            length >>= 7;
        }
        out.push(length as u8);
        out.extend(value.as_bytes());
        out
    }

    fn mbp(songs: &[String]) -> Vec<u8> {
        let mut out = 4i32.to_le_bytes().to_vec();
        out.extend(text("\0\0C:\\Example\\MusicBee\\\x000\0False\0\0-20\0"));
        out.extend([4, 0]);
        for number in [-1, 0, -1, songs.len() as i32] {
            out.extend(number.to_le_bytes());
        }
        for song in songs {
            out.extend(text(song));
            out.extend((-1i32).to_le_bytes());
        }
        out
    }

    #[test]
    fn imports_a_playlist_in_order_with_repeats_and_absent_songs() {
        let dir = tempfile::tempdir().unwrap();
        // Long enough that its length takes two bytes.
        let root = dir
            .path()
            .join("Ein sehr langer Ordnername ".repeat(5).trim());
        fs::create_dir(&root).unwrap();
        let here = root.join("Zuhause – 夜.wav");
        fs::write(&here, wav()).unwrap();
        let here = here.to_string_lossy().into_owned();
        let gone = root.join("Gone.flac").to_string_lossy().into_owned();
        let share = "\\\\server\\music\\song.mp3".to_string();
        let list = [here.clone(), gone.clone(), share, here.clone()];
        let playlists = dir.path().join("Playlists");
        fs::create_dir_all(playlists.join("Folder")).unwrap();
        let file = playlists.join("Folder").join("Abend.mbp");
        fs::write(&file, mbp(&list)).unwrap();
        fs::write(playlists.join("NowPlaying.mbp"), mbp(&list)).unwrap();
        fs::write(playlists.join("Top 25.xautopf"), "<SmartPlaylist />").unwrap();
        assert_eq!(exact(&fs::read(&file).unwrap()).unwrap(), list);

        let lib = open(dir.path());
        let found = lib.musicbee_playlists(&playlists).unwrap();
        assert_eq!(found.len(), 2);
        assert_eq!(
            (
                found[0].name.as_str(),
                found[0].songs,
                found[0].found,
                found[0].exists
            ),
            ("Abend", 4, 2, false)
        );
        assert!(found[1].automatic);
        let id = lib.import_playlist(&file).unwrap();
        let entries = lib.playlist_entries(id).unwrap();
        let paths: Vec<_> = entries
            .iter()
            .map(|e| (e.path.as_str(), e.unavailable))
            .collect();
        assert_eq!(
            paths,
            [
                (here.as_str(), false),
                (gone.as_str(), true),
                (here.as_str(), false)
            ]
        );
        assert!(lib.musicbee_playlists(&playlists).unwrap()[0].exists);
        // The same name again doesn't replace the first one.
        lib.import_playlist(&file).unwrap();
        assert_eq!(lib.playlists().unwrap()[1].name, "Abend (2)");
        assert!(
            lib.import_playlist(&playlists.join("Top 25.xautopf"))
                .is_err()
        );
    }

    #[test]
    fn unknown_layouts_and_damage_do_not_break_it() {
        let songs = [
            "D:\\Musik\\Lied 1.mp3".to_string(),
            "D:\\Musik\\Lied – 2.flac".into(),
        ];
        let mut other = vec![7, 1, 2, 3, 250, 0, 9];
        for song in &songs {
            other.extend(text(song));
            other.extend([0; 7]);
        }
        assert!(exact(&other).is_none());
        assert_eq!(search(&other), songs);
        let whole = mbp(&songs);
        for end in 0..whole.len() {
            assert!(exact(&whole[..end]).is_none());
            assert!(search(&whole[..end]).len() <= songs.len());
        }
        assert_eq!(exact(&mbp(&[])), Some(Vec::new()));
        let mut lying = mbp(&songs);
        let count = 5 + text("\0\0C:\\Example\\MusicBee\\\x000\0False\0\0-20\0").len() - 1 + 2 + 12;
        lying[count..count + 4].copy_from_slice(&i32::MAX.to_le_bytes());
        assert!(exact(&lying).is_none());
    }
}

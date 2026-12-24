use super::{MAX_BYTES, metadata, stamp};
use std::{
    collections::{HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

#[derive(Default)]
pub(super) struct Folders(Mutex<HashMap<PathBuf, Arc<Listing>>>);

#[derive(Default)]
struct Listing {
    stamp: Option<(u64, i64)>,
    images: Vec<(String, PathBuf)>,
    artwork_dirs: Vec<PathBuf>,
    songs: HashSet<String>,
}

fn words(name: &str) -> String {
    name.to_lowercase()
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join(" ")
}

fn stem(path: &Path) -> String {
    words(&path.file_stem().unwrap_or_default().to_string_lossy())
}

// Accept CD2, Disc 02, disk-2, etc., but not a year or a track number.
fn disc(name: &str) -> Option<u32> {
    let mut tokens = name.split_whitespace().peekable();
    while let Some(token) = tokens.next() {
        for prefix in ["disc", "disk", "cd"] {
            if let Some(rest) = token.strip_prefix(prefix) {
                let digits = if rest.is_empty() {
                    tokens.peek().copied().unwrap_or("")
                } else {
                    rest
                };
                if let Ok(n) = digits.parse::<u32>()
                    && n > 0
                {
                    return Some(n);
                }
            }
        }
    }
    None
}

impl Listing {
    fn read(dir: &Path) -> Option<Self> {
        let mut list = Self {
            stamp: stamp(dir),
            ..Self::default()
        };
        for entry in fs::read_dir(dir).ok()?.flatten() {
            let Ok(kind) = entry.file_type() else {
                continue;
            };
            let path = entry.path();
            if kind.is_dir() {
                let name = words(&entry.file_name().to_string_lossy());
                if matches!(
                    name.as_str(),
                    "art"
                        | "artwork"
                        | "artworks"
                        | "albumart"
                        | "album art"
                        | "cover"
                        | "covers"
                        | "scans"
                ) {
                    list.artwork_dirs.push(path);
                }
            } else if kind.is_file() {
                let ext = path
                    .extension()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .to_ascii_lowercase();
                if matches!(
                    ext.as_str(),
                    "jpg" | "jpeg" | "png" | "webp" | "gif" | "bmp"
                ) {
                    list.images.push((stem(&path), path));
                } else if metadata::supported(&path) {
                    list.songs.insert(stem(&path));
                }
            }
        }
        Some(list)
    }
}

struct Track {
    song: String,
    album: String,
    folder: String,
    disc: Option<u32>,
}

impl Track {
    fn rank(&self, name: &str, songs: &HashSet<String>) -> Option<u8> {
        if !name.is_empty() && name == self.song {
            return Some(0);
        }
        let named = !name.is_empty()
            && (name == self.album
                || name == self.folder
                || (!self.album.is_empty()
                    && name
                        .strip_suffix(&self.album)
                        .is_some_and(|prefix| prefix.ends_with(' '))));
        let has = |word| name.split_whitespace().any(|part| part == word);
        if !named
            && (songs.contains(name)
                || [
                    "back",
                    "rear",
                    "tray",
                    "booklet",
                    "inlay",
                    "spine",
                    "label",
                    "logo",
                    "fanart",
                    "wallpaper",
                ]
                .into_iter()
                .any(has))
        {
            return None;
        }
        let explicit = disc(name);
        let number = explicit.or_else(|| {
            // Numbered cover sets such as cover01.png and Front-2.jpg.
            ["cover", "front", "folder"].into_iter().find_map(|prefix| {
                let suffix = name.strip_prefix(prefix)?.trim();
                (suffix.len() <= 2).then(|| suffix.parse().ok()).flatten()
            })
        });
        if number.is_some() && number != self.disc {
            // "Front 01" may just be the first scan of an unnumbered album.
            if self.disc.is_none() && explicit.is_none() && number == Some(1) {
                return Some(7);
            }
            return None;
        }
        let rank = if has("front") || name == "cover" || name == "frontcover" {
            1
        } else if name == "folder" || name == "albumart" || name == "album art" || named {
            2
        } else if has("cover") || has("artwork") || name.starts_with("albumart") || number.is_some()
        {
            3
        } else {
            4
        };
        Some(if number.is_some() { rank } else { rank + 4 })
    }
}

pub(super) struct Candidates {
    // Rank, distance from the track, path, file size and modification time.
    files: Vec<(u8, u8, PathBuf, u64, i64)>,
}

impl Candidates {
    pub(super) fn fingerprint(&self) -> String {
        let mut hash = blake3::Hasher::new();
        for (rank, location, path, size, time) in &self.files {
            hash.update(&[*rank, *location]);
            hash.update(path.as_os_str().as_encoded_bytes());
            hash.update(&size.to_le_bytes());
            hash.update(&time.to_le_bytes());
        }
        format!("folder:{}", hash.finalize().to_hex())
    }

    pub(super) fn ordered(&self) -> impl Iterator<Item = &Path> {
        let (known, unknown) = self.files.split_at(self.files.partition_point(|f| f.0 < 8));
        let named = known.iter().map(|f| f.2.as_path());
        // Only inspect dimensions if all stronger matches failed. For ambiguous
        // names prefer a large square scan over a landscape photo.
        let fallback = std::iter::once_with(move || {
            let mut images = Vec::new();
            for (_, location, path, ..) in unknown.iter().take(32) {
                let Ok((w, h)) = image::image_dimensions(path) else {
                    continue;
                };
                let square = u64::from(w.min(h)) * 5 >= u64::from(w.max(h)) * 4;
                if square || unknown.len() == 1 {
                    images.push((location, std::cmp::Reverse(w.min(h)), path.as_path()));
                }
            }
            images.sort();
            images.into_iter().map(|(_, _, path)| path)
        })
        .flatten();
        named.chain(fallback)
    }
}

impl Folders {
    fn listing(&self, dir: &Path) -> Option<Arc<Listing>> {
        let cached = self.0.lock().ok()?.get(dir).cloned();
        if let Some(list) = cached
            && list.stamp.is_some()
            && list.stamp == stamp(dir)
        {
            return Some(list);
        }
        let list = Arc::new(Listing::read(dir)?);
        let mut folders = self.0.lock().ok()?;
        if folders.len() >= 64 {
            folders.clear();
        }
        folders.insert(dir.to_owned(), list.clone());
        Some(list)
    }

    pub(super) fn clear(&self) {
        self.0.lock().unwrap().clear();
    }

    pub(super) fn find(&self, path: &Path, album: &str, number: Option<u32>) -> Candidates {
        let mut files = Vec::new();
        let Some(dir) = path.parent() else {
            return Candidates { files };
        };
        let folder = words(&dir.file_name().unwrap_or_default().to_string_lossy());
        let folder_disc = disc(&folder);
        let song = stem(path);
        let track = Track {
            disc: number
                .filter(|&n| n != 0)
                .or(folder_disc)
                .or_else(|| disc(&song)),
            song,
            album: words(album),
            folder,
        };
        // Only a disc subfolder justifies looking one level above the music.
        let parent = dir.parent().filter(|p| {
            folder_disc.is_some()
                && p.file_name().is_some()
                && ["cd", "disc", "disk"]
                    .iter()
                    .any(|prefix| track.folder.starts_with(prefix))
        });
        for (depth, root) in std::iter::once(dir).chain(parent).enumerate() {
            let Some(list) = self.listing(root) else {
                continue;
            };
            let subdirs = list.artwork_dirs.iter().filter_map(|p| self.listing(p));
            for folder in std::iter::once(list.clone()).chain(subdirs) {
                let location = depth as u8 * 2 + u8::from(!Arc::ptr_eq(&list, &folder));
                for (name, file) in &folder.images {
                    let Some(mut rank) = track.rank(name, &list.songs) else {
                        continue;
                    };
                    // A cover inside CD2 is specific to CD2, even if its
                    // filename is just "folder.jpg" and the parent has cover.jpg.
                    if depth == 0 && parent.is_some() && (5..8).contains(&rank) {
                        rank -= 4;
                    }
                    if let Some((size, time)) = stamp(file)
                        && (1..=MAX_BYTES).contains(&size)
                    {
                        files.push((rank, location, file.clone(), size, time));
                    }
                }
            }
        }
        // Break ties deterministically even if the filesystem changes order.
        files.sort();
        Candidates { files }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tagged_discs_album_names_and_ambiguous_images() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("Release");
        fs::create_dir(&dir).unwrap();
        let song = dir.join("01 Song.flac");
        let best = |disc| {
            Folders::default()
                .find(&song, "The Album", disc)
                .ordered()
                .next()
                .map(Path::to_path_buf)
        };
        let picture = |name: &str, w, h| {
            let path = dir.join(name);
            image::RgbImage::new(w, h).save(&path).unwrap();
            path
        };
        picture("../cover.jpg", 100, 100);
        picture("Back Cover.png", 200, 200);
        picture("Booklet 01.jpg", 200, 200);
        fs::write(dir.join("02 Other.wav"), []).unwrap();
        picture("02 Other.png", 200, 200);
        assert_eq!(best(None), None);
        let front = picture("Front-01.png", 50, 50);
        assert_eq!(best(None), Some(front.clone()));
        fs::remove_file(front).unwrap();
        let unnamed = picture("mystery.png", 90, 90);
        picture("landscape.jpg", 320, 120);
        picture("smaller.jpeg", 60, 60);
        assert_eq!(best(None), Some(unnamed));
        let album = picture("The_Album.png", 60, 60);
        assert_eq!(best(None), Some(album));
        let one = picture("cover01.png", 60, 60);
        let two = picture("The Album - Disk 02.jpg", 60, 60);
        assert_eq!(best(Some(1)), Some(one));
        assert_eq!(best(Some(2)), Some(two));
        let own = picture("01 Song.jpg", 60, 60);
        assert_eq!(best(Some(2)), Some(own));
    }
}

//! Turns what YouTube says about a video into a song's title, artist and cover.
use crate::services::online::{bare, fold};
use image::{DynamicImage, ImageReader, Limits, codecs::jpeg::JpegEncoder};
use lofty::{
    config::WriteOptions,
    picture::{MimeType, Picture, PictureType},
    prelude::*,
    probe::Probe,
    tag::{Tag, items::Timestamp},
};
use serde_json::Value;
use std::{error::Error, io::Cursor, path::Path};

#[derive(Debug, Default, PartialEq)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub year: Option<u16>,
    pub track: Option<u32>,
}

/// A channel's name without the endings that YouTube and labels add.
pub fn channel(name: &str) -> &str {
    let name = name.trim();
    let name = name.strip_suffix(" - Topic").unwrap_or(name);
    match name.strip_suffix("VEVO") {
        Some(artist) if !artist.trim().is_empty() => artist.trim(),
        _ => name,
    }
}

/// Without the words that only say it's the real one.
fn key(name: &str) -> String {
    fold(&name.to_lowercase().replace("official", ""))
}

/// Is this name the channel's, perhaps with guests?
fn same(name: &str, channel: &str) -> bool {
    let channel = key(channel);
    let guests = [" & ", ", ", " x ", " and ", " with "]
        .iter()
        .filter_map(|mark| name.to_lowercase().find(mark))
        .min();
    let lead = guests.and_then(|end| name.get(..end));
    !channel.is_empty()
        && [Some(bare(name)), lead.map(str::to_owned)]
            .iter()
            .flatten()
            .any(|name| key(name) == channel)
}

/// "Artist - Title" is only taken apart when the channel says who the artist
/// is. Otherwise it could just as well be "Title - Artist" or part of a name.
fn split<'a>(title: &'a str, channel: &str) -> Option<(&'a str, &'a str)> {
    let (at, mark) = [" - ", " – ", " — "]
        .iter()
        .filter_map(|mark| Some((title.find(mark)?, mark.len())))
        .min()?;
    let (first, rest) = (title[..at].trim(), title[at + mark..].trim());
    if first.is_empty() || rest.is_empty() {
        None
    } else if same(first, channel) {
        Some((first, rest))
    } else if same(rest, channel) {
        Some((rest, first))
    } else {
        None
    }
}

/// A title without "(Official Video)" and the like.
fn clean(title: &str) -> String {
    const SAYS: [&str; 14] = [
        "official",
        "video",
        "audio",
        "lyric",
        "lyrics",
        "visualizer",
        "visualiser",
        "hd",
        "hq",
        "4k",
        "uhd",
        "mv",
        "1080p",
        "videoclip",
    ];
    const FILLS: [&str; 6] = ["music", "with", "the", "clip", "full", "in"];
    let empty = |note: &str| {
        let note = note.to_lowercase();
        let words: Vec<_> = note
            .split(|c: char| !c.is_alphanumeric())
            .filter(|word| !word.is_empty())
            .collect();
        words.iter().any(|word| SAYS.contains(word))
            && words
                .iter()
                .all(|word| SAYS.contains(word) || FILLS.contains(word))
    };
    let mut out = String::new();
    let mut rest = title;
    while let Some(start) = rest.find(['(', '[']) {
        let close = if rest[start..].starts_with('(') {
            ')'
        } else {
            ']'
        };
        let Some(end) = rest[start..].find(close).map(|end| start + end) else {
            break;
        };
        out.push_str(&rest[..start]);
        if !empty(&rest[start + 1..end]) {
            out.push_str(&rest[start..=end]);
        }
        rest = &rest[end + 1..];
    }
    out.push_str(rest);
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.is_empty() {
        title.trim().into()
    } else {
        out
    }
}

impl Song {
    pub fn read(info: &Value, track: Option<u32>) -> Self {
        let text = |key: &str| {
            info[key]
                .as_str()
                .map(|text| text.trim().to_owned())
                .filter(|text| !text.is_empty())
        };
        let artists: Vec<String> = info["artists"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|name| Some(name.as_str()?.trim().to_owned()))
            .collect();
        let channel = channel(info["channel"].as_str().unwrap_or_default());
        let full = clean(&text("title").unwrap_or_default());
        let (artist, title) = split(&full, channel).unwrap_or((channel, &full));
        let artist = match &artists[..] {
            [] => text("artist").unwrap_or_else(|| artist.into()),
            names => names.join(", "),
        };
        let album = text("album");
        Self {
            title: text("track").unwrap_or_else(|| title.into()),
            album_artist: album.as_ref().and(artists.first().cloned()),
            album,
            artist,
            // The day of the upload says nothing about the song.
            year: info["release_year"]
                .as_u64()
                .or_else(|| text("release_date")?.get(..4)?.parse().ok())
                .and_then(|year| u16::try_from(year).ok()),
            track,
        }
    }

    pub fn file_name(&self, ext: &str) -> String {
        if self.artist.is_empty() {
            format!("{}.{ext}", self.title)
        } else {
            format!("{} - {}.{ext}", self.artist, self.title)
        }
    }

    /// Write all of this into a file that is still ours alone.
    pub fn dress(&self, path: &Path, cover: Option<Vec<u8>>) -> Result<(), Box<dyn Error>> {
        let mut audio = Probe::open(path)?.read()?;
        let mut tag = Tag::new(audio.primary_tag_type());
        tag.set_title(self.title.clone());
        if !self.artist.is_empty() {
            tag.set_artist(self.artist.clone());
        }
        if let Some(album) = &self.album {
            tag.set_album(album.clone());
        }
        if let Some(name) = &self.album_artist {
            tag.insert_text(ItemKey::AlbumArtist, name.clone());
        }
        if let Some(track) = self.track {
            tag.set_track(track);
        }
        if let Some(year) = self.year {
            tag.set_date(Timestamp {
                year,
                ..Default::default()
            });
        }
        if let Some(bytes) = cover {
            tag.push_picture(
                Picture::unchecked(bytes)
                    .pic_type(PictureType::CoverFront)
                    .mime_type(MimeType::Jpeg)
                    .build(),
            );
        }
        audio.clear();
        audio.insert_tag(tag);
        Ok(audio.save_to_path(path, WriteOptions::default())?)
    }
}

/// The middle of a video's picture as a square JPEG. For songs from YouTube
/// Music that is exactly the album cover.
pub fn square(bytes: &[u8]) -> Option<Vec<u8>> {
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let mut limits = Limits::default();
    limits.max_image_width = Some(4096);
    limits.max_image_height = Some(4096);
    reader.limits(limits);
    let image = reader.decode().ok()?;
    let (width, height) = (image.width(), image.height());
    // The older sizes are 4:3, with black bars above and below the picture.
    let side = if width * 3 == height * 4 {
        width * 9 / 16
    } else {
        width.min(height)
    };
    let image = image.crop_imm((width - side) / 2, (height - side) / 2, side, side);
    let mut jpeg = Vec::new();
    JpegEncoder::new_with_quality(&mut jpeg, 92)
        .encode_image(&DynamicImage::into_rgb8(image))
        .ok()?;
    Some(jpeg)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn titles_and_artists_are_only_split_when_it_is_safe() {
        for (channel, title, artist, song) in [
            (
                "Daft Punk",
                "Daft Punk - Digital Love (Official Video)",
                "Daft Punk",
                "Digital Love",
            ),
            (
                "DaftPunkVEVO",
                "Daft Punk – One More Time [HD]",
                "Daft Punk",
                "One More Time",
            ),
            (
                "Daft Punk",
                "Daft Punk feat. Guest - Song",
                "Daft Punk feat. Guest",
                "Song",
            ),
            (
                "Band",
                "Band & Friends - Song (Live)",
                "Band & Friends",
                "Song (Live)",
            ),
            ("Band Official", "Song - Band", "Band", "Song"),
            (
                "Band - Topic",
                "Song - 2011 Remaster",
                "Band",
                "Song - 2011 Remaster",
            ),
            // Somebody else's upload. Either half could be the artist.
            (
                "LyricsWorld",
                "Chopin - Nocturne (Lyrics)",
                "LyricsWorld",
                "Chopin - Nocturne",
            ),
            ("Band", "Bandits - Song", "Band", "Bandits - Song"),
            ("Band", "Song (Part 1)", "Band", "Song (Part 1)"),
            (
                "Band",
                "Song (The Video Game)",
                "Band",
                "Song (The Video Game)",
            ),
            ("Band", "(Official Video)", "Band", "(Official Video)"),
            ("Band", "Song (unfinished", "Band", "Song (unfinished"),
            ("", "夜に駆ける - 夜", "", "夜に駆ける - 夜"),
        ] {
            let found = Song::read(&json!({ "channel": channel, "title": title }), None);
            assert_eq!((&*found.artist, &*found.title), (artist, song), "{title}");
        }
    }

    #[test]
    fn what_a_label_says_wins() {
        let info = json!({
            "title": "Get Lucky (Radio Edit) (Official Audio)", "track": "Get Lucky",
            "artists": ["Daft Punk", "Pharrell Williams"], "channel": "Daft Punk - Topic",
            "album": "Random Access Memories", "release_date": "20130517", "upload_date": "20180101",
        });
        let song = Song::read(&info, Some(8));
        assert_eq!(
            song,
            Song {
                title: "Get Lucky".into(),
                artist: "Daft Punk, Pharrell Williams".into(),
                album: Some("Random Access Memories".into()),
                album_artist: Some("Daft Punk".into()),
                year: Some(2013),
                track: Some(8),
            }
        );
        assert_eq!(
            song.file_name("m4a"),
            "Daft Punk, Pharrell Williams - Get Lucky.m4a"
        );
        assert_eq!(Song::read(&json!({}), None), Song::default());
    }

    #[test]
    fn covers_are_the_square_in_the_middle() {
        let picture = |width: u32, height: u32, art: [u32; 2]| {
            let image = image::RgbImage::from_fn(width, height, |x, y| {
                let inside =
                    x.abs_diff(width / 2) < art[0] / 2 && y.abs_diff(height / 2) < art[1] / 2;
                image::Rgb(if inside { [220, 220, 220] } else { [0, 0, 0] })
            });
            let mut bytes = Cursor::new(Vec::new());
            image.write_to(&mut bytes, image::ImageFormat::Png).unwrap();
            bytes.into_inner()
        };
        for (bytes, side) in [
            (picture(1280, 720, [720, 720]), 720),
            (picture(480, 360, [480, 270]), 270),
            (picture(300, 300, [300, 300]), 300),
        ] {
            let cover = image::load_from_memory(&square(&bytes).unwrap())
                .unwrap()
                .into_rgb8();
            assert_eq!(cover.dimensions(), (side, side));
            assert!(cover.get_pixel(side / 2, 4)[0] > 180 && cover.get_pixel(4, side / 2)[0] > 180);
        }
        assert!(square(b"<html>").is_none());
    }
}

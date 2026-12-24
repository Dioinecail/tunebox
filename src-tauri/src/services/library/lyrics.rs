//! Lyrics for a song: the listener's own, an .lrc file beside it, the ones
//! inside it, or a copy found online, in that order.
use super::{Library, Result, edit::embedded_lyrics};
use crate::{
    error::AppError,
    services::online::lyrics::{self as online, Song},
};
use rusqlite::OptionalExtension;
use serde::Serialize;
use specta::Type;
use std::{fs, path::Path};

// The collection grows, so a song without lyrics gets another look some day.
const LOOK_AGAIN: &str = "7 days";
const MAX_FILE: u64 = 1024 * 1024;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub enum LyricsOrigin {
    Chosen,
    File,
    Embedded,
    Online,
}

#[derive(Clone, Debug, PartialEq, Serialize, Type)]
pub struct LyricLine {
    pub at_ms: Option<u32>,
    pub text: String,
}

#[derive(Debug, Serialize, Type)]
pub struct Lyrics {
    pub origin: LyricsOrigin,
    pub instrumental: bool,
    pub synced: bool,
    pub lines: Vec<LyricLine>,
    /// As written, for editing.
    pub text: String,
}

impl Lyrics {
    fn new(origin: LyricsOrigin, text: String) -> Self {
        let lines = parse(&text);
        Self {
            origin,
            instrumental: lines.is_empty(),
            synced: lines.first().is_some_and(|line| line.at_ms.is_some()),
            lines,
            text,
        }
    }
}

/// "01:23.45", "1:23:45" and "01:23" in milliseconds.
fn time(stamp: &str) -> Option<i64> {
    let (minutes, rest) = stamp.split_once(':')?;
    let (seconds, part) = rest.split_once(['.', ':', ',']).unwrap_or((rest, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if minutes.is_empty()
        || minutes.len() > 3
        || seconds.is_empty()
        || seconds.len() > 2
        || part.len() > 6
        || !(digits(minutes) && digits(seconds) && digits(part))
    {
        return None;
    }
    let fraction: i64 = format!("{part:0<3}")[..3].parse().ok()?;
    Some(minutes.parse::<i64>().ok()? * 60_000 + seconds.parse::<i64>().ok()? * 1000 + fraction)
}

// Karaoke files time each word: "<00:12.30>One <00:12.90>two".
fn without_word_times(line: &str) -> String {
    let mut out = String::new();
    let mut rest = line;
    while let Some(start) = rest.find('<') {
        let Some(end) = rest[start..].find('>') else {
            break;
        };
        out.push_str(&rest[..start]);
        if time(&rest[start + 1..start + end]).is_none() {
            out.push_str(&rest[start..=start + end]);
        }
        rest = &rest[start + end + 1..];
    }
    out.push_str(rest);
    out.trim().to_owned()
}

/// Lines of plain or LRC text. Timed lines come back in the order they are sung.
fn parse(text: &str) -> Vec<LyricLine> {
    let mut timed: Vec<(i64, String)> = Vec::new();
    let mut plain = Vec::new();
    let mut offset = 0;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let mut rest = line.trim();
        let mut stamps = Vec::new();
        let mut label = false;
        while let Some((tag, after)) = rest.strip_prefix('[').and_then(|r| r.split_once(']')) {
            if let Some(at) = time(tag) {
                stamps.push(at);
            } else if let Some((name, value)) = tag.split_once(':')
                && stamps.is_empty()
                && after.trim().is_empty()
                && !name.is_empty()
                && name.bytes().all(|b| b.is_ascii_alphabetic() || b == b'#')
            {
                // "[ar:Artist]" describes the file. "[Chorus: Guest]" doesn't.
                label = matches!(
                    name.to_ascii_lowercase().as_str(),
                    "ar" | "ti"
                        | "al"
                        | "au"
                        | "by"
                        | "re"
                        | "ve"
                        | "la"
                        | "length"
                        | "offset"
                        | "id"
                        | "lr"
                        | "tool"
                );
                if name.eq_ignore_ascii_case("offset") {
                    offset = value.trim().parse().unwrap_or(0);
                }
                break;
            } else {
                break;
            }
            rest = after.trim_start();
        }
        if label {
            continue;
        }
        let words = without_word_times(rest);
        if stamps.is_empty() {
            // A second half without its own time belongs to the line above.
            if let Some((at, _)) = timed.last()
                && !words.is_empty()
            {
                timed.push((*at, words.clone()));
            }
            plain.push(words);
        } else {
            timed.extend(stamps.iter().map(|at| (*at, words.clone())));
            plain.push(words);
        }
    }
    // Some files carry a zero on every line to look timed.
    if timed.iter().any(|(at, _)| *at > 0) {
        timed.sort_by_key(|(at, _)| *at);
        return timed
            .into_iter()
            .map(|(at, text)| LyricLine {
                at_ms: Some((at - offset).clamp(0, i64::from(u32::MAX)) as u32),
                text,
            })
            .collect();
    }
    let mut lines: Vec<LyricLine> = Vec::new();
    for text in plain {
        let blank = text.is_empty();
        if blank && lines.last().is_none_or(|line| line.text.is_empty()) {
            continue;
        }
        lines.push(LyricLine { at_ms: None, text });
    }
    if lines.last().is_some_and(|line| line.text.is_empty()) {
        lines.pop();
    }
    lines
}

fn beside(song: &Path) -> Option<String> {
    let file = song.with_extension("lrc");
    if fs::metadata(&file).ok()?.len() > MAX_FILE {
        return None;
    }
    let bytes = fs::read(file).ok()?;
    let (encoding, _) = encoding_rs::Encoding::for_bom(&bytes).unwrap_or_else(|| {
        if std::str::from_utf8(&bytes).is_ok() {
            (encoding_rs::UTF_8, 0)
        } else {
            (encoding_rs::WINDOWS_1252, 0)
        }
    });
    let text = encoding.decode(&bytes).0.into_owned();
    (!parse(&text).is_empty()).then_some(text)
}

impl Library {
    /// `online` allows asking the lyrics service when there are none here.
    pub fn lyrics(&self, id: u32, online: bool) -> Result<Option<Lyrics>> {
        let Some(detail) = self.detail(id)? else {
            return Ok(None);
        };
        let id = detail.track.id;
        let saved = self
            .read()?
            .query_row(
                &format!(
                    "SELECT kind,text,chosen,checked_at<unixepoch('now','-{LOOK_AGAIN}') FROM lyrics WHERE track_id=?"
                ),
                [id],
                |r| {
                    Ok((
                        r.get::<_, String>(0)?,
                        r.get::<_, String>(1)?,
                        r.get::<_, bool>(2)?,
                        r.get::<_, bool>(3)?,
                    ))
                },
            )
            .optional()?;
        if let Some((_, text, true, _)) = &saved {
            return Ok(Some(Lyrics::new(LyricsOrigin::Chosen, text.clone())));
        }
        let path = Path::new(&detail.path);
        if let Some(text) = beside(path) {
            return Ok(Some(Lyrics::new(LyricsOrigin::File, text)));
        }
        if let Some(text) = embedded_lyrics(path) {
            return Ok(Some(Lyrics::new(LyricsOrigin::Embedded, text)));
        }
        match saved {
            Some((kind, _, _, stale)) if kind == "none" => {
                if !online || !stale {
                    return Ok(None);
                }
            }
            Some((_, text, ..)) => return Ok(Some(Lyrics::new(LyricsOrigin::Online, text))),
            None if !online => return Ok(None),
            None => {}
        }
        let found = online::find(&Song {
            title: detail.track.title,
            artist: detail.track.artist,
            album: detail.track.album.unwrap_or_default(),
            duration: detail.track.duration_ms.map(|ms| (ms + 500) / 1000),
        })
        .map_err(|error| AppError::Online(error.to_string()))?;
        let (kind, text) = match found {
            Some(m) if m.text.is_empty() => ("instrumental", Some(String::new())),
            Some(m) => ("text", Some(m.text)),
            None => ("none", None),
        };
        self.write()?.execute(
            "INSERT INTO lyrics(track_id,kind,text) VALUES(?,?,?) ON CONFLICT(track_id) DO UPDATE
             SET kind=excluded.kind,text=excluded.text,checked_at=unixepoch() WHERE chosen=0",
            (id, kind, text.as_deref().unwrap_or_default()),
        )?;
        Ok(text.map(|text| Lyrics::new(LyricsOrigin::Online, text)))
    }

    /// Keep these lyrics for a song, or forget the kept ones.
    pub fn choose_lyrics(&self, id: u32, text: Option<&str>) -> Result<()> {
        let id = self.detail(id)?.ok_or(AppError::StaleSelection)?.track.id;
        let db = self.write()?;
        if let Some(text) = text {
            if text.len() as u64 > MAX_FILE {
                return Err(AppError::InvalidFile);
            }
            let kind = if text.trim().is_empty() {
                "instrumental"
            } else {
                "text"
            };
            db.execute(
                "INSERT OR REPLACE INTO lyrics(track_id,kind,text,chosen) VALUES(?,?,?,1)",
                (id, kind, text.trim()),
            )?;
        } else {
            db.execute("DELETE FROM lyrics WHERE track_id=?", [id])?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::library::{
        Browse,
        tests::{open, wav},
    };

    fn lines(text: &str) -> Vec<(Option<u32>, String)> {
        parse(text)
            .into_iter()
            .map(|line| (line.at_ms, line.text))
            .collect()
    }

    #[test]
    fn reads_timed_and_plain_text() {
        let text = "\u{feff}[ar:Halide]\r\n[ti:Salt]\r\n[offset:+500]\r\n[00:12.30][01:02.3]Chorus one\r\n\
            [00:01.00]<00:01.00>First <00:01.60>words\r\n[00:20:75]\r\n[00:05]Second <3\r\nuntimed half";
        assert_eq!(
            lines(text),
            [
                (Some(500), "First words".into()),
                (Some(4500), "Second <3".into()),
                (Some(4500), "untimed half".into()),
                (Some(11800), "Chorus one".into()),
                (Some(20250), "".into()),
                (Some(61800), "Chorus one".into()),
            ]
        );
        assert_eq!(
            lines("\n\n[Verse 1]\nOne\n\n\n\n[Chorus: Guest]\nTwo\n\n"),
            ["[Verse 1]", "One", "", "[Chorus: Guest]", "Two"].map(|t| (None, t.into()))
        );
        assert_eq!(
            lines("[00:00.00]One\n[00:00.00]Two"),
            [(None, "One".into()), (None, "Two".into())]
        );
        for odd in [
            "",
            "[",
            "[]",
            "[:]",
            "[99999:00]",
            "<",
            "[é:x]",
            "[00:00.0000000]",
        ] {
            parse(odd);
        }
        assert!(lines(" \n\n").is_empty());
    }

    #[test]
    fn own_lyrics_come_first_then_the_file_beside_then_the_ones_inside() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Music");
        fs::create_dir(&root).unwrap();
        fs::write(root.join("song.wav"), wav()).unwrap();
        let lib = open(dir.path());
        lib.add(&root).unwrap();
        lib.scan(|_| {}).unwrap();
        let id = lib.tracks(&Browse::default(), 0, 1).unwrap()[0].id;
        let origin = || lib.lyrics(id, false).unwrap().map(|l| (l.origin, l.synced));
        assert_eq!(origin(), None);
        lib.write()
            .unwrap()
            .execute(
                "INSERT INTO lyrics(track_id,kind,text) VALUES(?,'text','Found')",
                [id],
            )
            .unwrap();
        assert_eq!(origin(), Some((LyricsOrigin::Online, false)));
        lib.embed_lyrics(id, "Inside").unwrap();
        assert_eq!(origin(), Some((LyricsOrigin::Embedded, false)));
        // UTF-16, as Notepad used to save it.
        let text: Vec<u8> = "\u{feff}[00:01.00]Drüben"
            .encode_utf16()
            .flat_map(u16::to_le_bytes)
            .collect();
        fs::write(root.join("song.lrc"), text).unwrap();
        let beside = lib.lyrics(id, false).unwrap().unwrap();
        assert_eq!((beside.origin, beside.synced), (LyricsOrigin::File, true));
        assert_eq!(beside.lines[0].text, "Drüben");
        lib.choose_lyrics(id, Some("Mine")).unwrap();
        assert_eq!(origin(), Some((LyricsOrigin::Chosen, false)));
        lib.choose_lyrics(id, Some(" ")).unwrap();
        assert!(lib.lyrics(id, false).unwrap().unwrap().instrumental);
        lib.choose_lyrics(id, None).unwrap();
        assert_eq!(origin(), Some((LyricsOrigin::File, true)));
    }
}

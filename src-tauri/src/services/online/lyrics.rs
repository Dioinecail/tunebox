//! Lyrics from LRCLIB, a free community collection with timed and plain text.
use super::{OnlineError, Result, bare, json, known, likeness, number, text};
use serde::Serialize;
use serde_json::Value;
use specta::Type;

const HOST: &str = "https://lrclib.net/api";

#[derive(Serialize, Type, Clone, Debug)]
pub struct LyricsMatch {
    pub id: u32,
    pub title: String,
    pub artist: String,
    pub album: String,
    /// Seconds.
    pub duration: Option<u32>,
    pub instrumental: bool,
    pub synced: bool,
    pub text: String,
}

#[derive(Clone, Debug, Default)]
pub struct Song {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub duration: Option<u32>,
}

fn record(value: &Value) -> Option<LyricsMatch> {
    let (synced, plain) = (text(value, "syncedLyrics"), text(value, "plainLyrics"));
    let instrumental = value["instrumental"].as_bool().unwrap_or_default();
    if synced.is_empty() && plain.is_empty() && !instrumental {
        return None;
    }
    Some(LyricsMatch {
        id: number(&value["id"])?,
        title: text(value, "trackName"),
        artist: text(value, "artistName"),
        album: text(value, "albumName"),
        duration: number(&value["duration"]),
        instrumental,
        synced: !synced.is_empty(),
        text: if synced.is_empty() { plain } else { synced },
    })
}

fn records(value: &Value) -> Vec<LyricsMatch> {
    let mut found: Vec<LyricsMatch> = Vec::new();
    for entry in value.as_array().into_iter().flatten().filter_map(record) {
        // The collection holds many copies of popular songs.
        if !found
            .iter()
            .any(|other| other.text == entry.text && !entry.text.is_empty())
        {
            found.push(entry);
        }
    }
    found
}

/// Search by separate fields, or by any words when `words` isn't empty.
pub fn search(title: &str, artist: &str, album: &str, words: &str) -> Result<Vec<LyricsMatch>> {
    let mut query = Vec::new();
    if words.trim().is_empty() {
        for (name, value) in [
            ("track_name", title),
            ("artist_name", known(artist)),
            ("album_name", known(album)),
        ] {
            if !value.trim().is_empty() {
                query.push((name, value.trim()));
            }
        }
    } else {
        query.push(("q", words.trim()));
    }
    Ok(records(&json(&format!("{HOST}/search"), &query)?))
}

/// The best entry that is clearly this song. Timed lyrics from another cut run
/// out of step, so their length has to agree.
fn best(song: &Song, found: Vec<LyricsMatch>) -> Option<LyricsMatch> {
    let title = bare(&song.title);
    let artist = known(&song.artist);
    found
        .into_iter()
        .filter_map(|entry| {
            let same = likeness(&title, &bare(&entry.title));
            let by = if artist.is_empty() {
                0.5
            } else {
                likeness(artist, &entry.artist).max(contains(artist, &entry.artist))
            };
            let apart = match (song.duration, entry.duration) {
                (Some(a), Some(b)) => a.abs_diff(b),
                _ => 6,
            };
            let near = apart <= if entry.synced { 3 } else { 12 };
            // Without an artist only a matching length can confirm the title.
            let sure = if artist.is_empty() {
                apart <= 2
            } else {
                by >= 0.6
            };
            (same >= 0.8 && sure && near).then(|| {
                let score = same + by + if entry.synced { 0.6 } else { 0. } - apart as f32 * 0.04;
                (score, entry)
            })
        })
        .max_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, entry)| entry)
}

// "A & B" and "A" are the same song's artist often enough.
fn contains(a: &str, b: &str) -> f32 {
    let (a, b) = (super::fold(a), super::fold(b));
    let (short, long) = if a.len() < b.len() { (a, b) } else { (b, a) };
    if short.chars().count() >= 3 && long.contains(&short) {
        0.8
    } else {
        0.
    }
}

/// Look for one song: its exact entry first, then a wider search.
pub fn find(song: &Song) -> Result<Option<LyricsMatch>> {
    let (artist, album) = (known(&song.artist), known(&song.album));
    if !artist.is_empty()
        && let Some(seconds) = song.duration.filter(|s| (1..=3600).contains(s))
    {
        let seconds = seconds.to_string();
        let mut query = vec![
            ("track_name", song.title.as_str()),
            ("artist_name", artist),
            ("duration", &seconds),
        ];
        if !album.is_empty() {
            query.push(("album_name", album));
        }
        match json(&format!("{HOST}/get"), &query) {
            Ok(value) => {
                if let Some(found) = record(&value) {
                    return Ok(Some(found));
                }
            }
            Err(OnlineError::Status(404)) => {}
            Err(error) => return Err(error),
        }
    }
    let title = bare(&song.title);
    if let Some(found) = best(song, search(&title, artist, "", "")?) {
        return Ok(Some(found));
    }
    let words = format!("{title} {artist}");
    Ok(best(song, search("", "", "", &words)?))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn entry(id: u32, title: &str, artist: &str, seconds: f64, synced: bool) -> Value {
        json!({"id":id,"trackName":title,"artistName":artist,"albumName":"","duration":seconds,"instrumental":false,
            "plainLyrics":format!("line {id}"),"syncedLyrics":if synced {json!(format!("[00:01.00]line {id}"))} else {Value::Null}})
    }

    #[test]
    fn picks_the_same_recording_and_refuses_lookalikes() {
        let song = Song {
            title: "03 - Afterglow (Album Version)".into(),
            artist: "The Paper Tigers".into(),
            album: String::new(),
            duration: Some(200),
        };
        let pick = |list: Vec<Value>| best(&song, records(&json!(list))).map(|m| m.id);
        // Timed text in step beats plain text; a longer cut would drift.
        assert_eq!(
            pick(vec![
                entry(1, "Afterglow", "The Paper Tigers", 200.2, false),
                entry(2, "Afterglow", "Paper Tigers", 201.0, true),
                entry(3, "Afterglow", "The Paper Tigers", 219.0, true),
            ]),
            Some(2)
        );
        assert_eq!(
            pick(vec![entry(4, "Afterglow", "Somebody Else", 200.0, true)]),
            None
        );
        assert_eq!(
            pick(vec![entry(
                5,
                "Aftershock",
                "The Paper Tigers",
                200.0,
                true
            )]),
            None
        );
        let untagged = Song {
            artist: "Unknown Artist".into(),
            ..song.clone()
        };
        let list = vec![entry(6, "Afterglow", "Anyone", 200.0, true)];
        assert_eq!(best(&untagged, records(&json!(list))).unwrap().id, 6);
        let list = vec![entry(7, "Afterglow", "Anyone", 209.0, false)];
        assert!(best(&untagged, records(&json!(list))).is_none());
    }

    #[test]
    fn instrumentals_count_and_empty_or_repeated_entries_do_not() {
        let mut quiet = entry(1, "Interlude", "Halide", 60.0, false);
        quiet["instrumental"] = json!(true);
        quiet["plainLyrics"] = Value::Null;
        let mut empty = entry(2, "Interlude", "Halide", 60.0, false);
        empty["plainLyrics"] = Value::Null;
        let copy = entry(3, "Other", "Halide", 60.0, true);
        let found = records(&json!([quiet, empty, copy.clone(), copy]));
        assert_eq!(found.iter().map(|m| m.id).collect::<Vec<_>>(), [1, 3]);
        assert!(found[0].instrumental && found[1].synced);
        assert!(records(&json!({"message": "busy"})).is_empty());
    }
}

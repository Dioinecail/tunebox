//! Album and song details with covers, from MusicBrainz, Apple Music and Deezer.
use super::{OnlineError, Result, bare, fold, json, known, likeness, number, text, year};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use specta::Type;
use std::{
    sync::Mutex,
    thread,
    time::{Duration, Instant},
};

#[derive(Serialize, Deserialize, Type, Clone, Copy, PartialEq, Debug)]
pub enum Source {
    MusicBrainz,
    Apple,
    Deezer,
}

#[derive(Serialize, Type, Clone, Debug)]
pub struct Release {
    pub source: Source,
    pub id: String,
    pub title: String,
    pub artist: String,
    pub year: Option<u32>,
    pub songs: u32,
    /// What sets apart editions of one album, such as the country and format.
    pub note: String,
    pub thumb: String,
    pub cover: String,
}

#[derive(Serialize, Type, Clone, Debug, Default)]
pub struct CatalogSong {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: String,
    pub year: Option<u32>,
    pub track_no: Option<u32>,
    pub disc_no: Option<u32>,
    pub duration_ms: Option<u32>,
    pub thumb: String,
    pub cover: String,
}

#[derive(Serialize, Type)]
pub struct FoundReleases {
    pub releases: Vec<Release>,
    /// Catalogs that didn't answer.
    pub failed: Vec<Source>,
}

#[derive(Serialize, Type)]
pub struct FoundSongs {
    pub songs: Vec<CatalogSong>,
    pub failed: Vec<Source>,
}

const BRAINZ: &str = "https://musicbrainz.org/ws/2";
const APPLE: &str = "https://itunes.apple.com";
pub(super) const DEEZER: &str = "https://api.deezer.com";

/// MusicBrainz allows one request a second and is sometimes briefly busy.
pub(super) fn brainz(path: &str, query: &[(&str, &str)]) -> Result<Value> {
    static LAST: Mutex<Option<Instant>> = Mutex::new(None);
    let mut last = LAST.lock().unwrap_or_else(|e| e.into_inner());
    let mut query = query.to_vec();
    query.push(("fmt", "json"));
    let mut tries = 0;
    loop {
        if let Some(at) = *last {
            thread::sleep(Duration::from_millis(1100).saturating_sub(at.elapsed()));
        }
        let answer = json(&format!("{BRAINZ}/{path}"), &query);
        *last = Some(Instant::now());
        tries += 1;
        if tries == 3 || !matches!(answer, Err(OnlineError::Status(503))) {
            return answer;
        }
    }
}

pub(super) fn list<'a>(value: &'a Value, key: &str) -> impl Iterator<Item = &'a Value> {
    value[key].as_array().into_iter().flatten()
}

fn credit(value: &Value) -> String {
    list(value, "artist-credit")
        .map(|part| {
            format!(
                "{}{}",
                part["name"].as_str().unwrap_or_default(),
                part["joinphrase"].as_str().unwrap_or_default()
            )
        })
        .collect()
}

fn brainz_cover(release: &Value, size: u32) -> String {
    format!(
        "https://coverartarchive.org/release/{}/front-{size}",
        text(release, "id")
    )
}

fn brainz_releases(value: &Value) -> Vec<Release> {
    list(value, "releases")
        .map(|r| Release {
            source: Source::MusicBrainz,
            id: text(r, "id"),
            title: text(r, "title"),
            artist: credit(r),
            year: year(&text(r, "date")),
            songs: number(&r["track-count"]).unwrap_or_default(),
            note: [
                text(&r["media"][0], "format"),
                text(r, "country"),
                text(r, "disambiguation"),
            ]
            .into_iter()
            .filter(|part| !part.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
            thumb: brainz_cover(r, 250),
            cover: brainz_cover(r, 1200),
        })
        .collect()
}

// Genres are votes. Take the one most people agree on.
fn brainz_genre(value: &Value) -> String {
    let name = list(value, "genres")
        .chain(list(&value["release-group"], "genres"))
        .max_by_key(|genre| genre["count"].as_i64().unwrap_or_default())
        .map(|genre| text(genre, "name"))
        .unwrap_or_default();
    name.split_inclusive([' ', '-'])
        .map(|word| {
            let mut letters = word.chars();
            letters
                .next()
                .map(|c| c.to_uppercase().collect::<String>() + letters.as_str())
                .unwrap_or_default()
        })
        .collect()
}

fn brainz_album(value: &Value) -> Vec<CatalogSong> {
    let (album, album_artist, genre) = (text(value, "title"), credit(value), brainz_genre(value));
    let discs = list(value, "media").count();
    list(value, "media")
        .flat_map(|disc| list(disc, "tracks").map(move |track| (disc, track)))
        .map(|(disc, track)| CatalogSong {
            title: text(track, "title"),
            artist: credit(track),
            album: album.clone(),
            album_artist: album_artist.clone(),
            genre: genre.clone(),
            year: year(&text(value, "date")),
            track_no: number(&track["position"]),
            disc_no: number(&disc["position"]).filter(|_| discs > 1),
            duration_ms: number(&track["length"]),
            thumb: brainz_cover(value, 250),
            cover: brainz_cover(value, 1200),
        })
        .collect()
}

fn brainz_songs(value: &Value) -> Vec<CatalogSong> {
    list(value, "recordings")
        .flat_map(|song| {
            // Prefer the album a song belongs to over later collections.
            let mut releases: Vec<_> = list(song, "releases").collect();
            releases.sort_by_key(|r| {
                (
                    text(r, "status") != "Official",
                    list(&r["release-group"], "secondary-types").count(),
                    text(&r["release-group"], "primary-type") != "Album",
                    text(r, "date"),
                )
            });
            releases.into_iter().take(2).map(move |r| {
                let disc = &r["media"][0];
                let own = credit(r);
                CatalogSong {
                    title: text(song, "title"),
                    artist: credit(song),
                    album: text(r, "title"),
                    album_artist: if own.is_empty() { credit(song) } else { own },
                    genre: String::new(),
                    year: year(&text(r, "date")),
                    track_no: disc["track"][0]["number"]
                        .as_str()
                        .and_then(|n| n.parse().ok()),
                    disc_no: number(&disc["position"]).filter(|n| *n > 1),
                    duration_ms: number(&song["length"]),
                    thumb: brainz_cover(r, 250),
                    cover: brainz_cover(r, 1200),
                }
            })
        })
        .collect()
}

fn apple_cover(value: &Value, size: u32) -> String {
    text(value, "artworkUrl100").replace("100x100bb", &format!("{size}x{size}bb"))
}

fn apple_releases(value: &Value) -> Vec<Release> {
    list(value, "results")
        .map(|r| Release {
            source: Source::Apple,
            id: r["collectionId"].to_string(),
            title: text(r, "collectionName"),
            artist: text(r, "artistName"),
            year: year(&text(r, "releaseDate")),
            songs: number(&r["trackCount"]).unwrap_or_default(),
            note: text(r, "primaryGenreName"),
            thumb: apple_cover(r, 300),
            cover: apple_cover(r, 1200),
        })
        .collect()
}

/// Songs from a search, or an album's songs led by the album itself.
fn apple_songs(value: &Value) -> Vec<CatalogSong> {
    let album = list(value, "results").find(|r| text(r, "wrapperType") == "collection");
    list(value, "results")
        .filter(|r| text(r, "wrapperType") == "track" && text(r, "kind") == "song")
        .map(|r| {
            let owner = [
                album.map(|a| text(a, "artistName")).unwrap_or_default(),
                text(r, "collectionArtistName"),
                text(r, "artistName"),
            ]
            .into_iter()
            .find(|name| !name.is_empty())
            .unwrap_or_default();
            CatalogSong {
                title: text(r, "trackName"),
                artist: text(r, "artistName"),
                album: text(r, "collectionName"),
                album_artist: owner,
                genre: text(r, "primaryGenreName"),
                // Songs can carry the date of an earlier single.
                year: year(&text(album.unwrap_or(r), "releaseDate")),
                track_no: number(&r["trackNumber"]),
                disc_no: number(&r["discNumber"])
                    .filter(|_| r["discCount"].as_u64().unwrap_or_default() > 1),
                duration_ms: number(&r["trackTimeMillis"]),
                thumb: apple_cover(r, 300),
                cover: apple_cover(r, 1200),
            }
        })
        .collect()
}

fn deezer_releases(value: &Value) -> Vec<Release> {
    list(value, "data")
        .map(|r| Release {
            source: Source::Deezer,
            id: r["id"].to_string(),
            title: text(r, "title"),
            artist: text(&r["artist"], "name"),
            year: None,
            songs: number(&r["nb_tracks"]).unwrap_or_default(),
            note: match r["record_type"].as_str() {
                Some("ep") => "EP".into(),
                Some("single") => "Single".into(),
                _ => String::new(),
            },
            thumb: text(r, "cover_medium"),
            cover: text(r, "cover_xl"),
        })
        .collect()
}

fn deezer_album(album: &Value, tracks: &Value) -> Vec<CatalogSong> {
    let discs = list(tracks, "data")
        .filter_map(|t| number(&t["disk_number"]))
        .max();
    list(tracks, "data")
        .map(|t| CatalogSong {
            title: text(t, "title"),
            artist: text(&t["artist"], "name"),
            album: text(album, "title"),
            album_artist: text(&album["artist"], "name"),
            genre: text(&album["genres"]["data"][0], "name"),
            year: year(&text(album, "release_date")),
            track_no: number(&t["track_position"]),
            disc_no: number(&t["disk_number"]).filter(|_| discs > Some(1)),
            duration_ms: number(&t["duration"]).map(|s| s * 1000),
            thumb: text(album, "cover_medium"),
            cover: text(album, "cover_xl"),
        })
        .collect()
}

// Search syntax characters would change the meaning of a MusicBrainz query.
pub(super) fn terms(name: &str) -> String {
    name.chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .map(str::to_lowercase)
        .collect::<Vec<_>>()
        .join(" ")
}

fn lucene(field: &str, name: &str, artist: &str) -> String {
    let mut query = format!("{field}:({})", terms(name));
    if !terms(artist).is_empty() {
        query += &format!(" AND artist:({})", terms(artist));
    }
    query
}

type Search<'a, T> = Box<dyn FnOnce() -> Result<Vec<T>> + Send + 'a>;

/// Ask several catalogs at once and keep whatever arrives.
fn gather<T: Send>(sources: Vec<(Source, Search<'_, T>)>) -> (Vec<T>, Vec<Source>) {
    thread::scope(|scope| {
        let running: Vec<_> = sources
            .into_iter()
            .map(|(source, ask)| (source, scope.spawn(ask)))
            .collect();
        let (mut found, mut failed) = (Vec::new(), Vec::new());
        for (source, answer) in running {
            match answer.join() {
                Ok(Ok(list)) => found.extend(list),
                Ok(Err(error)) => {
                    tracing::warn!(?source, %error, "Catalog unavailable");
                    failed.push(source);
                }
                Err(_) => failed.push(source),
            }
        }
        (found, failed)
    })
}

/// Albums by name, best match first. `songs` is the size of the local album.
pub fn releases(album: &str, artist: &str, songs: u32) -> FoundReleases {
    let (album, artist) = (known(album), known(artist));
    let words = format!("{album} {artist}");
    let (mut releases, failed) = gather::<Release>(vec![
        (
            Source::MusicBrainz,
            Box::new(|| {
                let query = lucene("release", album, artist);
                brainz("release/", &[("query", &query), ("limit", "10")])
                    .map(|v| brainz_releases(&v))
            }),
        ),
        (
            Source::Apple,
            Box::new(|| {
                let query = [
                    ("term", &*words),
                    ("media", "music"),
                    ("entity", "album"),
                    ("limit", "12"),
                ];
                json(&format!("{APPLE}/search"), &query).map(|v| apple_releases(&v))
            }),
        ),
        (
            Source::Deezer,
            Box::new(|| {
                let query = [("q", &*words), ("limit", "12")];
                json(&format!("{DEEZER}/search/album"), &query).map(|v| deezer_releases(&v))
            }),
        ),
    ]);
    let score = |r: &Release| {
        let by = if artist.is_empty() {
            0.5
        } else {
            likeness(artist, &r.artist)
        };
        let size = if songs > 0 && r.songs == songs {
            0.4
        } else {
            0.
        };
        2. * likeness(album, &r.title).max(likeness(&bare(album), &bare(&r.title)) * 0.95)
            + by
            + size
    };
    releases.retain(|r| !r.title.is_empty() && score(r) > 0.6);
    releases.sort_by(|a, b| score(b).total_cmp(&score(a)));
    // MusicBrainz lists every pressing. One of each kind is enough.
    let mut seen = std::collections::HashSet::new();
    releases.retain(|r| {
        seen.insert((
            r.source as u8,
            fold(&r.title),
            fold(&r.artist),
            r.year,
            r.songs,
            r.note.clone(),
        ))
    });
    // Alternate between catalogs that fit equally well. Each knows something the
    // others don't: MusicBrainz the editions, the shops the covers and genres.
    let mut places = [0_u8; 3];
    let mut ranked: Vec<_> = releases
        .into_iter()
        .map(|release| {
            let place = &mut places[release.source as usize];
            *place += 1;
            (score(&release) - f32::from(*place) * 0.12, release)
        })
        .collect();
    ranked.sort_by(|a, b| b.0.total_cmp(&a.0));
    let releases = ranked.into_iter().take(24).map(|(_, r)| r).collect();
    FoundReleases { releases, failed }
}

/// Every song on one release, in order.
pub fn album(source: Source, id: &str) -> Result<Vec<CatalogSong>> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        return Err(OnlineError::Invalid);
    }
    let songs = match source {
        Source::MusicBrainz => brainz_album(&brainz(
            &format!("release/{id}"),
            &[("inc", "recordings+artist-credits+genres+release-groups")],
        )?),
        Source::Apple => apple_songs(&json(
            &format!("{APPLE}/lookup"),
            &[("id", id), ("entity", "song"), ("limit", "200")],
        )?),
        Source::Deezer => deezer_album(
            &json(&format!("{DEEZER}/album/{id}"), &[])?,
            &json(&format!("{DEEZER}/album/{id}/tracks"), &[("limit", "500")])?,
        ),
    };
    if songs.is_empty() {
        return Err(OnlineError::Invalid);
    }
    Ok(songs)
}

/// Single songs by title, best match first.
pub fn songs(title: &str, artist: &str, album: &str, duration_ms: Option<u32>) -> FoundSongs {
    let (title, artist, album) = (bare(title), known(artist), known(album));
    let words = format!("{title} {artist}");
    let (mut songs, failed) = gather::<CatalogSong>(vec![
        (
            Source::MusicBrainz,
            Box::new(|| {
                let query = lucene("recording", &title, artist);
                brainz("recording/", &[("query", &query), ("limit", "12")])
                    .map(|v| brainz_songs(&v))
            }),
        ),
        (
            Source::Apple,
            Box::new(|| {
                let query = [
                    ("term", &*words),
                    ("media", "music"),
                    ("entity", "song"),
                    ("limit", "20"),
                ];
                json(&format!("{APPLE}/search"), &query).map(|v| apple_songs(&v))
            }),
        ),
    ]);
    let score = |s: &CatalogSong| {
        let by = if artist.is_empty() {
            0.5
        } else {
            likeness(artist, &s.artist)
        };
        let on = if album.is_empty() {
            0.
        } else {
            likeness(album, &s.album) * 0.6
        };
        2. * likeness(&title, &bare(&s.title))
            + by
            + on
            + closeness(duration_ms, s.duration_ms) * 0.3
    };
    songs.retain(|s| likeness(&title, &bare(&s.title)) > 0.4);
    songs.sort_by(|a, b| score(b).total_cmp(&score(a)));
    let mut seen = std::collections::HashSet::new();
    songs.retain(|s| seen.insert((fold(&s.title), fold(&s.artist), fold(&s.album))));
    songs.truncate(20);
    FoundSongs { songs, failed }
}

/// 1 for the same length, falling below zero for clearly different recordings.
fn closeness(a: Option<u32>, b: Option<u32>) -> f32 {
    match (a, b) {
        (Some(a), Some(b)) => (1. - a.abs_diff(b) as f32 / 8000.).max(-1.),
        _ => 0.,
    }
}

pub struct Local {
    pub title: String,
    pub track_no: Option<u32>,
    pub disc_no: Option<u32>,
    pub duration_ms: Option<u32>,
}

/// The track number in a name like "04", "04 - Salt" or "Track 04".
fn numbered(title: &str) -> Option<u32> {
    let name = title.trim().to_lowercase();
    let name = name.strip_prefix("track").unwrap_or(&name).trim_start();
    let digits = name.bytes().take_while(u8::is_ascii_digit).count();
    let next = name[digits..].trim_start().chars().next();
    ((1..=2).contains(&digits) && next.is_none_or(|c| matches!(c, '-' | '.' | '_' | ')')))
        .then(|| name[..digits].parse().ok())?
}

/// Which release song each local song is, by title, length and position.
pub fn pair(local: &[Local], songs: &[CatalogSong]) -> Vec<Option<u32>> {
    let mut options = Vec::new();
    for (i, a) in local.iter().enumerate() {
        let number = a.track_no.or_else(|| numbered(&a.title));
        for (j, b) in songs.iter().enumerate() {
            let title = likeness(&bare(&a.title), &bare(&b.title));
            let placed = number.is_some()
                && number == b.track_no
                && a.disc_no.unwrap_or(1) == b.disc_no.unwrap_or(1);
            let length = closeness(a.duration_ms, b.duration_ms);
            let score = 3. * title + 1.5 * length + if placed { 1. } else { 0. };
            // A position alone proves nothing on a different edition.
            if score >= 2. && (title >= 0.45 || length > 0.6) {
                options.push((score, i, j));
            }
        }
    }
    options.sort_by(|a, b| b.0.total_cmp(&a.0));
    let mut pairs = vec![None; local.len()];
    let mut used = vec![false; songs.len()];
    for (_, i, j) in options {
        if pairs[i].is_none() && !used[j] {
            pairs[i] = Some(j as u32);
            used[j] = true;
        }
    }
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn reads_every_catalog_the_same_way() {
        let release = json!({"id":"abc-1","title":"Cold Season","date":"2014-05-02","track-count":2,"country":"JP",
            "artist-credit":[{"name":"Halide","joinphrase":" & "},{"name":"Juno Park"}],
            "genres":[{"name":"indie rock","count":1}],
            "release-group":{"genres":[{"name":"synth-pop","count":4}]},
            "media":[{"position":1,"format":"CD","tracks":[{"position":1,"title":"Salt","length":61000,"artist-credit":[{"name":"Halide"}]}]},
                     {"position":2,"format":"CD","tracks":[{"position":1,"title":"Tide","length":null,"artist-credit":[{"name":"Juno Park"}]}]}]});
        let found = &brainz_releases(&json!({"releases":[release]}))[0];
        assert_eq!(
            (found.artist.as_str(), found.year, found.songs),
            ("Halide & Juno Park", Some(2014), 2)
        );
        assert_eq!(found.note, "CD, JP");
        assert_eq!(
            found.thumb,
            "https://coverartarchive.org/release/abc-1/front-250"
        );
        let songs = brainz_album(&release);
        assert_eq!(
            (songs[1].title.as_str(), songs[1].disc_no, songs[1].track_no),
            ("Tide", Some(2), Some(1))
        );
        assert_eq!(
            (songs[0].genre.as_str(), songs[1].duration_ms),
            ("Synth-Pop", None)
        );

        let apple = json!({"results":[
            {"wrapperType":"collection","collectionId":7,"collectionName":"Cold Season","artistName":"Halide","trackCount":1,
             "releaseDate":"2014-05-02T07:00:00Z","primaryGenreName":"Pop","artworkUrl100":"https://a.mzstatic.com/x/100x100bb.jpg"},
            {"wrapperType":"track","kind":"song","collectionName":"Cold Season","artistName":"Guest","trackName":"Salt","trackNumber":1,
             "discNumber":1,"discCount":1,"trackTimeMillis":61000,"releaseDate":"2013-01-01T07:00:00Z","artworkUrl100":"https://a.mzstatic.com/x/100x100bb.jpg"}]});
        let songs = apple_songs(&apple);
        assert_eq!(songs.len(), 1);
        assert_eq!(
            (
                songs[0].album_artist.as_str(),
                songs[0].year,
                songs[0].disc_no
            ),
            ("Halide", Some(2014), None)
        );
        assert_eq!(songs[0].cover, "https://a.mzstatic.com/x/1200x1200bb.jpg");
        assert_eq!(apple_releases(&apple)[0].id, "7");

        let album = json!({"title":"Cold Season","artist":{"name":"Halide"},"release_date":"2014-05-02",
            "genres":{"data":[{"name":"Electro"}]},"cover_xl":"https://e.dzcdn.net/1000.jpg"});
        let tracks = json!({"data":[{"title":"Salt","duration":61,"track_position":1,"disk_number":1,"artist":{"name":"Halide"}},
            {"title":"Tide","duration":70,"track_position":1,"disk_number":2,"artist":{"name":"Halide"}}]});
        let songs = deezer_album(&album, &tracks);
        assert_eq!(
            (
                songs[1].disc_no,
                songs[1].duration_ms,
                songs[1].genre.as_str()
            ),
            (Some(2), Some(70000), "Electro")
        );
        // An error object instead of a list is an empty answer, not a crash.
        assert!(deezer_releases(&json!({"error":{"code":4}})).is_empty());
    }

    #[test]
    fn songs_keep_their_place_on_a_different_edition() {
        let songs: Vec<_> = [
            ("Intro", 1, 40),
            ("Salt", 2, 61),
            ("Tide", 3, 95),
            ("Tide (Reprise)", 4, 30),
        ]
        .map(|(title, no, seconds)| CatalogSong {
            title: title.into(),
            track_no: Some(no),
            duration_ms: Some(seconds * 1000),
            ..Default::default()
        })
        .into();
        let local = |title: &str, no, seconds: u32| Local {
            title: title.into(),
            track_no: no,
            disc_no: None,
            duration_ms: Some(seconds * 1000),
        };
        // Shifted numbers, a file name for a title, and a song that isn't there.
        assert_eq!(
            pair(
                &[
                    local("Tide", Some(2), 95),
                    local("SALT", Some(1), 62),
                    local("Track 04", None, 30),
                    local("Hidden Song", Some(1), 300),
                ],
                &songs
            ),
            [Some(2), Some(1), Some(3), None]
        );
        assert_eq!(pair(&[], &songs), []);
    }

    #[test]
    fn search_words_cannot_change_the_query() {
        assert_eq!(
            lucene("release", "AC/DC: \"Live\" (1992)", "a OR b"),
            "release:(ac dc live 1992) AND artist:(a or b)"
        );
        assert_eq!(lucene("release", "Salt", ""), "release:(salt)");
        assert!(album(Source::Deezer, "1/../../x").is_err());
    }
}

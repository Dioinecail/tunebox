//! Lookups on public music services. Nothing here runs by itself: every call
//! follows a search, a cover pick, an open lyrics panel, an artist page or a new
//! mix. Only the words being looked up are sent.
pub mod artists;
pub mod catalog;
pub mod lyrics;

use serde_json::Value;
use std::{collections::HashMap, sync::LazyLock, time::Duration};
use ureq::{
    Agent,
    tls::{RootCerts, TlsConfig, TlsProvider},
};

const MAX_JSON: u64 = 8 * 1024 * 1024;
const MAX_IMAGE: u64 = 16 * 1024 * 1024;

#[derive(Debug, thiserror::Error)]
pub enum OnlineError {
    #[error("{0}")]
    Connection(#[from] ureq::Error),
    #[error("The service answered {0}")]
    Status(u16),
    #[error("Unexpected answer")]
    Invalid,
}

type Result<T> = std::result::Result<T, OnlineError>;

// Windows supplies the certificates and the encryption.
static AGENT: LazyLock<Agent> = LazyLock::new(|| {
    Agent::config_builder()
        .https_only(true)
        .http_status_as_error(false)
        .timeout_global(Some(Duration::from_secs(15)))
        .user_agent("DesktopMusicPlayer/0.1")
        .tls_config(
            TlsConfig::builder()
                .provider(TlsProvider::NativeTls)
                .root_certs(RootCerts::PlatformVerifier)
                .build(),
        )
        .build()
        .into()
});

fn get(url: &str, query: &[(&str, &str)], limit: u64) -> Result<Vec<u8>> {
    let mut request = AGENT.get(url);
    for (name, value) in query {
        request = request.query(name, value);
    }
    let mut response = request.call()?;
    let status = response.status().as_u16();
    if status != 200 {
        return Err(OnlineError::Status(status));
    }
    Ok(response
        .body_mut()
        .with_config()
        .limit(limit)
        .read_to_vec()?)
}

fn json(url: &str, query: &[(&str, &str)]) -> Result<Value> {
    serde_json::from_slice(&get(url, query, MAX_JSON)?).map_err(|_| OnlineError::Invalid)
}

/// Download a cover that one of the catalogs pointed to.
pub fn image(url: &str) -> Result<Vec<u8>> {
    let host = url
        .strip_prefix("https://")
        .and_then(|rest| rest.split('/').next())
        .unwrap_or_default();
    let known = host == "coverartarchive.org"
        || [".mzstatic.com", ".dzcdn.net"]
            .iter()
            .any(|domain| host.ends_with(domain));
    if !known {
        return Err(OnlineError::Invalid);
    }
    let picture = get(url, &[], MAX_IMAGE);
    // Small uploads have no large version.
    match (&picture, url.strip_suffix("/front-1200")) {
        (Err(OnlineError::Status(404)), Some(release)) => {
            get(&format!("{release}/front-500"), &[], MAX_IMAGE)
        }
        _ => picture,
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().trim().to_owned()
}

fn number(value: &Value) -> Option<u32> {
    value.as_f64().filter(|n| *n > 0.).map(|n| n.round() as u32)
}

fn year(date: &str) -> Option<u32> {
    date.get(..4)?.parse().ok()
}

/// Letters and digits only, so punctuation and case don't count as differences.
pub fn fold(text: &str) -> String {
    text.to_lowercase()
        .replace('&', "and")
        .chars()
        .filter(|c| c.is_alphanumeric())
        .collect()
}

/// How alike two names are, from 0 to 1, by the letter pairs they share.
pub fn likeness(a: &str, b: &str) -> f32 {
    let (a, b) = (fold(a), fold(b));
    if a.is_empty() || b.is_empty() {
        return 0.;
    }
    if a == b {
        return 1.;
    }
    let pairs = |s: &str| {
        let letters: Vec<char> = s.chars().collect();
        letters.windows(2).map(|w| (w[0], w[1])).collect::<Vec<_>>()
    };
    let (first, second) = (pairs(&a), pairs(&b));
    let mut counts = HashMap::new();
    for pair in &first {
        *counts.entry(*pair).or_insert(0) += 1;
    }
    let shared = second
        .iter()
        .filter(|pair| match counts.get_mut(pair) {
            Some(n) if *n > 0 => {
                *n -= 1;
                true
            }
            _ => false,
        })
        .count();
    2. * shared as f32 / (first.len() + second.len()).max(1) as f32
}

/// A title without its track number, bracketed notes, guests or edition.
pub fn bare(title: &str) -> String {
    let mut rest = title.trim();
    // "02 - City", "02. City" and "02_City", but not "99 Luftballons".
    let digits = rest.bytes().take_while(u8::is_ascii_digit).count();
    if (1..=3).contains(&digits) {
        let after = rest[digits..].trim_start();
        if let Some(name) = after.strip_prefix(['-', '.', '_', ')'])
            && name.chars().any(char::is_alphabetic)
        {
            rest = name.trim_start();
        }
    }
    let mut depth = 0;
    let mut out = String::new();
    for c in rest.chars() {
        match c {
            '(' | '[' => depth += 1,
            ')' | ']' => depth = (depth - 1).max(0),
            _ if depth == 0 => out.push(if c == '_' { ' ' } else { c }),
            _ => {}
        }
    }
    let lower = out.to_lowercase();
    // Lowercasing can change byte positions outside ASCII. Leave those alone.
    if lower.len() == out.len() {
        let end = [" feat. ", " feat ", " ft. ", " ft "]
            .iter()
            .filter_map(|mark| lower.find(mark))
            .chain(lower.find(" - ").filter(|at| {
                [
                    "remaster", "version", "edit", "mono", "stereo", "live", "bonus",
                ]
                .iter()
                .any(|word| lower[*at..].contains(word))
            }))
            .min();
        if let Some(end) = end.filter(|end| *end > 0 && out.is_char_boundary(*end)) {
            out.truncate(end);
        }
    }
    let out = out.split_whitespace().collect::<Vec<_>>().join(" ");
    if out.is_empty() {
        title.trim().into()
    } else {
        out
    }
}

/// Names the scanner fills in for songs without tags say nothing in a search.
fn known(name: &str) -> &str {
    match name.trim() {
        "Unknown Artist" | "Unknown Album" => "",
        name => name,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn titles_compare_by_their_words() {
        for (title, expected) in [
            (
                "02 - City Ruins _ Rays of Light",
                "City Ruins Rays of Light",
            ),
            ("99 Luftballons", "99 Luftballons"),
            ("Afterglow (feat. Somebody) [Live]", "Afterglow"),
            ("Afterglow feat. Somebody", "Afterglow"),
            ("Afterglow - 2011 Remaster", "Afterglow"),
            ("Afterglow - Part Two", "Afterglow - Part Two"),
            ("(Intro)", "(Intro)"),
            ("7", "7"),
            ("夜に駆ける (Live)", "夜に駆ける"),
        ] {
            assert_eq!(bare(title), expected);
        }
        assert_eq!(likeness("Salt & Pepper!", "salt and pepper"), 1.);
        assert!(likeness("Halo 3 ODST Original Soundtrack", "Halo 3: ODST") > 0.4);
        assert!(likeness("Afterglow", "Backseat") < 0.2);
        assert_eq!(likeness("", ""), 0.);
    }

    /// Asks the real services about a well-known record.
    #[test]
    #[ignore]
    fn services_still_answer() {
        let song = lyrics::Song {
            title: "Digital Love".into(),
            artist: "Daft Punk".into(),
            album: "Discovery".into(),
            duration: Some(301),
        };
        let found = lyrics::find(&song).unwrap().unwrap();
        println!(
            "lyrics: timed {}, {} lines",
            found.synced,
            found.text.lines().count()
        );
        let found = catalog::releases("Discovery", "Daft Punk", 14);
        println!("failed: {:?}", found.failed);
        for release in &found.releases {
            println!(
                "{:?} {} / {} {:?} {} songs [{}]",
                release.source,
                release.title,
                release.artist,
                release.year,
                release.songs,
                release.note
            );
        }
        for source in [
            catalog::Source::MusicBrainz,
            catalog::Source::Apple,
            catalog::Source::Deezer,
        ] {
            let Some(release) = found.releases.iter().find(|r| r.source == source) else {
                println!("{source:?}: none");
                continue;
            };
            match catalog::album(source, &release.id) {
                Ok(songs) => println!("{source:?}: {} songs, first {:?}", songs.len(), songs[0]),
                Err(error) => println!("{source:?}: {error}"),
            }
            for url in [&release.thumb, &release.cover] {
                println!("  {url}: {:?}", image(url).map(|bytes| bytes.len()));
            }
        }
        let found = catalog::songs("Digital Love", "Daft Punk", "Discovery", Some(301_000));
        println!("songs failed: {:?}", found.failed);
        for song in found.songs.iter().take(5) {
            println!(
                "{} / {} / {} #{:?} {:?} {:?}",
                song.title, song.artist, song.album, song.track_no, song.year, song.duration_ms
            );
        }
    }

    #[test]
    fn covers_only_come_from_the_catalogs() {
        for url in [
            "http://coverartarchive.org/release/x/front",
            "https://coverartarchive.org.example.com/a.jpg",
            "https://example.com/.mzstatic.com",
            "https://localhost/a.jpg",
            "file:///C:/a.jpg",
        ] {
            assert!(matches!(image(url), Err(OnlineError::Invalid)), "{url}");
        }
    }
}

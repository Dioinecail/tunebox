//! Who an artist is: a picture, their popular songs and similar artists, from
//! Deezer. MusicBrainz helps with names written in another alphabet.
use super::{
    Result,
    catalog::{DEEZER, brainz, list, terms},
    fold, json, text,
};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone, Debug, Default, PartialEq)]
pub struct Profile {
    pub name: String,
    /// Where to download the picture. Empty if there is none.
    pub picture: String,
    pub fans: u32,
    /// Titles, the most popular first.
    pub top: Vec<String>,
    /// Names, the closest first.
    pub related: Vec<String>,
}

struct Match {
    id: u64,
    name: String,
    picture: String,
    fans: u32,
}

/// Names that stand for nobody in particular.
pub fn nobody(name: &str) -> bool {
    matches!(
        fold(name).as_str(),
        "" | "unknown" | "unknownartist" | "various" | "variousartists" | "va" | "soundtrack"
    )
}

/// The first of several artists on one song.
fn first(name: &str) -> Option<&str> {
    let lower = name.to_lowercase();
    // Lowercasing can change byte positions outside ASCII. Leave those alone.
    if lower.len() != name.len() {
        return None;
    }
    [
        " feat", "(feat", "[feat", "(with ", " ft.", "(ft", " ft ", " with ", " vs", " x ", " & ",
        " and ", ", ", ";", " / ",
    ]
    .iter()
    .filter_map(|mark| lower.find(mark))
    .min()
    .filter(|end| *end > 0 && name.is_char_boundary(*end))
    .map(|end| name[..end].trim_end_matches(['(', '[', ' ']))
}

fn search(name: &str) -> Result<Option<Match>> {
    let found = json(
        &format!("{DEEZER}/search/artist"),
        &[("q", name), ("limit", "15")],
    )?;
    let wanted = fold(name);
    Ok(list(&found, "data")
        .filter(|artist| fold(&text(artist, "name")) == wanted)
        .map(|artist| {
            let picture = text(artist, "picture_xl");
            Match {
                id: artist["id"].as_u64().unwrap_or_default(),
                name: text(artist, "name"),
                // Without a picture, the address has a gap where its name goes.
                picture: if picture.contains("/artist//") {
                    String::new()
                } else {
                    picture
                },
                fans: artist["nb_fan"].as_u64().unwrap_or_default() as u32,
            }
        })
        .max_by_key(|artist| artist.fans))
}

fn readable(name: &str) -> bool {
    name.chars().any(|c| c.is_ascii_alphabetic())
}

/// Other spellings of a name in the Latin alphabet.
fn aliases(name: &str) -> Result<Vec<String>> {
    let words = terms(name);
    let found = brainz(
        "artist",
        &[
            ("query", &format!("artist:\"{words}\" OR alias:\"{words}\"")),
            ("limit", "3"),
        ],
    )?;
    let wanted = fold(name);
    let mut names = Vec::new();
    for artist in list(&found, "artists") {
        let own = text(artist, "name");
        let others: Vec<_> = list(artist, "aliases").map(|a| text(a, "name")).collect();
        if !others.iter().chain([&own]).any(|name| fold(name) == wanted) {
            continue;
        }
        // "Okabe, Keiichi" sorts by the family name.
        let sorted = text(artist, "sort-name");
        let turned = sorted
            .split_once(", ")
            .map(|(family, given)| format!("{given} {family}"));
        names.extend([own].into_iter().chain(turned).chain(others));
    }
    let mut seen = std::collections::HashSet::from([wanted]);
    names.retain(|name| readable(name) && seen.insert(fold(name)));
    names.truncate(3);
    Ok(names)
}

pub fn find(name: &str) -> Result<Option<Profile>> {
    if nobody(name) {
        return Ok(None);
    }
    let mut best = search(name)?;
    if best.is_none() || !readable(name) {
        // The artist can have a second, better known entry under another spelling.
        for alias in aliases(name).unwrap_or_default() {
            if let Some(other) = search(&alias)?
                && best.as_ref().is_none_or(|best| other.fans > best.fans)
            {
                best = Some(other);
            }
        }
    }
    if best.is_none()
        && let Some(first) = first(name).filter(|first| !nobody(first))
    {
        best = search(first)?;
    }
    let Some(artist) = best else {
        return Ok(None);
    };
    let ask = |what: &str, limit: &str| {
        json(
            &format!("{DEEZER}/artist/{}/{what}", artist.id),
            &[("limit", limit)],
        )
    };
    let names = |value: &serde_json::Value, key: &str| -> Vec<String> {
        list(value, "data")
            .map(|item| text(item, key))
            .filter(|name| !name.is_empty())
            .collect()
    };
    Ok(Some(Profile {
        top: names(&ask("top", "100")?, "title"),
        related: names(&ask("related", "50")?, "name"),
        name: artist.name,
        picture: artist.picture,
        fans: artist.fans,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_of_groups_and_guests() {
        for (name, expected) in [
            ("Nova feat. Lumen", Some("Nova")),
            ("Nova (feat. Lumen)", Some("Nova")),
            ("Nova & Lumen", Some("Nova")),
            ("Nova, Lumen", Some("Nova")),
            ("Nova x Lumen", Some("Nova")),
            ("Nova", None),
            ("Maxx", None),
            ("岡部啓一, 帆足圭吾", Some("岡部啓一")),
        ] {
            assert_eq!(first(name), expected, "{name}");
        }
        assert!(nobody("Unknown Artist") && nobody(" ") && nobody("Various Artists"));
        assert!(!nobody("The Unknown"));
    }

    /// Asks the real services about well-known names.
    #[test]
    #[ignore]
    fn artists_are_still_found() {
        for name in [
            "Daft Punk",
            "Linkin Park & Jay-Z",
            "岡部啓一",
            "Unknown Artist",
        ] {
            match find(name) {
                Ok(Some(p)) => println!(
                    "{name}: {} with {} fans, picture {}, {} songs, related {:?}",
                    p.name,
                    p.fans,
                    p.picture,
                    p.top.len(),
                    &p.related[..p.related.len().min(4)]
                ),
                other => println!("{name}: {other:?}"),
            }
        }
    }
}

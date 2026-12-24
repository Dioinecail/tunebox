//! Everything the artist page shows. Most of it comes from the library. The
//! picture, the popular songs and similar artists can come from a catalog.
use super::{
    AlbumRow, Category, GroupRow, Library, Result, Track, artist_names, artwork::Artwork,
    browse::Group, track,
};
use crate::{
    error::AppError,
    services::online::{
        self,
        artists::{Profile, nobody},
        bare, fold, likeness,
    },
};
use rusqlite::{Connection, OptionalExtension};
use serde::Serialize;
use specta::Type;
use std::collections::{HashMap, HashSet};

const TOP: usize = 10;
const SIMILAR: usize = 12;
/// Pictures and popular songs change slowly. An artist that wasn't found gets
/// another look a little sooner.
const FRESH: i64 = 45 * 86_400;
const RETRY: i64 = 10 * 86_400;

#[derive(Serialize, Type)]
pub struct ArtistSong {
    pub track: Track,
    pub plays: u32,
}

#[derive(Serialize, Type)]
pub struct SimilarArtist {
    pub artist: GroupRow,
    pub picture: Option<String>,
}

#[derive(Serialize, Type)]
pub struct Artist {
    pub name: String,
    pub songs: u32,
    pub plays: u32,
    pub duration_ms: f64,
    /// How long the listener has heard this artist, roughly.
    pub heard_ms: f64,
    /// How many of the songs they have played at least once.
    pub heard_songs: u32,
    /// When they first and last played one of these songs.
    pub first_play: Option<f64>,
    pub last_play: Option<f64>,
    /// 1 for the artist they play most. Only for artists they have played.
    pub rank: Option<u32>,
    pub first_year: Option<u32>,
    pub last_year: Option<u32>,
    pub genres: Vec<String>,
    pub cover_id: u32,
    pub top: Vec<ArtistSong>,
    /// The top songs follow what people play elsewhere, not only here.
    pub charted: bool,
    pub most_played: Vec<ArtistSong>,
    pub albums: Vec<AlbumRow>,
    pub appears_on: Vec<AlbumRow>,
    pub similar: Vec<SimilarArtist>,
    pub picture: Option<String>,
    /// The listener picked the picture.
    pub chosen: bool,
    /// Nobody has looked online yet, or not for a long time.
    pub stale: bool,
}

#[derive(Default)]
struct Kept {
    profile: Option<Profile>,
    picture: Option<String>,
    checked_at: Option<i64>,
    chosen: Option<Vec<u8>>,
}

impl Kept {
    fn portrait(&self, art: &Artwork) -> Option<String> {
        match &self.chosen {
            Some(bytes) => art
                .keep_portrait(bytes)
                .and_then(|hash| art.portrait(&hash)),
            None => self.picture.as_deref().and_then(|hash| art.portrait(hash)),
        }
    }
}

/// What the catalog said about every artist so far.
pub(super) struct Profiles(HashMap<String, (Profile, Option<String>)>);

impl Profiles {
    pub fn load(db: &Connection) -> Result<Self> {
        let mut stmt =
            db.prepare_cached("SELECT name,found,picture FROM artists WHERE found IS NOT NULL")?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(0)?,
                r.get::<_, String>(1)?,
                r.get::<_, Option<String>>(2)?,
            ))
        })?;
        let mut known = HashMap::new();
        for row in rows {
            let (name, found, picture) = row?;
            if let Ok(profile) = serde_json::from_str(&found) {
                known.insert(name.to_lowercase(), (profile, picture));
            }
        }
        Ok(Self(known))
    }

    /// Lowercase names that go with any of these, and how closely.
    pub fn related(&self, artists: &HashSet<&str>) -> HashMap<String, f32> {
        let mut found: HashMap<String, f32> = HashMap::new();
        let mut add = |name: String, value: f32| {
            let best = found.entry(name).or_default();
            *best = best.max(value);
        };
        let closeness = |place: usize| 0.85 / (1. + place as f32 / 25.);
        for name in artists {
            if let Some((profile, _)) = self.0.get(*name) {
                for (place, other) in profile.related.iter().enumerate() {
                    add(other.to_lowercase(), closeness(place));
                }
            }
        }
        // It works both ways: whoever lists these artists is close to them.
        for (name, (profile, _)) in &self.0 {
            let place = profile
                .related
                .iter()
                .position(|other| artists.contains(other.to_lowercase().as_str()));
            if let Some(place) = place {
                add(name.clone(), closeness(place));
            }
        }
        found
    }
}

/// Whether a credit such as "Nova feat. Lumen" includes this artist.
fn credited(credit: &str, name: &str) -> bool {
    let (credit, name) = (credit.to_lowercase(), name.to_lowercase());
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    !name.is_empty()
        && credit.match_indices(&name).any(|(at, _)| {
            edge(credit[..at].chars().next_back()) && edge(credit[at + name.len()..].chars().next())
        })
}

fn json(ids: &[u32]) -> String {
    serde_json::json!(ids).to_string()
}

/// Songs by popularity, matched by title.
fn charts(titles: &[String], songs: &[ArtistSong]) -> Vec<usize> {
    let names: Vec<(String, String)> = songs
        .iter()
        .map(|s| {
            let name = bare(&s.track.title);
            (fold(&name), name)
        })
        .collect();
    let mut found = Vec::new();
    let mut used = HashSet::new();
    for title in titles {
        let title = bare(title);
        let folded = fold(&title);
        if folded.is_empty() || !used.insert(folded.clone()) {
            continue;
        }
        let best = names
            .iter()
            .enumerate()
            .filter(|(i, _)| !songs[*i].track.missing && !found.contains(i))
            .map(|(i, (key, name))| {
                let like = if *key == folded {
                    1.
                } else {
                    likeness(name, &title)
                };
                (i, like)
            })
            .filter(|(_, like)| *like > 0.86)
            // Songs come with the most played first, so keep the earlier one.
            .reduce(|best, next| if next.1 > best.1 { next } else { best });
        if let Some((i, _)) = best {
            found.push(i);
            if found.len() == TOP {
                break;
            }
        }
    }
    found
}

impl Library {
    fn kept(&self, name: &str) -> Result<Kept> {
        Ok(self
            .read()?
            .query_row(
                "SELECT found,picture,checked_at,chosen FROM artists WHERE name=?",
                [name],
                |r| {
                    Ok(Kept {
                        profile: r
                            .get::<_, Option<String>>(0)?
                            .and_then(|found| serde_json::from_str(&found).ok()),
                        picture: r.get(1)?,
                        checked_at: r.get(2)?,
                        chosen: r.get(3)?,
                    })
                },
            )
            .optional()?
            .unwrap_or_default())
    }

    fn songs_by(&self, name: &str) -> Result<Vec<ArtistSong>> {
        let db = self.read()?;
        let mut stmt = db.prepare_cached(
            "SELECT id,title,artist,album,genre,year,date_added,mtime,duration_ms,missing,tag_error,custom_tags,
                (SELECT count(*) FROM plays WHERE track_id=t.id) AS plays,
                (SELECT count(DISTINCT playlist_id) FROM playlist_tracks WHERE track_id=t.id) AS lists
            FROM library_tracks t WHERE artist COLLATE NOCASE=?
            ORDER BY missing,plays+2*lists DESC,year DESC,title COLLATE NOCASE,id",
        )?;
        Ok(stmt
            .query_map([name], |r| {
                Ok(ArtistSong {
                    track: track(r)?,
                    plays: r.get("plays")?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Songs by others with this artist as a guest or as the album artist.
    fn guest_songs(&self, name: &str) -> Result<Vec<u32>> {
        let db = self.read()?;
        let mut stmt = db.prepare_cached(
            "SELECT id,artist,coalesce(album_artist,''),title FROM library_tracks
            WHERE artist COLLATE NOCASE<>?1 AND (instr(lower(artist),lower(?1))
                OR instr(lower(album_artist),lower(?1)) OR instr(lower(title),lower(?1)))",
        )?;
        let mut rows = stmt.query([name])?;
        let mut ids = Vec::new();
        while let Some(row) = rows.next()? {
            let [artist, owner, title]: [String; 3] = [row.get(1)?, row.get(2)?, row.get(3)?];
            // Titles only name guests in brackets or after "feat."
            let guests = title.find(['(', '[']).map_or("", |at| &title[at..]);
            if credited(&artist, name) || credited(&owner, name) || credited(guests, name) {
                ids.push(row.get(0)?);
            }
        }
        Ok(ids)
    }

    /// The artist's own albums and the ones by others they are on.
    fn albums_with(
        &self,
        name: &str,
        songs: &[u32],
        guest: &[u32],
    ) -> Result<(Vec<AlbumRow>, Vec<AlbumRow>)> {
        let db = self.read()?;
        let mut stmt = db.prepare_cached(
            "SELECT record_name,json_group_array(DISTINCT artist),count(*),
                coalesce(min(id) FILTER(WHERE missing=0 AND art_hash IS NOT NULL),min(id) FILTER(WHERE missing=0),min(id)),
                max(year),max(date_added),
                2*count(*) FILTER(WHERE id IN (SELECT value FROM json_each(?1)))>=count(*)
                    OR max(coalesce(trim(album_artist),'')=?3 COLLATE NOCASE)
            FROM library_tracks WHERE record_name<>'' AND record_name IN (
                SELECT record_name FROM library_tracks WHERE id IN (
                    SELECT value FROM json_each(?1) UNION SELECT value FROM json_each(?2)
                )
            ) GROUP BY 1 ORDER BY max(year) DESC,1",
        )?;
        let mut rows = stmt.query((json(songs), json(guest), name))?;
        let (mut own, mut others) = (Vec::new(), Vec::new());
        while let Some(r) = rows.next()? {
            let album = AlbumRow {
                name: r.get(0)?,
                artists: artist_names(r.get(1)?),
                songs: r.get(2)?,
                cover_id: r.get(3)?,
                year: r.get(4)?,
                added: r.get(5)?,
            };
            if r.get(6)? {
                own.push(album);
            } else {
                others.push(album);
            }
        }
        Ok((own, others))
    }

    fn similar_artists(&self, name: &str, art: &Artwork) -> Result<Vec<SimilarArtist>> {
        let profiles = Profiles::load(&*self.read()?)?;
        let key = name.to_lowercase();
        let mut related: Vec<_> = profiles
            .related(&HashSet::from([key.as_str()]))
            .into_iter()
            .collect();
        related.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let db_names: HashSet<String> = related.iter().map(|(name, _)| name.clone()).collect();
        // Catalogs don't know everyone. Whoever sounds alike fills the rest.
        let alike = self.shelf()?.artists_like(name);
        let order: Vec<String> = related
            .into_iter()
            .map(|(name, _)| name)
            .chain(
                alike
                    .into_iter()
                    .filter(|name| !db_names.contains(name))
                    .take(SIMILAR),
            )
            .filter(|other| *other != key && !nobody(other) && !credited(other, name))
            .collect();
        let db = self.read()?;
        let mut stmt = db.prepare_cached(
            "SELECT artist,count(*),coalesce(min(id) FILTER(WHERE art_hash IS NOT NULL),min(id))
            FROM library_tracks WHERE missing=0 AND artist COLLATE NOCASE=? HAVING count(*)>0",
        )?;
        let mut found = Vec::new();
        for other in order {
            let row = stmt
                .query_row([&other], |r| {
                    Ok(GroupRow {
                        group: Group {
                            kind: Category::Artist,
                            name: r.get(0)?,
                            artists: Vec::new(),
                        },
                        songs: r.get(1)?,
                        cover_id: r.get(2)?,
                    })
                })
                .optional()?;
            if let Some(artist) = row {
                let picture = profiles
                    .0
                    .get(&other)
                    .and_then(|(_, picture)| art.portrait(picture.as_deref()?));
                found.push(SimilarArtist { artist, picture });
                if found.len() == SIMILAR {
                    break;
                }
            }
        }
        Ok(found)
    }

    pub fn artist(&self, name: &str, art: &Artwork) -> Result<Option<Artist>> {
        let songs = self.songs_by(name)?;
        let ids: Vec<u32> = songs.iter().map(|s| s.track.id).collect();
        let guest = self.guest_songs(name)?;
        if songs.is_empty() && guest.is_empty() {
            return Ok(None);
        }
        let (albums, appears_on) = self.albums_with(name, &ids, &guest)?;
        let kept = self.kept(name)?;
        let now: i64 = self
            .read()?
            .query_row("SELECT unixepoch()", [], |r| r.get(0))?;
        // Not inside the answer below: the database would stay taken until the
        // whole of it is put together, and other parts of it need it as well.
        let (first_play, last_play) = self.read()?.query_row(
            "SELECT min(played_at),max(played_at) FROM plays WHERE track_id IN (SELECT value FROM json_each(?))",
            [json(&ids)],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let plays: u32 = songs.iter().map(|s| s.plays).sum();
        let rank = if plays == 0 {
            None
        } else {
            Some(self.read()?.query_row(
                "SELECT 1+count(*) FROM (SELECT 1 FROM plays JOIN library_tracks t ON t.id=track_id
                WHERE t.artist<>'' GROUP BY t.artist COLLATE NOCASE HAVING count(*)>?)",
                [plays],
                |r| r.get(0),
            )?)
        };
        let picture = kept.portrait(art);
        let profile = kept.profile.unwrap_or_default();
        let wait = if profile.name.is_empty() {
            RETRY
        } else {
            FRESH
        };
        let stale = !nobody(name)
            && (kept.checked_at.is_none_or(|at| now - at > wait)
                // The artwork cache was emptied.
                || (kept.chosen.is_none() && kept.picture.is_some() && picture.is_none()));

        let mut genres: HashMap<String, (usize, String)> = HashMap::new();
        for genre in songs.iter().filter_map(|s| s.track.genre.as_deref()) {
            if !genre.trim().is_empty() {
                let entry = genres.entry(genre.to_lowercase()).or_default();
                *entry = (entry.0 + 1, genre.trim().to_owned());
            }
        }
        let mut genres: Vec<_> = genres.into_values().collect();
        genres.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.cmp(&b.1)));
        let years = || {
            songs
                .iter()
                .filter_map(|s| s.track.year)
                .filter(|year| *year > 1000)
        };

        let mut top = charts(&profile.top, &songs);
        let charted = !top.is_empty();
        for (i, song) in songs.iter().enumerate() {
            if top.len() >= TOP / 2 || song.track.missing {
                break;
            }
            if !top.contains(&i) {
                top.push(i);
            }
        }
        let mut most: Vec<usize> = (0..songs.len()).filter(|i| songs[*i].plays > 0).collect();
        most.sort_by_key(|i| std::cmp::Reverse(songs[*i].plays));
        most.truncate(TOP);
        let list = |places: Vec<usize>| -> Vec<ArtistSong> {
            places
                .into_iter()
                .map(|i| ArtistSong {
                    track: songs[i].track.clone(),
                    plays: songs[i].plays,
                })
                .collect()
        };
        let cover_id = albums
            .iter()
            .chain(&appears_on)
            .map(|album| album.cover_id)
            .chain(ids.first().copied())
            .next()
            .unwrap_or_default();
        Ok(Some(Artist {
            // Spelled as in the library, not as in the link.
            name: songs
                .first()
                .map_or_else(|| name.to_owned(), |s| s.track.artist.clone()),
            songs: songs.len() as u32,
            plays,
            duration_ms: songs
                .iter()
                .filter_map(|s| s.track.duration_ms)
                .map(f64::from)
                .sum(),
            heard_ms: songs
                .iter()
                .map(|s| f64::from(s.plays) * f64::from(s.track.duration_ms.unwrap_or_default()))
                .sum(),
            heard_songs: songs.iter().filter(|s| s.plays > 0).count() as u32,
            first_play,
            last_play,
            rank,
            first_year: years().min(),
            last_year: years().max(),
            genres: genres.into_iter().take(3).map(|(_, name)| name).collect(),
            cover_id,
            top: list(top),
            charted,
            most_played: list(most),
            albums,
            appears_on,
            similar: self.similar_artists(name, art)?,
            picture,
            chosen: kept.chosen.is_some(),
            stale,
        }))
    }

    /// The listener's own picture of an artist, or the one from the catalog.
    pub(super) fn portrait_of(&self, name: &str, art: &Artwork) -> Result<Option<String>> {
        Ok(self.kept(name)?.portrait(art))
    }

    /// Ask the catalog about an artist and keep the answer.
    pub fn look_up_artist(&self, name: &str, art: &Artwork) -> Result<()> {
        let kept = self.kept(name)?;
        let offline = |error: online::OnlineError| AppError::Online(error.to_string());
        let found = online::artists::find(name).map_err(offline)?;
        let picture = match found.as_ref().map(|p| p.picture.as_str()) {
            Some(url) if !url.is_empty() => {
                let same = kept.profile.as_ref().is_some_and(|old| old.picture == url);
                match kept
                    .picture
                    .filter(|hash| same && art.portrait(hash).is_some())
                {
                    Some(hash) => Some(hash),
                    None => online::image(url)
                        .map_err(|error| tracing::warn!(%error, "No artist picture"))
                        .ok()
                        .and_then(|bytes| art.keep_portrait(&bytes)),
                }
            }
            _ => None,
        };
        self.write()?.execute(
            "INSERT INTO artists(name,found,picture,checked_at) VALUES(?,?,?,unixepoch())
            ON CONFLICT(name) DO UPDATE SET found=excluded.found,picture=excluded.picture,checked_at=excluded.checked_at",
            (
                name,
                found.map(|profile| serde_json::json!(profile).to_string()),
                picture,
            ),
        )?;
        Ok(())
    }

    /// Whether anybody has asked the catalog about this song's artist.
    pub fn unknown_artist(&self, song: u32) -> Result<Option<String>> {
        Ok(self
            .read()?
            .query_row(
                "SELECT artist FROM library_tracks t WHERE id=? AND NOT EXISTS (
                    SELECT 1 FROM artists a WHERE a.name=t.artist AND checked_at IS NOT NULL
                )",
                [song],
                |r| r.get(0),
            )
            .optional()?
            .filter(|name: &String| !nobody(name)))
    }

    /// Use this picture for the artist, or go back to the one that was found.
    pub fn choose_portrait(&self, name: &str, jpeg: Option<&[u8]>) -> Result<()> {
        self.write()?.execute(
            "INSERT INTO artists(name,chosen) VALUES(?,?)
            ON CONFLICT(name) DO UPDATE SET chosen=excluded.chosen",
            (name, jpeg),
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::open;
    use super::*;
    use std::{path::Path, sync::Arc};

    fn library(dir: &Path) -> (Arc<Library>, Artwork) {
        let lib = Arc::new(open(dir));
        lib.write()
            .unwrap()
            .execute_batch(
                "INSERT INTO folders(path,prefix) VALUES('C:/Music','c:/music/');
                INSERT INTO tracks(id,path,path_key,title,artist,album,album_artist,genre,year,duration_ms,size,mtime)
                SELECT value->>0,'C:/Music/'||(value->>0),'c:/music/'||(value->>0),value->>1,value->>2,value->>3,
                    value->>4,value->>5,value->>6,60000,1,1 FROM json_each('[
                    [1,\"First Light\",\"Nova\",\"Dawn\",null,\"Pop\",2001],
                    [2,\"Second Sun (Live)\",\"nova\",\"Dawn\",null,\"Pop\",2001],
                    [3,\"Third Moon\",\"Nova\",\"Dusk\",\"Nova\",\"Rock\",2010],
                    [4,\"Duet\",\"Lumen feat. Nova\",\"Prism\",\"Lumen\",\"Pop\",2005],
                    [5,\"Solo\",\"Lumen\",\"Prism\",\"Lumen\",\"Pop\",2005],
                    [6,\"Trio (with Nova)\",\"Lumen\",\"Prism\",\"Lumen\",\"Pop\",2005],
                    [7,\"Fast\",\"Supernova\",\"Other\",null,\"Jazz\",1990],
                    [8,\"Faster\",\"Supernova\",\"Other\",null,\"Jazz\",1990],
                    [9,\"Hit\",\"Nova\",\"Hits\",\"Various Artists\",\"Pop\",0],
                    [10,\"Hit 2\",\"Lumen\",\"Hits\",\"Various Artists\",\"Pop\",2012],
                    [11,\"Hit 3\",\"Supernova\",\"Hits\",\"Various Artists\",\"Pop\",2012]]');
                INSERT INTO plays(track_id) VALUES(3),(3),(1);",
            )
            .unwrap();
        let art = Artwork::start(lib.clone(), dir.join("cache")).unwrap();
        (lib, art)
    }

    #[test]
    fn a_page_gathers_songs_albums_and_guests() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, art) = library(dir.path());
        let page = lib.artist("NOVA", &art).unwrap().unwrap();
        assert_eq!((page.name.as_str(), page.songs, page.plays), ("Nova", 4, 3));
        assert_eq!((page.first_year, page.last_year), (Some(2001), Some(2010)));
        assert_eq!(page.genres, ["Pop", "Rock"]);
        assert_eq!((page.duration_ms, page.heard_ms), (240_000., 180_000.));
        assert!(page.first_play.is_some() && page.last_play >= page.first_play);
        assert_eq!((page.heard_songs, page.rank), (2, Some(1)));
        let other = lib.artist("Lumen", &art).unwrap().unwrap();
        assert_eq!(other.rank, (other.plays > 0).then_some(2));
        let ids = |songs: &[ArtistSong]| songs.iter().map(|s| s.track.id).collect::<Vec<_>>();
        assert_eq!(ids(&page.most_played), [3, 1]);
        assert!(!page.charted && ids(&page.top).starts_with(&[3, 1]) && page.top.len() == 4);
        let names = |albums: &[AlbumRow]| albums.iter().map(|a| a.name.clone()).collect::<Vec<_>>();
        assert_eq!(names(&page.albums), ["Dusk", "Dawn"]);
        assert_eq!(names(&page.appears_on), ["Hits", "Prism"]);
        assert!(page.picture.is_none() && !page.chosen && page.stale);
        assert!(lib.artist("Nobody", &art).unwrap().is_none());
        // Never asked about, so never stale.
        assert!(lib.unknown_artist(1).unwrap().is_some());
        assert!(credited("Lumen & Nova", "nova") && !credited("Supernova", "nova"));
    }

    #[test]
    fn popular_songs_and_similar_artists_come_from_the_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, art) = library(dir.path());
        let profile = Profile {
            name: "Nova".into(),
            top: [
                "Not Here",
                "Second Sun",
                "Second Sun (Remix)",
                "First Light",
            ]
            .map(String::from)
            .into(),
            related: vec!["Somebody Else".into(), "SUPERNOVA".into()],
            ..Default::default()
        };
        lib.write()
            .unwrap()
            .execute(
                "INSERT INTO artists(name,found,checked_at) VALUES('nova',?,unixepoch())",
                [serde_json::json!(profile).to_string()],
            )
            .unwrap();
        let page = lib.artist("Nova", &art).unwrap().unwrap();
        assert!(page.charted && !page.stale);
        let top: Vec<_> = page.top.iter().map(|s| s.track.id).collect();
        assert_eq!(top[..2], [2, 1]);
        let similar = |name: &str| -> Vec<String> {
            let page = lib.artist(name, &art).unwrap().unwrap();
            page.similar
                .into_iter()
                .map(|s| s.artist.group.name)
                .collect()
        };
        assert_eq!(similar("Nova"), ["Supernova", "Lumen"]);
        assert_eq!(similar("Supernova")[0], "Nova");
        assert!(lib.unknown_artist(1).unwrap().is_none());
    }

    #[test]
    fn a_chosen_picture_outlives_the_cache() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, art) = library(dir.path());
        let mut bytes = std::io::Cursor::new(Vec::new());
        image::RgbImage::from_pixel(80, 60, image::Rgb([90, 40, 160]))
            .write_to(&mut bytes, image::ImageFormat::Jpeg)
            .unwrap();
        lib.choose_portrait("Nova", Some(bytes.get_ref())).unwrap();
        let picture = |lib: &Library| lib.artist("nova", &art).unwrap().unwrap().picture;
        let path = picture(&lib).unwrap();
        assert!(path.contains("artist-"));
        std::fs::remove_file(&path).unwrap();
        assert_eq!(picture(&lib).as_deref(), Some(path.as_str()));
        assert_eq!(std::fs::read(&path).unwrap(), *bytes.get_ref());
        lib.choose_portrait("NOVA", None).unwrap();
        assert!(picture(&lib).is_none());
    }
}

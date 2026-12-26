//! The listener's page: who they are and what they have listened to.
use super::{
    GroupRow, Library, Result, Track,
    artists::ArtistSong,
    artwork::Artwork,
    home::{ALBUM, COLUMNS, album, rows},
    track,
};
use crate::error::AppError;
use rusqlite::Connection;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::collections::{BTreeMap, HashMap, HashSet};

const TOP: usize = 10;
/// How many pictures of each kind are kept to go back to.
const RECENT: u32 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Type)]
pub enum Span {
    Week,
    Month,
    Year,
    All,
}

impl Span {
    /// Whole days including today, or `None` for everything.
    fn days(self) -> Option<i32> {
        match self {
            Self::Week => Some(7),
            Self::Month => Some(30),
            Self::Year => Some(365),
            Self::All => None,
        }
    }
}

#[derive(Serialize, Type)]
pub struct Profile {
    pub name: String,
    pub about: String,
    pub layout: Option<String>,
    /// Where the pictures are, if the listener chose any.
    pub picture: Option<String>,
    pub banner: Option<String>,
}

/// A picture that was on the page before, or still is.
#[derive(Serialize, Type)]
pub struct RecentPicture {
    pub id: u32,
    pub file: String,
}

/// A name with how often it was played.
#[derive(Serialize, Type)]
pub struct Played {
    pub name: String,
    pub plays: u32,
    pub heard_ms: f64,
    /// Their most played song, for a cover.
    pub cover_id: u32,
    /// An artist's photo.
    pub picture: Option<String>,
}

#[derive(Serialize, Type)]
pub struct PlayedAlbum {
    pub album: GroupRow,
    pub plays: u32,
}

/// Days are counted from 1970 in the listener's own calendar.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub struct Day {
    pub day: i32,
    pub plays: u32,
    pub heard_ms: f64,
}

#[derive(Serialize, Type)]
pub struct OnRepeat {
    pub track: Track,
    pub day: i32,
    pub plays: u32,
}

#[derive(Serialize, Type)]
pub struct Decade {
    pub decade: u32,
    pub plays: u32,
}

/// What the library holds, whatever has been played.
#[derive(Serialize, Type)]
pub struct Shelves {
    pub songs: u32,
    pub albums: u32,
    pub artists: u32,
    pub duration_ms: f64,
    pub heard_songs: u32,
}

#[derive(Serialize, Type)]
pub struct Stats {
    pub today: i32,
    pub plays: u32,
    pub heard_ms: f64,
    /// The same number of days before these. `None` if the history doesn't
    /// reach that far, which would make any comparison unfair.
    pub before: Option<Day>,
    pub songs: u32,
    pub artists: u32,
    pub albums: u32,
    /// Songs heard for the first time.
    pub discovered: u32,
    pub top_songs: Vec<ArtistSong>,
    pub top_artists: Vec<Played>,
    pub top_albums: Vec<PlayedAlbum>,
    pub genres: Vec<Played>,
    pub decades: Vec<Decade>,
    /// Plays by the hour of the day, and by weekday from Sunday.
    pub hours: Vec<u32>,
    pub weekdays: Vec<u32>,
    pub best_day: Option<Day>,
    pub repeat: Option<OnRepeat>,
    /// Every day with music, whatever the span.
    pub days: Vec<Day>,
    pub streak: u32,
    pub longest_streak: u32,
    pub library: Shelves,
}

pub(super) struct Play {
    pub track: u32,
    pub day: i32,
    pub hour: usize,
    /// The date as a number, such as 20261031.
    pub date: u32,
}

pub(super) struct Song {
    pub track: Track,
    pub record: String,
}

/// Everything that was ever played, oldest first, in the listener's own time.
pub(super) struct History {
    pub today: i32,
    pub plays: Vec<Play>,
    pub songs: HashMap<u32, Song>,
}

/// Days in a row with music: the run that is still going, and the longest.
/// Today may still be quiet without ending it.
pub(super) fn streaks(days: impl Iterator<Item = i32>, today: i32) -> (u32, u32) {
    let (mut run, mut longest, mut last) = (0, 0, i32::MIN);
    for day in days {
        run = if last != i32::MIN && day == last + 1 {
            run + 1
        } else {
            1
        };
        longest = longest.max(run);
        last = day;
    }
    let going = last != i32::MIN && today - last <= 1;
    (if going { run } else { 0 }, longest)
}

/// Adds up plays under a name, however it is capitalized.
#[derive(Default)]
pub(super) struct Tally(HashMap<String, Sum>);

#[derive(Default)]
pub(super) struct Sum {
    plays: u32,
    heard_ms: f64,
    /// Each song with its plays and how it spells the name.
    songs: HashMap<u32, (u32, String)>,
}

impl Tally {
    pub fn add(&mut self, name: &str, id: u32, ms: f64) {
        let name = name.trim();
        if name.is_empty() {
            return;
        }
        let sum = self.0.entry(name.to_lowercase()).or_default();
        sum.plays += 1;
        sum.heard_ms += ms;
        sum.songs
            .entry(id)
            .or_insert_with(|| (0, name.to_owned()))
            .0 += 1;
    }

    pub fn top(self, limit: usize) -> Vec<Played> {
        let mut all: Vec<_> = self.0.into_iter().collect();
        all.sort_by(|a, b| b.1.plays.cmp(&a.1.plays).then_with(|| a.0.cmp(&b.0)));
        all.truncate(limit);
        all.into_iter()
            .filter_map(|(_, sum)| {
                let (cover_id, (_, name)) = sum
                    .songs
                    .into_iter()
                    .max_by_key(|(id, (plays, _))| (*plays, std::cmp::Reverse(*id)))?;
                Some(Played {
                    name,
                    plays: sum.plays,
                    heard_ms: sum.heard_ms,
                    cover_id,
                    picture: None,
                })
            })
            .collect()
    }
}

impl Library {
    pub fn profile(&self, art: &Artwork) -> Result<Profile> {
        let (name, about, layout, picture, banner): (_, _, _, Option<Vec<u8>>, Option<Vec<u8>>) =
            self.read()?.query_row(
                "SELECT name,about,layout,picture,banner FROM profile WHERE id=1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)),
            )?;
        // The artwork cache can be emptied at any time, so the originals are
        // kept with the library and put back from there.
        let file = |bytes: Option<Vec<u8>>| {
            bytes
                .and_then(|bytes| art.keep_portrait(&bytes))
                .and_then(|hash| art.portrait(&hash))
        };
        Ok(Profile {
            name,
            about,
            layout,
            picture: file(picture),
            banner: file(banner),
        })
    }

    pub fn save_profile(&self, name: &str, about: &str, layout: Option<&str>) -> Result<()> {
        let short = |text: &str, most| text.trim().chars().take(most).collect::<String>();
        if layout.is_some_and(|layout| layout.chars().count() > 8000) {
            return Err(AppError::StaleSelection);
        }
        self.write()?.execute(
            "UPDATE profile SET name=?,about=?,layout=? WHERE id=1",
            (short(name, 60), short(about, 160), layout),
        )?;
        Ok(())
    }

    pub fn set_profile_picture(&self, banner: bool, jpeg: Option<&[u8]>) -> Result<()> {
        let column = if banner { "banner" } else { "picture" };
        let mut db = self.write()?;
        let tx = db.transaction()?;
        tx.execute(&format!("UPDATE profile SET {column}=? WHERE id=1"), [jpeg])?;
        if let Some(jpeg) = jpeg {
            let used: i64 = tx.query_row(
                "SELECT coalesce(max(used),0)+1 FROM profile_pictures",
                [],
                |r| r.get(0),
            )?;
            // The same picture again only moves to the front.
            let known = tx.execute(
                "UPDATE profile_pictures SET used=? WHERE banner=? AND jpeg=?",
                (used, banner, jpeg),
            )?;
            if known == 0 {
                tx.execute(
                    "INSERT INTO profile_pictures(banner,jpeg,used) VALUES(?,?,?)",
                    (banner, jpeg, used),
                )?;
            }
            tx.execute(
                "DELETE FROM profile_pictures WHERE banner=?1 AND id NOT IN
                    (SELECT id FROM profile_pictures WHERE banner=?1 ORDER BY used DESC LIMIT ?2)",
                (banner, RECENT),
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn recent_pictures(&self, banner: bool, art: &Artwork) -> Result<Vec<RecentPicture>> {
        let kept: Vec<(u32, Vec<u8>)> = rows(
            &*self.read()?,
            "SELECT id,jpeg FROM profile_pictures WHERE banner=? ORDER BY used DESC",
            [banner],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        Ok(kept
            .into_iter()
            .filter_map(|(id, jpeg)| {
                let file = art.portrait(&art.keep_portrait(&jpeg)?)?;
                Some(RecentPicture { id, file })
            })
            .collect())
    }

    pub fn use_recent_picture(&self, id: u32) -> Result<()> {
        let (banner, jpeg): (bool, Vec<u8>) = self.read()?.query_row(
            "SELECT banner,jpeg FROM profile_pictures WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        self.set_profile_picture(banner, Some(&jpeg))
    }

    pub fn forget_recent_picture(&self, id: u32) -> Result<()> {
        self.write()?
            .execute("DELETE FROM profile_pictures WHERE id=?", [id])?;
        Ok(())
    }

    pub fn stats(&self, span: Span, art: &Artwork) -> Result<Stats> {
        let mut stats = {
            let db = self.read()?;
            let history = History::read(&db)?;
            let from = span.days().map(|days| history.today - days + 1);
            history.stats(&db, from, history.today)?
        };
        // Asks for one artist at a time, so the database can't be held here.
        for artist in &mut stats.top_artists {
            artist.picture = self.portrait_of(&artist.name, art)?;
        }
        Ok(stats)
    }
}

impl History {
    pub fn read(db: &Connection) -> Result<Self> {
        let day =
            |time: &str| format!("CAST(julianday(date({time},'localtime'))-2440587.5 AS INTEGER)");
        let today: i32 = db.query_row(&format!("SELECT {}", day("'now'")), [], |r| r.get(0))?;
        let plays = rows(
            db,
            &format!(
                "SELECT track_id,{},CAST(strftime('%H',played_at,'unixepoch','localtime') AS INTEGER),
                    CAST(strftime('%Y%m%d',played_at,'unixepoch','localtime') AS INTEGER)
                FROM plays WHERE track_id IN (SELECT id FROM library_tracks) ORDER BY played_at,id",
                day("played_at,'unixepoch'")
            ),
            [],
            |r| {
                Ok(Play {
                    track: r.get(0)?,
                    // A clock that was wrong for a while must not reach ahead.
                    day: r.get::<_, i32>(1)?.min(today),
                    hour: r.get::<_, usize>(2)?.min(23),
                    date: r.get(3)?,
                })
            },
        )?;
        let songs = rows(
            db,
            &format!(
                "SELECT {COLUMNS},t.record_name FROM library_tracks t
                WHERE t.id IN (SELECT track_id FROM plays)"
            ),
            [],
            |r| {
                Ok(Song {
                    track: track(r)?,
                    record: r.get::<_, Option<String>>(12)?.unwrap_or_default(),
                })
            },
        )?
        .into_iter()
        .map(|song| (song.track.id, song))
        .collect();
        Ok(Self {
            today,
            plays,
            songs,
        })
    }

    pub fn length(&self, id: u32) -> f64 {
        self.songs
            .get(&id)
            .and_then(|song| song.track.duration_ms)
            .map_or(0.0, f64::from)
    }

    /// What was heard from one day to another, both included. Without a first
    /// day it starts at the beginning.
    pub fn stats(&self, db: &Connection, start: Option<i32>, to: i32) -> Result<Stats> {
        let (today, plays, heard) = (self.today, &self.plays, &self.songs);
        let from = start.unwrap_or(i32::MIN);
        let mut days: BTreeMap<i32, Day> = BTreeMap::new();
        let mut counts: HashMap<u32, u32> = HashMap::new();
        let mut in_a_day: HashMap<(u32, i32), u32> = HashMap::new();
        let mut known = HashSet::new();
        let (mut artists, mut records, mut genres) =
            (Tally::default(), Tally::default(), Tally::default());
        let mut decades: BTreeMap<u32, u32> = BTreeMap::new();
        let (mut hours, mut weekdays) = (vec![0; 24], vec![0; 7]);
        let (mut total, mut heard_ms, mut discovered) = (0, 0.0, 0);
        for play in plays {
            let ms = self.length(play.track);
            let entry = days.entry(play.day).or_insert(Day {
                day: play.day,
                plays: 0,
                heard_ms: 0.0,
            });
            entry.plays += 1;
            entry.heard_ms += ms;
            let new = known.insert(play.track);
            if play.day < from || play.day > to {
                continue;
            }
            total += 1;
            heard_ms += ms;
            discovered += u32::from(new);
            hours[play.hour] += 1;
            // The first day of 1970 was a Thursday.
            weekdays[(play.day + 4).rem_euclid(7) as usize] += 1;
            *counts.entry(play.track).or_default() += 1;
            *in_a_day.entry((play.track, play.day)).or_default() += 1;
            if let Some(Song { track, record }) = heard.get(&play.track) {
                artists.add(&track.artist, play.track, ms);
                records.add(record, play.track, ms);
                genres.add(track.genre().unwrap_or_default(), play.track, ms);
                if let Some(year) = track.year().filter(|year| *year > 1000) {
                    *decades.entry(year / 10 * 10).or_default() += 1;
                }
            }
        }

        let before = start.and_then(|from| {
            let first = *days.keys().next()?;
            let start = from.checked_sub(to.checked_sub(from)?.checked_add(1)?)?;
            (first <= start).then(|| {
                days.range(start..from).fold(
                    Day {
                        day: start,
                        plays: 0,
                        heard_ms: 0.0,
                    },
                    |sum, (_, day)| Day {
                        plays: sum.plays + day.plays,
                        heard_ms: sum.heard_ms + day.heard_ms,
                        ..sum
                    },
                )
            })
        });
        let best_day = days
            .range(from..=to.max(from))
            .map(|(_, day)| *day)
            // The latest of several equal ones.
            .max_by_key(|day| (day.plays, day.day));
        let (streak, longest_streak) = streaks(days.keys().copied(), today);
        let repeat = in_a_day
            .iter()
            .filter(|(_, plays)| **plays > 1)
            .max_by_key(|((id, day), plays)| (**plays, *day, std::cmp::Reverse(*id)))
            .and_then(|((id, day), plays)| {
                Some(OnRepeat {
                    track: heard.get(id)?.track.clone(),
                    day: *day,
                    plays: *plays,
                })
            });
        let mut top: Vec<(u32, u32)> = counts.iter().map(|(id, plays)| (*id, *plays)).collect();
        top.sort_by_key(|(id, plays)| (std::cmp::Reverse(*plays), *id));
        let top_songs = top
            .iter()
            .filter_map(|(id, plays)| {
                Some(ArtistSong {
                    track: heard.get(id)?.track.clone(),
                    plays: *plays,
                })
            })
            .take(TOP)
            .collect();
        let (artist_count, album_count) = (artists.0.len() as u32, records.0.len() as u32);
        let mut top_albums = Vec::new();
        for record in records.top(12) {
            top_albums.extend(
                rows(
                    db,
                    &format!("SELECT {ALBUM} FROM library_tracks WHERE record_name=? GROUP BY 1"),
                    [&record.name],
                    album,
                )?
                .into_iter()
                .take(1)
                .map(|album| PlayedAlbum {
                    album,
                    plays: record.plays,
                }),
            );
        }
        let library = db.query_row(
            "SELECT count(*),count(DISTINCT nullif(record_name,'')),
                count(DISTINCT nullif(lower(artist),'')),coalesce(sum(duration_ms),0),
                (SELECT count(DISTINCT track_id) FROM plays WHERE track_id IN (SELECT id FROM library_tracks))
            FROM library_tracks",
            [],
            |r| {
                Ok(Shelves {
                    songs: r.get(0)?,
                    albums: r.get(1)?,
                    artists: r.get(2)?,
                    duration_ms: r.get::<_, i64>(3)? as f64,
                    heard_songs: r.get(4)?,
                })
            },
        )?;
        Ok(Stats {
            today,
            plays: total,
            heard_ms,
            before,
            songs: counts.len() as u32,
            artists: artist_count,
            albums: album_count,
            discovered,
            top_songs,
            top_artists: artists.top(TOP),
            top_albums,
            genres: genres.top(8),
            decades: decades
                .into_iter()
                .map(|(decade, plays)| Decade { decade, plays })
                .collect(),
            hours,
            weekdays,
            best_day,
            repeat,
            days: days.into_values().collect(),
            streak,
            longest_streak,
            library,
        })
    }
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn streaks_survive_until_the_day_is_over() {
        let run = |days: &[i32], today| streaks(days.iter().copied(), today);
        assert_eq!(run(&[], 10), (0, 0));
        assert_eq!(run(&[10], 10), (1, 1));
        assert_eq!(run(&[1, 2, 3, 4, 8, 9], 9), (2, 4));
        assert_eq!(run(&[1, 2, 3, 4, 8, 9], 10), (2, 4));
        assert_eq!(run(&[1, 2, 3, 4, 8, 9], 11), (0, 4));
    }

    pub fn library(dir: &std::path::Path) -> (Library, Artwork) {
        let db = crate::db::open(dir).unwrap();
        db.execute_batch(
            "INSERT INTO folders(id,path,prefix) VALUES(1,'C:/Music','c:/music/');
            INSERT INTO tracks(id,path,path_key,title,artist,album,genre,year,duration_ms,size,mtime)
            SELECT value->>0,'C:/Music/'||(value->>0)||'.mp3','c:/music/'||(value->>0)||'.mp3',
                value->>1,value->>2,value->>3,value->>4,value->>5,60000,1,1
            FROM json_each('[[1,\"One\",\"Nova\",\"First\",\"Rock\",1998],[2,\"Two\",\"NOVA\",\"First\",\"rock\",1998],
                [3,\"Three\",\"Lumen\",\"Prism\",\"Pop\",2005],[4,\"Quiet\",\"Lumen\",\"Prism\",\"Pop\",0]]');
            INSERT INTO tracks(id,path,path_key,title,artist,size,mtime) VALUES(5,'D:/x.mp3','d:/x.mp3','Elsewhere','X',1,1);",
        )
        .unwrap();
        let library = Library::new(dir, Arc::new(Mutex::new(db))).unwrap();
        let art = Artwork::start(
            Arc::new(Library::new(dir, library_db(dir)).unwrap()),
            dir.join("cache"),
        )
        .unwrap();
        (library, art)
    }

    fn library_db(dir: &std::path::Path) -> Arc<Mutex<rusqlite::Connection>> {
        Arc::new(Mutex::new(crate::db::open(dir).unwrap()))
    }

    /// Plays at noon local time, so that no time zone moves them to another day.
    pub fn play(library: &Library, id: u32, days: i64, times: u32) {
        for _ in 0..times {
            library
                .write()
                .unwrap()
                .execute(
                    "INSERT INTO plays(track_id,played_at)
                    VALUES(?,unixepoch(date('now','localtime',?),'+12 hours','utc'))",
                    (id, format!("-{days} days")),
                )
                .unwrap();
        }
    }

    #[test]
    fn counts_what_was_heard_in_each_span() {
        let dir = tempfile::tempdir().unwrap();
        let (library, art) = library(dir.path());
        let empty = library.stats(Span::All, &art).unwrap();
        assert_eq!((empty.plays, empty.library.songs, empty.streak), (0, 4, 0));
        assert!(empty.best_day.is_none() && empty.repeat.is_none() && empty.before.is_none());

        play(&library, 1, 0, 3);
        play(&library, 2, 1, 1);
        play(&library, 3, 1, 2);
        play(&library, 1, 10, 4);
        // Nothing to compare with until the history covers the week before.
        let short = library.stats(Span::Week, &art).unwrap();
        assert!(short.before.is_none());
        play(&library, 3, 20, 1);
        play(&library, 5, 0, 9);
        let week = library.stats(Span::Week, &art).unwrap();
        assert_eq!((week.plays, week.heard_ms), (6, 360_000.0));
        assert_eq!((week.songs, week.artists, week.albums), (3, 2, 2));
        // Two of the three were already known.
        assert_eq!(week.discovered, 1);
        assert_eq!(week.before.unwrap().plays, 4);
        assert_eq!(week.top_songs[0].track.id, 1);
        assert_eq!(week.top_songs[0].plays, 3);
        // One artist and one genre, spelled in two ways.
        assert_eq!(
            (&*week.top_artists[0].name, week.top_artists[0].plays),
            ("Nova", 4)
        );
        assert_eq!((week.genres[0].plays, week.genres.len()), (4, 2));
        assert_eq!(week.top_albums[0].plays, 4);
        let decades: Vec<_> = week.decades.iter().map(|d| (d.decade, d.plays)).collect();
        assert_eq!(decades, [(1990, 4), (2000, 2)]);
        assert_eq!(week.hours[12], 6);
        assert_eq!(week.weekdays.iter().sum::<u32>(), 6);
        assert_eq!((week.streak, week.longest_streak), (2, 2));
        assert_eq!(week.best_day.unwrap().day, week.today);
        let repeat = week.repeat.unwrap();
        assert_eq!((repeat.track.id, repeat.plays), (1, 3));
        assert_eq!(week.library.heard_songs, 3);
        assert_eq!(week.days.len(), 4);

        let month = library.stats(Span::Month, &art).unwrap();
        assert_eq!((month.plays, month.discovered), (11, 3));
        assert!(month.before.is_none());
        assert_eq!(month.repeat.unwrap().plays, 4);
    }

    #[test]
    fn a_profile_keeps_its_words_and_pictures() {
        let dir = tempfile::tempdir().unwrap();
        let (library, art) = library(dir.path());
        let new = library.profile(&art).unwrap();
        assert!(new.name.is_empty() && new.picture.is_none() && new.layout.is_none());
        library
            .save_profile("  Nova  ", &"é".repeat(200), Some("[]"))
            .unwrap();
        let mut png = Vec::new();
        image::RgbImage::new(8, 8)
            .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
            .unwrap();
        let jpeg = art.jpeg(&png).unwrap();
        library.set_profile_picture(false, Some(&jpeg)).unwrap();
        let kept = library.profile(&art).unwrap();
        assert_eq!((&*kept.name, kept.about.chars().count()), ("Nova", 160));
        assert_eq!(kept.layout.as_deref(), Some("[]"));
        assert!(std::path::Path::new(&kept.picture.unwrap()).is_file());
        assert!(kept.banner.is_none());
        library.set_profile_picture(false, None).unwrap();
        assert!(library.profile(&art).unwrap().picture.is_none());
        // It is gone from the page, but can be taken back.
        let recent = library.recent_pictures(false, &art).unwrap();
        assert_eq!(recent.len(), 1);
        library.use_recent_picture(recent[0].id).unwrap();
        assert_eq!(
            library.profile(&art).unwrap().picture.as_ref(),
            Some(&recent[0].file)
        );
        assert!(
            library
                .save_profile("", "", Some(&"x".repeat(9000)))
                .is_err()
        );
    }

    #[test]
    fn earlier_pictures_are_kept_once_and_not_forever() {
        let dir = tempfile::tempdir().unwrap();
        let (library, art) = library(dir.path());
        let picture = |shade: u8| {
            let mut png = Vec::new();
            image::RgbImage::from_pixel(8, 8, image::Rgb([shade; 3]))
                .write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png)
                .unwrap();
            art.jpeg(&png).unwrap()
        };
        let ids = |banner| -> Vec<u32> {
            let recent = library.recent_pictures(banner, &art).unwrap();
            recent.into_iter().map(|picture| picture.id).collect()
        };
        library
            .set_profile_picture(true, Some(&picture(0)))
            .unwrap();
        for shade in 1..=9 {
            library
                .set_profile_picture(false, Some(&picture(shade * 20)))
                .unwrap();
        }
        let before = ids(false);
        assert_eq!((before.len(), ids(true).len()), (RECENT as usize, 1));
        // Choosing an old one moves it to the front without a second copy.
        let last = *before.last().unwrap();
        library.use_recent_picture(last).unwrap();
        let after = ids(false);
        assert_eq!((after[0], after.len()), (last, before.len()));
        library.forget_recent_picture(before[0]).unwrap();
        assert!(!ids(false).contains(&before[0]));
        assert!(library.profile(&art).unwrap().picture.is_some());
        assert!(library.use_recent_picture(before[0]).is_err());
    }
}

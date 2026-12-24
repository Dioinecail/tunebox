use super::{Category, GroupRow, Library, Result, Track, artist_names, browse::Group, track};
use crate::services::queue::TrackRef;
use rusqlite::{Connection, OptionalExtension, Params, Row};
use serde::Serialize;
use specta::Type;

const DAY: i64 = 86_400;
const MIX_SIZE: usize = 40;
const SPEED_DIAL: usize = 9;
const SHELF: usize = 14;

/// A generated queue. The same day and spin always produce the same songs.
#[derive(Serialize, Type)]
pub struct Mix {
    pub key: String,
    pub name: String,
    pub detail: String,
    pub covers: Vec<u32>,
    pub tracks: Vec<u32>,
}

/// An album with the reason it was suggested.
#[derive(Serialize, Type)]
pub struct Suggestion {
    pub album: GroupRow,
    /// Days since the last listen, or `None` when it was never played.
    pub idle_days: Option<u32>,
}

#[derive(Default, Serialize, Type)]
pub struct Home {
    pub songs: u32,
    /// Listens in the last seven days.
    pub week: u32,
    /// False until there is history, when the speed dial shows random picks.
    pub personal: bool,
    pub spotlight: Option<GroupRow>,
    pub speed_dial: Vec<Track>,
    pub mixes: Vec<Mix>,
    pub recent: Vec<GroupRow>,
    pub forgotten: Vec<Suggestion>,
    pub fresh: Vec<GroupRow>,
}

pub(super) const COLUMNS: &str = "t.id,t.title,t.artist,t.album,t.genre,t.year,t.date_added,t.mtime,t.duration_ms,t.missing,t.tag_error,t.custom_tags";

pub(super) const ALBUM: &str = "record_name,json_group_array(DISTINCT artist),count(*),
    coalesce(min(id) FILTER(WHERE missing=0 AND art_hash IS NOT NULL),min(id) FILTER(WHERE missing=0),min(id))";

pub(super) fn album(row: &Row) -> rusqlite::Result<GroupRow> {
    Ok(GroupRow {
        group: Group {
            kind: Category::Album,
            name: row.get(0)?,
            artists: artist_names(row.get(1)?),
        },
        songs: row.get(2)?,
        cover_id: row.get(3)?,
    })
}

pub(super) fn rows<T, P: Params>(
    db: &Connection,
    sql: &str,
    params: P,
    map: impl FnMut(&Row) -> rusqlite::Result<T>,
) -> Result<Vec<T>> {
    Ok(db
        .prepare_cached(sql)?
        .query_map(params, map)?
        .collect::<rusqlite::Result<_>>()?)
}

// SQLite's random() cannot be seeded. Read the candidates in a stable order
// and shuffle here so a mix survives restarts and refreshes within the day.
fn pick<T>(mut items: Vec<T>, rng: &mut fastrand::Rng, count: usize) -> Vec<T> {
    rng.shuffle(&mut items);
    items.truncate(count);
    items
}

struct Maker<'a> {
    db: &'a Connection,
    rng: fastrand::Rng,
    mixes: Vec<Mix>,
}

impl Maker<'_> {
    fn add<P: Params>(
        &mut self,
        key: &str,
        name: String,
        detail: &str,
        filter: &str,
        params: P,
        least: usize,
    ) -> Result<()> {
        let songs = rows(
            self.db,
            &format!(
                "SELECT id,record_name FROM library_tracks WHERE missing=0 AND {filter} ORDER BY id"
            ),
            params,
            |r| Ok((r.get::<_, u32>(0)?, r.get::<_, String>(1)?)),
        )?;
        if songs.len() < least {
            return Ok(());
        }
        let songs = pick(songs, &mut self.rng, MIX_SIZE);
        // Four different albums make a better collage than four of the same.
        let mut seen = std::collections::HashSet::new();
        let covers = songs
            .iter()
            .filter(|(_, album)| seen.insert(album.to_lowercase()))
            .map(|(id, _)| *id)
            .take(4)
            .collect();
        self.mixes.push(Mix {
            key: key.into(),
            name,
            detail: detail.into(),
            covers,
            tracks: songs.into_iter().map(|(id, _)| id).collect(),
        });
        Ok(())
    }
}

impl Library {
    pub fn record_play(&self, track: TrackRef) -> Result<()> {
        let TrackRef::Local(id) = track;
        self.write()?.execute(
            "INSERT INTO plays(track_id) SELECT id FROM tracks
             WHERE id=coalesce((SELECT redirect FROM tracks WHERE id=?1),?1)",
            [id],
        )?;
        Ok(())
    }

    /// `day` is the listener's local day number, so suggestions rotate at their
    /// midnight. `spin` lets them ask for a different set on the same day.
    pub fn home(&self, day: u32, spin: u32) -> Result<Home> {
        let db = self.read()?;
        let now: i64 = db.query_row("SELECT unixepoch()", [], |r| r.get(0))?;
        let songs = db.query_row(
            "SELECT count(*) FROM library_tracks WHERE missing=0",
            [],
            |r| r.get(0),
        )?;
        if songs == 0 {
            return Ok(Home::default());
        }
        let mut rng = fastrand::Rng::with_seed(u64::from(day) << 32 | u64::from(spin));

        // A listen loses half its weight every 30 days, so the dial follows
        // current taste without forgetting long-term favourites at once.
        let mut speed_dial = rows(
            &db,
            &format!(
                "SELECT {COLUMNS} FROM library_tracks t JOIN (
                    SELECT track_id,sum(1.0/(1+(?1-played_at)/{}.0)) AS weight,max(played_at) AS latest
                    FROM plays GROUP BY track_id
                ) p ON p.track_id=t.id WHERE t.missing=0
                ORDER BY weight DESC,latest DESC,t.id LIMIT {SPEED_DIAL}",
                30 * DAY
            ),
            [now],
            track,
        )?;
        let personal = !speed_dial.is_empty();
        if speed_dial.len() < SPEED_DIAL {
            let ids = rows(
                &db,
                "SELECT id FROM library_tracks WHERE missing=0 ORDER BY id",
                [],
                |r| r.get::<_, u32>(0),
            )?;
            let mut dial = rng.fork();
            for id in pick(ids, &mut dial, SPEED_DIAL * 2) {
                if speed_dial.len() == SPEED_DIAL {
                    break;
                }
                if !speed_dial.iter().any(|t| t.id == id) {
                    speed_dial.push(db.query_row(
                        &format!("SELECT {COLUMNS} FROM library_tracks t WHERE t.id=?"),
                        [id],
                        track,
                    )?);
                }
            }
        }

        let recent = rows(
            &db,
            &format!(
                "SELECT {ALBUM},(SELECT max(played_at) FROM plays p JOIN library_tracks h ON h.id=p.track_id
                    WHERE h.record_name=t.record_name) AS latest
                FROM library_tracks t WHERE record_name IN (
                    SELECT record_name FROM library_tracks JOIN plays ON track_id=library_tracks.id
                    WHERE played_at>?1 AND record_name<>''
                ) GROUP BY 1 ORDER BY latest DESC LIMIT {SHELF}"
            ),
            [now - 30 * DAY],
            album,
        )?;

        // Albums that went quiet for three weeks, or have sat unplayed since
        // they were added. Draw from the longest-neglected and rotate daily.
        let neglected = rows(
            &db,
            &format!(
                "SELECT {ALBUM},max(date_added),(SELECT max(played_at) FROM plays p
                    JOIN library_tracks h ON h.id=p.track_id WHERE h.record_name=t.record_name) AS latest
                FROM library_tracks t WHERE record_name<>'' GROUP BY 1
                HAVING max(missing=0) AND coalesce(latest,0)<?1
                ORDER BY latest IS NULL,latest,max(date_added) LIMIT 60"
            ),
            [now - 21 * DAY],
            |r| {
                let latest: Option<i64> = r.get(5)?;
                Ok(Suggestion {
                    album: album(r)?,
                    idle_days: latest.map(|at| ((now - at) / DAY) as u32),
                })
            },
        )?;
        let mut forgotten = pick(neglected, &mut rng.fork(), SHELF);
        // Lead with music the listener demonstrably liked once.
        forgotten.sort_by_key(|s| s.idle_days.is_none());

        let fresh = rows(
            &db,
            &format!(
                "SELECT {ALBUM} FROM library_tracks WHERE record_name<>'' GROUP BY 1
                HAVING max(missing=0) ORDER BY max(date_added) DESC,max(id) DESC LIMIT {SHELF}"
            ),
            [],
            album,
        )?;

        let albums: u32 = db.query_row(
            "SELECT count(DISTINCT record_name) FROM library_tracks WHERE record_name<>'' AND missing=0",
            [],
            |r| r.get(0),
        )?;
        let spotlight = if albums == 0 {
            None
        } else {
            db.query_row(
                &format!(
                    "SELECT {ALBUM} FROM library_tracks WHERE record_name<>'' GROUP BY 1
                    HAVING max(missing=0) ORDER BY 1 LIMIT 1 OFFSET ?"
                ),
                [rng.u32(..albums)],
                album,
            )
            .optional()?
        };

        Ok(Home {
            songs,
            week: db.query_row(
                "SELECT count(*) FROM plays WHERE played_at>?",
                [now - 7 * DAY],
                |r| r.get(0),
            )?,
            personal,
            spotlight,
            speed_dial,
            mixes: Self::mixes(&db, rng, now)?,
            recent,
            forgotten,
            fresh,
        })
    }

    fn mixes(db: &Connection, rng: fastrand::Rng, now: i64) -> Result<Vec<Mix>> {
        let mut make = Maker {
            db,
            rng,
            mixes: Vec::new(),
        };
        make.add(
            "repeat",
            "Heavy rotation".into(),
            "What you've had on lately",
            "id IN (SELECT track_id FROM plays WHERE played_at>?1 GROUP BY track_id HAVING count(*)>1)",
            [now - 45 * DAY],
            8,
        )?;
        make.add(
            "again",
            "Been a while".into(),
            "Songs you used to play",
            "id IN (SELECT track_id FROM plays GROUP BY track_id HAVING max(played_at)<?1)",
            [now - 21 * DAY],
            8,
        )?;

        // Weight artists and genres by listens, then by how much of them there is.
        for (field, key, detail, count) in [
            ("artist", "artist", "Deep cuts and favourites", 3),
            ("style", "genre", "One genre, shuffled", 3),
        ] {
            let names = rows(
                db,
                &format!(
                    "SELECT {field},(SELECT count(*) FROM plays p JOIN library_tracks h ON h.id=p.track_id
                        WHERE h.{field}=t.{field} COLLATE NOCASE) AS listens
                    FROM library_tracks t WHERE missing=0 AND trim({field})<>'' GROUP BY {field} COLLATE NOCASE
                    HAVING count(*)>=8 ORDER BY listens DESC,count(*) DESC,1 LIMIT 9"
                ),
                [],
                |r| r.get::<_, String>(0),
            )?;
            for name in pick(names, &mut make.rng, count) {
                make.add(
                    &format!("{key}:{name}"),
                    format!("{name} mix"),
                    detail,
                    &format!("{field}=?1 COLLATE NOCASE"),
                    [&name],
                    8,
                )?;
            }
        }

        let decades = rows(
            db,
            "SELECT year/10*10 FROM library_tracks WHERE missing=0 AND year>=1900 GROUP BY 1 HAVING count(*)>=12 ORDER BY 1",
            [],
            |r| r.get::<_, u32>(0),
        )?;
        for decade in pick(decades, &mut make.rng, 1) {
            make.add(
                &format!("decade:{decade}"),
                format!("{decade}s"),
                "Everything from the decade",
                "year/10*10=?1",
                [decade],
                12,
            )?;
        }
        make.add(
            "remix",
            "Remixes".into(),
            "Remixes, edits and extended cuts",
            "(title LIKE '%remix%' OR title LIKE '%extended mix%' OR title LIKE '%club mix%' OR title LIKE '% edit)%'
              OR title LIKE '%rework%' OR title LIKE '%bootleg%' OR title LIKE '%mashup%' OR title LIKE '% dub)%')",
            [],
            4,
        )?;
        make.add(
            "unplayed",
            "Never played".into(),
            "Songs still waiting for a first listen",
            "NOT EXISTS (SELECT 1 FROM plays WHERE track_id=library_tracks.id)",
            [],
            8,
        )?;

        // Rotate which mixes lead, but keep the personal ones in front.
        let personal = make
            .mixes
            .iter()
            .take_while(|m| matches!(m.key.as_str(), "repeat" | "again"))
            .count();
        make.rng.shuffle(&mut make.mixes[personal..]);
        Ok(make.mixes)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::open;
    use super::*;

    fn library(dir: &std::path::Path) -> Library {
        let lib = open(dir);
        lib.write()
            .unwrap()
            .execute_batch(
                "INSERT INTO folders(path,prefix) VALUES('C:/Music','c:/music/');
                WITH RECURSIVE ids(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM ids WHERE n<200)
                INSERT INTO tracks(id,path,path_key,title,artist,album,genre,year,size,mtime,date_added)
                SELECT n,'C:/Music/'||n,'c:/music/'||n,'Song '||n||iif(n%20=0,' (Club Remix)',''),
                    'Artist '||(n%5),'Record '||printf('%02d',(n-1)/10),'Genre '||(n%4),1980+n%30,1,1,
                    unixepoch()-86400*100+n FROM ids;",
            )
            .unwrap();
        lib
    }

    fn play(lib: &Library, id: u32, days: i64) {
        lib.write()
            .unwrap()
            .execute(
                "INSERT INTO plays(track_id,played_at) VALUES(?,unixepoch()-?)",
                (id, days * DAY + 60),
            )
            .unwrap();
    }

    #[test]
    fn suggestions_are_stable_for_a_day_and_rotate_after_it() {
        let dir = tempfile::tempdir().unwrap();
        let lib = library(dir.path());
        let shape = |day, spin| {
            let home = lib.home(day, spin).unwrap();
            (
                home.speed_dial.iter().map(|t| t.id).collect::<Vec<_>>(),
                home.mixes
                    .into_iter()
                    .map(|m| (m.key, m.tracks))
                    .collect::<Vec<_>>(),
            )
        };
        assert_eq!(shape(20_000, 0), shape(20_000, 0));
        assert_ne!(shape(20_000, 0), shape(20_001, 0));
        assert_ne!(shape(20_000, 0), shape(20_000, 1));
        let home = lib.home(20_000, 0).unwrap();
        assert!(!home.personal && home.recent.is_empty());
        assert_eq!(home.speed_dial.len(), SPEED_DIAL);
        assert_eq!(home.songs, 200);
        assert!(home.spotlight.is_some());
        let remixes = home.mixes.iter().find(|m| m.key == "remix").unwrap();
        assert_eq!(remixes.tracks.len(), 10);
        assert!(remixes.tracks.iter().all(|id| id % 20 == 0));
        for mix in &home.mixes {
            assert!(mix.tracks.len() <= MIX_SIZE && (1..=4).contains(&mix.covers.len()));
        }
    }

    #[test]
    fn history_ranks_favourites_and_finds_neglected_albums() {
        let dir = tempfile::tempdir().unwrap();
        let lib = library(dir.path());
        for _ in 0..3 {
            play(&lib, 11, 1);
        }
        // Four old listens weigh less than three from yesterday.
        for _ in 0..4 {
            play(&lib, 55, 200);
        }
        lib.record_play(TrackRef::Local(31)).unwrap();
        let home = lib.home(1, 0).unwrap();
        assert!(home.personal);
        assert_eq!(home.week, 4);
        assert_eq!(home.speed_dial[0].id, 11);
        assert_eq!(home.speed_dial.len(), SPEED_DIAL);
        let names: Vec<_> = home.recent.iter().map(|a| a.group.name.as_str()).collect();
        assert_eq!(names, ["Record 03", "Record 01"]);
        // Only the album with old listens reports how long it has been.
        let known: Vec<_> = (0..40)
            .flat_map(|spin| lib.home(1, spin).unwrap().forgotten)
            .inspect(|s| assert!(!names.contains(&s.album.group.name.as_str())))
            .filter(|s| s.idle_days.is_some())
            .collect();
        assert!(!known.is_empty());
        assert!(
            known
                .iter()
                .all(|s| s.album.group.name == "Record 05" && s.idle_days == Some(200))
        );
    }

    #[test]
    fn missing_songs_and_empty_libraries_are_never_suggested() {
        let dir = tempfile::tempdir().unwrap();
        let lib = library(dir.path());
        play(&lib, 1, 0);
        lib.write()
            .unwrap()
            .execute("UPDATE tracks SET missing=1 WHERE id<=100", [])
            .unwrap();
        for spin in 0..10 {
            let home = lib.home(5, spin).unwrap();
            assert!(home.speed_dial.iter().all(|t| t.id > 100));
            assert!(
                home.mixes
                    .iter()
                    .flat_map(|m| &m.tracks)
                    .all(|&id| id > 100)
            );
            assert!(home.forgotten.iter().all(|s| s.album.cover_id > 100));
            assert!(home.spotlight.unwrap().cover_id > 100);
        }
        lib.write()
            .unwrap()
            .execute("DELETE FROM folders", [])
            .unwrap();
        let home = lib.home(5, 0).unwrap();
        assert_eq!(home.songs, 0);
        assert!(home.speed_dial.is_empty() && home.mixes.is_empty() && home.spotlight.is_none());
    }
}

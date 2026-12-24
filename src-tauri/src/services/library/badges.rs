//! Badges for listening. What they are called is up to the interface.
use super::{
    Library, Result,
    home::rows,
    profile::{History, Song},
};
use serde::Serialize;
use specta::Type;
use std::collections::{HashMap, HashSet};

/// Every badge and what each of its levels asks for.
const GOALS: &[(&str, &[u32])] = &[
    ("plays", &[100, 1_000, 5_000, 25_000]),
    ("hours", &[10, 100, 500, 2_000]),
    ("streak", &[3, 7, 30, 100]),
    ("songs", &[50, 250, 1_000, 5_000]),
    ("artists", &[10, 50, 200, 500]),
    ("genres", &[5, 10, 20, 40]),
    ("decades", &[3, 5, 7]),
    ("records", &[1, 10, 50, 200]),
    ("library", &[10, 25, 50, 100]),
    ("repeat", &[5, 10, 25]),
    ("favorite", &[25, 100, 250]),
    ("devoted", &[50, 250, 1_000]),
    ("marathon", &[3, 6, 12]),
    ("night", &[10, 100, 500]),
    ("early", &[10, 100, 500]),
    ("comeback", &[1, 25, 100]),
    ("halloween", &[1]),
    ("october", &[50]),
    ("holidays", &[1]),
    ("newyear", &[1]),
    ("valentine", &[1]),
    ("anniversary", &[1, 3, 5]),
];
/// A record needs this many songs to count as heard from front to back.
const RECORD: u32 = 5;
/// Hearing a tenth of a handful of songs is nothing special.
const SHELF: u32 = 25;
/// Days without a song before it counts as a comeback.
const AWAY: i32 = 180;

#[derive(Serialize, Type)]
pub struct Badge {
    pub id: String,
    pub value: f64,
    pub goals: Vec<u32>,
    /// The day each level was earned on, for the levels that are.
    pub earned: Vec<i32>,
    /// How many of those are new since the badges were last asked for.
    pub fresh: u32,
}

#[derive(Serialize, Type)]
pub struct Badges {
    pub today: i32,
    pub list: Vec<Badge>,
}

/// Follows the plays from the first to the last and notes the day a level was
/// reached.
struct Meters(HashMap<&'static str, (f64, Vec<i32>)>);

impl Meters {
    fn reach(&mut self, id: &'static str, value: f64, day: i32) {
        let (highest, days) = self.0.entry(id).or_default();
        if value <= *highest {
            return;
        }
        *highest = value;
        let goals = GOALS
            .iter()
            .find(|(name, _)| *name == id)
            .map_or(&[][..], |(_, goals)| goals);
        while goals
            .get(days.len())
            .is_some_and(|goal| value >= f64::from(*goal))
        {
            days.push(day);
        }
    }

    fn count(&mut self, id: &'static str, value: usize, day: i32) {
        self.reach(id, value as f64, day);
    }
}

/// Goes through the history once. `records` says how many songs each one has.
fn measure(history: &History, records: &HashMap<String, u32>, library: u32) -> Meters {
    let mut meters = Meters(HashMap::new());
    let mut last: HashMap<u32, i32> = HashMap::new();
    let mut artists: HashMap<String, usize> = HashMap::new();
    let mut counts: HashMap<u32, usize> = HashMap::new();
    let mut in_a_day: HashMap<(u32, i32), usize> = HashMap::new();
    let (mut genres, mut decades) = (HashSet::new(), HashSet::new());
    let mut sittings: HashMap<(String, i32), HashSet<u32>> = HashMap::new();
    let mut finished = HashSet::new();
    let mut evenings: HashMap<i32, f64> = HashMap::new();
    let (mut hours, mut night, mut early, mut comebacks) = (0.0, 0, 0, 0);
    let mut spooky: HashMap<u32, usize> = HashMap::new();
    let (mut run, mut previous) = (0, i32::MIN);
    let first = history.plays.first().map_or(history.today, |play| play.day);
    for (index, play) in history.plays.iter().enumerate() {
        let (id, day) = (play.track, play.day);
        meters.count("plays", index + 1, day);
        hours += history.length(id) / 3_600_000.0;
        meters.reach("hours", hours, day);
        // A clock that was set back can bring an earlier day after a later one.
        if day > previous {
            run = if previous != i32::MIN && day == previous + 1 {
                run + 1
            } else {
                1
            };
            previous = day;
            meters.count("streak", run, day);
            meters.reach("anniversary", f64::from((day - first) / 365), day);
        }
        let away = last.insert(id, day).map(|before| day - before);
        if away.is_some_and(|days| days >= AWAY) {
            comebacks += 1;
            meters.count("comeback", comebacks, day);
        }
        meters.count("songs", last.len(), day);
        if library >= SHELF {
            let share = last.len() as f64 / f64::from(library) * 100.0;
            meters.reach("library", share.min(100.0), day);
        }
        let count = |of: &mut usize| {
            *of += 1;
            *of
        };
        meters.count("favorite", count(counts.entry(id).or_default()), day);
        meters.count("repeat", count(in_a_day.entry((id, day)).or_default()), day);
        match play.hour {
            0..=4 => meters.count("night", count(&mut night), day),
            5..=7 => meters.count("early", count(&mut early), day),
            _ => {}
        }
        // What is still playing at two in the morning belongs to the evening.
        let evening = if play.hour < 5 { day - 1 } else { day };
        let sat = evenings.entry(evening).or_default();
        *sat += history.length(id) / 3_600_000.0;
        meters.reach("marathon", *sat, day);

        let date = play.date % 10_000;
        if date / 100 == 10 {
            let songs = count(spooky.entry(play.date / 10_000).or_default());
            meters.count("october", songs, day);
        }
        match date {
            1031 => meters.count("halloween", 1, day),
            1224..=1226 => meters.count("holidays", 1, day),
            101 if play.hour == 0 => meters.count("newyear", 1, day),
            214 => meters.count("valentine", 1, day),
            _ => {}
        }

        let Some(Song { track, record }) = history.songs.get(&id) else {
            continue;
        };
        let artist = track.artist.trim().to_lowercase();
        if !artist.is_empty() {
            let plays = count(artists.entry(artist).or_default());
            meters.count("devoted", plays, day);
            meters.count("artists", artists.len(), day);
        }
        let genre = track.genre().unwrap_or_default().trim().to_lowercase();
        if !genre.is_empty() && genres.insert(genre) {
            meters.count("genres", genres.len(), day);
        }
        if let Some(year) = track.year().filter(|year| *year > 1000)
            && decades.insert(year / 10)
        {
            meters.count("decades", decades.len(), day);
        }
        let size = records.get(record).copied().unwrap_or(0);
        if size >= RECORD && !finished.contains(record) {
            let heard = sittings.entry((record.clone(), evening)).or_default();
            heard.insert(id);
            if heard.len() as u32 >= size {
                finished.insert(record.clone());
                meters.count("records", finished.len(), day);
            }
        }
    }
    meters
}

impl Library {
    /// Every badge, and which ones are new since the last time.
    pub fn badges(&self) -> Result<Badges> {
        let (today, mut meters) = {
            let db = self.read()?;
            let history = History::read(&db)?;
            let records: HashMap<String, u32> = rows(
                &db,
                "SELECT record_name,count(*) FROM library_tracks
                WHERE missing=0 AND record_name<>'' GROUP BY 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )?
            .into_iter()
            .collect();
            let library = db.query_row("SELECT count(*) FROM library_tracks", [], |r| r.get(0))?;
            (history.today, measure(&history, &records, library))
        };
        let mut db = self.write()?;
        let tx = db.transaction()?;
        let mut list = Vec::with_capacity(GOALS.len());
        for (id, goals) in GOALS {
            let (value, days) = meters.0.remove(id).unwrap_or_default();
            let mut fresh = 0;
            for (level, day) in days.iter().enumerate() {
                fresh += tx.execute(
                    "INSERT OR IGNORE INTO badges(id,level,day) VALUES(?,?,?)",
                    (id, level as u32 + 1, day),
                )?;
            }
            // Songs can leave the library again. A badge stays earned.
            let earned: Vec<i32> = rows(
                &tx,
                "SELECT day FROM badges WHERE id=? AND level<=? ORDER BY level",
                (id, goals.len() as u32),
                |r| r.get(0),
            )?;
            list.push(Badge {
                id: (*id).into(),
                value,
                goals: goals.to_vec(),
                earned,
                fresh: fresh as u32,
            });
        }
        tx.commit()?;
        Ok(Badges { today, list })
    }
}

#[cfg(test)]
mod tests {
    use super::super::profile::tests::{library, play};
    use super::*;

    fn badge(library: &Library, id: &str) -> Badge {
        let badges = library.badges().unwrap();
        badges.list.into_iter().find(|b| b.id == id).unwrap()
    }

    #[test]
    fn badges_are_earned_once_and_kept() {
        let dir = tempfile::tempdir().unwrap();
        let (library, _) = library(dir.path());
        let none = library.badges().unwrap();
        assert_eq!(none.list.len(), GOALS.len());
        assert!(
            none.list
                .iter()
                .all(|b| b.earned.is_empty() && b.value == 0.0)
        );

        for days in [4, 3, 2] {
            play(&library, 1, days, 2);
        }
        let streak = badge(&library, "streak");
        assert_eq!((streak.value, streak.fresh), (3.0, 1));
        assert_eq!(streak.earned, [none.today - 2]);
        assert_eq!(badge(&library, "streak").fresh, 0);
        assert!(badge(&library, "repeat").earned.is_empty());

        play(&library, 2, 200, 1);
        play(&library, 2, 0, 11);
        let repeat = badge(&library, "repeat");
        assert_eq!((repeat.value, repeat.earned.len()), (11.0, 2));
        assert_eq!(badge(&library, "comeback").earned, [none.today]);

        // A song that is gone takes its plays along, but not the badges.
        library
            .write()
            .unwrap()
            .execute("DELETE FROM tracks WHERE id=2", [])
            .unwrap();
        let repeat = badge(&library, "repeat");
        assert_eq!((repeat.value, repeat.earned.len()), (2.0, 2));
        assert_eq!(repeat.fresh, 0);
    }

    #[test]
    fn a_whole_record_counts_within_one_sitting() {
        let dir = tempfile::tempdir().unwrap();
        let (library, _) = library(dir.path());
        library
            .write()
            .unwrap()
            .execute_batch(
                "INSERT INTO tracks(id,path,path_key,title,artist,album,duration_ms,size,mtime)
                SELECT value,'C:/Music/r'||value||'.mp3','c:/music/r'||value||'.mp3','Song '||value,'Vela','Long',
                    1800000,1,1
                FROM json_each('[11,12,13,14,15,16]');",
            )
            .unwrap();
        for id in 11..=13 {
            play(&library, id, 3, 1);
        }
        for id in 14..=16 {
            play(&library, id, 2, 1);
        }
        assert!(badge(&library, "records").earned.is_empty());
        assert_eq!(badge(&library, "hours").value, 3.0);
        assert!(badge(&library, "marathon").earned.is_empty());
        for id in 11..=16 {
            play(&library, id, 1, 1);
        }
        let records = badge(&library, "records");
        assert_eq!((records.value, records.earned.len()), (1.0, 1));
        assert_eq!(badge(&library, "marathon").earned.len(), 1);
    }

    #[test]
    fn special_days_have_their_own_badges() {
        let dir = tempfile::tempdir().unwrap();
        let (library, _) = library(dir.path());
        let at = |time: &str| {
            library
                .write()
                .unwrap()
                .execute(
                    "INSERT INTO plays(track_id,played_at) VALUES(1,unixepoch(?,'utc'))",
                    [time],
                )
                .unwrap();
        };
        at("2024-10-31 21:00");
        at("2024-12-31 23:59");
        assert!(badge(&library, "newyear").earned.is_empty());
        at("2025-01-01 00:01");
        at("2025-02-13 23:59");
        for (id, earned) in [
            ("halloween", 1),
            ("holidays", 0),
            ("newyear", 1),
            ("valentine", 0),
            ("october", 0),
            ("night", 0),
        ] {
            assert_eq!(badge(&library, id).earned.len(), earned, "{id}");
        }
        for _ in 0..49 {
            at("2024-10-02 12:00");
        }
        assert_eq!(badge(&library, "october").earned.len(), 1);
    }
}

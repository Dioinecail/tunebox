//! A stretch of listening told as a story.
use super::{
    Library, Result, Track,
    artists::ArtistSong,
    artwork::Artwork,
    profile::{History, Played, Stats, Tally, streaks},
};
use serde::Serialize;
use specta::Type;
use std::collections::{BTreeMap, HashMap, HashSet};

#[derive(Serialize, Type)]
pub struct MonthTop {
    /// Year and month as one number, such as 202610.
    pub month: u32,
    pub artist: Played,
}

#[derive(Serialize, Type)]
pub struct Recap {
    pub stats: Stats,
    /// The most days in a row with music.
    pub longest_streak: u32,
    pub first: Option<Track>,
    pub last: Option<Track>,
    /// The day of the first song.
    pub first_day: Option<i32>,
    /// The song that was new and then played the most.
    pub found: Option<ArtistSong>,
    /// The song of the top artist that was played the most.
    pub anthem: Option<ArtistSong>,
    /// When the music came out, on average.
    pub year: Option<u32>,
    pub months: Vec<MonthTop>,
}

impl History {
    fn recap(&self, db: &rusqlite::Connection, from: i32, to: i32) -> Result<Recap> {
        let stats = self.stats(db, Some(from), to)?;
        let inside = |day: i32| (from..=to).contains(&day);
        let mut counts: HashMap<u32, u32> = HashMap::new();
        let mut months: BTreeMap<u32, Tally> = BTreeMap::new();
        let mut days = Vec::new();
        let (mut years, mut dated) = (0_u64, 0_u64);
        for play in self.plays.iter().filter(|play| inside(play.day)) {
            *counts.entry(play.track).or_default() += 1;
            if days.last() != Some(&play.day) {
                days.push(play.day);
            }
            let Some(song) = self.songs.get(&play.track) else {
                continue;
            };
            months.entry(play.date / 100).or_default().add(
                &song.track.artist,
                play.track,
                self.length(play.track),
            );
            if let Some(year) = song.track.year().filter(|year| *year > 1000) {
                years += u64::from(year);
                dated += 1;
            }
        }
        let known: HashSet<u32> = self
            .plays
            .iter()
            .filter(|play| play.day < from)
            .map(|play| play.track)
            .collect();
        // The first of several songs with as many plays, as in the top songs.
        let favorite = |wanted: &dyn Fn(u32) -> bool| {
            counts
                .iter()
                .filter(|(id, _)| wanted(**id))
                .max_by_key(|(id, plays)| (**plays, std::cmp::Reverse(**id)))
                .and_then(|(id, plays)| {
                    Some(ArtistSong {
                        track: self.songs.get(id)?.track.clone(),
                        plays: *plays,
                    })
                })
        };
        let champion = stats
            .top_artists
            .first()
            .map(|artist| artist.name.to_lowercase());
        let of_champion = |id: u32| {
            self.songs
                .get(&id)
                .is_some_and(|song| Some(song.track.artist.trim().to_lowercase()) == champion)
        };
        let ends = |mut plays: Box<dyn Iterator<Item = &super::profile::Play> + '_>| {
            plays
                .find(|play| inside(play.day))
                .and_then(|play| self.songs.get(&play.track))
                .map(|song| song.track.clone())
        };
        Ok(Recap {
            longest_streak: streaks(days.iter().copied(), self.today).1,
            first: ends(Box::new(self.plays.iter())),
            last: ends(Box::new(self.plays.iter().rev())),
            first_day: days.first().copied(),
            found: favorite(&|id| !known.contains(&id)),
            anthem: favorite(&of_champion),
            year: years.checked_div(dated).map(|year| year as u32),
            months: months
                .into_iter()
                .filter_map(|(month, artists)| {
                    Some(MonthTop {
                        month,
                        artist: artists.top(1).pop()?,
                    })
                })
                .collect(),
            stats,
        })
    }
}

impl Library {
    pub fn recap(&self, from: i32, to: i32, art: &Artwork) -> Result<Recap> {
        let mut recap = {
            let db = self.read()?;
            History::read(&db)?.recap(&db, from, to)?
        };
        // Asks for one artist at a time, so the database can't be held here.
        let months = recap.months.iter_mut().map(|month| &mut month.artist);
        for artist in recap.stats.top_artists.iter_mut().chain(months) {
            artist.picture = self.portrait_of(&artist.name, art)?;
        }
        Ok(recap)
    }
}

#[cfg(test)]
mod tests {
    use super::super::profile::tests::{library, play};

    #[test]
    fn tells_what_happened_between_two_days() {
        let dir = tempfile::tempdir().unwrap();
        let (library, art) = library(dir.path());
        let empty = library.recap(0, 10, &art).unwrap();
        assert_eq!((empty.stats.plays, empty.longest_streak), (0, 0));
        assert!(empty.first.is_none() && empty.found.is_none() && empty.months.is_empty());

        play(&library, 1, 30, 1);
        play(&library, 3, 12, 1);
        play(&library, 1, 11, 2);
        play(&library, 2, 11, 4);
        play(&library, 3, 10, 3);
        // Before and after the time in question.
        play(&library, 4, 40, 9);
        play(&library, 4, 2, 9);
        let today = empty.stats.today;
        let recap = library.recap(today - 12, today - 9, &art).unwrap();
        assert_eq!((recap.stats.plays, recap.longest_streak), (10, 3));
        assert_eq!(recap.first_day, Some(today - 12));
        assert_eq!(recap.first.unwrap().id, 3);
        assert_eq!(recap.last.unwrap().id, 3);
        assert_eq!(&*recap.stats.top_artists[0].name, "NOVA");
        // One was already known, so the most played new song is another.
        let found = recap.found.unwrap();
        assert_eq!((found.track.id, found.plays), (2, 4));
        assert_eq!(recap.anthem.unwrap().track.id, 2);
        assert_eq!(recap.year, Some((1998 * 6 + 2005 * 4) / 10));
        assert_eq!(recap.stats.best_day.unwrap().day, today - 11);
        // The four days before are covered, and nothing was played then.
        assert_eq!(recap.stats.before.unwrap().plays, 0);
        let plays: u32 = recap.months.iter().map(|month| month.artist.plays).sum();
        assert!((4..=10).contains(&plays));
        // Asking for everything must not run out of days.
        let all = library.recap(i32::MIN, i32::MAX, &art).unwrap();
        assert_eq!(all.stats.plays, 29);
    }
}

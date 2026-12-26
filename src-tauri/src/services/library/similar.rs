//! Mixes of songs that sound like, or belong with, the ones they start from.
use super::{Library, Result, artists::Profiles};
use crate::services::{
    online::{bare, fold},
    player::sketch::{Listener, SIZE, Sketch, VERSION, at},
};
use std::{
    collections::{HashMap, HashSet},
    path::Path,
    sync::{
        Arc, Mutex,
        atomic::{AtomicUsize, Ordering},
    },
    thread,
    time::{Duration, Instant},
};
use tracing::subscriber::NoSubscriber;

const LENGTH: usize = 40;
/// Enough songs to know what an album or a long playlist is like.
const SEEDS: usize = 12;
/// What to assume for a song nobody has listened to yet: less than average.
const UNHEARD: f32 = 0.35;
const SAVE_EVERY: usize = 8;

pub(super) struct Song {
    id: u32,
    pub artist: String,
    album: String,
    /// Equal for copies of one song on different albums.
    name: String,
    genres: Vec<String>,
    year: Option<u32>,
    tags: Vec<String>,
    sketch: Option<Sketch>,
}

/// A song that still has to be listened to.
struct Job {
    id: u32,
    path: String,
    length: u32,
}

/// Sketches on a common scale, where an equal distance sounds equally different.
struct Sounds(Vec<Option<Sketch>>);

impl Sounds {
    fn new(songs: &[Song]) -> Self {
        let heard: Vec<&Sketch> = songs.iter().filter_map(|s| s.sketch.as_ref()).collect();
        let n = heard.len().max(1) as f32;
        let mut mean = [0.; SIZE];
        let mut spread = [0.; SIZE];
        for sketch in &heard {
            for (sum, value) in mean.iter_mut().zip(*sketch) {
                *sum += value / n;
            }
        }
        for sketch in &heard {
            for ((sum, value), mean) in spread.iter_mut().zip(*sketch).zip(&mean) {
                *sum += (value - mean).powi(2) / n;
            }
        }
        let weight = |i: usize| match i {
            i if at::TIMBRE.contains(&i) => 1.,
            i if at::MOTION.contains(&i) => 0.6,
            at::LOUDNESS | at::SHIMMER => 0.7,
            at::BRIGHTNESS | at::NOISE => 1.2,
            at::ATTACK => 1.6,
            _ => 1.2,
        };
        Self(
            songs
                .iter()
                .map(|song| {
                    song.sketch.map(|mut sketch| {
                        // Tempo keeps its own scale; see `apart`.
                        for i in 0..at::TEMPO {
                            sketch[i] =
                                (sketch[i] - mean[i]) / spread[i].sqrt().max(1e-3) * weight(i);
                        }
                        sketch
                    })
                })
                .collect(),
        )
    }

    fn apart(a: &Sketch, b: &Sketch) -> f32 {
        let color: f32 = a[..at::TEMPO]
            .iter()
            .zip(&b[..at::TEMPO])
            .map(|(a, b)| (a - b).powi(2))
            .sum();
        // Half and double time feel related, everything else only up to a point.
        let octaves = (a[at::TEMPO] - b[at::TEMPO]).abs();
        let tempo = octaves.min((octaves - 1.).abs() + 0.12);
        (color + (tempo / 0.12).min(3.).powi(2)).sqrt()
    }

    /// How much each song sounds like this one: 1 for the same, half for the
    /// typical song of the library.
    fn like(&self, seed: usize) -> Option<Vec<Option<f32>>> {
        let from = self.0[seed].as_ref()?;
        let distances: Vec<Option<f32>> = self
            .0
            .iter()
            .map(|to| to.as_ref().map(|to| Self::apart(from, to)))
            .collect();
        let mut known: Vec<f32> = distances.iter().flatten().copied().collect();
        let middle = known.len() / 2;
        let typical = known
            .select_nth_unstable_by(middle, f32::total_cmp)
            .1
            .max(1e-3);
        Some(
            distances
                .into_iter()
                .map(|d| d.map(|d| 1. / (1. + (d / typical).powi(4))))
                .collect(),
        )
    }
}

fn words(text: &str, marks: &[char]) -> Vec<String> {
    text.split(marks)
        .map(|word| word.trim().to_lowercase())
        .filter(|word| !word.is_empty())
        .collect()
}

fn overlap(a: &[String], b: &[String]) -> f32 {
    let shared = a.iter().filter(|word| b.contains(word)).count();
    shared as f32 / (a.len() + b.len() - shared).max(1) as f32
}

pub(super) struct Shelf {
    pub songs: Vec<Song>,
    /// How telling each genre is. One that covers the whole library says little.
    rarity: HashMap<String, f32>,
}

impl Shelf {
    fn new(songs: Vec<Song>) -> Self {
        let mut counts: HashMap<String, f32> = HashMap::new();
        for genre in songs.iter().flat_map(|song| &song.genres) {
            *counts.entry(genre.clone()).or_default() += 1.;
        }
        let all = (songs.len() as f32).max(2.);
        let rarity = counts
            .into_iter()
            .map(|(genre, n)| (genre, (1. - n.ln() / all.ln()).clamp(0., 1.) * 0.6 + 0.4))
            .collect();
        Self { songs, rarity }
    }

    fn genre(&self, a: &Song, b: &Song) -> f32 {
        let same = a
            .genres
            .iter()
            .filter(|genre| b.genres.contains(genre))
            .map(|genre| self.rarity[genre])
            .fold(0., f32::max);
        if same > 0. {
            return same;
        }
        // "Alternative Rock" is still near "Rock".
        let split = |song: &Song| {
            song.genres
                .iter()
                .flat_map(|genre| words(genre, &[' ', '-']))
                .collect::<Vec<_>>()
        };
        0.6 * overlap(&split(a), &split(b))
    }

    /// How well two songs go together by what is written about them.
    fn kin(&self, seed: &Song, song: &Song, related: &HashMap<String, f32>) -> f32 {
        let artist = if seed.artist == song.artist {
            1.
        } else {
            related.get(&song.artist).copied().unwrap_or_default()
        };
        let year = match (seed.year, song.year) {
            (Some(a), Some(b)) => (-(a.abs_diff(b) as f32 / 9.).powi(2)).exp(),
            _ => 0.3,
        };
        0.32 * artist
            + 0.4 * self.genre(seed, song)
            + 0.13 * year
            + 0.15 * overlap(&seed.tags, &song.tags)
    }

    /// One score per song for how well it goes with the seeds.
    fn rate(
        &self,
        seeds: &[usize],
        sounds: Option<&Sounds>,
        related: &HashMap<String, f32>,
        company: &HashMap<u32, f32>,
    ) -> Vec<f32> {
        let ratings: Vec<Vec<f32>> = seeds
            .iter()
            .map(|&seed| {
                let like = sounds.and_then(|sounds| sounds.like(seed));
                self.songs
                    .iter()
                    .enumerate()
                    .map(|(i, song)| {
                        let kin = self.kin(&self.songs[seed], song, related);
                        match &like {
                            Some(like) => 0.55 * like[i].unwrap_or(UNHEARD) + 0.45 * kin,
                            None => kin,
                        }
                    })
                    .collect()
            })
            .collect();
        (0..self.songs.len())
            .map(|i| {
                // An album has quiet and loud songs. Fitting some of them is enough.
                let mut best: Vec<f32> = ratings.iter().map(|rating| rating[i]).collect();
                best.sort_by(|a, b| b.total_cmp(a));
                best.truncate(3);
                let fit = best.iter().sum::<f32>() / best.len().max(1) as f32;
                fit + 0.25 * company.get(&self.songs[i].id).copied().unwrap_or_default()
            })
            .collect()
    }

    /// The best songs with a limit for each artist and album, unless the
    /// library has too little else.
    fn choose(&self, lead: usize, scores: &[f32]) -> Vec<usize> {
        let mut ranked: Vec<usize> = (0..self.songs.len()).filter(|i| *i != lead).collect();
        ranked.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
        // The best few set what counts as fitting.
        let best = ranked.iter().take(5).map(|i| scores[*i]).sum::<f32>()
            / ranked.len().clamp(1, 5) as f32;
        ranked.retain(|i| scores[*i] >= best * 0.5);
        ranked.truncate(LENGTH * 5);
        let mut names = HashSet::from([self.songs[lead].name.as_str()]);
        ranked.retain(|i| names.insert(self.songs[*i].name.as_str()));

        let mut chosen = Vec::new();
        let mut artists: HashMap<&str, usize> = HashMap::from([(&*self.songs[lead].artist, 1)]);
        let mut albums: HashMap<&str, usize> = HashMap::new();
        // Before songs that hardly fit, take more from the artists who do.
        for (limit, fit) in [
            (3, 0.6),
            (5, 0.6),
            (3, 0.5),
            (5, 0.5),
            (9, 0.5),
            (LENGTH, 0.5),
        ] {
            ranked.retain(|&i| {
                let song = &self.songs[i];
                let by = artists.entry(&song.artist).or_default();
                let on = albums.entry(&song.album).or_default();
                let full = chosen.len() + 1 >= LENGTH
                    || scores[i] < best * fit
                    || *by >= limit
                    || (*on >= limit && !song.album.is_empty());
                if !full {
                    *by += 1;
                    *on += 1;
                    chosen.push(i);
                }
                full
            });
        }
        chosen.sort_by(|a, b| scores[*b].total_cmp(&scores[*a]));
        chosen
    }

    /// Put songs that flow into each other side by side, the closest ones first.
    fn arrange(&self, lead: usize, mut left: Vec<usize>, sounds: &Sounds) -> Vec<usize> {
        let mut order = vec![lead];
        while !left.is_empty() {
            let last = order[order.len() - 1];
            let before = order.len().checked_sub(2).map(|i| order[i]);
            let cost = |rank: usize, i: usize| {
                let step = match (&sounds.0[last], &sounds.0[i]) {
                    (Some(a), Some(b)) => Sounds::apart(a, b) / 8.,
                    _ => 1.,
                };
                let artist = |other: usize| self.songs[other].artist == self.songs[i].artist;
                step + 0.05 * rank as f32
                    + f32::from(artist(last)) * 3.
                    + f32::from(before.is_some_and(artist))
                    + f32::from(self.songs[last].album == self.songs[i].album) * 0.5
            };
            let next = left
                .iter()
                .enumerate()
                .map(|(rank, &i)| (rank, cost(rank, i)))
                .min_by(|a, b| a.1.total_cmp(&b.1))
                .map_or(0, |(rank, _)| rank);
            order.push(left.remove(next));
        }
        order
    }

    /// Artists whose songs go with this one's, best first.
    pub fn artists_like(&self, name: &str) -> Vec<String> {
        let name = name.to_lowercase();
        let seeds: Vec<usize> = (0..self.songs.len())
            .filter(|i| self.songs[*i].artist == name)
            .collect();
        let seeds = sample(seeds, &mut fastrand::Rng::with_seed(7));
        if seeds.is_empty() {
            return Vec::new();
        }
        let sounds = Sounds::new(&self.songs);
        let scores = self.rate(&seeds, Some(&sounds), &HashMap::new(), &HashMap::new());
        let mut artists: HashMap<&str, Vec<f32>> = HashMap::new();
        for (song, score) in self.songs.iter().zip(scores) {
            artists.entry(&song.artist).or_default().push(score);
        }
        let mut ranked: Vec<(f32, &str)> = artists
            .into_iter()
            // One song can fit by chance.
            .filter(|(artist, scores)| *artist != name && scores.len() > 1)
            .map(|(artist, mut scores)| {
                scores.sort_by(|a, b| b.total_cmp(a));
                scores.truncate(4);
                (scores.iter().sum::<f32>() / scores.len() as f32, artist)
            })
            .collect();
        ranked.sort_by(|a, b| b.0.total_cmp(&a.0).then(a.1.cmp(b.1)));
        ranked.into_iter().map(|(_, name)| name.into()).collect()
    }
}

fn sample<T>(mut items: Vec<T>, rng: &mut fastrand::Rng) -> Vec<T> {
    if items.len() > SEEDS {
        rng.shuffle(&mut items);
        items.truncate(SEEDS);
    }
    items
}

/// Steps back so that listening never gets in the way of playing music.
struct Quiet {
    #[cfg(windows)]
    background: bool,
}

impl Quiet {
    /// `background` also slows down reading from the drive.
    fn new(background: bool) -> Self {
        #[cfg(windows)]
        // SAFETY: the pseudo handle always refers to the calling thread.
        unsafe {
            use windows::Win32::System::Threading::{
                GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_BEGIN,
                THREAD_PRIORITY_BELOW_NORMAL,
            };
            let level = if background {
                THREAD_MODE_BACKGROUND_BEGIN
            } else {
                THREAD_PRIORITY_BELOW_NORMAL
            };
            let _ = SetThreadPriority(GetCurrentThread(), level);
            Self { background }
        }
        #[cfg(not(windows))]
        {
            let _ = background;
            Self {}
        }
    }
}

impl Drop for Quiet {
    fn drop(&mut self) {
        #[cfg(windows)]
        // SAFETY: as above; this ends the mode that `new` began on this thread.
        unsafe {
            use windows::Win32::System::Threading::{
                GetCurrentThread, SetThreadPriority, THREAD_MODE_BACKGROUND_END,
                THREAD_PRIORITY_NORMAL,
            };
            let level = if self.background {
                THREAD_MODE_BACKGROUND_END
            } else {
                THREAD_PRIORITY_NORMAL
            };
            let _ = SetThreadPriority(GetCurrentThread(), level);
        }
    }
}

type Heard = (Job, Option<Sketch>);

/// `None` when the file can't be reached now and is worth another try later.
fn hear(listener: &Listener, job: Job) -> Option<Heard> {
    let path = Path::new(&job.path);
    // A decoder may give up on a broken file in its own way. Its remarks about
    // thousands of songs nobody is playing would only fill the log.
    let heard = tracing::subscriber::with_default(NoSubscriber::default(), || {
        std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| listener.listen(path)))
    });
    let sketch = match heard {
        Ok(Ok(sketch)) => sketch,
        _ if !path.is_file() => return None,
        Ok(Err(error)) => {
            tracing::debug!(%error, id = job.id, "Could not listen to a song");
            None
        }
        Err(_) => None,
    };
    Some((job, sketch))
}

impl Library {
    pub(super) fn shelf(&self) -> Result<Shelf> {
        let db = self.read()?;
        let mut stmt = db.prepare_cached(
            "SELECT t.id,t.title,t.artist,t.record_name,t.style,t.year,t.custom_tags,s.data
            FROM library_tracks t LEFT JOIN sketches s ON s.track_id=t.id AND s.version=?
            WHERE t.missing=0 ORDER BY t.id",
        )?;
        let songs = stmt
            .query_map([VERSION], |r| {
                let artist: String = r.get(2)?;
                let data: Option<Vec<u8>> = r.get(7)?;
                Ok(Song {
                    id: r.get(0)?,
                    name: format!("{} {}", fold(&bare(&r.get::<_, String>(1)?)), fold(&artist)),
                    artist: artist.to_lowercase(),
                    album: r.get::<_, String>(3)?.to_lowercase(),
                    genres: words(&r.get::<_, String>(4)?, &[';', '/', ',', '|']),
                    year: r.get::<_, Option<u32>>(5)?.filter(|year| *year > 1900),
                    tags: words(&r.get::<_, String>(6)?, &['\n']),
                    sketch: data.and_then(|bytes| {
                        let mut sketch = [0.; SIZE];
                        (bytes.len() == SIZE * 4).then(|| {
                            for (out, raw) in sketch.iter_mut().zip(bytes.as_chunks::<4>().0) {
                                *out = f32::from_le_bytes(*raw);
                            }
                            sketch
                        })
                    }),
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Shelf::new(songs))
    }

    /// Songs that share playlists with the seeds or were played around them.
    fn company(&self, seeds: &[u32]) -> Result<HashMap<u32, f32>> {
        let db = self.read()?;
        let ids = serde_json::json!(seeds).to_string();
        let mut company: HashMap<u32, f32> = HashMap::new();
        for sql in [
            // Being on a short list together means more than on a long one.
            "WITH lists AS (
                SELECT playlist_id,count(*) AS songs FROM playlist_tracks GROUP BY 1
            ) SELECT b.track_id,sum(30.0/(30+songs)) FROM (
                SELECT DISTINCT playlist_id FROM playlist_tracks
                WHERE track_id IN (SELECT value FROM json_each(?1))
            ) a JOIN playlist_tracks b USING(playlist_id) JOIN lists USING(playlist_id) GROUP BY 1",
            "WITH seeds AS (
                SELECT track_id,played_at FROM plays WHERE track_id IN (SELECT value FROM json_each(?1))
                ORDER BY played_at DESC LIMIT 200
            ) SELECT b.track_id,count(*)*0.5 FROM seeds a JOIN plays b
                ON b.played_at BETWEEN a.played_at-1200 AND a.played_at+1200 AND b.track_id<>a.track_id GROUP BY 1",
        ] {
            let mut stmt = db.prepare_cached(sql)?;
            let mut rows = stmt.query([&ids])?;
            while let Some(row) = rows.next()? {
                *company.entry(row.get(0)?).or_default() += row.get::<_, f64>(1)? as f32;
            }
        }
        company.values_mut().for_each(|n| *n /= *n + 0.5);
        Ok(company)
    }

    /// About forty songs that go with these, led by one of them. Listens to
    /// likely songs first if that hasn't happened yet, but not for longer
    /// than `patience`.
    pub fn mix(&self, ids: &[u32], patience: Duration) -> Result<Vec<u32>> {
        let until = Instant::now() + patience;
        let wanted = self.resolve(ids)?;
        let mut rng = fastrand::Rng::new();
        let mut shelf = self.shelf()?;
        let find = |shelf: &Shelf| -> Vec<usize> {
            (0..shelf.songs.len())
                .filter(|i| wanted.contains(&shelf.songs[*i].id))
                .collect()
        };
        let seeds = sample(find(&shelf), &mut rng);
        let Some(&lead) = seeds.first() else {
            return Ok(Vec::new());
        };
        let company =
            self.company(&seeds.iter().map(|i| shelf.songs[*i].id).collect::<Vec<_>>())?;
        let artists: HashSet<&str> = seeds.iter().map(|i| &*shelf.songs[*i].artist).collect();
        let related = self.profiles()?.related(&artists);

        // Listen to the seeds and then to what would fit by its details.
        let likely = shelf.rate(&seeds, None, &related, &company);
        let mut order: Vec<usize> = (0..shelf.songs.len()).collect();
        order.sort_by(|a, b| likely[*b].total_cmp(&likely[*a]));
        let queue: Vec<u32> = seeds
            .iter()
            .copied()
            .chain(
                order
                    .into_iter()
                    .take(LENGTH * 6)
                    .filter(|i| !seeds.contains(i)),
            )
            .filter(|i| shelf.songs[*i].sketch.is_none())
            .map(|i| shelf.songs[i].id)
            .collect();
        if !queue.is_empty() && self.study(&queue, until)? > 0 {
            let songs = self.shelf()?.songs;
            // A scan could have changed the library in between.
            if songs.len() != shelf.songs.len()
                || songs.iter().zip(&shelf.songs).any(|(a, b)| a.id != b.id)
            {
                return self.mix(ids, Duration::ZERO);
            }
            shelf.songs = songs;
        }

        let sounds = Sounds::new(&shelf.songs);
        let mut scores = shelf.rate(&seeds, Some(&sounds), &related, &company);
        // The same start shouldn't always lead to the same mix.
        for score in &mut scores {
            *score *= 0.94 + 0.12 * rng.f32();
        }
        let chosen = shelf.choose(lead, &scores);
        Ok(shelf
            .arrange(lead, chosen, &sounds)
            .into_iter()
            .map(|i| shelf.songs[i].id)
            .collect())
    }

    /// Where songs are now, if they were moved since the list was made.
    fn resolve(&self, ids: &[u32]) -> Result<HashSet<u32>> {
        Ok(self
            .read()?
            .prepare_cached(
                "SELECT coalesce(redirect,id) FROM tracks WHERE id IN (SELECT value FROM json_each(?))",
            )?
            .query_map([serde_json::json!(ids).to_string()], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?)
    }

    fn jobs(&self, sql: &str, ids: &str) -> Result<Vec<Job>> {
        Ok(self
            .read()?
            .prepare_cached(sql)?
            .query_map([ids], |r| {
                Ok(Job {
                    id: r.get(0)?,
                    path: r.get(1)?,
                    length: r.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Listen to as many of these as there is time for, in this order.
    fn study(&self, ids: &[u32], until: Instant) -> Result<usize> {
        let jobs = self.jobs(
            "SELECT t.id,t.path,coalesce(t.duration_ms,0) FROM json_each(?) j JOIN tracks t ON t.id=j.value ORDER BY j.key",
            &serde_json::json!(ids).to_string(),
        )?;
        let workers = thread::available_parallelism().map_or(2, |n| (n.get() / 2).clamp(1, 4));
        let jobs: Vec<Mutex<Option<Job>>> = jobs.into_iter().map(|j| Mutex::new(Some(j))).collect();
        let next = AtomicUsize::new(0);
        let heard = Mutex::new(Vec::new());
        thread::scope(|scope| {
            for _ in 0..workers {
                scope.spawn(|| {
                    let _quiet = Quiet::new(false);
                    let listener = Listener::default();
                    while Instant::now() < until {
                        let Some(slot) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) else {
                            break;
                        };
                        if let Some(job) = slot.lock().unwrap().take()
                            && let Some(found) = hear(&listener, job)
                        {
                            heard.lock().unwrap().push(found);
                        }
                    }
                });
            }
        });
        let heard = heard.into_inner().unwrap();
        self.remember(&heard)?;
        Ok(heard.len())
    }

    fn remember(&self, heard: &[Heard]) -> Result<()> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        for (job, sketch) in heard {
            let data: Vec<u8> = sketch
                .iter()
                .flatten()
                .flat_map(|n: &f32| n.to_le_bytes())
                .collect();
            tx.prepare_cached(
                "INSERT INTO sketches(track_id,version,length,data) SELECT id,?2,?3,?4 FROM tracks WHERE id=?1
                ON CONFLICT(track_id) DO UPDATE SET version=excluded.version,length=excluded.length,data=excluded.data",
            )?
            .execute((job.id, VERSION, job.length, data))?;
        }
        tx.commit()?;
        Ok(())
    }

    /// Get to know the whole library over time, one song after another and
    /// never for more than half of the time.
    pub fn learn(self: &Arc<Self>) -> std::io::Result<()> {
        let library = self.clone();
        thread::Builder::new()
            .name("song-learner".into())
            .spawn(move || {
                // Let the window open and the first song start in peace.
                thread::sleep(Duration::from_secs(25));
                let listener = Listener::default();
                let mut unreachable: Vec<u32> = Vec::new();
                loop {
                    match library.learn_some(&listener, &mut unreachable) {
                        Ok(true) => {}
                        Ok(false) => {
                            thread::sleep(Duration::from_secs(300));
                            unreachable.clear();
                        }
                        Err(error) => {
                            tracing::warn!(%error, "Could not learn how songs sound");
                            thread::sleep(Duration::from_secs(300));
                        }
                    }
                }
            })?;
        Ok(())
    }

    /// Returns false once there is nothing left to do.
    fn learn_some(&self, listener: &Listener, unreachable: &mut Vec<u32>) -> Result<bool> {
        // Songs that get played are the likely start of a mix. A length that
        // changed means there is another song at this place now.
        let jobs = self.jobs(
            &format!(
                "SELECT t.id,path,coalesce(duration_ms,0) FROM library_tracks t LEFT JOIN sketches s ON s.track_id=t.id
                WHERE missing=0 AND t.id NOT IN (SELECT value FROM json_each(?))
                    AND (s.version IS NOT {VERSION} OR abs(s.length-coalesce(duration_ms,0))>2000)
                ORDER BY EXISTS(SELECT 1 FROM plays WHERE track_id=t.id) DESC,t.id LIMIT 64"
            ),
            &serde_json::json!(unreachable).to_string(),
        )?;
        let more = !jobs.is_empty();
        let mut heard = Vec::new();
        for job in jobs {
            while self.progress()?.running {
                thread::sleep(Duration::from_secs(2));
            }
            let id = job.id;
            let start = Instant::now();
            // Only listen quietly. Holding the database at a low priority
            // would make everyone else wait.
            let found = {
                let _quiet = Quiet::new(true);
                hear(listener, job)
            };
            match found {
                Some(found) => heard.push(found),
                None => unreachable.push(id),
            }
            if heard.len() >= SAVE_EVERY {
                self.remember(&heard)?;
                heard.clear();
            }
            thread::sleep(
                start
                    .elapsed()
                    .clamp(Duration::from_millis(50), Duration::from_secs(3)),
            );
        }
        self.remember(&heard)?;
        Ok(more)
    }

    fn profiles(&self) -> Result<Profiles> {
        Profiles::load(&*self.read()?)
    }
}

#[cfg(test)]
mod tests {
    use super::super::tests::open;
    use super::*;

    /// 300 songs by 30 artists in 3 genres. Within a genre, songs sound alike.
    fn library(dir: &Path) -> Library {
        let lib = open(dir);
        {
            let db = lib.write().unwrap();
            db.execute_batch(
                "INSERT INTO folders(path,prefix) VALUES('C:/Music','c:/music/');
                WITH RECURSIVE ids(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM ids WHERE n<300)
                INSERT INTO tracks(id,path,path_key,title,artist,album,genre,year,size,mtime)
                SELECT n,'C:/Music/'||n,'c:/music/'||n,'Song '||n,'Artist '||(n%30),'Record '||(n%60),
                    'Genre '||(n%3),2000+n%20,1,1 FROM ids;",
            )
            .unwrap();
        }
        let mut rng = fastrand::Rng::with_seed(3);
        let heard: Vec<Heard> = (1..=300)
            .map(|id| {
                let mut sketch = [0.; SIZE];
                for (i, n) in sketch.iter_mut().enumerate() {
                    *n = rng.f32() + if i % 3 == id as usize % 3 { 2. } else { 0. };
                }
                sketch[at::TEMPO] = 6.8;
                let job = Job {
                    id,
                    path: String::new(),
                    length: 0,
                };
                (job, Some(sketch))
            })
            .collect();
        lib.remember(&heard).unwrap();
        lib
    }

    #[test]
    fn a_mix_goes_with_the_song_it_starts_from() {
        let dir = tempfile::tempdir().unwrap();
        let lib = library(dir.path());
        let mix = lib.mix(&[31], Duration::ZERO).unwrap();
        assert_eq!(mix[0], 31);
        assert_eq!(mix.len(), LENGTH);
        assert_eq!(mix.iter().collect::<HashSet<_>>().len(), LENGTH);
        let fitting = mix.iter().filter(|id| *id % 3 == 1).count();
        assert!(fitting >= 35, "{fitting}");
        let by_artist = |n| mix.iter().filter(|id| *id % 30 == n).count();
        assert!((0..30).all(|n| by_artist(n) <= 5));
        assert!(by_artist(1) >= 2);
        assert!(mix.windows(2).filter(|w| w[0] % 30 == w[1] % 30).count() <= 2);
        assert_ne!(mix, lib.mix(&[31], Duration::ZERO).unwrap());
    }

    #[test]
    fn mixes_use_tags_playlists_and_skip_copies_and_missing_songs() {
        let dir = tempfile::tempdir().unwrap();
        let lib = library(dir.path());
        lib.write()
            .unwrap()
            .execute_batch(
                "UPDATE tracks SET missing=1 WHERE id%7=0;
                UPDATE tracks SET title='Same Song (Remastered)',artist='Artist 1' WHERE id IN (61,91);
                UPDATE tracks SET title='Same Song' WHERE id=31;",
            )
            .unwrap();
        let list = lib.create_playlist("Night", &[31, 34, 37, 40]).unwrap();
        assert!(list > 0);
        let mut together = 0;
        for _ in 0..5 {
            let mix = lib.mix(&[31], Duration::ZERO).unwrap();
            assert!(mix.iter().all(|id| id % 7 != 0 && ![61, 91].contains(id)));
            together += usize::from([34, 37, 40].iter().all(|id| mix.contains(id)));
        }
        // Many songs would fit as well, but these share a playlist with it.
        assert_eq!(together, 5);
        assert!(lib.mix(&[999], Duration::ZERO).unwrap().is_empty());
        assert!(lib.mix(&[], Duration::ZERO).unwrap().is_empty());
        // A whole genre as the start of a mix. It has enough songs of its own,
        // even though that takes more than three by some artists.
        let ids: Vec<u32> = (0..300).filter(|n| n % 3 == 2).collect();
        for _ in 0..20 {
            let mix = lib.mix(&ids, Duration::ZERO).unwrap();
            assert_eq!(mix.len(), LENGTH);
            assert!(mix.iter().all(|id| id % 3 == 2), "{mix:?}");
        }
    }

    #[test]
    fn unheard_songs_are_listened_to_once() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("music");
        std::fs::create_dir(&root).unwrap();
        for i in 0..4 {
            std::fs::write(root.join(format!("{i}.wav")), super::super::tests::wav()).unwrap();
        }
        let lib = open(dir.path());
        lib.add(&root).unwrap();
        lib.scan(|_| {}).unwrap();
        std::fs::remove_file(root.join("3.wav")).unwrap();
        let listener = Listener::default();
        let mut unreachable = Vec::new();
        assert!(lib.learn_some(&listener, &mut unreachable).unwrap());
        assert_eq!(unreachable.len(), 1);
        assert!(!lib.learn_some(&listener, &mut unreachable).unwrap());
        let known = |lib: &Library| {
            lib.read()
                .unwrap()
                .query_row("SELECT count(*),sum(length(data)) FROM sketches", [], |r| {
                    Ok((r.get::<_, u32>(0)?, r.get::<_, u32>(1)?))
                })
                .unwrap()
        };
        // They are silent, which is worth remembering too.
        assert_eq!(known(&lib), (3, 0));
        let ids = lib.selection(&Default::default()).unwrap();
        assert_eq!(
            lib.mix(&[ids[0].id()], Duration::from_secs(5))
                .unwrap()
                .len(),
            4
        );
    }

    /// Prints mixes from a copy of a real library:
    /// SOULGEM_COPY=folder cargo test --release real_mixes -- --ignored --nocapture
    #[test]
    #[ignore]
    fn real_mixes() {
        let lib = open(Path::new(&std::env::var("SOULGEM_COPY").unwrap()));
        let label = |id: u32| -> String {
            lib.read()
                .unwrap()
                .query_row(
                    "SELECT artist||' - '||title||'  ['||coalesce(genre,'')||' '||coalesce(year,'')||']' FROM tracks WHERE id=?",
                    [id],
                    |r| r.get(0),
                )
                .unwrap()
        };
        let ids: Vec<u32> = lib
            .selection(&Default::default())
            .unwrap()
            .iter()
            .map(|t| t.id())
            .collect();
        let listen = std::env::var("LISTEN")
            .ok()
            .and_then(|n| n.parse().ok())
            .unwrap_or(0);
        if listen > 0 {
            let start = Instant::now();
            let count = lib
                .study(&ids, start + Duration::from_secs(listen))
                .unwrap();
            println!(
                "Listened to {count} of {} in {:?}",
                ids.len(),
                start.elapsed()
            );
        }
        let mut rng = fastrand::Rng::with_seed(5);
        for _ in 0..4 {
            let seed = ids[rng.usize(..ids.len())];
            let start = Instant::now();
            let mix = lib.mix(&[seed], Duration::from_millis(2500)).unwrap();
            println!(
                "\n=== {} ({} songs, {:?})",
                label(seed),
                mix.len(),
                start.elapsed()
            );
            for id in &mix[1..mix.len().min(16)] {
                println!("  {}", label(*id));
            }
        }
    }
}

use super::{Library, Result, Track, TrackRef, artist_names, key, track};
use rusqlite::{params_from_iter, types::Value};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Clone, Copy, Deserialize, Type, Default, Debug)]
pub enum Sort {
    #[default]
    Title,
    Artist,
    Album,
    Genre,
    Year,
    Added,
    Modified,
    Tag,
}

#[derive(Clone, Copy, Serialize, Deserialize, Type)]
pub enum Category {
    Artist,
    Album,
    Genre,
}

#[derive(Serialize, Deserialize, Type)]
pub struct Group {
    pub kind: Category,
    pub name: String,
    /// Who made the songs of an album, by name. Empty for artist and genre groups.
    #[serde(default)]
    pub artists: Vec<String>,
}

#[derive(Serialize, Type)]
pub struct GroupRow {
    pub group: Group,
    pub songs: u32,
    pub cover_id: u32,
}

/// Everything the album wall needs to lay out and sort itself.
#[derive(Serialize, Type)]
pub struct AlbumRow {
    pub name: String,
    pub artists: Vec<String>,
    pub songs: u32,
    pub cover_id: u32,
    pub year: Option<u32>,
    pub added: f64,
}

#[derive(Default, Deserialize, Type)]
pub struct Browse {
    pub folder: Option<u32>,
    pub subfolder: String,
    pub group: Option<Group>,
    pub query: String,
    pub sort: Sort,
    pub descending: bool,
    #[serde(default)]
    pub tag_ids: Vec<u32>,
    #[serde(default)]
    pub match_all: bool,
}

impl Browse {
    fn order(&self) -> String {
        let dir = if self.descending { " DESC" } else { "" };
        let primary = match self.sort {
            Sort::Title => "",
            Sort::Artist => "artist COLLATE NOCASE",
            // Album direction never reverses the running order of a record.
            Sort::Album => {
                return format!(
                    "record_name{dir},coalesce(disc_no,1),track_no IS NULL,track_no,title COLLATE NOCASE,id"
                );
            }
            Sort::Genre => "style",
            Sort::Year => "year",
            Sort::Added => "date_added",
            Sort::Modified => "mtime",
            Sort::Tag => {
                return format!("tag_sort_key IS NULL,tag_sort_key{dir},title COLLATE NOCASE,id");
            }
        };
        let ties = format!("title COLLATE NOCASE{dir},id{dir}");
        if primary.is_empty() {
            ties
        } else {
            format!("{primary}{dir},{ties}")
        }
    }

    fn filter(&self) -> (String, Vec<Value>) {
        let mut sql = String::from("FROM library_tracks WHERE 1");
        let mut args = Vec::new();
        if let Some(id) = self.folder {
            sql.push_str(" AND instr(path_key,(SELECT prefix FROM folders WHERE id=?) || ?)=1");
            args.push(id.into());
            args.push(relative(&self.subfolder).into());
        }
        if let Some(group) = &self.group {
            match group.kind {
                Category::Artist => sql.push_str(" AND artist COLLATE NOCASE=?"),
                Category::Genre => sql.push_str(" AND style=?"),
                Category::Album => sql.push_str(" AND record_name=?"),
            }
            args.push(group.name.clone().into());
        }
        if !self.tag_ids.is_empty() {
            let mut tags = self.tag_ids.clone();
            tags.sort_unstable();
            tags.dedup();
            args.push(serde_json::json!(tags).to_string().into());
            sql.push_str(" AND id IN (SELECT track_id FROM track_tags WHERE tag_id IN (SELECT value FROM json_each(?))");
            if self.match_all {
                sql.push_str(" GROUP BY track_id HAVING count(*)=?");
                args.push((tags.len() as i64).into());
            }
            sql.push(')');
        }
        let mut terms = Vec::new();
        for word in self.query.split_whitespace().take(32) {
            if word.chars().count() >= 3 {
                terms.push(format!("\"{}\"", word.replace('"', "\"\"")));
            } else {
                // Trigrams cannot match one or two characters.
                let n = args.len() + 1;
                sql.push_str(&format!(" AND (instr(lower(title),?{n}) OR instr(lower(artist),?{n}) OR instr(lower(album),?{n}) OR instr(lower(album_artist),?{n}) OR instr(lower(genre),?{n}) OR instr(lower(custom_tags),?{n}))"));
                args.push(word.to_ascii_lowercase().into());
            }
        }
        if !terms.is_empty() {
            // For a single term, walk the requested sort index and check FTS
            // membership. This avoids sorting every match before LIMIT.
            let id = if terms.len() == 1 { "+id" } else { "id" };
            sql.push_str(&format!(
                " AND {id} IN (SELECT rowid FROM song_search WHERE song_search MATCH ?)"
            ));
            args.push(terms.join(" AND ").into());
        }
        (sql, args)
    }
}

fn relative(path: &str) -> String {
    let normalized = key(path);
    let part = normalized.trim_matches('/');
    if part.is_empty() {
        String::new()
    } else {
        format!("{part}/")
    }
}

impl Library {
    pub fn count(&self, view: &Browse) -> Result<u32> {
        let (filter, args) = view.filter();
        Ok(self.read()?.query_row(
            &format!("SELECT count(*) {filter}"),
            params_from_iter(args),
            |r| r.get(0),
        )?)
    }

    pub fn selection(&self, view: &Browse) -> Result<Vec<TrackRef>> {
        let (filter, args) = view.filter();
        let db = self.read()?;
        let mut stmt =
            db.prepare_cached(&format!("SELECT id {filter} ORDER BY {}", view.order()))?;
        Ok(stmt
            .query_map(params_from_iter(args), |r| Ok(TrackRef::Local(r.get(0)?)))?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn tracks(&self, view: &Browse, offset: u32, limit: u32) -> Result<Vec<Track>> {
        let (filter, mut args) = view.filter();
        args.extend([Value::from(limit.min(250)), offset.into()]);
        let db = self.read()?;
        let mut stmt = db.prepare_cached(&format!(
            "SELECT id,title,artist,album,genre,year,date_added,mtime,duration_ms,missing,tag_error,custom_tags
            {filter} ORDER BY {} LIMIT ? OFFSET ?",
            view.order()
        ))?;
        Ok(stmt
            .query_map(params_from_iter(args), track)?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn groups(
        &self,
        kind: Category,
        query: String,
        descending: bool,
        offset: u32,
    ) -> Result<Vec<GroupRow>> {
        let (filter, args) = Browse {
            query,
            ..Default::default()
        }
        .filter();
        let (field, artists_sql) = match kind {
            Category::Album => ("record_name", "json_group_array(DISTINCT artist)"),
            Category::Artist => ("artist COLLATE NOCASE", "''"),
            Category::Genre => ("style", "''"),
        };
        let direction = if descending { "DESC" } else { "ASC" };
        let db = self.read()?;
        let mut stmt = db.prepare_cached(&format!(
            "SELECT {field},{artists_sql},count(*),coalesce(min(id) FILTER(WHERE missing=0 AND art_hash IS NOT NULL),min(id) FILTER(WHERE missing=0),min(id)) {filter}
            GROUP BY 1 ORDER BY 1 {direction} LIMIT 101 OFFSET ?"
        ))?;
        Ok(stmt
            .query_map(
                params_from_iter(args.into_iter().chain([offset.into()])),
                |r| {
                    let artists = if matches!(kind, Category::Album) {
                        artist_names(r.get(1)?)
                    } else {
                        Vec::new()
                    };
                    Ok(GroupRow {
                        group: Group {
                            kind,
                            name: r.get(0)?,
                            artists,
                        },
                        songs: r.get(2)?,
                        cover_id: r.get(3)?,
                    })
                },
            )?
            .collect::<rusqlite::Result<_>>()?)
    }

    /// Every matching album at once. The wall virtualizes its rows, and needs
    /// the full list to jump by letter and to size the scrollbar.
    pub fn albums(&self, query: String) -> Result<Vec<AlbumRow>> {
        let (filter, args) = Browse {
            query,
            ..Default::default()
        }
        .filter();
        let db = self.read()?;
        let mut stmt = db.prepare_cached(&format!(
            "SELECT record_name,json_group_array(DISTINCT artist),count(*),
                coalesce(min(id) FILTER(WHERE missing=0 AND art_hash IS NOT NULL),min(id) FILTER(WHERE missing=0),min(id)),
                max(year),max(date_added) {filter} GROUP BY 1 ORDER BY 1"
        ))?;
        Ok(stmt
            .query_map(params_from_iter(args), |r| {
                Ok(AlbumRow {
                    name: r.get(0)?,
                    artists: artist_names(r.get(1)?),
                    songs: r.get(2)?,
                    cover_id: r.get(3)?,
                    year: r.get(4)?,
                    added: r.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn children(&self, folder: u32, path: &str) -> Result<Vec<String>> {
        let db = self.read()?;
        let prefix: String =
            db.query_row("SELECT prefix FROM folders WHERE id=?", [folder], |r| {
                r.get(0)
            })?;
        let prefix = prefix + &relative(path);
        // Derive one level from indexed paths, including offline folders.
        let mut stmt = db.prepare_cached(
            "SELECT min(path),substr(path_key,length(?1)+1) AS tail
            FROM library_tracks WHERE path_key>=?1 AND path_key<?2 AND instr(tail,'/')>0
            GROUP BY substr(tail,1,instr(tail,'/')-1) ORDER BY 2",
        )?;
        let upper = format!("{}0", prefix.trim_end_matches('/'));
        Ok(stmt
            .query_map((prefix, upper), |r| {
                let path: String = r.get(0)?;
                let tail: String = r.get(1)?;
                Ok(path
                    .rsplit(['/', '\\'])
                    .nth(tail.matches('/').count())
                    .unwrap_or_default()
                    .to_owned())
            })?
            .collect::<rusqlite::Result<_>>()?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::{
        sync::{Arc, Mutex},
        time::Instant,
    };

    fn sample(dir: &std::path::Path, n: u32) -> Library {
        let db = crate::db::open(dir).unwrap();
        db.execute(
            "INSERT INTO folders(path,prefix) VALUES('C:/Music','c:/music/')",
            [],
        )
        .unwrap();
        db.execute("WITH RECURSIVE ids(n) AS (SELECT 1 UNION ALL SELECT n+1 FROM ids WHERE n<?)
            INSERT INTO tracks(id,path,path_key,title,artist,album,album_artist,genre,year,disc_no,track_no,date_added,size,mtime)
            SELECT n, 'C:/Music/'||n, 'c:/music/'||n,printf('Song %05d',(n*7919)%50000),
                'Artist '||(n%500), 'Record '||((n-1)/10%500), 'Band '||((n-1)/5000),
                'Genre '||(n%20),1970+n%55,1+(n-1)/5%2,5-(n-1)%5,n/100,100,n*171%50000 FROM ids",[n]).unwrap();
        Library::new(dir, Arc::new(Mutex::new(db))).unwrap()
    }

    const SORTS: [Sort; 8] = [
        Sort::Tag,
        Sort::Title,
        Sort::Artist,
        Sort::Album,
        Sort::Genre,
        Sort::Year,
        Sort::Added,
        Sort::Modified,
    ];

    #[test]
    #[ignore = "Windows output and scripts/audio-fixtures.ps1 required"]
    fn profile_100k() {
        use crate::services::player::{Command, Player, Status};
        use std::{fs, thread, time::Duration};
        let dir = tempfile::tempdir().unwrap();
        let seed = sample(dir.path(), 100_000);
        seed.write()
            .unwrap()
            .execute(
                "UPDATE folders SET path=?",
                [dir.path().join("offline").to_str().unwrap()],
            )
            .unwrap();
        drop(seed);
        let root = dir.path().join("new");
        fs::create_dir(&root).unwrap();
        let tone = std::path::PathBuf::from("target/fixtures/tone.wav")
            .canonicalize()
            .unwrap();
        for n in 0..1500 {
            fs::copy("target/fixtures/tone.mp3", root.join(format!("{n}.mp3"))).unwrap();
        }
        let start = Instant::now();
        let db = crate::db::open(dir.path()).unwrap();
        let lib = Arc::new(Library::new(dir.path(), Arc::new(Mutex::new(db))).unwrap());
        let player = Player::start(lib.clone(), 0, |_, _| {}).unwrap();
        let startup = start.elapsed();
        let tracks = lib.open_files(&[tone]).unwrap();
        lib.add(&root).unwrap();
        assert_eq!(lib.count(&Browse::default()).unwrap(), 100000);
        player.send(Command::Files(tracks));
        player.send(Command::Repeat(crate::services::queue::Repeat::One));
        while player.snapshot().position_ms == 0 {
            assert!(start.elapsed() < Duration::from_secs(5));
            thread::sleep(Duration::from_millis(10));
        }
        let scanning = lib.clone();
        let task = thread::spawn(move || scanning.scan(|_| {}).unwrap());
        let mut pages = Vec::new();
        while !task.is_finished() {
            let now = Instant::now();
            assert_eq!(lib.tracks(&Browse::default(), 0, 175).unwrap().len(), 175);
            pages.push(now.elapsed());
            thread::sleep(Duration::from_millis(15));
        }
        task.join().unwrap();
        pages.sort();
        let state = player.snapshot();
        assert!(state.status == Status::Playing);
        let memory = std::process::Command::new("powershell.exe")
            .args([
                "-NoProfile",
                "-Command",
                &format!("(Get-Process -Id {}).PeakWorkingSet64", std::process::id()),
            ])
            .output()
            .unwrap();
        println!(
            "Startup {startup:?}, {} pages median {:?}, p95 {:?}, underruns {}, peak bytes {}",
            pages.len(),
            pages[pages.len() / 2],
            pages[pages.len() * 95 / 100],
            state.underruns,
            String::from_utf8_lossy(&memory.stdout)
        );
        player.send(Command::Stop);
        player.flush();
        assert_eq!(state.underruns, 0);
    }

    #[test]
    fn missing_tags_and_compilations_have_stable_groups() {
        let dir = tempfile::tempdir().unwrap();
        let lib = sample(dir.path(), 5);
        lib.write().unwrap().execute_batch("
            UPDATE tracks SET genre=NULL,track_no=NULL,disc_no=NULL,artist='Guest',album_artist=NULL;
            UPDATE tracks SET album_artist='Various' WHERE id IN (1,2);
            UPDATE tracks SET artist='Solo, Jr.' WHERE id=2;
            UPDATE tracks SET artist='Session' WHERE id=4;
            UPDATE tracks SET album=NULL WHERE id=5;").unwrap();
        let albums = lib
            .groups(Category::Album, String::new(), false, 0)
            .unwrap();
        // Different album artists and track artists stay in one album.
        assert_eq!(albums.len(), 2);
        assert_eq!(albums[0].group.name, "");
        assert_eq!(albums[0].group.artists, ["Guest"]);
        assert_eq!(albums[1].group.name, "Record 0");
        assert_eq!(albums[1].group.artists, ["Guest", "Session", "Solo, Jr."]);
        assert_eq!(albums[1].songs, 4);
        assert_eq!(
            lib.album_artists("Record 0").unwrap(),
            ["Guest", "Session", "Solo, Jr."]
        );
        assert_eq!(lib.album_artists("").unwrap(), ["Guest"]);
        assert!(lib.album_artists("Missing").unwrap().is_empty());
        let tracks = lib.tracks(&Browse::default(), 0, 5).unwrap();
        for track in tracks {
            assert_eq!(track.album.is_some(), track.id <= 4);
        }
        assert_eq!(
            lib.album(1).unwrap(),
            [
                TrackRef::Local(1),
                TrackRef::Local(2),
                TrackRef::Local(3),
                TrackRef::Local(4)
            ]
        );
        assert_eq!(
            lib.album(3).unwrap(),
            [
                TrackRef::Local(1),
                TrackRef::Local(2),
                TrackRef::Local(3),
                TrackRef::Local(4)
            ]
        );
        let genres = lib
            .groups(Category::Genre, String::new(), false, 0)
            .unwrap();
        assert_eq!(genres.len(), 1);
        assert_eq!(genres[0].group.name, "");
        assert_eq!(genres[0].songs, 5);
    }

    #[test]
    fn pages_match_playback_and_search_tracks_changes() {
        let dir = tempfile::tempdir().unwrap();
        let lib = sample(dir.path(), 700);
        for sort in SORTS {
            for descending in [false, true] {
                let view = Browse {
                    sort,
                    descending,
                    query: "ong genre 1".into(),
                    ..Default::default()
                };
                let ids = lib.selection(&view).unwrap();
                assert!(ids.len() > 250);
                assert_eq!(ids.len(), lib.count(&view).unwrap() as usize);
                let pages: Vec<_> = (0..ids.len())
                    .step_by(100)
                    .flat_map(|i| lib.tracks(&view, i as u32, 100).unwrap())
                    .map(|t| TrackRef::Local(t.id))
                    .collect();
                assert_eq!(ids, pages);
            }
        }
        let albums = lib.groups(Category::Album, "".into(), false, 0).unwrap();
        assert_eq!(albums.len(), 70);
        let wall = lib.albums(String::new()).unwrap();
        assert_eq!(wall.len(), 70);
        for (row, album) in albums.iter().zip(&wall) {
            assert_eq!(
                (&row.group.name, row.songs, row.cover_id),
                (&album.name, album.songs, album.cover_id)
            );
        }
        let found = lib
            .groups(Category::Album, "record 12".into(), false, 0)
            .unwrap();
        assert!(found.len() < 70);
        assert_eq!(lib.albums("record 12".into()).unwrap().len(), found.len());
        let view = Browse {
            group: Some(albums.into_iter().next().unwrap().group),
            sort: Sort::Album,
            ..Default::default()
        };
        assert_eq!(
            lib.selection(&view).unwrap(),
            [5, 4, 3, 2, 1, 10, 9, 8, 7, 6].map(TrackRef::Local)
        );
        let find = |s: &str| {
            lib.count(&Browse {
                query: s.into(),
                ..Default::default()
            })
            .unwrap()
        };
        lib.write()
            .unwrap()
            .execute(
                "UPDATE tracks SET title='Miles \"Blue\"',genre=NULL WHERE id=1",
                [],
            )
            .unwrap();
        assert_eq!(find("miles \"Blue\""), 1);
        assert_eq!(find("song"), 699);
        assert_eq!(find("OR *"), 0);
        lib.write()
            .unwrap()
            .execute("DELETE FROM tracks WHERE id=1", [])
            .unwrap();
        assert_eq!(find("miles"), 0);
    }

    #[test]
    #[ignore = "50k SQLite browse benchmark"]
    fn benchmark_browse() {
        let dir = tempfile::tempdir().unwrap();
        let lib = sample(dir.path(), 50000);
        for (sort, query, descending) in SORTS
            .into_iter()
            .flat_map(|s| [(s, "", false), (s, "", true)])
            .chain([
                (Sort::Title, "song 012", false),
                (Sort::Title, "song", false),
                (Sort::Title, "so", false),
            ])
        {
            let view = Browse {
                sort,
                descending,
                query: query.into(),
                ..Default::default()
            };
            let (sql, args) = view.filter();
            let plan=lib.read().unwrap().prepare(&format!("EXPLAIN QUERY PLAN SELECT id,title,artist,album,mtime {sql} ORDER BY {} LIMIT 175 OFFSET 49000",view.order())).unwrap()
                .query_map(params_from_iter(args),|r|r.get::<_,String>(3)).unwrap().collect::<rusqlite::Result<Vec<_>>>().unwrap();
            let count = lib.count(&view).unwrap();
            let mut times = [0.; 3];
            for i in 0..6 {
                let start = Instant::now();
                lib.tracks(&view, 0, 175).unwrap();
                let page = start.elapsed();
                lib.count(&view).unwrap();
                let both = start.elapsed();
                lib.tracks(&view, count.saturating_sub(175), 175).unwrap();
                if i > 0 {
                    for (sum, d) in times.iter_mut().zip([page, both, start.elapsed() - both]) {
                        *sum += d.as_secs_f64() * 200.;
                    }
                }
            }
            println!("{sort:?} desc={descending} '{query}' {count}: {times:.2?} {plan:?}");
        }
    }
}

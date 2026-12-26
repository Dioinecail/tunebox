use crate::error::AppError;
use rusqlite::Connection;
use std::{fs, path::Path};

const MIGRATIONS: &[&str] = &[
    include_str!("001_settings.sql"),
    include_str!("002_library.sql"),
    include_str!("003_queue.sql"),
    include_str!("004_equalizer.sql"),
    include_str!("005_browse.sql"),
    include_str!("006_playlists.sql"),
    include_str!("007_tags.sql"),
    include_str!("008_artwork.sql"),
    include_str!("009_albums.sql"),
    include_str!("010_album_names.sql"),
    include_str!("011_pass_filters.sql"),
    include_str!("012_folder_exclusions.sql"),
    include_str!("013_plays.sql"),
    include_str!("014_lyrics.sql"),
    include_str!("015_similar.sql"),
    include_str!("016_profile.sql"),
    include_str!("017_badges.sql"),
    include_str!("018_pictures.sql"),
];

pub fn open(dir: &Path) -> Result<Connection, AppError> {
    fs::create_dir_all(dir)?;
    // The file and the app identifier keep the original name so libraries made
    // before the rename to Soulgem still open.
    let mut db = Connection::open(dir.join("tunebox.sqlite3"))?;
    db.pragma_update(None, "foreign_keys", true)?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    renumber(&db)?;
    migrate(&mut db, dir, MIGRATIONS)?;
    Ok(db)
}

/// Early redesign builds added play history as version 11, a number the EQ
/// filters also used. Step those libraries back so they get the filters.
fn renumber(db: &Connection) -> Result<(), AppError> {
    let version: usize = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version == 11 && db.table_exists(None, "plays")? {
        db.pragma_update(None, "user_version", 10)?;
    }
    Ok(())
}

fn migrate(db: &mut Connection, dir: &Path, migrations: &[&str]) -> Result<(), AppError> {
    let version: usize = db.pragma_query_value(None, "user_version", |row| row.get(0))?;
    if version > migrations.len() {
        return Err(AppError::NewerSchema(version));
    }
    for (index, sql) in migrations.iter().enumerate().skip(version) {
        if index > 0 {
            let backup = dir.join(format!("before-v{}.sqlite3", index + 1));
            db.backup("main", backup, None)?;
        }
        let tx = db.transaction()?;
        tx.execute_batch(sql)?;
        tx.pragma_update(None, "user_version", index + 1)?;
        tx.commit()?;
        tracing::info!(version = index + 1, "Database migrated");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn populated_library_restores_before_and_after_tags() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Connection::open(dir.path().join("tunebox.sqlite3")).unwrap();
        db.execute_batch("PRAGMA journal_mode=WAL; PRAGMA foreign_keys=ON;")
            .unwrap();
        migrate(&mut db, dir.path(), &MIGRATIONS[..6]).unwrap();
        db.execute_batch("INSERT INTO folders(path,prefix) VALUES('C:/Music','c:/music/');
            INSERT INTO tracks(path,path_key,title,artist,size,mtime) VALUES('C:/Music/one.wav','c:/music/one.wav','Anthem','Artist',10,1);
            INSERT INTO playlists(name,name_key) VALUES('Mix','mix');
            INSERT INTO playlist_tracks(playlist_id,track_id,position) VALUES(1,1,0),(1,1,1);").unwrap();
        migrate(&mut db, dir.path(), MIGRATIONS).unwrap();
        db.execute_batch(
            "INSERT INTO tags(name,name_key) VALUES('Morning','morning');
            INSERT INTO track_tags VALUES(1,1); INSERT INTO playlist_tags VALUES(1,1);",
        )
        .unwrap();
        let tagged = dir.path().join("tagged.sqlite3");
        db.backup("main", &tagged, None).unwrap();
        for (source, expected) in [(dir.path().join("before-v7.sqlite3"), 0), (tagged, 1)] {
            let restore_dir = tempfile::tempdir().unwrap();
            let mut restored =
                Connection::open(restore_dir.path().join("tunebox.sqlite3")).unwrap();
            restored
                .restore("main", source, None::<fn(rusqlite::backup::Progress)>)
                .unwrap();
            migrate(&mut restored, restore_dir.path(), MIGRATIONS).unwrap();
            let count = |sql: &str| restored.query_row(sql, [], |r| r.get::<_, i32>(0)).unwrap();
            assert_eq!(
                count("SELECT count(*) FROM playlist_tracks WHERE playlist_id=1 AND track_id=1"),
                2
            );
            assert_eq!(
                count("SELECT count(*) FROM song_search WHERE song_search MATCH 'Anthem'"),
                1
            );
            assert_eq!(
                count("SELECT count(*) FROM song_search WHERE song_search MATCH 'Morning'"),
                expected
            );
            assert_eq!(count("SELECT count(*) FROM playlist_tags"), expected);
            assert_eq!(count("SELECT count(*) FROM pragma_foreign_key_check"), 0);
            restored
                .execute(
                    "INSERT INTO song_search(song_search,rank) VALUES('integrity-check',1)",
                    [],
                )
                .unwrap();
        }
    }

    #[test]
    fn early_redesign_libraries_keep_plays_and_gain_the_skipped_upgrades() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = Connection::open(dir.path().join("tunebox.sqlite3")).unwrap();
        let mut early = MIGRATIONS[..10].to_vec();
        early.push(include_str!("013_plays.sql"));
        migrate(&mut db, dir.path(), &early).unwrap();
        db.execute_batch("INSERT INTO folders(path,prefix) VALUES('C:/Music','c:/music/');
            INSERT INTO tracks(path,path_key,title,artist,size,mtime) VALUES('C:/Music/one.wav','c:/music/one.wav','Anthem','Artist',10,1);
            INSERT INTO plays(track_id) VALUES(1),(1);
            INSERT INTO settings VALUES('example','saved');").unwrap();
        drop(db);
        // The second launch must leave an upgraded library alone.
        for _ in 0..2 {
            let db = open(dir.path()).unwrap();
            let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i32>(0)).unwrap();
            assert_eq!(count("SELECT count(*) FROM plays"), 2);
            assert_eq!(
                count("SELECT count(*) FROM settings WHERE key='example'"),
                1
            );
            assert_eq!(count("SELECT count(*) FROM excluded_folders"), 0);
            assert_eq!(
                count(
                    "SELECT count(*) FROM pragma_table_info('eq_profiles') WHERE name='pass_filters'"
                ),
                1
            );
            assert_eq!(count("PRAGMA user_version"), MIGRATIONS.len() as i32);
        }
        let backup = Connection::open(dir.path().join("before-v11.sqlite3")).unwrap();
        let plays: i32 = backup
            .query_row("SELECT count(*) FROM plays", [], |r| r.get(0))
            .unwrap();
        assert_eq!(plays, 2);
    }

    #[test]
    fn failed_upgrade_rolls_back_and_backup_includes_wal_writes() {
        let dir = tempfile::tempdir().unwrap();
        let mut db = open(dir.path()).unwrap();
        db.execute("INSERT INTO settings VALUES ('example', 'saved')", [])
            .unwrap();
        let mut migrations = MIGRATIONS.to_vec();
        migrations.push("DELETE FROM settings; INVALID SQL;");
        assert!(migrate(&mut db, dir.path(), &migrations).is_err());
        let backup = Connection::open(
            dir.path()
                .join(format!("before-v{}.sqlite3", migrations.len())),
        )
        .unwrap();
        for conn in [db, backup] {
            let value: String = conn
                .query_row(
                    "SELECT value FROM settings WHERE key='example'",
                    [],
                    |row| row.get(0),
                )
                .unwrap();
            assert_eq!(value, "saved");
            let version: usize = conn
                .pragma_query_value(None, "user_version", |row| row.get(0))
                .unwrap();
            assert_eq!(version, MIGRATIONS.len());
        }
    }
}

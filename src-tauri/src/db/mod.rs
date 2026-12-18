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
];

pub fn open(dir: &Path) -> Result<Connection, AppError> {
    fs::create_dir_all(dir)?;
    let mut db = Connection::open(dir.join("tunebox.sqlite3"))?;
    db.pragma_update(None, "foreign_keys", true)?;
    db.pragma_update(None, "journal_mode", "WAL")?;
    migrate(&mut db, dir, MIGRATIONS)?;
    Ok(db)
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

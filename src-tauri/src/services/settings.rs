use crate::error::AppError;
use rusqlite::{Connection, OptionalExtension};
use std::sync::{Arc, Mutex};

pub struct Settings(pub Arc<Mutex<Connection>>);

impl Settings {
    pub fn tray_enabled(&self) -> Result<bool, AppError> {
        Ok(self
            .0
            .lock()
            .map_err(|_| AppError::Unavailable)?
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM settings WHERE key='tray' AND value='1')",
                [],
                |r| r.get(0),
            )?)
    }

    pub fn get(&self, key: &str) -> Result<Option<String>, AppError> {
        let db = self.0.lock().map_err(|_| AppError::Unavailable)?;
        Ok(db
            .query_row("SELECT value FROM settings WHERE key=?", [key], |r| {
                r.get(0)
            })
            .optional()?)
    }

    pub fn set(&self, key: &str, value: Option<&str>) -> Result<(), AppError> {
        let db = self.0.lock().map_err(|_| AppError::Unavailable)?;
        if let Some(value) = value {
            db.execute(
                "INSERT OR REPLACE INTO settings(key,value) VALUES(?,?)",
                (key, value),
            )?;
        } else {
            db.execute("DELETE FROM settings WHERE key=?", [key])?;
        }
        Ok(())
    }
    pub fn startup_volume(&self) -> Result<u8, AppError> {
        let db = self.0.lock().map_err(|_| AppError::Unavailable)?;
        let value: String = db.query_row(
            "SELECT value FROM settings WHERE key = 'startup_volume'",
            [],
            |row| row.get(0),
        )?;
        value
            .parse::<u8>()
            .ok()
            .filter(|v| *v <= 100)
            .ok_or(AppError::InvalidVolume)
    }

    pub fn save_startup_volume(&self, volume: u8) -> Result<u8, AppError> {
        if volume > 100 {
            return Err(AppError::InvalidVolume);
        }
        let mut db = self.0.lock().map_err(|_| AppError::Unavailable)?;
        let tx = db.transaction()?;
        tx.execute(
            "UPDATE settings SET value = ?1 WHERE key = 'startup_volume'",
            [volume.to_string()],
        )?;
        // An explicit preference change takes priority over the next session restore.
        tx.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES ('next_volume',?1)",
            [volume.to_string()],
        )?;
        tx.commit()?;
        Ok(volume)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn valid_volume_survives_invalid_edit_and_restart() {
        let dir = tempfile::tempdir().unwrap();
        let load = || Settings(Arc::new(Mutex::new(crate::db::open(dir.path()).unwrap())));
        let settings = load();
        settings.save_startup_volume(73).unwrap();
        assert!(settings.save_startup_volume(101).is_err());
        drop(settings);
        assert_eq!(load().startup_volume().unwrap(), 73);
    }
}

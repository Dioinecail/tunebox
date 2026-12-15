mod dsp;
#[cfg(test)]
mod tests;

use super::library::Library;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

pub use dsp::Equalizer;

const LAYOUT: u32 = 1;
const LIVE_KEY: &str = "eq_live_v1";

#[derive(Debug, Default, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct EqCurve {
    pub preamp: f64,
    pub bands: [f64; 10],
}

impl EqCurve {
    fn validate(self) -> Result<Self, EqError> {
        if !(-24.0..=12.0).contains(&self.preamp)
            || self.bands.iter().any(|v| !(-12.0..=12.0).contains(v))
        {
            return Err(EqError::InvalidGain);
        }
        Ok(self)
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Type)]
pub struct EqState {
    pub enabled: bool,
    pub curve: EqCurve,
    pub profile_id: Option<u32>,
    pub dirty: bool,
    #[serde(skip)]
    #[specta(skip)]
    baseline: EqCurve,
}

#[derive(Serialize, Type)]
pub struct EqProfile {
    pub id: u32,
    pub name: String,
}

pub enum Edit {
    Enabled(bool),
    Curve(EqCurve),
    Save(Option<String>),
    Load(u32),
    Rename(u32, String),
    Delete(u32),
}

#[derive(Debug, Serialize, Type, PartialEq)]
pub enum EqError {
    InvalidName,
    DuplicateName,
    InvalidGain,
    MissingProfile,
    UnsupportedLayout,
    Storage,
    Unavailable,
}

impl From<rusqlite::Error> for EqError {
    fn from(err: rusqlite::Error) -> Self {
        tracing::error!(%err, "Equalizer storage failure");
        Self::Storage
    }
}

fn read_curve(db: &Connection, id: u32) -> Result<EqCurve, EqError> {
    let (version, preamp, bands): (u32, f64, String) = db
        .query_row(
            "SELECT layout_version, preamp, bands FROM eq_profiles WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .optional()?
        .ok_or(EqError::MissingProfile)?;
    if version != LAYOUT {
        return Err(EqError::UnsupportedLayout);
    }
    EqCurve {
        preamp,
        bands: serde_json::from_str(&bands).map_err(|_| EqError::InvalidGain)?,
    }
    .validate()
}

fn name_key(db: &Connection, name: &str, except: Option<u32>) -> Result<String, EqError> {
    if name.is_empty() || name.chars().count() > 64 || name.chars().any(char::is_control) {
        return Err(EqError::InvalidName);
    }
    let key = name.to_lowercase();
    if db.query_row(
        "SELECT EXISTS(SELECT 1 FROM eq_profiles WHERE name_key=? AND id IS NOT ?)",
        (&key, except),
        |r| r.get::<_, bool>(0),
    )? {
        return Err(EqError::DuplicateName);
    }
    Ok(key)
}

impl Library {
    pub fn eq_profiles(&self) -> Result<Vec<EqProfile>, EqError> {
        let db = self.write().map_err(|_| EqError::Storage)?;
        let mut stmt = db.prepare("SELECT id,name FROM eq_profiles ORDER BY name_key")?;
        Ok(stmt
            .query_map([], |r| {
                Ok(EqProfile {
                    id: r.get(0)?,
                    name: r.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }
}

impl EqState {
    pub fn restore(library: &Library) -> Result<Self, EqError> {
        let db = library.write().map_err(|_| EqError::Storage)?;
        let data: Option<String> = db
            .query_row("SELECT value FROM settings WHERE key=?", [LIVE_KEY], |r| {
                r.get(0)
            })
            .optional()?;
        let Some(data) = data else {
            return Ok(Self::default());
        };
        let mut live: Self = serde_json::from_str(&data).map_err(|_| EqError::Storage)?;
        live.curve.validate()?;
        if let Some(id) = live.profile_id {
            match read_curve(&db, id) {
                Ok(curve) => {
                    live.baseline = curve;
                    live.dirty = live.curve != curve;
                }
                Err(EqError::MissingProfile | EqError::UnsupportedLayout) => {
                    live.profile_id = None;
                    live.dirty = true;
                }
                Err(err) => return Err(err),
            }
        }
        Ok(live)
    }

    pub fn persist(&self, db: &Connection) -> Result<(), EqError> {
        let data = serde_json::to_string(self).map_err(|_| EqError::Storage)?;
        db.execute(
            "INSERT OR REPLACE INTO settings(key,value) VALUES (?,?)",
            (LIVE_KEY, data),
        )?;
        Ok(())
    }

    pub fn apply(&mut self, library: &Library, edit: Edit) -> Result<(), EqError> {
        match edit {
            Edit::Enabled(value) => {
                self.enabled = value;
                return Ok(());
            }
            Edit::Curve(curve) => {
                self.curve = curve.validate()?;
                self.dirty = self.curve != self.baseline;
                return Ok(());
            }
            _ => {}
        }
        // Change the selection and the saved profile atomically. A rejected
        // name or failed write must leave the audible curve untouched.
        let mut next = self.clone();
        let mut db = library.write().map_err(|_| EqError::Storage)?;
        let tx = db.transaction()?;
        match edit {
            Edit::Save(name) => {
                let bands =
                    serde_json::to_string(&self.curve.bands).map_err(|_| EqError::Storage)?;
                if let Some(name) = name {
                    let name = name.trim();
                    let key = name_key(&tx, name, None)?;
                    tx.execute("INSERT INTO eq_profiles(name,name_key,layout_version,preamp,bands) VALUES(?,?,?,?,?)",
                        (name,key,LAYOUT,self.curve.preamp,bands))?;
                    next.profile_id = Some(tx.last_insert_rowid() as u32);
                } else {
                    let id = self.profile_id.ok_or(EqError::MissingProfile)?;
                    if tx.execute(
                        "UPDATE eq_profiles SET preamp=?,bands=? WHERE id=? AND layout_version=?",
                        (self.curve.preamp, bands, id, LAYOUT),
                    )? == 0
                    {
                        return Err(EqError::MissingProfile);
                    }
                }
                next.baseline = self.curve;
                next.dirty = false;
            }
            Edit::Load(id) => {
                next.curve = read_curve(&tx, id)?;
                next.profile_id = Some(id);
                next.baseline = next.curve;
                next.dirty = false;
            }
            Edit::Rename(id, name) => {
                let name = name.trim();
                let key = name_key(&tx, name, Some(id))?;
                if tx.execute(
                    "UPDATE eq_profiles SET name=?,name_key=? WHERE id=?",
                    (name, key, id),
                )? == 0
                {
                    return Err(EqError::MissingProfile);
                }
            }
            Edit::Delete(id) => {
                if tx.execute("DELETE FROM eq_profiles WHERE id=?", [id])? == 0 {
                    return Err(EqError::MissingProfile);
                }
                if self.profile_id == Some(id) {
                    next.profile_id = None;
                    next.baseline = EqCurve::default();
                    next.dirty = true;
                }
            }
            _ => unreachable!(),
        }
        next.persist(&tx)?;
        tx.commit()?;
        *self = next;
        Ok(())
    }
}

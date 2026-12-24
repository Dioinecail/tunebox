mod dsp;
#[cfg(test)]
mod tests;

use super::library::Library;
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use specta::Type;

pub use dsp::Equalizer;

const LAYOUT: u32 = 3;
const LIVE_KEY: &str = "eq_live_v1";

fn default_frequencies() -> [u32; 10] {
    [31, 62, 125, 250, 500, 1000, 2000, 4000, 8000, 16000]
}

fn default_q() -> [f64; 10] {
    [0.5; 10]
}

// Profiles and live settings saved before adjustable Q used a fixed width.
fn legacy_q() -> [f64; 10] {
    [std::f64::consts::SQRT_2; 10]
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct PassFilter {
    pub enabled: bool,
    pub frequency: u32,
    pub q: f64,
}

fn highpass_default() -> PassFilter {
    PassFilter {
        enabled: false,
        frequency: 20,
        q: 0.5,
    }
}

fn lowpass_default() -> PassFilter {
    PassFilter {
        frequency: 20000,
        ..highpass_default()
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize, Type)]
pub struct EqCurve {
    pub preamp: f64,
    pub bands: [f64; 10],
    #[serde(default = "default_frequencies")]
    pub frequencies: [u32; 10],
    #[serde(default = "legacy_q")]
    pub q: [f64; 10],
    #[serde(default = "highpass_default")]
    pub highpass: PassFilter,
    #[serde(default = "lowpass_default")]
    pub lowpass: PassFilter,
}

impl Default for EqCurve {
    fn default() -> Self {
        Self {
            preamp: 0.,
            bands: [0.; 10],
            frequencies: default_frequencies(),
            q: default_q(),
            highpass: highpass_default(),
            lowpass: lowpass_default(),
        }
    }
}

impl EqCurve {
    fn validate(self) -> Result<Self, EqError> {
        let passes = [self.highpass, self.lowpass];
        if self
            .q
            .into_iter()
            .chain(passes.map(|p| p.q))
            .any(|q| !(0.1..=10.).contains(&q))
        {
            return Err(EqError::InvalidQ);
        }
        if self
            .frequencies
            .into_iter()
            .chain(passes.map(|p| p.frequency))
            .any(|hz| !(20..=20000).contains(&hz))
        {
            return Err(EqError::InvalidFrequency);
        }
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
    Curve(Box<EqCurve>),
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
    InvalidFrequency,
    InvalidQ,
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
    let (version, preamp, bands, passes): (u32, f64, String, Option<String>) = db
        .query_row(
            "SELECT layout_version, preamp, bands, pass_filters FROM eq_profiles WHERE id=?",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )
        .optional()?
        .ok_or(EqError::MissingProfile)?;
    let mut curve = EqCurve {
        preamp,
        q: legacy_q(),
        ..Default::default()
    };
    match version {
        1 => curve.bands = serde_json::from_str(&bands).map_err(|_| EqError::InvalidGain)?,
        2 => {
            let pairs: [(u32, f64); 10] =
                serde_json::from_str(&bands).map_err(|_| EqError::InvalidGain)?;
            curve.frequencies = pairs.map(|(hz, _)| hz);
            curve.bands = pairs.map(|(_, gain)| gain);
        }
        LAYOUT => {
            let entries: [(u32, f64, f64); 10] =
                serde_json::from_str(&bands).map_err(|_| EqError::UnsupportedLayout)?;
            curve.frequencies = entries.map(|entry| entry.0);
            curve.bands = entries.map(|entry| entry.1);
            curve.q = entries.map(|entry| entry.2);
        }
        _ => return Err(EqError::UnsupportedLayout),
    }
    if let Some(json) = passes {
        (curve.highpass, curve.lowpass) =
            serde_json::from_str(&json).map_err(|_| EqError::UnsupportedLayout)?;
    }
    curve.validate()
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
        // A previous installation may have persisted the untouched flat EQ.
        let old_flat = EqCurve {
            q: legacy_q(),
            ..Default::default()
        };
        if live.profile_id.is_none() && !live.dirty && live.curve == old_flat {
            live.curve = EqCurve::default();
        }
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
                let entries = std::array::from_fn::<_, 10, _>(|i| {
                    (
                        self.curve.frequencies[i],
                        self.curve.bands[i],
                        self.curve.q[i],
                    )
                });
                let bands = serde_json::to_string(&entries).map_err(|_| EqError::Storage)?;
                let passes = serde_json::to_string(&(self.curve.highpass, self.curve.lowpass))
                    .map_err(|_| EqError::Storage)?;
                if let Some(name) = name {
                    let name = name.trim();
                    let key = name_key(&tx, name, None)?;
                    tx.execute("INSERT INTO eq_profiles(name,name_key,layout_version,preamp,bands,pass_filters) VALUES(?,?,?,?,?,?)",
                        (name,key,LAYOUT,self.curve.preamp,bands,passes))?;
                    next.profile_id = Some(tx.last_insert_rowid() as u32);
                } else {
                    let id = self.profile_id.ok_or(EqError::MissingProfile)?;
                    if tx.execute(
                        "UPDATE eq_profiles SET preamp=?1,bands=?2,layout_version=?3,pass_filters=?4 WHERE id=?5 AND layout_version IN (1,2,?3)",
                        (self.curve.preamp, bands, LAYOUT, passes, id),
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

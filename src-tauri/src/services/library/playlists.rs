use super::{Library, Result, TrackRef};
use crate::error::AppError;
use rusqlite::{Connection, Transaction};
use serde::Serialize;
use specta::Type;
use std::path::Path;
mod m3u;
pub mod musicbee;

#[derive(Serialize, Type)]
pub struct Playlist {
    pub id: u32,
    pub name: String,
    pub count: u32,
    pub cover_id: Option<u32>,
    pub tag_ids: Vec<u32>,
}

#[derive(Serialize, Type)]
pub struct PlaylistEntry {
    pub id: u32,
    pub track_id: u32,
    pub title: String,
    pub artist: String,
    pub path: String,
    pub duration_ms: Option<u32>,
    pub unavailable: bool,
}

fn named(db: &Connection, name: &str, except: Option<u32>) -> Result<String> {
    let key = name.to_lowercase();
    if name.is_empty()
        || name.chars().count() > 100
        || name.chars().any(char::is_control)
        || db.query_row(
            "SELECT EXISTS(SELECT 1 FROM playlists WHERE name_key=? AND id IS NOT ?)",
            (&key, except),
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(AppError::PlaylistName);
    }
    Ok(key)
}

fn create(tx: &Transaction, name: &str) -> Result<u32> {
    let name = name.trim();
    let key = named(tx, name, None)?;
    tx.execute(
        "INSERT INTO playlists(name,name_key) VALUES(?,?)",
        (name, key),
    )?;
    Ok(tx.last_insert_rowid() as u32)
}

fn append(tx: &Transaction, id: u32, tracks: &[u32]) -> Result<()> {
    let start: usize = tx.query_row(
        "SELECT coalesce(max(position)+1,0) FROM playlist_tracks WHERE playlist_id=?",
        [id],
        |r| r.get(0),
    )?;
    let mut insert = tx.prepare(
        "INSERT INTO playlist_tracks(playlist_id,track_id,position)
        SELECT ?,coalesce(redirect,id),? FROM tracks WHERE id=?",
    )?;
    for (i, track) in tracks.iter().enumerate() {
        if insert.execute((id, start + i, track))? != 1 {
            return Err(AppError::StaleSelection);
        }
    }
    Ok(())
}

impl Library {
    pub fn playlists(&self) -> Result<Vec<Playlist>> {
        let db = self.read()?;
        let mut stmt = db.prepare(
            "SELECT p.id,p.name,count(e.id),
                (SELECT json_group_array(tag_id) FROM playlist_tags WHERE playlist_id=p.id),
                (SELECT track_id FROM playlist_tracks WHERE playlist_id=p.id ORDER BY position LIMIT 1)
             FROM playlists p LEFT JOIN playlist_tracks e
            ON e.playlist_id=p.id GROUP BY p.id ORDER BY p.name_key",
        )?;
        Ok(stmt
            .query_map([], |r| {
                Ok(Playlist {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    count: r.get(2)?,
                    cover_id: r.get(4)?,
                    tag_ids: serde_json::from_str(&r.get::<_, String>(3)?)
                        .map_err(|_| rusqlite::Error::InvalidQuery)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn playlist_entries(&self, id: u32) -> Result<Vec<PlaylistEntry>> {
        let db = self.read()?;
        let mut stmt=db.prepare("SELECT e.id,t.id,t.title,t.artist,t.path,t.duration_ms,t.missing OR NOT(t.in_library OR t.standalone)
            FROM playlist_tracks e JOIN tracks t ON t.id=e.track_id WHERE e.playlist_id=? ORDER BY e.position")?;
        let mut rows = stmt
            .query_map([id], |r| {
                Ok(PlaylistEntry {
                    id: r.get(0)?,
                    track_id: r.get(1)?,
                    title: r.get(2)?,
                    artist: r.get(3)?,
                    path: r.get(4)?,
                    duration_ms: r.get(5)?,
                    unavailable: r.get(6)?,
                })
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        drop(stmt);
        drop(db);
        // A drive may be offline without a complete scan marking songs missing.
        let mut available = std::collections::HashMap::new();
        for row in &mut rows {
            row.unavailable = row.unavailable
                || !*available
                    .entry(row.track_id)
                    .or_insert_with(|| Path::new(&row.path).is_file());
        }
        Ok(rows)
    }

    pub fn playlist_context(
        &self,
        id: u32,
        entry: Option<u32>,
    ) -> Result<(Vec<TrackRef>, Option<usize>)> {
        let db = self.read()?;
        let mut stmt = db.prepare(
            "SELECT id,track_id FROM playlist_tracks WHERE playlist_id=? ORDER BY position",
        )?;
        let mut items = Vec::new();
        let mut start = None;
        let mut rows = stmt.query([id])?;
        while let Some(row) = rows.next()? {
            if Some(row.get(0)?) == entry {
                start = Some(items.len());
            }
            items.push(TrackRef::Local(row.get(1)?));
        }
        if entry.is_some() && start.is_none() {
            return Err(AppError::StaleSelection);
        }
        Ok((items, start))
    }

    pub fn create_playlist(&self, name: &str, tracks: &[u32]) -> Result<u32> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        let id = create(&tx, name)?;
        append(&tx, id, tracks)?;
        tx.commit()?;
        Ok(id)
    }

    pub fn rename_playlist(&self, id: u32, name: &str) -> Result<()> {
        let db = self.write()?;
        let name = name.trim();
        let key = named(&db, name, Some(id))?;
        if db.execute(
            "UPDATE playlists SET name=?,name_key=? WHERE id=?",
            (name, key, id),
        )? != 1
        {
            return Err(AppError::StaleSelection);
        }
        Ok(())
    }

    pub fn delete_playlist(&self, id: u32) -> Result<()> {
        self.write()?
            .execute("DELETE FROM playlists WHERE id=?", [id])?;
        Ok(())
    }

    pub fn add_tracks_to_playlist(&self, id: u32, tracks: &[u32]) -> Result<()> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        append(&tx, id, tracks)?;
        tx.commit()?;
        Ok(())
    }

    pub fn remove_entries(&self, id: u32, entries: &[u32]) -> Result<()> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        for entry in entries {
            if tx
                .prepare_cached("DELETE FROM playlist_tracks WHERE playlist_id=? AND id=?")?
                .execute((id, entry))?
                != 1
            {
                return Err(AppError::StaleSelection);
            }
        }
        tx.commit()?;
        Ok(())
    }

    pub fn reorder_playlist(&self, id: u32, entries: &[u32]) -> Result<()> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        // Stage in negative positions. Only a full permutation of this playlist can commit.
        if tx.execute(
            "UPDATE playlist_tracks SET position=-position-1 WHERE playlist_id=?",
            [id],
        )? != entries.len()
        {
            return Err(AppError::StaleSelection);
        }
        {
            let mut place = tx.prepare(
                "UPDATE playlist_tracks SET position=? WHERE playlist_id=? AND id=? AND position<0",
            )?;
            for (index, entry) in entries.iter().enumerate() {
                if place.execute((index, id, entry))? != 1 {
                    return Err(AppError::StaleSelection);
                }
            }
        }
        tx.commit()?;
        Ok(())
    }
}

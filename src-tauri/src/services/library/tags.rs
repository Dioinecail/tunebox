use super::{Library, Result};
use crate::error::AppError;
use rusqlite::{Connection, Transaction};
use serde::{Deserialize, Serialize};
use specta::Type;

#[derive(Serialize, Type)]
pub struct Tag {
    pub id: u32,
    pub name: String,
    pub color: Option<String>,
    pub songs: u32,
    pub playlists: u32,
    pub assigned: u32,
}

#[derive(Deserialize, Type)]
pub struct TagInfo {
    pub name: String,
    pub color: Option<String>,
}

#[derive(Deserialize, Type)]
pub enum TagTarget {
    Tracks(Vec<u32>),
    Playlist(u32),
}

impl TagTarget {
    fn selection(&self) -> (&'static str, &'static str, String) {
        match self {
            Self::Tracks(ids) => ("track_tags", "track_id", serde_json::json!(ids).to_string()),
            Self::Playlist(id) => ("playlist_tags", "playlist_id", format!("[{id}]")),
        }
    }
}

#[derive(Deserialize, Type)]
pub struct TagChanges {
    pub add: Vec<u32>,
    pub remove: Vec<u32>,
    pub create: Vec<TagInfo>,
}

fn save(db: &Connection, id: Option<u32>, info: &TagInfo) -> Result<u32> {
    let name = info.name.trim();
    let key = name.to_lowercase();
    if name.is_empty()
        || name.chars().count() > 64
        || name.chars().any(char::is_control)
        || info.color.as_ref().is_some_and(|s| {
            s.len() != 7 || !s.starts_with('#') || !s[1..].bytes().all(|c| c.is_ascii_hexdigit())
        })
        || db.query_row(
            "SELECT EXISTS(SELECT 1 FROM tags WHERE name_key=? AND id IS NOT ?)",
            (&key, id),
            |r| r.get::<_, bool>(0),
        )?
    {
        return Err(AppError::InvalidTag);
    }
    if let Some(id) = id {
        if db.execute(
            "UPDATE tags SET name=?,name_key=?,color=? WHERE id=?",
            (name, key, &info.color, id),
        )? != 1
        {
            return Err(AppError::StaleSelection);
        }
        Ok(id)
    } else {
        db.execute(
            "INSERT INTO tags(name,name_key,color) VALUES(?,?,?)",
            (name, key, &info.color),
        )?;
        Ok(db.last_insert_rowid() as u32)
    }
}

fn delete(tx: &Transaction, id: u32) -> Result<()> {
    if tx.execute("DELETE FROM tags WHERE id=?", [id])? != 1 {
        return Err(AppError::StaleSelection);
    }
    Ok(())
}

impl Library {
    pub fn tags(&self, target: &TagTarget) -> Result<Vec<Tag>> {
        let (table, column, ids) = target.selection();
        let db = self.read()?;
        let mut stmt=db.prepare(&format!("SELECT id,name,color,
            (SELECT count(*) FROM track_tags WHERE tag_id=tags.id),
            (SELECT count(*) FROM playlist_tags WHERE tag_id=tags.id),
            (SELECT count(*) FROM {table} WHERE tag_id=tags.id AND {column} IN (SELECT value FROM json_each(?)))
            FROM tags ORDER BY name_key"))?;
        Ok(stmt
            .query_map([ids], |r| {
                Ok(Tag {
                    id: r.get(0)?,
                    name: r.get(1)?,
                    color: r.get(2)?,
                    songs: r.get(3)?,
                    playlists: r.get(4)?,
                    assigned: r.get(5)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?)
    }

    pub fn save_tag(&self, id: Option<u32>, info: &TagInfo) -> Result<u32> {
        let db = self.write()?;
        save(&db, id, info)
    }

    pub fn edit_tags(&self, target: &TagTarget, changes: TagChanges) -> Result<()> {
        let (table, column, ids) = target.selection();
        let mut db = self.write()?;
        let tx = db.transaction()?;
        let valid = match target {
            TagTarget::Tracks(_) => {
                "SELECT 1 FROM tracks WHERE id=selected.value AND redirect IS NULL"
            }
            TagTarget::Playlist(_) => "SELECT 1 FROM playlists WHERE id=selected.value",
        };
        if ids == "[]"
            || tx.query_row(
                &format!(
                    "SELECT EXISTS(SELECT 1 FROM json_each(?) selected WHERE NOT EXISTS({valid}))"
                ),
                [&ids],
                |r| r.get::<_, bool>(0),
            )?
        {
            return Err(AppError::StaleSelection);
        }
        let mut add = changes.add;
        for info in changes.create {
            add.push(save(&tx, None, &info)?);
        }
        for tag in changes.remove {
            tx.execute(
                &format!("DELETE FROM {table} WHERE tag_id=? AND {column} IN (SELECT value FROM json_each(?))"),
                (tag,&ids),
            )?;
        }
        for tag in add {
            tx.execute(
                &format!("INSERT OR IGNORE INTO {table}({column},tag_id) SELECT value,? FROM json_each(?)"),
                (tag,&ids),
            )?;
        }
        tx.commit()?;
        Ok(())
    }

    pub fn delete_tag(&self, id: u32) -> Result<()> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        delete(&tx, id)?;
        tx.commit()?;
        Ok(())
    }

    pub fn merge_tags(&self, source: u32, destination: u32) -> Result<()> {
        let mut db = self.write()?;
        let tx = db.transaction()?;
        if source == destination
            || !tx.query_row(
                "SELECT EXISTS(SELECT 1 FROM tags WHERE id=?)",
                [destination],
                |r| r.get::<_, bool>(0),
            )?
        {
            return Err(AppError::StaleSelection);
        }
        for (table, column) in [("track_tags", "track_id"), ("playlist_tags", "playlist_id")] {
            tx.execute(
                &format!("INSERT OR IGNORE INTO {table}({column},tag_id) SELECT {column},? FROM {table} WHERE tag_id=?"),
                (destination,source),
            )?;
        }
        delete(&tx, source)?;
        tx.commit()?;
        Ok(())
    }
}

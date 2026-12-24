use super::{Library, Result, metadata};
use crate::error::AppError;
use rusqlite::Transaction;
use std::{fs, path::Path};

// Preserve the old ID and date_added. A copy indexed before the match was
// known may already have playlist or queue references; resolve those too.
fn merge(tx: &Transaction, old: u32, new: u32) -> Result<()> {
    if old == new {
        return Ok(());
    }
    tx.execute("INSERT OR IGNORE INTO track_tags(track_id,tag_id) SELECT ?,tag_id FROM track_tags WHERE track_id=?",(old,new))?;
    tx.execute("DELETE FROM track_tags WHERE track_id=?", [new])?;
    tx.execute(
        "UPDATE playlist_tracks SET track_id=? WHERE track_id=?",
        (old, new),
    )?;
    tx.execute("UPDATE plays SET track_id=? WHERE track_id=?", (old, new))?;
    tx.execute(
        "UPDATE OR IGNORE lyrics SET track_id=? WHERE track_id=?",
        (old, new),
    )?;
    tx.execute("UPDATE tracks SET redirect=? WHERE redirect=?", (old, new))?;
    let key: String = tx.query_row(
        "SELECT path_key FROM tracks WHERE id=? AND redirect IS NULL",
        [new],
        |r| r.get(0),
    )?;
    tx.execute("UPDATE tracks SET path_key=':redirect:'||id,redirect=?,missing=1,standalone=0,pending_move=0 WHERE id=?",(old,new))?;
    tx.execute("UPDATE tracks SET path_key=?1,missing=0,pending_move=0,
        (path,title,artist,album,album_artist,genre,year,track_no,disc_no,duration_ms,size,mtime,content_hash,tag_error)
        =(SELECT path,title,artist,album,album_artist,genre,year,track_no,disc_no,duration_ms,size,mtime,content_hash,tag_error FROM tracks WHERE id=?2)
        WHERE id=?3",(key,new,old))?;
    Ok(())
}

impl Library {
    pub(super) fn reconcile_moves(&self, absent_roots: &[String]) -> Result<u32> {
        // Count both sides before changing any rows. A second copy (including
        // one that predates this scan) or an unverified peer blocks auto-link.
        let candidates = {
            let db = self.read()?;
            let mut stmt=db.prepare("SELECT o.id,n.id,o.path,n.path,n.size,n.mtime FROM tracks o
                CROSS JOIN tracks n ON n.size=o.size AND n.duration_ms=o.duration_ms AND n.content_hash=o.content_hash
                WHERE o.redirect IS NULL AND n.redirect IS NULL AND o.id<>n.id
                AND (o.missing=1 OR o.in_library=0 OR EXISTS(
                    SELECT 1 FROM json_each(?1) WHERE instr(o.path_key,value)=1))
                AND n.in_library=1 AND n.missing=0 AND n.pending_move=1
                AND NOT EXISTS (SELECT 1 FROM tracks x WHERE x.redirect IS NULL AND x.size=o.size
                  AND x.duration_ms=o.duration_ms AND (x.content_hash=o.content_hash OR x.content_hash IS NULL)
                  AND x.id NOT IN (o.id,n.id))")?;
            stmt.query_map([serde_json::json!(absent_roots).to_string()], |r| {
                Ok((
                    r.get::<_, u32>(0)?,
                    r.get::<_, u32>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    (r.get::<_, u64>(4)?, r.get::<_, i64>(5)?),
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?
        };
        let verified: Vec<_> = candidates
            .into_iter()
            .filter(|(_, _, old, new, stamp)| {
                let mut parent = Path::new(old).parent();
                while parent.is_some_and(|p| matches!(p.try_exists(), Ok(false))) {
                    parent = parent.and_then(Path::parent);
                }
                parent.is_some_and(Path::is_dir)
                    && matches!(Path::new(old).try_exists(), Ok(false))
                    && fs::metadata(new).and_then(|m| metadata::stamp(&m)).ok() == Some(*stamp)
            })
            .collect();
        let mut db = self.write()?;
        let tx = db.transaction()?;
        for (old, new, ..) in &verified {
            merge(&tx, *old, *new)?;
        }
        tx.execute("UPDATE tracks SET pending_move=0 WHERE pending_move=1", [])?;
        tx.commit()?;
        Ok(verified.len() as u32)
    }

    pub fn relink(&self, id: u32, path: &Path) -> Result<()> {
        if !metadata::supported(path) || !path.is_file() {
            return Err(AppError::InvalidFile);
        }
        let file = metadata::File::inspect(path)?;
        let mut hasher = blake3::Hasher::new();
        hasher.update_reader(fs::File::open(path)?)?;
        let tags = file.read();
        let _idle = self.idle()?;
        let (old,available):(String,bool)=self.read()?.query_row(
            "SELECT path,missing=0 AND (in_library OR standalone) FROM tracks WHERE id=? AND redirect IS NULL",[id],|r|Ok((r.get(0)?,r.get(1)?)))?;
        if available && Path::new(&old).is_file() {
            return Err(AppError::StaleSelection);
        }
        if metadata::stamp(&fs::metadata(path)?)? != tags.file.stamp {
            return Err(AppError::StaleSelection);
        }
        let mut db = self.write()?;
        let tx = db.transaction()?;
        tags.save(&tx)?;
        let new = tx.query_row(
            "SELECT id FROM tracks WHERE path_key=?",
            [&tags.file.key],
            |r| r.get(0),
        )?;
        merge(&tx, id, new)?;
        tx.execute(
            "UPDATE tracks SET content_hash=?,standalone=NOT in_library,pending_move=0 WHERE id=?",
            (hasher.finalize().as_bytes(), id),
        )?;
        tx.commit()?;
        Ok(())
    }
}

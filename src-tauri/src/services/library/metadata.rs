use super::{Result, key};
use crate::error::AppError;
use lofty::{config::ParseOptions, prelude::*, probe::Probe};
use rusqlite::{Transaction, params};
use std::{fs, path::Path, time::UNIX_EPOCH};

pub fn supported(path: &Path) -> bool {
    path.extension().and_then(|s| s.to_str()).is_some_and(|s| {
        matches!(
            s.to_ascii_lowercase().as_str(),
            "mp3" | "flac" | "ogg" | "oga" | "wav" | "m4a" | "aac" | "alac"
        )
    })
}

pub fn stamp(meta: &fs::Metadata) -> std::io::Result<(u64, i64)> {
    let time = meta.modified()?.duration_since(UNIX_EPOCH).map_or_else(
        |e| -(e.duration().as_nanos() as i128),
        |d| d.as_nanos() as i128,
    );
    Ok((
        meta.len(),
        time.clamp(i64::MIN as i128, i64::MAX as i128) as i64,
    ))
}

pub struct File {
    pub path: String,
    pub key: String,
    pub stamp: (u64, i64),
}

impl File {
    pub fn inspect(path: &Path) -> Result<Self> {
        let name = path.to_str().ok_or(AppError::InvalidFolder)?;
        Ok(Self {
            path: name.into(),
            key: key(name),
            stamp: stamp(&fs::metadata(path)?)?,
        })
    }

    pub fn read(self) -> Tags {
        let result = Probe::open(&self.path).and_then(|probe| {
            probe
                .options(ParseOptions::new().read_cover_art(false))
                .read()
        });
        let audio = result.as_ref().ok();
        let tag = audio.and_then(|f| f.primary_tag().or_else(|| f.first_tag()));
        let text = |v: Option<std::borrow::Cow<'_, str>>| {
            v.map(|v| v.trim().to_owned()).filter(|v| !v.is_empty())
        };
        Tags {
            title: text(tag.and_then(|t| t.title())).unwrap_or_else(|| {
                Path::new(&self.path)
                    .file_stem()
                    .unwrap_or_default()
                    .to_string_lossy()
                    .into_owned()
            }),
            artist: text(tag.and_then(|t| t.artist())).unwrap_or_else(|| "Unknown Artist".into()),
            album: text(tag.and_then(|t| t.album())),
            album_artist: tag
                .and_then(|t| t.get_string(ItemKey::AlbumArtist))
                .map(str::to_owned),
            genre: text(tag.and_then(|t| t.genre())),
            year: tag.and_then(|t| t.date()).map(|d| d.year),
            track: tag.and_then(|t| t.track()),
            disc: tag.and_then(|t| t.disk()),
            duration: audio.and_then(|f| u32::try_from(f.properties().duration().as_millis()).ok()),
            error: result.err().map(|e| e.to_string()),
            file: self,
        }
    }
}

pub struct Tags {
    pub file: File,
    title: String,
    artist: String,
    album: Option<String>,
    album_artist: Option<String>,
    genre: Option<String>,
    year: Option<u16>,
    track: Option<u32>,
    disc: Option<u32>,
    duration: Option<u32>,
    pub error: Option<String>,
}

impl Tags {
    pub fn save(&self, tx: &Transaction) -> Result<()> {
        tx.prepare_cached(
            "INSERT INTO tracks(path,path_key,title,artist,album,album_artist,
            genre,year,track_no,disc_no,duration_ms,size,mtime,tag_error,pending_move)
            VALUES (?,?,?,?,?,?,?,?,?,?,?,?,?,?,1)
            ON CONFLICT(path_key) DO UPDATE SET path=excluded.path,title=excluded.title,
            artist=excluded.artist,album=excluded.album,album_artist=excluded.album_artist,
            genre=excluded.genre,year=excluded.year,track_no=excluded.track_no,
            disc_no=excluded.disc_no,duration_ms=excluded.duration_ms,size=excluded.size,
            mtime=excluded.mtime,tag_error=excluded.tag_error,missing=0,content_hash=NULL",
        )?
        .execute(params![
            self.file.path,
            self.file.key,
            self.title,
            self.artist,
            self.album,
            self.album_artist,
            self.genre,
            self.year,
            self.track,
            self.disc,
            self.duration,
            self.file.stamp.0,
            self.file.stamp.1,
            self.error
        ])?;
        Ok(())
    }
}

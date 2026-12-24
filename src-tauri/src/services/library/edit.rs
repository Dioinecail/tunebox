//! Changes written into the audio files themselves: tags, covers and lyrics.
use super::{Library, Result, metadata};
use crate::{error::AppError, services::online::catalog::Local};
use lofty::{
    config::{ParseOptions, WriteOptions},
    file::{FileType, TaggedFile},
    picture::{MimeType, Picture, PictureType},
    prelude::*,
    probe::Probe,
    tag::{ItemValue, Tag, TagItem, TagType, items::Timestamp},
};
use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};
use specta::Type;
use std::{
    fs,
    io::{self, BufReader, ErrorKind, Read, Seek},
    path::{Path, PathBuf},
};

/// New values for one song. A missing field stays as it is, and an empty text
/// or a zero removes it from the file.
#[derive(Clone, Debug, Default, Deserialize, Type)]
pub struct SongEdit {
    pub id: u32,
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub album_artist: Option<String>,
    pub genre: Option<String>,
    pub year: Option<u32>,
    pub track_no: Option<u32>,
    pub disc_no: Option<u32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Type)]
pub enum EditProblem {
    Missing,
    ReadOnly,
    InUse,
    DiskFull,
    Unsupported,
    Failed,
}

#[derive(Debug, Serialize, Type)]
pub struct EditFailure {
    pub id: u32,
    pub title: String,
    pub problem: EditProblem,
}

#[derive(Debug, Default, Serialize, Type)]
pub struct EditReport {
    pub saved: u32,
    pub failed: Vec<EditFailure>,
}

#[derive(Clone, Copy)]
pub enum Cover<'a> {
    Keep,
    Remove,
    /// JPEG data.
    Set(&'a [u8]),
}

type Change<T> = std::result::Result<T, EditProblem>;

fn problem(error: io::Error) -> EditProblem {
    match error.kind() {
        ErrorKind::NotFound => EditProblem::Missing,
        ErrorKind::PermissionDenied => EditProblem::ReadOnly,
        ErrorKind::StorageFull | ErrorKind::QuotaExceeded => EditProblem::DiskFull,
        // Sharing and lock violations.
        _ if matches!(error.raw_os_error(), Some(32 | 33)) => EditProblem::InUse,
        _ => EditProblem::Failed,
    }
}

/// A copy beside the song. The library ignores its extension.
struct Copy(PathBuf);

impl Drop for Copy {
    fn drop(&mut self) {
        // Gone already once it has replaced the song.
        let _ = fs::remove_file(&self.0);
    }
}

fn parse(file: &mut fs::File, kind: FileType) -> Change<TaggedFile> {
    file.rewind().map_err(problem)?;
    Probe::with_file_type(BufReader::new(file), kind)
        .options(ParseOptions::new())
        .read()
        .map_err(|error| {
            tracing::warn!(%error, "Could not read tags for editing");
            EditProblem::Unsupported
        })
}

fn file_type(file: &mut fs::File, path: &Path) -> Change<FileType> {
    file.rewind().map_err(problem)?;
    let guess = Probe::new(BufReader::new(&mut *file))
        .guess_file_type()
        .map_err(problem)?
        .file_type();
    guess
        .or_else(|| FileType::from_path(path))
        .ok_or(EditProblem::Unsupported)
}

/// Change a song's tags in a copy, check that copy, then swap it in. A crash,
/// a full disk or another program can't leave half a file behind, and a song
/// that is playing goes on from the old one.
fn rewrite(path: &Path, change: impl Fn(&mut Tag, bool)) -> Change<()> {
    let before = fs::metadata(path).map_err(problem)?;
    if !before.is_file() {
        return Err(EditProblem::Missing);
    }
    if before.permissions().readonly() {
        return Err(EditProblem::ReadOnly);
    }
    let mut source = fs::File::open(path).map_err(problem)?;
    let mut head = [0; 4];
    // Older players only read version 2.3, so a file keeps the one it has.
    let older = source.read_exact(&mut head).is_ok() && head == *b"ID3\x03";
    let kind = file_type(&mut source, path)?;
    let copy = Copy(path.with_file_name(format!(".soulgem-{:016x}.tmp", fastrand::u64(..))));
    let mut target = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(&copy.0)
        .map_err(problem)?;
    source.rewind().map_err(problem)?;
    io::copy(&mut source, &mut target).map_err(problem)?;

    let mut audio = parse(&mut target, kind)?;
    let length = audio.properties().duration();
    let primary = audio.primary_tag_type();
    if !audio.tag_support(primary).is_writable() {
        return Err(EditProblem::Unsupported);
    }
    if audio.tag(primary).is_none() {
        // Carry over what an older kind of tag said, or this one would hide it.
        let mut tag = audio
            .first_tag()
            .cloned()
            .unwrap_or_else(|| Tag::new(primary));
        tag.re_map(primary);
        audio.insert_tag(tag);
    }
    let kinds: Vec<TagType> = audio.tags().iter().map(Tag::tag_type).collect();
    for kind in kinds {
        if let Some(tag) = audio.tag_mut(kind) {
            keep_links(tag);
            change(tag, kind == primary);
        }
    }
    target.rewind().map_err(problem)?;
    let failed = |error: &dyn std::fmt::Display| {
        tracing::warn!(%error, "Could not write tags");
        EditProblem::Failed
    };
    audio
        .save_to(&mut target, WriteOptions::default().use_id3v23(older))
        .map_err(|e| failed(&e))?;
    let written = parse(&mut target, kind)?;
    if written.properties().duration().abs_diff(length).as_millis() > 100 {
        return Err(failed(&"The copy came out with a different length"));
    }
    #[cfg(windows)]
    if let Ok(created) = before.created() {
        use std::os::windows::fs::FileTimesExt;
        let _ = target.set_times(fs::FileTimes::new().set_created(created));
    }
    target.sync_all().map_err(problem)?;
    drop((source, target));
    let now = fs::metadata(path).map_err(problem)?;
    if metadata::stamp(&now).ok() != metadata::stamp(&before).ok() {
        return Err(EditProblem::InUse);
    }
    fs::rename(&copy.0, path).map_err(|error| match error.kind() {
        ErrorKind::PermissionDenied => EditProblem::InUse,
        _ => problem(error),
    })
}

// The tag library drops web addresses from ID3 unless they arrive as text.
fn keep_links(tag: &mut Tag) {
    if tag.tag_type() != TagType::Id3v2 {
        return;
    }
    let links: Vec<_> = tag
        .items()
        .filter_map(|item| Some((item.key(), item.value().locator()?.to_owned())))
        .collect();
    tag.retain(|item| item.value().locator().is_none());
    for (key, link) in links {
        tag.push_unchecked(TagItem::new(key, ItemValue::Text(link)));
    }
}

fn put(tag: &mut Tag, key: ItemKey, value: &Option<String>) {
    if let Some(value) = value {
        tag.remove_key(key);
        if !value.trim().is_empty() {
            tag.insert_text(key, value.trim().into());
        }
    }
}

fn apply(tag: &mut Tag, edit: &SongEdit) {
    put(tag, ItemKey::TrackTitle, &edit.title);
    put(tag, ItemKey::TrackArtist, &edit.artist);
    put(tag, ItemKey::AlbumTitle, &edit.album);
    put(tag, ItemKey::AlbumArtist, &edit.album_artist);
    put(tag, ItemKey::Genre, &edit.genre);
    match edit.year {
        Some(0) => tag.remove_date(),
        // Keep the month and day of a date that is already in this year.
        Some(year) if tag.date().is_none_or(|d| u32::from(d.year) != year) => {
            tag.set_date(Timestamp {
                year: year.min(9999) as u16,
                ..Default::default()
            });
        }
        _ => {}
    }
    match edit.track_no {
        Some(0) => tag.remove_track(),
        Some(n) => tag.set_track(n),
        None => {}
    }
    match edit.disc_no {
        Some(0) => tag.remove_disk(),
        Some(n) => tag.set_disk(n),
        None => {}
    }
}

fn dress(tag: &mut Tag, cover: Cover, primary: bool) {
    if matches!(cover, Cover::Keep) {
        return;
    }
    // Some programs and all MP4 files don't say what a picture shows.
    tag.remove_picture_type(PictureType::CoverFront);
    tag.remove_picture_type(PictureType::Other);
    if let Cover::Set(bytes) = cover
        && primary
    {
        tag.push_picture(
            Picture::unchecked(bytes.to_vec())
                .pic_type(PictureType::CoverFront)
                .mime_type(MimeType::Jpeg)
                .build(),
        );
    }
}

/// Lyrics stored in the song, with or without timestamps.
pub fn embedded_lyrics(path: &Path) -> Option<String> {
    let audio = Probe::open(path)
        .ok()?
        .options(
            ParseOptions::new()
                .read_properties(false)
                .read_cover_art(false),
        )
        .read()
        .ok()?;
    audio
        .tags()
        .iter()
        .flat_map(|tag| [ItemKey::Lyrics, ItemKey::UnsyncLyrics].map(|key| tag.get_string(key)))
        .flatten()
        .find(|text| !text.trim().is_empty())
        .map(str::to_owned)
}

impl Library {
    fn song_file(&self, id: u32) -> Result<Option<(u32, String, PathBuf)>> {
        Ok(self
            .read()?
            .query_row(
                "SELECT id,title,path FROM playable_tracks
                 WHERE id=coalesce((SELECT redirect FROM tracks WHERE id=?1),?1)",
                [id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get::<_, String>(2)?.into())),
            )
            .optional()?)
    }

    /// Write tags and a cover to songs, one by one. A song that can't be
    /// changed is reported and the rest go on.
    pub fn edit_songs(
        &self,
        edits: &[SongEdit],
        cover: Cover,
        notify: impl Fn(u32),
    ) -> Result<EditReport> {
        let mut report = EditReport::default();
        for (done, edit) in edits.iter().enumerate() {
            notify(done as u32);
            let Some((id, title, path)) = self.song_file(edit.id)? else {
                report.failed.push(EditFailure {
                    id: edit.id,
                    title: "Unavailable song".into(),
                    problem: EditProblem::Missing,
                });
                continue;
            };
            let result = rewrite(&path, |tag, primary| {
                apply(tag, edit);
                dress(tag, cover, primary);
            });
            match result {
                Ok(()) => {
                    self.reread(id, &path)?;
                    report.saved += 1;
                }
                Err(problem) => {
                    tracing::warn!(id, ?problem, "Song not changed");
                    report.failed.push(EditFailure { id, title, problem });
                }
            }
        }
        Ok(report)
    }

    /// Put lyrics into the song itself, where other players find them too.
    pub fn embed_lyrics(&self, id: u32, text: &str) -> Result<Option<EditProblem>> {
        let (id, _, path) = self.song_file(id)?.ok_or(AppError::StaleSelection)?;
        let result = rewrite(&path, |tag, primary| {
            tag.remove_key(ItemKey::Lyrics);
            tag.remove_key(ItemKey::UnsyncLyrics);
            if primary && !text.trim().is_empty() {
                // ID3 has no plain "lyrics" field, only the unsynchronized one.
                let key = if tag.tag_type() == TagType::Id3v2 {
                    ItemKey::UnsyncLyrics
                } else {
                    ItemKey::Lyrics
                };
                tag.insert_text(key, text.trim().into());
            }
        });
        match result {
            Ok(()) => {
                self.reread(id, &path)?;
                Ok(None)
            }
            Err(problem) => Ok(Some(problem)),
        }
    }

    // The folder watcher would notice too, but only after a while.
    fn reread(&self, id: u32, path: &Path) -> Result<()> {
        let tags = metadata::File::inspect(path)?.read();
        let mut db = self.write()?;
        let tx = db.transaction()?;
        tags.save(&tx)?;
        // Lyrics found under the old name may belong to another song.
        tx.execute("DELETE FROM lyrics WHERE track_id=? AND chosen=0", [id])?;
        tx.commit()?;
        Ok(())
    }

    /// What tells a song apart from others on its album.
    pub fn local(&self, id: u32) -> Result<Local> {
        let detail = self.detail(id)?.ok_or(AppError::StaleSelection)?;
        Ok(Local {
            title: detail.track.title,
            track_no: detail.track_no,
            disc_no: detail.disc_no,
            duration_ms: detail.track.duration_ms,
        })
    }

    pub fn details(&self, ids: &[u32]) -> Result<Vec<super::TrackDetail>> {
        let mut found = Vec::with_capacity(ids.len());
        for id in ids {
            found.extend(self.detail(*id)?);
        }
        Ok(found)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::library::tests::{open, wav};
    use std::io::Write;

    fn jpeg(side: u32) -> Vec<u8> {
        let mut bytes = Vec::new();
        let image = image::RgbImage::from_pixel(side, side, image::Rgb([200, 40, 90]));
        image::codecs::jpeg::JpegEncoder::new(&mut bytes)
            .encode_image(&image)
            .unwrap();
        bytes
    }

    fn library(dir: &Path) -> (Library, u32, PathBuf) {
        let root = dir.join("Music");
        fs::create_dir(&root).unwrap();
        let file = root.join("Übung – 夜.wav");
        fs::write(&file, wav()).unwrap();
        let lib = open(dir);
        lib.add(&root).unwrap();
        lib.scan(|_| {}).unwrap();
        let id = lib
            .tracks(&crate::services::library::Browse::default(), 0, 1)
            .unwrap()[0]
            .id;
        (lib, id, file)
    }

    #[test]
    fn edits_reach_the_file_and_the_library_while_the_song_is_open() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, id, file) = library(dir.path());
        let mut playing = fs::File::open(&file).unwrap();
        let created = fs::metadata(&file).unwrap().created().unwrap();
        let edit = SongEdit {
            id,
            title: Some("  Nachtlied  ".into()),
            artist: Some("夜の合唱".into()),
            album: Some("Übungen".into()),
            album_artist: Some("Various".into()),
            genre: Some("Choral".into()),
            year: Some(1987),
            track_no: Some(4),
            disc_no: Some(2),
        };
        let report = lib
            .edit_songs(&[edit], Cover::Set(&jpeg(32)), |_| {})
            .unwrap();
        assert_eq!((report.saved, report.failed.len()), (1, 0));
        // The player keeps reading the version it opened.
        let mut old = Vec::new();
        playing.read_to_end(&mut old).unwrap();
        assert_eq!(old, wav());
        let detail = lib.detail(id).unwrap().unwrap();
        assert_eq!(detail.track.title, "Nachtlied");
        assert_eq!(detail.track.artist, "夜の合唱");
        assert_eq!(detail.album_artist.as_deref(), Some("Various"));
        assert_eq!(
            (detail.year, detail.track_no, detail.disc_no),
            (Some(1987), Some(4), Some(2))
        );
        assert_eq!(fs::metadata(&file).unwrap().created().unwrap(), created);
        let audio = Probe::open(&file).unwrap().read().unwrap();
        assert_eq!(audio.primary_tag().unwrap().picture_count(), 1);
        assert_eq!(audio.properties().duration().as_millis(), 100);
        // Nothing is left behind, and a rescan agrees that all is known.
        assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
        lib.scan(|_| {}).unwrap();
        assert_eq!(lib.progress().unwrap().updated, 0);

        // Empty values clear, untouched ones stay.
        let edit = SongEdit {
            id,
            album: Some(String::new()),
            year: Some(0),
            ..Default::default()
        };
        let report = lib.edit_songs(&[edit], Cover::Remove, |_| {}).unwrap();
        assert_eq!(report.saved, 1, "{report:?}");
        let detail = lib.detail(id).unwrap().unwrap();
        assert_eq!((detail.track.album, detail.year), (None, None));
        assert_eq!(detail.track.title, "Nachtlied");
        let audio = Probe::open(&file).unwrap().read().unwrap();
        assert_eq!(audio.primary_tag().unwrap().picture_count(), 0);
    }

    #[test]
    fn a_song_that_cannot_change_is_named_and_left_alone() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, id, file) = library(dir.path());
        let edit = SongEdit {
            id,
            title: Some("New".into()),
            ..Default::default()
        };
        let attempt = || {
            let report = lib
                .edit_songs(std::slice::from_ref(&edit), Cover::Keep, |_| {})
                .unwrap();
            assert_eq!(report.saved, 0);
            assert_eq!(fs::read_dir(file.parent().unwrap()).unwrap().count(), 1);
            report.failed[0].problem
        };
        let set_readonly = |on| {
            let mut permissions = fs::metadata(&file).unwrap().permissions();
            permissions.set_readonly(on);
            fs::set_permissions(&file, permissions).unwrap();
        };
        set_readonly(true);
        assert_eq!(attempt(), EditProblem::ReadOnly);
        set_readonly(false);
        assert_eq!(fs::read(&file).unwrap(), wav());
        #[cfg(windows)]
        {
            use std::os::windows::fs::OpenOptionsExt;
            // Another program that only shares reading.
            let held = fs::OpenOptions::new()
                .read(true)
                .share_mode(1)
                .open(&file)
                .unwrap();
            assert_eq!(attempt(), EditProblem::InUse);
            drop(held);
        }
        fs::File::create(&file)
            .unwrap()
            .write_all(b"not audio at all")
            .unwrap();
        assert_eq!(attempt(), EditProblem::Unsupported);
    }

    #[test]
    fn lyrics_live_in_the_song() {
        let dir = tempfile::tempdir().unwrap();
        let (lib, id, file) = library(dir.path());
        assert_eq!(embedded_lyrics(&file), None);
        let text = "[00:01.00]Erste Zeile\n[00:02.50]二行目";
        assert_eq!(lib.embed_lyrics(id, text).unwrap(), None);
        assert_eq!(embedded_lyrics(&file).as_deref(), Some(text));
        assert_eq!(lib.embed_lyrics(id, "").unwrap(), None);
        assert_eq!(embedded_lyrics(&file), None);
    }

    /// Run with `SOULGEM_EDIT_TEST` naming a folder of throwaway songs, then
    /// compare them with another tag reader.
    #[test]
    #[ignore]
    fn edit_real_formats() {
        let folder = std::env::var("SOULGEM_EDIT_TEST").unwrap();
        for item in fs::read_dir(folder).unwrap().flatten() {
            let path = item.path();
            if !metadata::supported(&path) {
                continue;
            }
            let edit = SongEdit {
                title: Some("New – 夜".into()),
                year: Some(1999),
                track_no: Some(7),
                ..Default::default()
            };
            let cover = jpeg(64);
            let result = rewrite(&path, |tag, primary| {
                apply(tag, &edit);
                dress(tag, Cover::Set(&cover), primary);
            });
            println!("{} {result:?}", path.display());
        }
    }
}

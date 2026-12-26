mod folder;

use super::{Library, metadata};
use image::{
    DynamicImage, ImageDecoder, ImageReader, Limits, codecs::jpeg::JpegEncoder,
    imageops::FilterType, metadata::Orientation,
};
use lofty::{config::ParseOptions, picture::PictureType, prelude::*, probe::Probe};
use rusqlite::OptionalExtension;
use serde::Serialize;
use specta::Type;
use std::{
    collections::HashSet,
    fs,
    io::{Cursor, Read},
    path::{Path, PathBuf},
    sync::{
        Arc, RwLock,
        mpsc::{self, SyncSender},
    },
};
use tokio::sync::oneshot;

const MAX_BYTES: u64 = 16 * 1024 * 1024;
const SIZES: [u32; 2] = [64, 300];
const MAX_SIDE: u32 = 1600;
const MAX_EMBEDDED: usize = 4 * 1024 * 1024;

struct Cache {
    library: Arc<Library>,
    dir: PathBuf,
    folders: folder::Folders,
    // Cleanup must not unlink a file between publication and its DB update.
    gate: RwLock<()>,
}

enum Job {
    Cover(u32, oneshot::Sender<Option<String>>),
    Album(String, bool, oneshot::Sender<Option<String>>),
    /// The whole picture for one song, for when it fills the window.
    Full(u32, oneshot::Sender<Option<String>>),
    Clean,
}

/// A picture ready to go into song files, and to show before it does.
#[derive(Clone, Debug, Serialize, Type)]
pub struct CoverPreview {
    pub hash: String,
    pub path: String,
    pub width: u32,
    pub height: u32,
    pub size: u32,
}

pub struct Artwork {
    dir: PathBuf,
    visible: SyncSender<Job>,
    playing: SyncSender<Job>,
    albums: SyncSender<Job>,
}

impl Artwork {
    pub fn start(library: Arc<Library>, dir: PathBuf) -> std::io::Result<Self> {
        forget_previews(&dir);
        let cache = Arc::new(Cache {
            library,
            dir: dir.clone(),
            folders: Default::default(),
            gate: RwLock::new(()),
        });
        // Reserve one worker for playback. A fast scroll can't queue work ahead of it.
        let worker = |name: &str, large: bool| -> std::io::Result<SyncSender<Job>> {
            let (tx, rx) = mpsc::sync_channel(32);
            let cache = cache.clone();
            std::thread::Builder::new()
                .name(name.into())
                .spawn(move || {
                    while let Ok(job) = rx.recv() {
                        match job {
                            Job::Album(name, full, reply) => {
                                let path = cache.album(&name, full).unwrap_or_else(|error| {
                                    tracing::warn!(%error,"Album artwork unavailable");
                                    None
                                });
                                let _ = reply.send(path);
                            }
                            Job::Cover(id, reply) => {
                                let path = cache.cover(id, large).unwrap_or_else(|error| {
                                    tracing::warn!(%error,id,"Artwork unavailable");
                                    None
                                });
                                let _ = reply.send(path);
                            }
                            Job::Full(id, reply) => {
                                let path = cache.load(id, true, true).unwrap_or_else(|error| {
                                    tracing::warn!(%error,id,"Artwork unavailable");
                                    None
                                });
                                let _ = reply.send(path);
                            }
                            Job::Clean => {
                                if let Err(error) = cache.clean() {
                                    tracing::warn!(%error,"Artwork cleanup failed");
                                }
                            }
                        }
                    }
                })?;
            Ok(tx)
        };
        let result = Self {
            dir,
            visible: worker("cover-list", false)?,
            playing: worker("cover-player", true)?,
            albums: worker("cover-album", true)?,
        };
        result.clean();
        Ok(result)
    }

    /// Turn a picture into the JPEG that would be written to the songs.
    pub fn prepare(&self, bytes: &[u8]) -> Option<CoverPreview> {
        prepare(&self.dir, bytes)
    }

    pub fn prepared(&self, hash: &str) -> Option<Vec<u8>> {
        if !valid(hash) {
            return None;
        }
        fs::read(preview_file(&self.dir, hash)).ok()
    }

    /// Any picture as a JPEG of a reasonable size.
    pub fn jpeg(&self, bytes: &[u8]) -> Option<Vec<u8>> {
        Some(jpeg(bytes)?.0)
    }

    /// Keep a picture of an artist and return its hash. Cleaning up leaves
    /// these alone, since no song refers to them.
    pub fn keep_portrait(&self, bytes: &[u8]) -> Option<String> {
        // Most of the time it is there already, and reading it takes a while.
        let hash = blake3::hash(bytes).to_hex().to_string();
        if self.portrait(&hash).is_some() {
            return Some(hash);
        }
        let (jpeg, ..) = jpeg(bytes)?;
        let hash = blake3::hash(&jpeg).to_hex().to_string();
        publish(&self.dir, &self.portrait_file(&hash), &jpeg)?;
        Some(hash)
    }

    pub fn portrait(&self, hash: &str) -> Option<String> {
        let path = self.portrait_file(hash);
        (valid(hash) && path.is_file()).then(|| path.to_string_lossy().into_owned())
    }

    fn portrait_file(&self, hash: &str) -> PathBuf {
        self.dir.join(format!("artist-{hash}.jpg"))
    }

    pub fn clean(&self) {
        let _ = self.visible.try_send(Job::Clean);
    }

    pub async fn get(&self, id: u32, large: bool) -> Option<String> {
        let (tx, rx) = oneshot::channel();
        let sender = if large { &self.playing } else { &self.visible };
        sender.try_send(Job::Cover(id, tx)).ok()?;
        rx.await.ok().flatten()
    }

    pub async fn full(&self, id: u32) -> Option<String> {
        let (tx, rx) = oneshot::channel();
        self.albums.try_send(Job::Full(id, tx)).ok()?;
        rx.await.ok().flatten()
    }

    pub async fn album(&self, name: String, full: bool) -> Option<String> {
        let (tx, rx) = oneshot::channel();
        self.albums.try_send(Job::Album(name, full, tx)).ok()?;
        rx.await.ok().flatten()
    }
}

fn stamp(path: &Path) -> Option<(u64, i64)> {
    metadata::stamp(&fs::metadata(path).ok()?).ok()
}

fn valid(hash: &str) -> bool {
    hash.len() == 64 && hash.bytes().all(|b| b.is_ascii_hexdigit())
}

fn preview_file(dir: &Path, hash: &str) -> PathBuf {
    dir.join(format!("preview-{hash}.jpg"))
}

fn forget_previews(dir: &Path) {
    for item in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = item.file_name();
        if name
            .to_str()
            .and_then(|name| name.strip_prefix("preview-")?.strip_suffix(".jpg"))
            .is_some_and(valid)
        {
            let _ = fs::remove_file(item.path());
        }
    }
}

fn limits() -> Limits {
    let mut limits = Limits::default();
    limits.max_image_width = Some(8192);
    limits.max_image_height = Some(8192);
    limits.max_alloc = Some(96 * 1024 * 1024);
    limits
}

/// The picture as a JPEG that isn't larger than needed, and its size.
fn jpeg(bytes: &[u8]) -> Option<(Vec<u8>, u32, u32)> {
    if bytes.is_empty() || bytes.len() as u64 > MAX_BYTES {
        return None;
    }
    let mut reader = ImageReader::new(Cursor::new(bytes))
        .with_guessed_format()
        .ok()?;
    let format = reader.format();
    reader.limits(limits());
    let mut decoder = reader.into_decoder().ok()?;
    let turn = decoder.orientation().unwrap_or(Orientation::NoTransforms);
    let mut image = DynamicImage::from_decoder(decoder).ok()?;
    // Every song on the album carries a copy, so don't keep huge scans.
    let fits = image.width().max(image.height()) <= MAX_SIDE && bytes.len() <= MAX_EMBEDDED;
    let mut jpeg = Vec::new();
    if format == Some(image::ImageFormat::Jpeg) && fits && turn == Orientation::NoTransforms {
        jpeg.extend(bytes);
    } else {
        // Phone photos are often stored sideways with a note to turn them.
        image.apply_orientation(turn);
        if image.width().max(image.height()) > MAX_SIDE {
            image = image.resize(MAX_SIDE, MAX_SIDE, FilterType::Lanczos3);
        }
        JpegEncoder::new_with_quality(&mut jpeg, 92)
            .encode_image(&image.to_rgb8())
            .ok()?;
    }
    Some((jpeg, image.width(), image.height()))
}

fn publish(dir: &Path, path: &Path, bytes: &[u8]) -> Option<()> {
    if !path.is_file() {
        fs::create_dir_all(dir).ok()?;
        let mut temp = tempfile::NamedTempFile::new_in(dir).ok()?;
        std::io::Write::write_all(&mut temp, bytes).ok()?;
        if temp.persist_noclobber(path).is_err() && !path.is_file() {
            return None;
        }
    }
    Some(())
}

fn prepare(dir: &Path, bytes: &[u8]) -> Option<CoverPreview> {
    let (jpeg, width, height) = jpeg(bytes)?;
    let hash = blake3::hash(&jpeg).to_hex().to_string();
    let path = preview_file(dir, &hash);
    publish(dir, &path, &jpeg)?;
    Some(CoverPreview {
        hash,
        path: path.to_string_lossy().into_owned(),
        width,
        height,
        size: jpeg.len() as u32,
    })
}

impl Cache {
    fn album(&self, name: &str, full: bool) -> super::Result<Option<String>> {
        // Prefer known covers; a compilation may have art on only one track.
        let ids = self
            .library
            .read()?
            .prepare(
                "SELECT id FROM library_tracks WHERE record_name=? AND missing=0
             ORDER BY coalesce(disc_no,1),art_hash IS NULL,track_no IS NULL,track_no,id",
            )?
            .query_map((name,), |r| r.get::<_, u32>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        for id in ids {
            if let Some(path) = self.load(id, true, full)? {
                return Ok(Some(path));
            }
        }
        Ok(None)
    }

    fn file(&self, hash: &str, size: u32) -> PathBuf {
        self.dir.join(format!("{hash}-{size}.jpg"))
    }

    fn cached(&self, hash: &str) -> bool {
        valid(hash) && SIZES.iter().all(|&s| self.file(hash, s).is_file())
    }

    fn store(&self, bytes: &[u8], full: bool) -> Option<String> {
        if bytes.is_empty() || bytes.len() as u64 > MAX_BYTES {
            return None;
        }
        let hash = blake3::hash(bytes).to_hex().to_string();
        let preview = self.dir.join(format!("{hash}-full.jpg"));
        if self.cached(&hash) && (!full || preview.is_file()) {
            return Some(hash);
        }
        let mut reader = ImageReader::new(Cursor::new(bytes))
            .with_guessed_format()
            .ok()?;
        reader.limits(limits());
        let image = reader.decode().ok()?;
        fs::create_dir_all(&self.dir).ok()?;
        if full && !preview.is_file() {
            let mut temp = tempfile::NamedTempFile::new_in(&self.dir).ok()?;
            // Preserve the entire picture, including non-square scans.
            if image::guess_format(bytes).ok() == Some(image::ImageFormat::Jpeg) {
                std::io::Write::write_all(&mut temp, bytes).ok()?;
            } else {
                JpegEncoder::new_with_quality(&mut temp, 95)
                    .encode_image(&image.to_rgb8())
                    .ok()?;
            }
            if temp.persist_noclobber(&preview).is_err() && !preview.is_file() {
                return None;
            }
        }
        for size in SIZES {
            let path = self.file(&hash, size);
            if path.is_file() {
                continue;
            }
            let side = image.width().min(image.height());
            let thumb = image
                .crop_imm(
                    (image.width() - side) / 2,
                    (image.height() - side) / 2,
                    side,
                    side,
                )
                .resize_exact(size, size, FilterType::Triangle)
                .to_rgb8();
            let mut temp = tempfile::NamedTempFile::new_in(&self.dir).ok()?;
            JpegEncoder::new_with_quality(&mut temp, 86)
                .encode_image(&thumb)
                .ok()?;
            if temp.persist_noclobber(&path).is_err() && !path.is_file() {
                return None;
            }
        }
        Some(hash)
    }

    fn embedded(&self, path: &Path, full: bool) -> Option<String> {
        if let Ok(audio) = Probe::open(path).and_then(|p| {
            p.options(
                ParseOptions::new()
                    .read_properties(false)
                    .read_cover_art(true),
            )
            .read()
        }) {
            for front in [true, false] {
                for pic in audio.tags().iter().flat_map(|t| t.pictures()) {
                    if (pic.pic_type() == PictureType::CoverFront) == front
                        && let Some(hash) = self.store(pic.data(), full)
                    {
                        return Some(hash);
                    }
                }
            }
        }
        None
    }

    fn external(&self, files: &folder::Candidates, full: bool) -> Option<String> {
        for file in files.ordered() {
            if let Ok(f) = fs::File::open(file) {
                let mut bytes = Vec::new();
                if f.take(MAX_BYTES + 1).read_to_end(&mut bytes).is_ok()
                    && let Some(hash) = self.store(&bytes, full)
                {
                    return Some(hash);
                }
            }
        }
        None
    }

    fn cover(&self, id: u32, large: bool) -> super::Result<Option<String>> {
        self.load(id, large, false)
    }

    fn load(&self, id: u32, large: bool, full: bool) -> super::Result<Option<String>> {
        let _guard = self.gate.read().unwrap();
        let row = self
            .library
            .read()?
            .query_row(
                "SELECT id,path,size,mtime,art_hash,art_stamp,record_name,disc_no FROM playable_tracks
             WHERE id=coalesce((SELECT redirect FROM tracks WHERE id=?1),?1) AND missing=0",
                [id],
                |r| {
                    Ok((
                        r.get::<_, u32>(0)?,
                        PathBuf::from(r.get::<_, String>(1)?),
                        (r.get::<_, u64>(2)?, r.get::<_, i64>(3)?),
                        r.get::<_, Option<String>>(4)?,
                        r.get::<_, Option<String>>(5)?,
                        r.get::<_, String>(6)?,
                        r.get::<_, Option<u32>>(7)?,
                    ))
                },
            )
            .optional()?;
        let Some((id, path, expected, hash, previous, album, disc)) = row else {
            return Ok(None);
        };
        let ready = hash.as_ref().is_none_or(|h| {
            self.cached(h) && (!full || self.dir.join(format!("{h}-full.jpg")).is_file())
        });
        // The DB trigger clears art_stamp when the audio changes. Once we know
        // the source, avoid either directory searches or re-reading audio tags.
        let previous = previous.as_deref().unwrap_or_default();
        let result = |hash: String| {
            let file = if full {
                self.dir.join(format!("{hash}-full.jpg"))
            } else {
                self.file(&hash, SIZES[usize::from(large)])
            };
            file.to_string_lossy().into_owned()
        };
        if ready && previous == "embedded" {
            return Ok(hash.map(result));
        }
        let embedded = if previous.starts_with("folder:") {
            None
        } else {
            if stamp(&path) != Some(expected) {
                return Ok(None);
            }
            self.embedded(&path, full)
        };
        let (found, fingerprint) = if embedded.is_some() {
            (embedded, "embedded".to_owned())
        } else {
            let files = self.folders.find(&path, &album, disc);
            let fingerprint = files.fingerprint();
            if ready && previous == fingerprint {
                return Ok(hash.map(result));
            }
            if stamp(&path) != Some(expected) {
                return Ok(None);
            }
            (self.external(&files, full), fingerprint)
        };
        let updated = self.library.write()?.execute(
            "UPDATE tracks SET art_hash=?,art_stamp=?
                 WHERE id=? AND path=? AND size=? AND mtime=? AND missing=0",
            (
                &found,
                fingerprint,
                id,
                path.to_string_lossy().as_ref(),
                expected.0,
                expected.1,
            ),
        )?;
        if updated == 0 {
            return Ok(None);
        }
        Ok(found.map(result))
    }

    fn clean(&self) -> super::Result<()> {
        let _guard = self.gate.write().unwrap();
        self.folders.clear();
        if !self.dir.exists() {
            return Ok(());
        }
        let sql = "SELECT DISTINCT art_hash FROM playable_tracks WHERE art_hash IS NOT NULL AND missing=0";
        let keep: HashSet<String> = self
            .library
            .read()?
            .prepare(sql)?
            .query_map([], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for item in fs::read_dir(&self.dir)?.flatten() {
            let name = item.file_name();
            let Some((hash, suffix)) = name.to_str().and_then(|s| s.split_once('-')) else {
                continue;
            };
            if valid(hash)
                && matches!(suffix, "64.jpg" | "300.jpg" | "full.jpg")
                && !keep.contains(hash)
            {
                let _ = fs::remove_file(item.path());
            }
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::services::library::{
        Browse,
        tests::{open, wav},
    };
    use lofty::{
        config::WriteOptions,
        picture::Picture,
        tag::{Tag, TagType},
    };

    #[test]
    fn chosen_covers_become_reasonable_jpegs() {
        let dir = tempfile::tempdir().unwrap();
        let encode = |width, height, format| {
            let mut out = Cursor::new(Vec::new());
            image::RgbImage::from_pixel(width, height, image::Rgb([20, 120, 90]))
                .write_to(&mut out, format)
                .unwrap();
            out.into_inner()
        };
        let small = encode(300, 200, image::ImageFormat::Jpeg);
        let kept = prepare(dir.path(), &small).unwrap();
        // A picture that already fits goes in untouched.
        assert_eq!(fs::read(&kept.path).unwrap(), small);
        assert_eq!((kept.width, kept.height), (300, 200));
        let large = prepare(dir.path(), &encode(4000, 2000, image::ImageFormat::Png)).unwrap();
        assert_eq!((large.width, large.height), (1600, 800));
        let bytes = fs::read(&large.path).unwrap();
        assert_eq!(
            image::guess_format(&bytes).unwrap(),
            image::ImageFormat::Jpeg
        );
        assert!(prepare(dir.path(), b"<html>Not found</html>").is_none());
        fs::write(dir.path().join("mine.jpg"), b"x").unwrap();
        forget_previews(dir.path());
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn a_screenful_of_large_covers_all_arrive() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("music");
        fs::create_dir(&root).unwrap();
        image::RgbImage::from_pixel(600, 600, image::Rgb([90, 20, 160]))
            .save(root.join("cover.jpg"))
            .unwrap();
        for i in 0..24 {
            fs::write(root.join(format!("{i}.wav")), wav()).unwrap();
        }
        let library = Arc::new(open(dir.path()));
        library.add(&root).unwrap();
        library.scan(|_| {}).unwrap();
        let rows = library.tracks(&Browse::default(), 0, 24).unwrap();
        let artwork = Arc::new(Artwork::start(library, dir.path().join("cache")).unwrap());
        let requests: Vec<_> = rows
            .iter()
            .map(|row| {
                let (artwork, id) = (artwork.clone(), row.id);
                tauri::async_runtime::spawn(async move { artwork.get(id, true).await })
            })
            .collect();
        let found = requests
            .into_iter()
            .map(|request| tauri::async_runtime::block_on(request).unwrap())
            .filter(Option::is_some)
            .count();
        assert_eq!(found, 24);
    }

    #[test]
    fn disc_folders_use_local_art_then_matching_scans_then_shared_cover() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("Album");
        let scans = root.join("Scans");
        let first = root.join("CD1");
        let second = root.join("Disc 02");
        for folder in [&scans, &first, &second] {
            fs::create_dir_all(folder).unwrap();
        }
        let cache = Cache {
            library: Arc::new(open(dir.path())),
            dir: dir.path().join("cache"),
            folders: Default::default(),
            gate: RwLock::new(()),
        };
        fs::write(first.join("a.wav"), wav()).unwrap();
        fs::write(second.join("b.wav"), wav()).unwrap();
        cache.library.add(&root).unwrap();
        cache.library.scan(|_| {}).unwrap();
        let rows = cache.library.tracks(&Browse::default(), 0, 2).unwrap();
        let get = |i: usize| cache.cover(rows[i].id, true).unwrap().map(PathBuf::from);
        assert_eq!(get(0), None);
        let picture = |path: &Path, red| {
            image::RgbImage::from_pixel(64, 64, image::Rgb([red, 0, 0]))
                .save(path)
                .unwrap();
            cache.file(&blake3::hash(&fs::read(path).unwrap()).to_hex(), 300)
        };
        let shared = picture(&root.join("COVER.JPEG"), 30);
        let first_scan = picture(&scans.join("Album - CD1 - Front.png"), 90);
        picture(&scans.join("Disc 2 Back.png"), 150);
        assert_eq!(get(0), Some(first_scan));
        assert_eq!(get(1), Some(shared.clone()));
        let local = picture(&second.join("folder.webp"), 200);
        assert_eq!(get(1), Some(local));
        fs::remove_file(second.join("folder.webp")).unwrap();
        let scan = picture(&scans.join("Disc-02 Front.png"), 210);
        assert_eq!(get(1), Some(scan));
        fs::remove_file(scans.join("Disc-02 Front.png")).unwrap();
        assert_eq!(get(1), Some(shared));
        assert_eq!(fs::read(second.join("b.wav")).unwrap(), wav());
    }

    #[test]
    fn embedded_first_fallback_dedup_and_eviction() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().join("music");
        fs::create_dir(&root).unwrap();
        let cache = Cache {
            library: Arc::new(open(dir.path())),
            dir: dir.path().join("cache"),
            folders: Default::default(),
            gate: RwLock::new(()),
        };
        let picture = |value| {
            let mut data = Vec::new();
            let rgb = image::RgbImage::from_pixel(64, 40, image::Rgb([value, 0, 0]));
            JpegEncoder::new(&mut data).encode_image(&rgb).unwrap();
            data
        };
        let embedded = picture(255);
        let cover = picture(120);
        let folder = picture(40);
        for name in ["a.wav", "b.wav", "c.wav"] {
            fs::write(root.join(name), wav()).unwrap();
        }
        let mut tag = Tag::new(TagType::Id3v2);
        tag.push_picture(Picture::from_reader(&mut Cursor::new(&embedded)).unwrap());
        tag.save_to_path(root.join("a.wav"), WriteOptions::default())
            .unwrap();
        fs::write(root.join("cover.jpg"), &cover).unwrap();
        fs::write(root.join("folder.jpg"), &folder).unwrap();
        cache.library.add(&root).unwrap();
        cache.library.scan(|_| {}).unwrap();
        let rows = cache.library.tracks(&Browse::default(), 0, 3).unwrap();
        let get = |i: usize, large| PathBuf::from(cache.cover(rows[i].id, large).unwrap().unwrap());
        let file = |bytes: &[u8], size| cache.file(&blake3::hash(bytes).to_hex(), size);
        assert_eq!(get(0, true), file(&embedded, 300));
        assert_eq!(get(1, false), file(&cover, 64));
        assert_eq!(get(1, false), get(2, false));
        assert_eq!(fs::read_dir(&cache.dir).unwrap().count(), 4);
        cache
            .library
            .write()
            .unwrap()
            .execute(
                "UPDATE tracks SET album='Demo',album_artist='Compilation' WHERE id=?",
                [rows[1].id],
            )
            .unwrap();
        let preview = cache.album("Demo", false).unwrap().unwrap();
        assert_eq!(image::image_dimensions(preview).unwrap(), (300, 300));
        let full = cache.album("Demo", true).unwrap().unwrap();
        assert_eq!(image::image_dimensions(&full).unwrap(), (64, 40));
        assert_eq!(fs::read(&full).unwrap(), cover);
        for size in SIZES {
            assert_eq!(
                image::image_dimensions(file(&cover, size)).unwrap(),
                (size, size)
            );
        }
        fs::remove_file(file(&cover, 64)).unwrap();
        assert!(get(1, false).exists());
        fs::write(root.join("cover.jpg"), b"bad").unwrap();
        assert_eq!(get(1, false), file(&folder, 64));
        cache.clean().unwrap();
        assert!(file(&cover, 64).exists());
        assert_eq!(get(2, true), file(&folder, 300));
        cache.clean().unwrap();
        assert!(!file(&cover, 64).exists());
        assert!(!Path::new(&full).exists());
        fs::remove_file(root.join("folder.jpg")).unwrap();
        assert!(cache.cover(rows[1].id, false).unwrap().is_none());
    }
}

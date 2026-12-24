use super::{AppHandle, CommandError, DialogExt, Emitter, Library, Manager, State};
use crate::services::{
    library::{
        TrackDetail,
        artwork::{Artwork, CoverPreview},
        edit::{Cover, EditProblem, EditReport, SongEdit},
        lyrics::Lyrics,
    },
    online::{
        self, OnlineError,
        catalog::{self, CatalogSong, FoundReleases, FoundSongs, Local, Source},
        lyrics::LyricsMatch,
    },
    player::{Command, Player},
};
use serde::{Deserialize, Serialize};
use specta::Type;

const PICTURE: u64 = 16 * 1024 * 1024;

pub(super) async fn work<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, CommandError> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|_| CommandError::StorageUnavailable)?
}

fn offline(error: OnlineError) -> CommandError {
    tracing::warn!(%error, "Online service unavailable");
    CommandError::Offline
}

#[derive(Deserialize, Type)]
pub enum CoverEdit {
    Keep,
    Remove,
    /// A cover from `fetch_cover` or `pick_cover`, by its hash.
    Set(String),
}

#[tauri::command]
pub async fn get_details(
    library: State<'_, Library>,
    ids: Vec<u32>,
) -> Result<Vec<TrackDetail>, CommandError> {
    let library = library.inner().clone();
    work(move || Ok(library.details(&ids)?)).await
}

fn changed(app: &AppHandle) {
    app.state::<Player>().send(Command::Refresh);
    let _ = app.emit("library://changed", ());
}

#[tauri::command]
pub async fn edit_songs(
    app: AppHandle,
    edits: Vec<SongEdit>,
    cover: CoverEdit,
) -> Result<EditReport, CommandError> {
    work(move || {
        let picture = match &cover {
            CoverEdit::Set(hash) => Some(
                app.state::<Artwork>()
                    .prepared(hash)
                    .ok_or(CommandError::InvalidFile)?,
            ),
            _ => None,
        };
        let cover = match (&cover, &picture) {
            (CoverEdit::Remove, _) => Cover::Remove,
            (_, Some(bytes)) => Cover::Set(bytes),
            _ => Cover::Keep,
        };
        let report = app.state::<Library>().edit_songs(&edits, cover, |done| {
            let _ = app.emit("library://edit_progress", done);
        });
        // Some songs may have changed before an error.
        changed(&app);
        Ok(report?)
    })
    .await
}

/// Ask for a picture file. `None` if the listener picked nothing.
pub(super) fn ask_picture(app: &AppHandle, title: &str) -> Result<Option<Vec<u8>>, CommandError> {
    let Some(file) = app
        .dialog()
        .file()
        .set_title(title)
        .add_filter("Pictures", &["jpg", "jpeg", "png", "webp", "bmp", "gif"])
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    let path = file.into_path().map_err(|_| CommandError::InvalidFile)?;
    if std::fs::metadata(&path).map_or(true, |m| m.len() > PICTURE) {
        return Err(CommandError::InvalidFile);
    }
    std::fs::read(path)
        .map(Some)
        .map_err(|_| CommandError::InvalidFile)
}

#[tauri::command]
pub async fn pick_cover(app: AppHandle) -> Result<Option<CoverPreview>, CommandError> {
    work(move || {
        let Some(bytes) = ask_picture(&app, "Choose a cover")? else {
            return Ok(None);
        };
        app.state::<Artwork>()
            .prepare(&bytes)
            .map(Some)
            .ok_or(CommandError::InvalidFile)
    })
    .await
}

#[tauri::command]
pub async fn fetch_cover(app: AppHandle, url: String) -> Result<CoverPreview, CommandError> {
    work(move || {
        let bytes = online::image(&url).map_err(offline)?;
        app.state::<Artwork>()
            .prepare(&bytes)
            .ok_or(CommandError::InvalidFile)
    })
    .await
}

#[tauri::command]
pub async fn find_releases(
    album: String,
    artist: String,
    songs: u32,
) -> Result<FoundReleases, CommandError> {
    work(move || Ok(catalog::releases(&album, &artist, songs))).await
}

#[derive(Serialize, Type)]
pub struct ReleaseMatch {
    pub songs: Vec<CatalogSong>,
    /// For each local song, its place in `songs`.
    pub pairs: Vec<Option<u32>>,
}

/// Load a release and work out which of its songs these are.
#[tauri::command]
pub async fn match_release(
    library: State<'_, Library>,
    source: Source,
    id: String,
    tracks: Vec<u32>,
) -> Result<ReleaseMatch, CommandError> {
    let library = library.inner().clone();
    work(move || {
        let songs = catalog::album(source, &id).map_err(offline)?;
        let local = tracks
            .iter()
            .map(|id| Ok(library.local(*id)?))
            .collect::<Result<Vec<Local>, CommandError>>()?;
        Ok(ReleaseMatch {
            pairs: catalog::pair(&local, &songs),
            songs,
        })
    })
    .await
}

#[tauri::command]
pub async fn find_songs(
    title: String,
    artist: String,
    album: String,
    duration_ms: Option<u32>,
) -> Result<FoundSongs, CommandError> {
    work(move || Ok(catalog::songs(&title, &artist, &album, duration_ms))).await
}

#[tauri::command]
pub async fn get_lyrics(
    library: State<'_, Library>,
    id: u32,
    online: bool,
) -> Result<Option<Lyrics>, CommandError> {
    let library = library.inner().clone();
    work(move || Ok(library.lyrics(id, online)?)).await
}

#[tauri::command]
pub async fn search_lyrics(
    title: String,
    artist: String,
    album: String,
    words: String,
) -> Result<Vec<LyricsMatch>, CommandError> {
    work(move || online::lyrics::search(&title, &artist, &album, &words).map_err(offline)).await
}

/// Keep lyrics for a song in Soulgem, or forget them when `text` is missing.
#[tauri::command]
pub async fn choose_lyrics(
    library: State<'_, Library>,
    id: u32,
    text: Option<String>,
) -> Result<(), CommandError> {
    Ok(library.choose_lyrics(id, text.as_deref())?)
}

#[tauri::command]
pub async fn embed_lyrics(
    app: AppHandle,
    id: u32,
    text: String,
) -> Result<Option<EditProblem>, CommandError> {
    work(move || {
        let result = app.state::<Library>().embed_lyrics(id, &text)?;
        changed(&app);
        Ok(result)
    })
    .await
}

/// Open a web search in the default browser.
#[tauri::command]
pub async fn search_web(words: String) -> Result<(), CommandError> {
    let words: String = words.chars().take(300).collect();
    crate::desktop::browse("https://www.google.com/search", &words)
        .then_some(())
        .ok_or(CommandError::StorageUnavailable)
}

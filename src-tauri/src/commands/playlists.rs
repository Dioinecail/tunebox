use super::{AppHandle, CommandError, DialogExt, Emitter, Library, Manager, State};
use crate::services::library::playlists::{Playlist, PlaylistEntry};

#[tauri::command]
pub async fn import_playlist(app: AppHandle) -> Result<Option<u32>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Import playlist")
            .add_filter("Playlists", &["m3u", "m3u8"])
            .blocking_pick_file()
        else {
            return Ok(None);
        };
        let path = file.into_path().map_err(|_| CommandError::InvalidFile)?;
        Ok(Some(app.state::<Library>().import_playlist(&path)?))
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

#[tauri::command]
pub async fn export_playlist(app: AppHandle, id: u32) -> Result<bool, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Export playlist")
            .set_file_name("Playlist.m3u8")
            .add_filter("UTF-8 playlist", &["m3u8"])
            .add_filter("M3U playlist", &["m3u"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let path = file.into_path().map_err(|_| CommandError::InvalidFile)?;
        app.state::<Library>().export_playlist(id, &path)?;
        Ok(true)
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

#[tauri::command]
pub async fn get_playlists(library: State<'_, Library>) -> Result<Vec<Playlist>, CommandError> {
    Ok(library.playlists()?)
}

#[tauri::command]
pub async fn playlist_entries(
    library: State<'_, Library>,
    id: u32,
) -> Result<Vec<PlaylistEntry>, CommandError> {
    let library = library.inner().clone();
    tauri::async_runtime::spawn_blocking(move || library.playlist_entries(id))
        .await
        .map_err(|_| CommandError::StorageUnavailable)?
        .map_err(Into::into)
}

#[tauri::command]
pub async fn create_playlist(
    library: State<'_, Library>,
    name: String,
    tracks: Vec<u32>,
) -> Result<u32, CommandError> {
    Ok(library.create_playlist(&name, &tracks)?)
}

#[tauri::command]
pub async fn rename_playlist(
    library: State<'_, Library>,
    id: u32,
    name: String,
) -> Result<(), CommandError> {
    Ok(library.rename_playlist(id, &name)?)
}

#[tauri::command]
pub async fn delete_playlist(library: State<'_, Library>, id: u32) -> Result<(), CommandError> {
    Ok(library.delete_playlist(id)?)
}

#[tauri::command]
pub async fn add_tracks_to_playlist(
    library: State<'_, Library>,
    id: u32,
    tracks: Vec<u32>,
) -> Result<(), CommandError> {
    Ok(library.add_tracks_to_playlist(id, &tracks)?)
}

#[tauri::command]
pub async fn remove_entries(
    library: State<'_, Library>,
    id: u32,
    entries: Vec<u32>,
) -> Result<(), CommandError> {
    Ok(library.remove_entries(id, &entries)?)
}

#[tauri::command]
pub async fn reorder_playlist(
    library: State<'_, Library>,
    id: u32,
    entries: Vec<u32>,
) -> Result<(), CommandError> {
    Ok(library.reorder_playlist(id, &entries)?)
}

#[tauri::command]
pub async fn relink_track(app: AppHandle, id: u32) -> Result<bool, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(file) = app
            .dialog()
            .file()
            .set_title("Choose the replacement audio file")
            .add_filter(
                "Audio",
                &["mp3", "flac", "wav", "m4a", "aac", "alac", "ogg", "oga"],
            )
            .blocking_pick_file()
        else {
            return Ok(false);
        };
        let path = file.into_path().map_err(|_| CommandError::InvalidFile)?;
        app.state::<Library>().relink(id, &path)?;
        let _ = app.emit("library://changed", ());
        Ok(true)
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

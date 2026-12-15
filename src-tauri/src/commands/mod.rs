use crate::services::library::{Folder, Library, Progress, Track, TrackDetail};
use crate::{error::CommandError, services::settings::Settings};
use tauri::{AppHandle, Emitter, Manager, State};
use tauri_plugin_dialog::DialogExt;

#[tauri::command]
async fn add_folder(app: AppHandle) -> Result<bool, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app
            .dialog()
            .file()
            .set_title("Add music folder")
            .blocking_pick_folder()
        else {
            return Ok(false);
        };
        let path = folder
            .into_path()
            .map_err(|_| CommandError::InvalidFolder)?;
        app.state::<Library>().add(&path)?;
        Ok(true)
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

#[tauri::command]
async fn remove_folder(library: State<'_, Library>, id: u32) -> Result<(), CommandError> {
    Ok(library.remove(id)?)
}

#[tauri::command]
async fn get_folders(library: State<'_, Library>) -> Result<Vec<Folder>, CommandError> {
    Ok(library.folders()?)
}

#[tauri::command]
async fn rescan(app: AppHandle) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Library>().scan(|progress| {
            let _ = app.emit("library://scan_progress", progress);
            if !progress.running {
                let _ = app.emit("library://changed", ());
            }
        })
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)??;
    Ok(())
}

#[tauri::command]
fn cancel_scan(library: State<'_, Library>) {
    library.cancel();
}

#[tauri::command]
fn scan_progress(library: State<'_, Library>) -> Result<Progress, CommandError> {
    Ok(library.progress()?)
}

#[tauri::command]
async fn get_tracks(
    library: State<'_, Library>,
    folder: Option<u32>,
    query: String,
    offset: u32,
    limit: u32,
) -> Result<Vec<Track>, CommandError> {
    Ok(library.tracks(folder, &query, offset, limit)?)
}

#[tauri::command]
async fn count_tracks(
    library: State<'_, Library>,
    folder: Option<u32>,
    query: String,
) -> Result<u32, CommandError> {
    Ok(library.count(folder, &query)?)
}

#[tauri::command]
async fn get_track_detail(
    library: State<'_, Library>,
    id: u32,
) -> Result<Option<TrackDetail>, CommandError> {
    Ok(library.detail(id)?)
}

#[tauri::command]
fn get_startup_volume(settings: State<'_, Settings>) -> Result<u8, CommandError> {
    Ok(settings.startup_volume()?)
}

#[tauri::command]
fn save_startup_volume(settings: State<'_, Settings>, volume: u8) -> Result<u8, CommandError> {
    Ok(settings.save_startup_volume(volume)?)
}

pub fn builder() -> tauri_specta::Builder<tauri::Wry> {
    tauri_specta::Builder::new().commands(tauri_specta::collect_commands![
        get_startup_volume,
        save_startup_volume,
        add_folder,
        remove_folder,
        get_folders,
        rescan,
        cancel_scan,
        scan_progress,
        get_tracks,
        count_tracks,
        get_track_detail
    ])
}

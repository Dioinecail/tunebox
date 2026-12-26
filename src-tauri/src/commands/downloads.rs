use super::*;
use crate::services::downloads;
use std::path::PathBuf;

/// Where downloaded music goes. Works before the folder exists.
pub fn music_folder(app: &AppHandle) -> Result<PathBuf, CommandError> {
    let music = app.path().audio_dir();
    let music = music.map_err(|_| CommandError::InvalidFolder)?;
    let settings = app.state::<Settings>();
    Ok(downloads::folder(&settings, downloads::MUSIC, &music)?)
}

pub fn video_folder(app: &AppHandle) -> Result<PathBuf, CommandError> {
    let videos = app.path().video_dir();
    let videos = videos.map_err(|_| CommandError::InvalidFolder)?;
    let settings = app.state::<Settings>();
    Ok(downloads::folder(&settings, downloads::VIDEOS, &videos)?)
}

/// Call this once a song is in the music folder. Soulgem notices new files in
/// the folders it knows, so this only has work to do the first time.
pub fn landed(app: &AppHandle) {
    let app = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Ok(folder) = music_folder(&app) else {
            return;
        };
        for _ in 0..120 {
            match app
                .state::<Library>()
                .add_folders(std::slice::from_ref(&folder))
            {
                Err(crate::error::AppError::ScanBusy) => {
                    std::thread::sleep(std::time::Duration::from_secs(1));
                }
                Err(e) => return tracing::warn!(%e, "Downloads aren't in the library"),
                Ok(report) => {
                    if report.added > 0 {
                        app.state::<LiveUpdates>().refresh();
                        let _ = app.emit("library://folders_changed", ());
                    }
                    return;
                }
            }
        }
    });
}

#[tauri::command]
pub fn get_download_folder(app: AppHandle, video: bool) -> Result<String, CommandError> {
    let folder = if video { video_folder } else { music_folder };
    Ok(folder(&app)?.to_string_lossy().into_owned())
}

#[tauri::command]
pub async fn pick_download_folder(
    app: AppHandle,
    video: bool,
) -> Result<Option<String>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let (kind, title) = if video {
            (downloads::VIDEOS, "Choose a folder for downloaded videos")
        } else {
            (downloads::MUSIC, "Choose a folder for downloaded music")
        };
        let Some(folder) = app.dialog().file().set_title(title).blocking_pick_folder() else {
            return Ok(None);
        };
        let folder = folder
            .into_path()
            .map_err(|_| CommandError::InvalidFolder)?;
        downloads::choose_folder(&app.state::<Settings>(), kind, &folder)?;
        Ok(Some(folder.to_string_lossy().into_owned()))
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}

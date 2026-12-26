use super::*;
use crate::services::{
    library::artwork::CoverPreview,
    youtube::{Format, Found, Host, Problem, Snapshot, Video, YouTube},
};
use std::path::{Path, PathBuf};

struct Desk(AppHandle);

impl Host for Desk {
    fn changed(&self, now: &Snapshot) {
        let _ = self.0.emit("youtube://changed", now);
    }

    fn folder(&self, video: bool) -> Option<PathBuf> {
        if video {
            downloads::video_folder(&self.0).ok()
        } else {
            downloads::music_folder(&self.0).ok()
        }
    }

    fn landed(&self) {
        downloads::landed(&self.0);
    }
}

pub fn start(app: &AppHandle) -> Result<YouTube, Box<dyn std::error::Error>> {
    Ok(YouTube::start(
        Box::new(Desk(app.clone())),
        app.path().app_cache_dir()?.join("incoming").join("youtube"),
        app.path().app_local_data_dir()?.join("tools"),
    )?)
}

async fn work<T: Send + 'static>(
    app: AppHandle,
    task: impl FnOnce(&YouTube) -> Result<T, Problem> + Send + 'static,
) -> Result<T, Problem> {
    tauri::async_runtime::spawn_blocking(move || task(&app.state::<YouTube>()))
        .await
        .map_err(|_| Problem::Failed)?
}

#[tauri::command]
pub fn youtube_state(youtube: State<'_, YouTube>) -> Snapshot {
    youtube.snapshot()
}

/// See which programs are installed. Doesn't use the internet.
#[tauri::command]
pub async fn youtube_check(app: AppHandle) -> Result<Snapshot, Problem> {
    work(app, |youtube| Ok(youtube.check())).await
}

/// Get what is missing, or with `update` the newest yt-dlp. Answers once it's
/// over, with whether it worked.
#[tauri::command]
pub async fn youtube_set_up(app: AppHandle, update: bool) -> Result<bool, Problem> {
    work(app, move |youtube| Ok(youtube.set_up(update))).await
}

#[tauri::command]
pub fn youtube_stop_setup(youtube: State<'_, YouTube>) {
    youtube.stop_setup();
}

/// Words to search for, or a link to a video, playlist, album or channel.
#[tauri::command]
pub async fn youtube_find(app: AppHandle, text: String) -> Result<Found, Problem> {
    work(app, move |youtube| youtube.find(&text)).await
}

#[tauri::command]
pub async fn youtube_picture(app: AppHandle, id: String) -> Result<CoverPreview, Problem> {
    let artwork = app.clone();
    work(app, move |youtube| {
        let bytes = youtube.picture(&id)?;
        artwork
            .state::<Artwork>()
            .prepare(&bytes)
            .ok_or(Problem::Failed)
    })
    .await
}

#[tauri::command]
pub fn youtube_download(youtube: State<'_, YouTube>, videos: Vec<Video>, formats: Vec<Format>) {
    youtube.download(videos, &formats);
}

#[tauri::command]
pub fn youtube_retry(youtube: State<'_, YouTube>, id: u32) {
    youtube.retry(id);
}

/// Stop a download, or take a finished one off the list.
#[tauri::command]
pub fn youtube_remove(youtube: State<'_, YouTube>, id: u32) {
    youtube.remove(id);
}

/// Take all that finished off the list, or stop all that didn't.
#[tauri::command]
pub fn youtube_clear(youtube: State<'_, YouTube>, unfinished: bool) {
    if unfinished {
        youtube.stop_all();
    } else {
        youtube.clear();
    }
}

/// Open a finished download, or show it in its folder. False if it's gone.
#[tauri::command]
pub async fn youtube_open(app: AppHandle, id: u32, folder: bool) -> Result<bool, Problem> {
    work(app, move |youtube| {
        Ok(youtube
            .file(id)
            .is_some_and(|path| if folder { reveal(&path) } else { open(&path) }))
    })
    .await
}

/// Only ever called with a file that a download just made.
fn open(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use windows::{
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            core::{HSTRING, w},
        };
        let path = HSTRING::from(path);
        let result = unsafe { ShellExecuteW(None, w!("open"), &path, None, None, SW_SHOWNORMAL) };
        // Values above 32 mean success.
        result.0 as usize > 32
    }
    #[cfg(not(windows))]
    std::process::Command::new("xdg-open")
        .arg(path)
        .spawn()
        .is_ok()
}

fn reveal(path: &Path) -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let Some(windows) = std::env::var_os("SystemRoot") else {
            return false;
        };
        // Explorer wants the quotes around the path alone. A name can't have any.
        std::process::Command::new(PathBuf::from(windows).join("explorer.exe"))
            .raw_arg(format!("/select,\"{}\"", path.display()))
            .spawn()
            .is_ok()
    }
    #[cfg(not(windows))]
    path.parent().is_some_and(open)
}

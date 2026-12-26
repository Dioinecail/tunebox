use super::*;
use crate::services::soulseek::{
    Event, FoundFile, FoundFolder, Setup, Soulseek, SoulseekState, shareable,
};
use std::path::PathBuf;

/// Get ready for Soulseek. It only connects now if the listener asked for that.
pub fn start(app: &AppHandle, settings: Settings) -> tauri::Result<Soulseek> {
    let (music, tell) = (app.clone(), app.clone());
    Ok(Soulseek::new(Setup {
        settings,
        staging: app
            .path()
            .app_cache_dir()?
            .join("incoming")
            .join("soulseek"),
        entry: format!("Soulgem Soulseek ({})", app.config().identifier),
        server: pretend(),
        music: Box::new(move || downloads::music_folder(&music).ok()),
        tell: Box::new(move |event| {
            let name = match event {
                Event::Changed => "soulseek://changed",
                Event::Results => "soulseek://results",
                Event::Landed => return downloads::landed(&tell),
            };
            let _ = tell.emit(name, ());
        }),
    }))
}

/// A pretend network on this PC, to try things out while working on Soulgem.
#[cfg(debug_assertions)]
fn pretend() -> Option<(String, u16)> {
    let port = std::env::var("SOULGEM_PRETEND_SOULSEEK").ok()?;
    Some(("127.0.0.1".into(), port.parse().ok()?))
}
#[cfg(not(debug_assertions))]
fn pretend() -> Option<(String, u16)> {
    None
}

#[tauri::command]
pub fn get_soulseek(soulseek: State<'_, Soulseek>) -> SoulseekState {
    soulseek.state()
}
#[tauri::command]
pub fn soulseek_open(soulseek: State<'_, Soulseek>) {
    soulseek.open();
}
/// False when the name or password can't be right.
#[tauri::command]
pub fn soulseek_sign_in(
    soulseek: State<'_, Soulseek>,
    name: String,
    password: String,
    remember: bool,
) -> bool {
    soulseek.sign_in(&name, &password, remember)
}
#[tauri::command]
pub fn soulseek_sign_out(soulseek: State<'_, Soulseek>) {
    soulseek.sign_out();
}
#[tauri::command]
pub fn soulseek_at_start(soulseek: State<'_, Soulseek>, enabled: bool) -> Result<(), CommandError> {
    soulseek
        .at_start(enabled)
        .then_some(())
        .ok_or(CommandError::StorageUnavailable)
}
#[tauri::command]
pub fn soulseek_search(soulseek: State<'_, Soulseek>, text: String) -> Result<(), CommandError> {
    soulseek
        .search(&text)
        .then_some(())
        .ok_or(CommandError::Offline)
}
#[tauri::command]
pub fn soulseek_stop_search(soulseek: State<'_, Soulseek>) {
    soulseek.stop_search();
}
#[tauri::command]
pub async fn soulseek_results(app: AppHandle) -> Result<Vec<FoundFolder>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Soulseek>().results())
        .await
        .map_err(|_| CommandError::StorageUnavailable)
}
#[tauri::command]
pub async fn soulseek_whole_folder(
    app: AppHandle,
    user: String,
    folder: String,
) -> Result<Vec<FoundFile>, CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        app.state::<Soulseek>().whole_folder(&user, &folder)
    })
    .await
    .ok()
    .flatten()
    .ok_or(CommandError::Offline)
}
#[tauri::command]
pub fn soulseek_download(
    soulseek: State<'_, Soulseek>,
    user: String,
    folder: String,
    files: Vec<FoundFile>,
) {
    soulseek.download(&user, &folder, &files);
}
#[tauri::command]
pub fn soulseek_cancel(soulseek: State<'_, Soulseek>, ids: Vec<u32>) {
    soulseek.cancel(&ids);
}
#[tauri::command]
pub fn soulseek_retry(soulseek: State<'_, Soulseek>, ids: Vec<u32>) {
    soulseek.retry(&ids);
}
#[tauri::command]
pub fn soulseek_clear_finished(soulseek: State<'_, Soulseek>) {
    soulseek.clear_finished();
}
/// Pick one more folder that other people may download from.
#[tauri::command]
pub async fn soulseek_share_folder(app: AppHandle) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        let Some(folder) = app
            .dialog()
            .file()
            .set_title("Choose a folder to share on Soulseek")
            .blocking_pick_folder()
        else {
            return Ok(());
        };
        let folder: PathBuf = folder
            .into_path()
            .map_err(|_| CommandError::InvalidFolder)?;
        let home = app.path().home_dir();
        if !home.is_ok_and(|home| shareable(&folder, &home)) {
            return Err(CommandError::InvalidFolder);
        }
        let soulseek = app.state::<Soulseek>();
        let mut folders = soulseek.shares();
        // A folder inside a shared one is already there.
        if folders.iter().any(|shared| folder.starts_with(shared)) {
            return Ok(());
        }
        folders.retain(|shared| !shared.starts_with(&folder));
        folders.push(folder);
        soulseek
            .share(folders)
            .then_some(())
            .ok_or(CommandError::StorageUnavailable)
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)?
}
#[tauri::command]
pub fn soulseek_unshare_folder(
    soulseek: State<'_, Soulseek>,
    folder: String,
) -> Result<(), CommandError> {
    let mut folders = soulseek.shares();
    folders.retain(|shared| shared.to_string_lossy() != folder);
    soulseek
        .share(folders)
        .then_some(())
        .ok_or(CommandError::StorageUnavailable)
}

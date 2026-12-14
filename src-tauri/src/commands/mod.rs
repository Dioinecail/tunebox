use crate::{error::CommandError, services::settings::Settings};
use tauri::State;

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
        save_startup_volume
    ])
}

use super::*;
use crate::services::updates::{
    Kind, LATEST, PAGE, Setup, UpdateState, UpdateWay, Updates, launch,
};

/// Keep Soulgem up to date, as far as the listener wants that.
pub fn start(app: &AppHandle, settings: Settings) -> Result<Updates, Box<dyn std::error::Error>> {
    let exe = std::env::current_exe()?;
    let pretend = pretend();
    let tell = app.clone();
    let updates = Updates::new(Setup {
        settings,
        home: app.path().app_cache_dir()?.join("updates"),
        kind: match Kind::of(&app.config().identifier, &exe) {
            Kind::Unknown if pretend.is_some() => Kind::Installed,
            kind => kind,
        },
        source: pretend.clone().unwrap_or_else(|| LATEST.into()),
        version: app.package_info().version.to_string(),
        exe,
        launch: Box::new(launch),
        tell: Box::new(move || {
            let _ = tell.emit("updates://changed", ());
        }),
    });
    // While working on Soulgem, the newest release is always an old one.
    if pretend.is_some() || !cfg!(debug_assertions) {
        updates.begin();
    }
    Ok(updates)
}

/// Pretend releases on this PC, to try things out while working on Soulgem.
#[cfg(debug_assertions)]
fn pretend() -> Option<String> {
    let port = std::env::var("SOULGEM_PRETEND_RELEASES").ok()?;
    let port: u16 = port.parse().ok()?;
    Some(format!("http://127.0.0.1:{port}/latest"))
}
#[cfg(not(debug_assertions))]
fn pretend() -> Option<String> {
    None
}

#[tauri::command]
pub fn get_updates(updates: State<'_, Updates>) -> UpdateState {
    updates.state()
}
/// The version before this one, once after an update.
#[tauri::command]
pub fn update_arrived(updates: State<'_, Updates>) -> Option<String> {
    updates.arrived()
}
#[tauri::command]
pub fn set_update_way(updates: State<'_, Updates>, way: UpdateWay) -> Result<(), CommandError> {
    updates
        .set_way(way)
        .then_some(())
        .ok_or(CommandError::StorageUnavailable)
}
#[tauri::command]
pub async fn look_for_update(app: AppHandle) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || app.state::<Updates>().look(true))
        .await
        .map_err(|_| CommandError::StorageUnavailable)
}
#[tauri::command]
pub fn fetch_update(updates: State<'_, Updates>) {
    updates.fetch();
}
#[tauri::command]
pub fn stop_update(updates: State<'_, Updates>) {
    updates.stop();
}
/// Start the new version instead of this one. The state says why if it can't.
#[tauri::command]
pub async fn restart_to_update(app: AppHandle) -> Result<(), CommandError> {
    tauri::async_runtime::spawn_blocking(move || {
        // The installer may end Soulgem before it gets to that itself.
        app.state::<Player>().flush();
        match app.state::<Updates>().install(true) {
            Ok(true) => app.request_restart(),
            Ok(false) => app.exit(0),
            Err(_) => {}
        }
    })
    .await
    .map_err(|_| CommandError::StorageUnavailable)
}
#[tauri::command]
pub fn open_update_page() -> bool {
    crate::desktop::visit(PAGE)
}

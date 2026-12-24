use super::{Library, Player, State};
use crate::services::eq::{Edit, EqCurve, EqError, EqProfile};

#[tauri::command]
pub async fn set_eq_enabled(player: State<'_, Player>, enabled: bool) -> Result<(), EqError> {
    player.edit_eq(Edit::Enabled(enabled)).await
}

#[tauri::command]
pub async fn set_eq_settings(player: State<'_, Player>, curve: EqCurve) -> Result<(), EqError> {
    player.edit_eq(Edit::Curve(Box::new(curve))).await
}

#[tauri::command]
pub async fn list_eq_profiles(library: State<'_, Library>) -> Result<Vec<EqProfile>, EqError> {
    library.eq_profiles()
}

#[tauri::command]
pub async fn save_eq_profile(
    player: State<'_, Player>,
    name: Option<String>,
) -> Result<(), EqError> {
    player.edit_eq(Edit::Save(name)).await
}

#[tauri::command]
pub async fn load_eq_profile(player: State<'_, Player>, id: u32) -> Result<(), EqError> {
    player.edit_eq(Edit::Load(id)).await
}

#[tauri::command]
pub async fn rename_eq_profile(
    player: State<'_, Player>,
    id: u32,
    name: String,
) -> Result<(), EqError> {
    player.edit_eq(Edit::Rename(id, name)).await
}

#[tauri::command]
pub async fn delete_eq_profile(player: State<'_, Player>, id: u32) -> Result<(), EqError> {
    player.edit_eq(Edit::Delete(id)).await
}

use super::{CommandError, Library, State};
use crate::services::library::tags::{Tag, TagChanges, TagInfo, TagTarget};

#[tauri::command]
pub async fn get_tags(
    library: State<'_, Library>,
    target: TagTarget,
) -> Result<Vec<Tag>, CommandError> {
    Ok(library.tags(&target)?)
}

#[tauri::command]
pub async fn edit_tags(
    library: State<'_, Library>,
    target: TagTarget,
    changes: TagChanges,
) -> Result<(), CommandError> {
    Ok(library.edit_tags(&target, changes)?)
}

#[tauri::command]
pub async fn save_tag(
    library: State<'_, Library>,
    id: Option<u32>,
    info: TagInfo,
) -> Result<u32, CommandError> {
    Ok(library.save_tag(id, &info)?)
}

#[tauri::command]
pub async fn merge_tags(
    library: State<'_, Library>,
    source: u32,
    destination: u32,
) -> Result<(), CommandError> {
    Ok(library.merge_tags(source, destination)?)
}

#[tauri::command]
pub async fn delete_tag(library: State<'_, Library>, id: u32) -> Result<(), CommandError> {
    Ok(library.delete_tag(id)?)
}

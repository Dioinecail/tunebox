use super::{AppHandle, CommandError, Library, Manager, songs::ask_picture, songs::work};
use crate::services::library::{
    artwork::Artwork,
    badges::Badges,
    profile::{Profile, RecentPicture, Span, Stats},
    recap::Recap,
};

#[tauri::command]
pub async fn get_profile(app: AppHandle) -> Result<Profile, CommandError> {
    work(move || Ok(app.state::<Library>().profile(&app.state::<Artwork>())?)).await
}

#[tauri::command]
pub async fn save_profile(
    app: AppHandle,
    name: String,
    about: String,
    layout: Option<String>,
) -> Result<(), CommandError> {
    work(move || {
        Ok(app
            .state::<Library>()
            .save_profile(&name, &about, layout.as_deref())?)
    })
    .await
}

/// Let the listener pick a picture of themselves, or one for the top of the
/// page. False if they changed their mind.
#[tauri::command]
pub async fn pick_profile_picture(app: AppHandle, banner: bool) -> Result<bool, CommandError> {
    work(move || {
        let Some(bytes) = ask_picture(&app, "Choose a picture")? else {
            return Ok(false);
        };
        let jpeg = app
            .state::<Artwork>()
            .jpeg(&bytes)
            .ok_or(CommandError::InvalidFile)?;
        app.state::<Library>()
            .set_profile_picture(banner, Some(&jpeg))?;
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn forget_profile_picture(app: AppHandle, banner: bool) -> Result<(), CommandError> {
    work(move || Ok(app.state::<Library>().set_profile_picture(banner, None)?)).await
}

/// Pictures used before, the latest first.
#[tauri::command]
pub async fn get_recent_pictures(
    app: AppHandle,
    banner: bool,
) -> Result<Vec<RecentPicture>, CommandError> {
    work(move || {
        Ok(app
            .state::<Library>()
            .recent_pictures(banner, &app.state::<Artwork>())?)
    })
    .await
}

/// Puts one of them back in its place.
#[tauri::command]
pub async fn use_recent_picture(app: AppHandle, id: u32) -> Result<(), CommandError> {
    work(move || Ok(app.state::<Library>().use_recent_picture(id)?)).await
}

#[tauri::command]
pub async fn forget_recent_picture(app: AppHandle, id: u32) -> Result<(), CommandError> {
    work(move || Ok(app.state::<Library>().forget_recent_picture(id)?)).await
}

#[tauri::command]
pub async fn get_stats(app: AppHandle, span: Span) -> Result<Stats, CommandError> {
    work(move || {
        Ok(app
            .state::<Library>()
            .stats(span, &app.state::<Artwork>())?)
    })
    .await
}

/// Every badge with how far the listener has come. Ones earned since the last
/// time are marked, and kept from then on.
#[tauri::command]
pub async fn get_badges(app: AppHandle) -> Result<Badges, CommandError> {
    work(move || Ok(app.state::<Library>().badges()?)).await
}

/// What was heard from one day to another, both included.
#[tauri::command]
pub async fn get_recap(app: AppHandle, from: i32, to: i32) -> Result<Recap, CommandError> {
    work(move || {
        Ok(app
            .state::<Library>()
            .recap(from, to, &app.state::<Artwork>())?)
    })
    .await
}

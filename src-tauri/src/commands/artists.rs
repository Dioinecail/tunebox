use super::{AppHandle, CommandError, Library, Manager, songs::ask_picture, songs::work};
use crate::services::library::{artists::Artist, artwork::Artwork};
use std::{sync::mpsc, thread, time::Duration};

#[tauri::command]
pub async fn get_artist(app: AppHandle, name: String) -> Result<Option<Artist>, CommandError> {
    work(move || {
        Ok(app
            .state::<Library>()
            .artist(&name, &app.state::<Artwork>())?)
    })
    .await
}

#[tauri::command]
pub async fn look_up_artist(app: AppHandle, name: String) -> Result<(), CommandError> {
    work(move || {
        app.state::<Library>()
            .look_up_artist(&name, &app.state::<Artwork>())?;
        Ok(())
    })
    .await
}

/// Let the listener pick a picture for an artist. False if they changed their mind.
#[tauri::command]
pub async fn pick_portrait(app: AppHandle, name: String) -> Result<bool, CommandError> {
    work(move || {
        let Some(bytes) = ask_picture(&app, "Choose a picture")? else {
            return Ok(false);
        };
        let jpeg = app
            .state::<Artwork>()
            .jpeg(&bytes)
            .ok_or(CommandError::InvalidFile)?;
        app.state::<Library>().choose_portrait(&name, Some(&jpeg))?;
        Ok(true)
    })
    .await
}

#[tauri::command]
pub async fn forget_portrait(app: AppHandle, name: String) -> Result<(), CommandError> {
    work(move || Ok(app.state::<Library>().choose_portrait(&name, None)?)).await
}

/// Songs that go with these. `online` allows a question about similar artists.
#[tauri::command]
pub async fn get_mix(
    app: AppHandle,
    ids: Vec<u32>,
    online: bool,
) -> Result<Vec<u32>, CommandError> {
    work(move || {
        let library = app.state::<Library>().inner().clone();
        let artist = match ids.first() {
            Some(id) if online => library.unknown_artist(*id)?,
            _ => None,
        };
        if let Some(name) = artist {
            // The answer is kept, so a slow one still helps the next mix.
            let (done, answer) = mpsc::channel();
            let app = app.clone();
            thread::spawn(move || {
                let _ = app
                    .state::<Library>()
                    .look_up_artist(&name, &app.state::<Artwork>());
                let _ = done.send(());
            });
            let _ = answer.recv_timeout(Duration::from_millis(1800));
        }
        Ok(library.mix(&ids, Duration::from_millis(2500))?)
    })
    .await
}

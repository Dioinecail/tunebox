mod commands;
mod db;
mod error;
mod services;

use services::player::{Event, Player};
use std::sync::{Arc, Mutex};
use tauri::{Emitter, Manager};

pub fn export_bindings() {
    commands::builder()
        .export(
            specta_typescript::Typescript::default(),
            concat!(env!("CARGO_MANIFEST_DIR"), "/../src/lib/bindings.ts"),
        )
        .expect("Failed to generate TypeScript bindings");
}

pub fn run() {
    tracing_subscriber::fmt::init();
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let dir = app.path().app_data_dir()?;
            let db = Arc::new(Mutex::new(db::open(&dir)?));
            let library = Arc::new(services::library::Library::new(&dir, db.clone())?);
            let settings = services::settings::Settings(db);
            let handle = app.handle().clone();
            let mut last_queue = (0, 0);
            let player = Player::start(
                library.clone(),
                settings.startup_volume()?,
                move |event, state| {
                    let name = match event {
                        Event::Position => "player://position",
                        Event::TrackChanged => "player://track_changed",
                        Event::Error => "player://error",
                        Event::State | Event::Equalizer | Event::Profiles => "player://state",
                    };
                    let _ = handle.emit(name, state);
                    if matches!(event, Event::Profiles) {
                        let _ = handle.emit("eq://profiles_changed", ());
                    }
                    if state.queue_version() != last_queue {
                        last_queue = state.queue_version();
                        let _ = handle.emit("queue://changed", state);
                    }
                    if matches!(event, Event::TrackChanged | Event::Error) {
                        let _ = handle.emit("player://state", state);
                    }
                },
            )?;
            app.manage(player);
            let cache = app.path().app_cache_dir()?.join("artwork");
            app.manage(services::library::artwork::Artwork::start(
                library.clone(),
                cache.clone(),
            )?);
            let handle = app.handle().clone();
            app.manage(services::library::watch::LiveUpdates::start(
                library.clone(),
                vec![dir, cache],
                move |p| commands::publish_scan(&handle, p),
            )?);
            app.manage(library);
            app.manage(settings);
            Ok(())
        })
        .on_window_event(|window, event| {
            if matches!(event, tauri::WindowEvent::CloseRequested { .. }) {
                window.state::<Player>().flush();
            }
        })
        .invoke_handler(commands::builder().invoke_handler())
        .run(tauri::generate_context!())
        .expect("Failed to run Tunebox");
}

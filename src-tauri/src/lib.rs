mod commands;
mod db;
mod desktop;
mod error;
mod frame;
#[cfg(windows)]
mod revive;
mod services;
#[cfg(windows)]
mod taskbar;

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
    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(desktop::open))
        .plugin(tauri_plugin_dialog::init())
        .manage(desktop::FolderDrop::default())
        .manage(frame::Frame::default())
        .setup(|app| {
            if let Err(e) = desktop::logs(&app.path().app_log_dir()?) {
                tracing_subscriber::fmt::init();
                tracing::warn!(%e,"File logging unavailable");
            }
            let dir = app.path().app_data_dir()?;
            let db = Arc::new(Mutex::new(db::open(&dir)?));
            let library = Arc::new(services::library::Library::new(&dir, db.clone())?);
            let settings = services::settings::Settings(db);
            let handle = app.handle().clone();
            let mut last_queue = (0, 0);
            let media = desktop::media(&handle)
                .map_err(|e| tracing::warn!(%e,"SMTC unavailable"))
                .ok();
            let media: desktop::Media = Arc::new(Mutex::new(media));
            app.manage(media.clone());
            let mut last_track = None;
            let player = Player::start(
                library.clone(),
                settings.startup_volume()?,
                move |event, state| {
                    if !matches!(event, Event::Position | Event::Profiles | Event::Equalizer) {
                        let changed = state.track != last_track;
                        last_track = state.track.clone();
                        let media = media.clone();
                        let snapshot = state.clone();
                        let _ = handle.run_on_main_thread(move || {
                            #[cfg(windows)]
                            taskbar::update(&snapshot);
                            if let Ok(mut guard) = media.lock()
                                && let Some(controls) = guard.as_mut()
                                && let Err(e) = desktop::update_media(controls, &snapshot, changed)
                            {
                                tracing::warn!(%e,"Could not update SMTC");
                            }
                        });
                    }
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
            player.monitor_devices()?;
            app.manage(player);
            #[cfg(windows)]
            if let Err(e) = taskbar::install(app.handle()) {
                tracing::warn!(%e, "Taskbar preview controls unavailable");
            }
            #[cfg(windows)]
            {
                app.manage(revive::Reviving::default());
                revive::watch(app.handle())?;
            }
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
            if let Err(e) = library.learn() {
                tracing::warn!(%e, "Mixes will take longer to make");
            }
            app.manage(library);
            if settings.tray_enabled()?
                && let Err(e) = desktop::tray(app.handle(), true)
            {
                tracing::warn!(%e,"Tray unavailable");
            }
            let soulseek = services::settings::Settings(settings.0.clone());
            app.manage(commands::soulseek::start(app.handle(), soulseek)?);
            let updates = services::settings::Settings(settings.0.clone());
            app.manage(commands::updates::start(app.handle(), updates)?);
            app.manage(settings);
            app.manage(commands::youtube::start(app.handle())?);
            desktop::open(
                app.handle(),
                std::env::args_os()
                    .map(|s| s.to_string_lossy().into_owned())
                    .collect(),
                std::env::current_dir()?.to_string_lossy().into_owned(),
            );
            Ok(())
        })
        .on_window_event(|window, event| {
            if let tauri::WindowEvent::DragDrop(drag) = event {
                window.state::<desktop::FolderDrop>().event(window, drag);
            }
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                window.state::<Player>().flush();
                if desktop::hide(window.app_handle()) {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(commands::builder().invoke_handler())
        .build(tauri::generate_context!())
        .expect("Failed to run Soulgem");
    app.run(|_app, _event| {
        if let tauri::RunEvent::Exit = _event
            && let Some(updates) = _app.try_state::<services::updates::Updates>()
        {
            updates.closing();
        }
        #[cfg(windows)]
        if let tauri::RunEvent::ExitRequested {
            code: None, api, ..
        } = _event
            && _app
                .try_state::<revive::Reviving>()
                .is_some_and(|r| r.active())
        {
            api.prevent_exit();
        }
    });
}

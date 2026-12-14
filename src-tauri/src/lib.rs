mod commands;
mod db;
mod error;
mod services;

use tauri::Manager;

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
        .setup(|app| {
            let db = db::open(&app.path().app_data_dir()?)?;
            app.manage(services::settings::Settings(db.into()));
            Ok(())
        })
        .invoke_handler(commands::builder().invoke_handler())
        .run(tauri::generate_context!())
        .expect("Failed to run Tunebox");
}

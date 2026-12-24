fn main() {
    // Tauri embeds the icon without watching it for changes.
    println!("cargo:rerun-if-changed=icons");
    tauri_build::build()
}

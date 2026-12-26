use crate::services::{
    library::Library,
    player::{Command, Player, PlayerState, Status},
};
use souvlaki::{
    MediaControlEvent as Key, MediaControls, MediaMetadata, MediaPlayback, MediaPosition,
    PlatformConfig, SeekDirection,
};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
    time::Duration,
};
use tauri::{
    AppHandle, Emitter, Manager, WebviewWindow,
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
};

/// The media keys. They belong to a window and are replaced along with it.
pub type Media = Arc<Mutex<Option<MediaControls>>>;

// Keep the paths on the native side. The webview may accept only the latest
// Explorer drop, and only once.
#[derive(Default)]
pub struct FolderDrop(Mutex<(u32, Vec<PathBuf>)>);

impl FolderDrop {
    pub fn take(&self, id: u32) -> Option<Vec<PathBuf>> {
        let mut last = self.0.lock().ok()?;
        (last.0 == id && !last.1.is_empty()).then(|| std::mem::take(&mut last.1))
    }

    pub fn event(&self, window: &tauri::Window, event: &tauri::DragDropEvent) {
        use tauri::DragDropEvent::*;
        let (position, id) = match event {
            Enter { position, .. } | Over { position } => (position, None),
            Drop { position, paths } => {
                let Ok(mut last) = self.0.lock() else { return };
                last.0 = last.0.wrapping_add(1);
                last.1.clone_from(paths);
                (position, Some(last.0))
            }
            _ => {
                let _ = window.emit("library://folder_drag", ());
                return;
            }
        };
        let _ = window.emit("library://folder_drag", (position.x, position.y, id));
    }
}

pub fn logs(dir: &Path) -> std::io::Result<()> {
    fs::create_dir_all(dir)?;
    let path = dir.join("soulgem.log");
    if fs::metadata(&path).is_ok_and(|m| m.len() > 2_000_000) {
        fs::rename(&path, dir.join("previous.log"))?;
    }
    let file = fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)?;
    tracing_subscriber::fmt()
        .with_ansi(false)
        .with_writer(Mutex::new(file))
        .init();
    let old = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        tracing::error!(%info,"Panic");
        old(info);
    }));
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "Starting Soulgem");
    Ok(())
}

fn show(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        let _ = w.show();
        let _ = w.unminimize();
        draw(&w, true);
        let _ = w.set_focus();
    }
}

/// Close to the tray. False if the window should really close.
pub fn hide(app: &AppHandle) -> bool {
    let Some(w) = app.get_webview_window("main") else {
        return false;
    };
    let hidden = app.tray_by_id("player").is_some() && w.hide().is_ok();
    if hidden {
        draw(&w, false);
    }
    hidden
}

/// A hidden window would go on drawing the visualizer for nobody. The music
/// doesn't need the interface.
pub fn draw(window: &WebviewWindow, on: bool) {
    #[cfg(windows)]
    {
        let result = window.with_webview(move |view| {
            if let Err(e) = unsafe { view.controller().SetIsVisible(on) } {
                tracing::warn!(%e, on, "Can't pause the interface");
            }
        });
        if let Err(e) = result {
            tracing::warn!(%e, on, "Can't reach the interface");
        }
    }
    #[cfg(not(windows))]
    let _ = (window, on);
}

pub fn open(app: &AppHandle, args: Vec<String>, cwd: String) {
    show(app);
    let files: Vec<PathBuf> = args
        .into_iter()
        .skip(1)
        .filter(|arg| !arg.starts_with('-'))
        .map(|arg| Path::new(&cwd).join(arg))
        .collect();
    if files.is_empty() {
        return;
    }
    let handle = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let Some(library) = handle.try_state::<Arc<Library>>() else {
            return;
        };
        let command = match library.open_files(&files) {
            Ok(items) => Command::Files(items),
            Err(e) => {
                tracing::warn!(%e,"Open With failed");
                Command::OpenError("Couldn’t open the selected audio files.".into())
            }
        };
        handle.state::<Player>().send(command);
    });
}

pub fn tray(app: &AppHandle, enabled: bool) -> tauri::Result<()> {
    if !enabled {
        app.remove_tray_by_id("player");
        return Ok(());
    }
    if app.tray_by_id("player").is_some() {
        return Ok(());
    }
    let open = MenuItem::with_id(app, "show", "Open Soulgem", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
    let menu = Menu::with_items(app, &[&open, &quit])?;
    let mut tray = TrayIconBuilder::with_id("player")
        .tooltip("Soulgem")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "show" => show(app),
            "quit" => {
                app.state::<Player>().flush();
                app.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if matches!(
                event,
                TrayIconEvent::Click {
                    button: MouseButton::Left,
                    button_state: MouseButtonState::Up,
                    ..
                }
            ) {
                show(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        tray = tray.icon(icon.clone());
    }
    tray.build(app)?;
    Ok(())
}

pub fn media(app: &AppHandle) -> Result<MediaControls, Box<dyn std::error::Error>> {
    let hwnd = app
        .get_webview_window("main")
        .ok_or("Missing main window")?
        .hwnd()?;
    let mut controls = MediaControls::new(PlatformConfig {
        display_name: "Soulgem",
        dbus_name: "soulgem",
        hwnd: Some(hwnd.0),
    })?;
    let handle = app.clone();
    controls.attach(move |key| {
        let Some(player) = handle.try_state::<Player>() else {
            return;
        };
        let command = match key {
            Key::Play => Command::Resume,
            Key::Pause => Command::Pause,
            Key::Toggle => {
                if player.snapshot().status == Status::Playing {
                    Command::Pause
                } else {
                    Command::Resume
                }
            }
            Key::Next => Command::Next,
            Key::Previous => Command::Previous,
            Key::Stop => Command::Stop,
            Key::SetPosition(pos) => Command::Seek(pos.0.as_millis().min(u32::MAX as u128) as u32),
            Key::Seek(direction) => {
                let ms = player.snapshot().position_ms;
                Command::Seek(match direction {
                    SeekDirection::Forward => ms.saturating_add(10000),
                    SeekDirection::Backward => ms.saturating_sub(10000),
                })
            }
            _ => return,
        };
        player.send(command);
    })?;
    Ok(controls)
}

pub fn update_media(
    controls: &mut MediaControls,
    state: &PlayerState,
    metadata: bool,
) -> Result<(), souvlaki::Error> {
    if metadata && let Some(track) = &state.track {
        controls.set_metadata(MediaMetadata {
            title: Some(&track.title),
            artist: Some(&track.artist),
            duration: track.duration_ms.map(|ms| Duration::from_millis(ms.into())),
            ..Default::default()
        })?;
    }
    let progress = Some(MediaPosition(Duration::from_millis(
        state.position_ms.into(),
    )));
    controls.set_playback(match state.status {
        Status::Playing => MediaPlayback::Playing { progress },
        Status::Paused => MediaPlayback::Paused { progress },
        Status::Stopped => MediaPlayback::Stopped,
    })
}

/// Open a search page in the default browser. The address is fixed, so typed
/// words can only ever become its query.
pub fn browse(page: &str, words: &str) -> bool {
    let mut address = format!("{page}?q=");
    for byte in words.bytes() {
        if byte.is_ascii_alphanumeric() {
            address.push(byte as char);
        } else {
            address.push_str(&format!("%{byte:02X}"));
        }
    }
    visit(&address)
}

/// Open one of Soulgem's own addresses in the default browser.
pub fn visit(address: &str) -> bool {
    #[cfg(windows)]
    {
        use windows::{
            Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
            core::{HSTRING, w},
        };
        let address = HSTRING::from(address);
        // Values above 32 mean success.
        let result =
            unsafe { ShellExecuteW(None, w!("open"), &address, None, None, SW_SHOWNORMAL) };
        result.0 as usize > 32
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("xdg-open")
            .arg(address)
            .spawn()
            .is_ok()
    }
}

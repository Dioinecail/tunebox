//! The interface runs in Windows' web component, which has processes of its own.
//! Windows ends them when the computer runs out of memory, and all that is left
//! is an empty window. The player isn't part of them and keeps playing, so only
//! the window has to be made again.
use crate::{
    desktop::{self, Media},
    frame,
    services::player::Player,
    taskbar,
};
use std::{
    sync::atomic::{AtomicBool, Ordering},
    thread,
    time::Duration,
};
use tauri::{
    AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, WebviewWindowBuilder,
};
use webview2_com::{
    Microsoft::Web::WebView2::Win32::{
        COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED,
        COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED,
    },
    ProcessFailedEventHandler,
};

/// For a moment there is no window at all, which would normally end the app.
#[derive(Default)]
pub struct Reviving(AtomicBool);

impl Reviving {
    pub fn active(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}

pub fn watch(app: &AppHandle) -> tauri::Result<()> {
    let Some(window) = app.get_webview_window("main") else {
        return Ok(());
    };
    let app = app.clone();
    window.with_webview(move |view| {
        let handler = ProcessFailedEventHandler::create(Box::new(move |view, event| {
            let mut kind = COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED;
            if let Some(event) = event {
                unsafe { event.ProcessFailedKind(&mut kind)? };
            }
            tracing::error!(kind = kind.0, "Part of the interface ended");
            if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_BROWSER_PROCESS_EXITED {
                revive(&app);
            } else if kind == COREWEBVIEW2_PROCESS_FAILED_KIND_RENDER_PROCESS_EXITED
                && let Some(view) = view
            {
                unsafe { view.Reload()? };
            }
            Ok(())
        }));
        let mut token = 0;
        let added = unsafe {
            view.controller()
                .CoreWebView2()
                .and_then(|core| core.add_ProcessFailed(&handler, &mut token))
        };
        if let Err(e) = added {
            tracing::warn!(%e, "Can't watch the interface");
        }
    })
}

struct Place {
    position: Option<PhysicalPosition<i32>>,
    size: Option<PhysicalSize<u32>>,
    maximized: bool,
    minimized: bool,
    visible: bool,
}

impl Place {
    fn of(window: &WebviewWindow) -> Self {
        let minimized = window.is_minimized().unwrap_or(false);
        let maximized = window.is_maximized().unwrap_or(false);
        // A minimized window reports a place far off the screen.
        let normal = !minimized && !maximized;
        Self {
            position: window.outer_position().ok().filter(|_| normal),
            size: window.inner_size().ok().filter(|_| normal),
            maximized,
            minimized,
            visible: window.is_visible().unwrap_or(true),
        }
    }

    fn build(&self, app: &AppHandle) -> Result<WebviewWindow, Box<dyn std::error::Error>> {
        let config = app.config().app.windows.first().ok_or("No window set up")?;
        let window = WebviewWindowBuilder::from_config(app, config)?
            .maximized(self.maximized)
            .visible(self.visible && !self.minimized)
            // Nobody asked for the window, so it must not take the keyboard.
            .focused(false)
            .build()?;
        frame::of(&window).restore(&window)?;
        if let Some(size) = self.size {
            window.set_size(size)?;
        }
        if let Some(position) = self.position {
            window.set_position(position)?;
        }
        if self.visible && self.minimized {
            window.minimize()?;
        }
        if !self.visible {
            desktop::draw(&window, false);
        }
        Ok(window)
    }
}

fn revive(app: &AppHandle) {
    if app.state::<Reviving>().0.swap(true, Ordering::SeqCst) {
        return;
    }
    let app = app.clone();
    // Windows can't be made from inside one of their own events.
    thread::spawn(move || {
        if let Some(old) = app.get_webview_window("main") {
            let place = Place::of(&old);
            // The media keys belong to the window that is about to go.
            let handle = app.clone();
            let _ = app.run_on_main_thread(move || {
                if let Ok(mut media) = handle.state::<Media>().lock() {
                    media.take();
                }
            });
            if let Err(e) = old.destroy() {
                tracing::error!(%e, "Can't close the empty window");
            }
            while app.get_webview_window("main").is_some() {
                thread::sleep(Duration::from_millis(20));
            }
            // Memory may still be short. The music goes on in the meantime.
            let mut tries = 0;
            while let Err(e) = place.build(&app) {
                tries += 1;
                tracing::warn!(%e, tries, "Can't open the window yet");
                if tries == 20 {
                    // Without a window there is nothing left to click.
                    app.state::<Player>().flush();
                    app.restart();
                }
                if let Some(half) = app.get_webview_window("main") {
                    let _ = half.destroy();
                }
                thread::sleep(Duration::from_secs(3));
            }
            tracing::info!("Opened the window again");
        }
        let handle = app.clone();
        let _ = app.run_on_main_thread(move || {
            handle.state::<Reviving>().0.store(false, Ordering::SeqCst);
            attach(&handle);
        });
    });
}

/// Everything Windows ties to the window itself.
fn attach(app: &AppHandle) {
    if let Err(e) = watch(app) {
        tracing::warn!(%e, "Can't watch the interface");
    }
    match desktop::media(app) {
        Ok(mut controls) => {
            let _ = desktop::update_media(&mut controls, &app.state::<Player>().snapshot(), true);
            if let Ok(mut media) = app.state::<Media>().lock() {
                *media = Some(controls);
            }
        }
        Err(e) => tracing::warn!(%e, "SMTC unavailable"),
    }
    if let Err(e) = taskbar::install(app) {
        tracing::warn!(%e, "Taskbar preview controls unavailable");
    }
}

use crate::{
    error::CommandError,
    frame::{self, Look, Shape},
};
use tauri::WebviewWindow;

fn done<T>(result: tauri::Result<T>) -> Result<T, CommandError> {
    result.map_err(|error| {
        tracing::warn!(%error, "Can't change the window");
        CommandError::Window
    })
}

#[tauri::command]
pub fn get_frame(window: WebviewWindow) -> Look {
    frame::of(&window).look()
}

#[tauri::command]
pub fn set_frame(window: WebviewWindow, shape: Shape, pinned: bool) -> Result<Look, CommandError> {
    done(frame::of(&window).change(&window, Look { shape, pinned }))
}

#[tauri::command]
pub fn pin_window(window: WebviewWindow, pinned: bool) -> Result<Look, CommandError> {
    done(frame::of(&window).pin(&window, pinned))
}

/// The miniplayer has no title bar to move it by.
#[tauri::command]
pub fn drag_window(window: WebviewWindow) -> Result<(), CommandError> {
    done(window.start_dragging())
}

//! Windows thumbnail toolbar. The shell interface, icons and subclass all
//! belong to the main window's UI thread, never the audio thread.
use crate::services::player::{Command, Player, PlayerState, Status};
use std::{
    cell::{Cell, RefCell},
    rc::Rc,
};
use tauri::{AppHandle, Manager};
use windows::{
    Win32::{
        Foundation::{HWND, LPARAM, LRESULT, WPARAM},
        System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance},
        UI::{
            Controls::{
                HIMAGELIST, ILC_COLOR32, ImageList_Create, ImageList_Destroy, ImageList_ReplaceIcon,
            },
            Shell::{
                DefSubclassProc, ITaskbarList3, RemoveWindowSubclass, SetWindowSubclass,
                THB_BITMAP, THB_FLAGS, THB_TOOLTIP, THBF_DISABLED, THBF_ENABLED, THBN_CLICKED,
                THUMBBUTTON, TaskbarList,
            },
            WindowsAndMessaging::{
                CreateIconFromResourceEx, DestroyIcon, GetSystemMetrics, LR_DEFAULTCOLOR,
                RegisterWindowMessageW, SM_CXSMICON, WM_COMMAND, WM_NCDESTROY,
            },
        },
    },
    core::w,
};

const PREVIOUS: u32 = 1;
const TOGGLE: u32 = 2;
const NEXT: u32 = 3;
const STOP: u32 = 4;

struct Icons(HIMAGELIST);

impl Icons {
    fn load() -> Result<Self, Box<dyn std::error::Error>> {
        let images: [&[u8]; 5] = [
            include_bytes!("../icons/taskbar/previous.png"),
            include_bytes!("../icons/taskbar/play.png"),
            include_bytes!("../icons/taskbar/pause.png"),
            include_bytes!("../icons/taskbar/next.png"),
            include_bytes!("../icons/taskbar/stop.png"),
        ];
        // Explorer can cache an individual HICON while the preview is open.
        // Switch image indices instead so the play/pause glyph redraws live.
        unsafe {
            let size = GetSystemMetrics(SM_CXSMICON);
            let handle = ImageList_Create(size, size, ILC_COLOR32, images.len() as i32, 0);
            if handle.is_invalid() {
                return Err("Could not create taskbar image list".into());
            }
            let list = Self(handle);
            for png in images {
                let icon =
                    CreateIconFromResourceEx(png, true, 0x30000, size, size, LR_DEFAULTCOLOR)?;
                let index = ImageList_ReplaceIcon(list.0, -1, icon);
                // The image list copied the icon.
                let _ = DestroyIcon(icon);
                if index < 0 {
                    return Err("Could not add taskbar icon".into());
                }
            }
            Ok(list)
        }
    }
}

impl Drop for Icons {
    fn drop(&mut self) {
        unsafe {
            let _ = ImageList_Destroy(Some(self.0));
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
struct Controls {
    enabled: bool,
    playing: bool,
    stoppable: bool,
}

impl Controls {
    fn from_player(state: &PlayerState) -> Self {
        let enabled = state.queue_len > 0;
        Self {
            enabled,
            playing: state.status == Status::Playing,
            stoppable: enabled && state.track.is_some() && state.status != Status::Stopped,
        }
    }

    fn command(self, id: u32) -> Option<Command> {
        if !self.enabled {
            return None;
        }
        match id {
            PREVIOUS => Some(Command::Previous),
            TOGGLE if self.playing => Some(Command::Pause),
            TOGGLE => Some(Command::Resume),
            NEXT => Some(Command::Next),
            STOP if self.stoppable => Some(Command::Stop),
            _ => None,
        }
    }
}

struct Toolbar {
    app: AppHandle,
    hwnd: HWND,
    shell: ITaskbarList3,
    icons: Icons,
    shown: Cell<Option<Controls>>,
}

thread_local! {
    static TOOLBAR: RefCell<Option<Rc<Toolbar>>> = const { RefCell::new(None) };
}

impl Toolbar {
    fn render(&self, state: Controls) {
        let previous = self.shown.get();
        if previous == Some(state) {
            return;
        }
        let button = |id, label: &str, index, enabled| {
            let mut button = THUMBBUTTON {
                dwMask: THB_BITMAP | THB_TOOLTIP | THB_FLAGS,
                iId: id,
                iBitmap: index,
                dwFlags: if enabled { THBF_ENABLED } else { THBF_DISABLED },
                ..Default::default()
            };
            for (dst, ch) in button.szTip.iter_mut().zip(label.encode_utf16()) {
                *dst = ch;
            }
            button
        };
        let buttons = [
            button(PREVIOUS, "Previous", 0, state.enabled),
            if state.playing {
                button(TOGGLE, "Pause", 2, state.enabled)
            } else {
                button(TOGGLE, "Play", 1, state.enabled)
            },
            button(NEXT, "Next", 3, state.enabled),
            button(STOP, "Stop", 4, state.stoppable),
        ];
        // Explorer copies the records during the call. Setup may run before
        // or after TaskbarButtonCreated, so handle an already registered bar.
        let result = unsafe {
            if previous.is_none() {
                self.shell
                    .ThumbBarSetImageList(self.hwnd, self.icons.0)
                    .and_then(|_| {
                        self.shell
                            .ThumbBarAddButtons(self.hwnd, &buttons)
                            .or_else(|_| self.shell.ThumbBarUpdateButtons(self.hwnd, &buttons))
                    })
            } else {
                self.shell.ThumbBarUpdateButtons(self.hwnd, &buttons)
            }
        };
        match result {
            Ok(()) => self.shown.set(Some(state)),
            Err(e) => {
                self.shown.set(None);
                tracing::warn!(%e,"Could not display taskbar buttons");
            }
        }
    }
}

pub fn update(state: &PlayerState) {
    // Shell calls can re-enter the window procedure. Release the thread-local
    // borrow first and retain the toolbar for the duration of the call.
    if let Some(bar) = TOOLBAR.with_borrow(Clone::clone) {
        bar.render(Controls::from_player(state));
    }
}

pub fn install(app: &AppHandle) -> Result<(), Box<dyn std::error::Error>> {
    let hwnd = app
        .get_webview_window("main")
        .ok_or("Missing main window")?
        .hwnd()?;
    // Tauri has already initialized COM on the window thread.
    let shell: ITaskbarList3 =
        unsafe { CoCreateInstance(&TaskbarList, None, CLSCTX_INPROC_SERVER)? };
    unsafe {
        shell.HrInit()?;
    }
    let created = unsafe { RegisterWindowMessageW(w!("TaskbarButtonCreated")) };
    if created == 0 {
        return Err(windows::core::Error::from_thread().into());
    }
    let toolbar = Toolbar {
        app: app.clone(),
        hwnd,
        shell,
        icons: Icons::load()?,
        shown: Cell::new(None),
    };
    // Only the registered message number crosses the FFI boundary.
    unsafe {
        SetWindowSubclass(hwnd, Some(window_proc), created as usize, 0).ok()?;
    }
    TOOLBAR.set(Some(Rc::new(toolbar)));
    update(&app.state::<Player>().snapshot());
    Ok(())
}

unsafe extern "system" fn window_proc(
    hwnd: HWND,
    msg: u32,
    wp: WPARAM,
    lp: LPARAM,
    created: usize,
    _: usize,
) -> LRESULT {
    if msg == WM_NCDESTROY {
        unsafe {
            let _ = RemoveWindowSubclass(hwnd, Some(window_proc), created);
        }
        TOOLBAR.take();
    } else if msg as usize == created || (msg == WM_COMMAND && wp.0 >> 16 == THBN_CLICKED as usize)
    {
        let handled = std::panic::catch_unwind(|| {
            let Some(bar) = TOOLBAR.with_borrow(Clone::clone) else {
                return false;
            };
            let player = bar.app.state::<Player>();
            let state = Controls::from_player(&player.snapshot());
            if msg as usize == created {
                // Also sent when Explorer restarts or a hidden window returns.
                bar.shown.set(None);
                bar.render(state);
            } else if let Some(command) = state.command((wp.0 & 0xffff) as u32) {
                return player.send(command);
            }
            false
        });
        if matches!(handled, Ok(true)) {
            return LRESULT(0);
        }
    }
    unsafe { DefSubclassProc(hwnd, msg, wp, lp) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thumbnail_commands_follow_playback_and_queue() {
        let mut controls = Controls {
            enabled: false,
            playing: false,
            stoppable: false,
        };
        for id in [PREVIOUS, TOGGLE, NEXT, STOP] {
            assert!(controls.command(id).is_none());
        }
        controls.enabled = true;
        assert!(matches!(
            controls.command(PREVIOUS),
            Some(Command::Previous)
        ));
        assert!(matches!(controls.command(NEXT), Some(Command::Next)));
        assert!(matches!(controls.command(TOGGLE), Some(Command::Resume)));
        assert!(controls.command(STOP).is_none());
        controls.playing = true;
        assert!(matches!(controls.command(TOGGLE), Some(Command::Pause)));
        controls.stoppable = true;
        assert!(matches!(controls.command(STOP), Some(Command::Stop)));
        assert!(controls.command(42).is_none());
    }
}

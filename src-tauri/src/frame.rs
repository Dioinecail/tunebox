//! The window comes in three shapes: the whole app, a compact player with a
//! tracklist, and a miniplayer without a title bar. Each remembers its place
//! until Soulgem closes, and Soulgem always starts with the whole app.
use serde::{Deserialize, Serialize};
use specta::Type;
use std::sync::Mutex;
use tauri::{LogicalSize, Manager, Monitor, PhysicalPosition, PhysicalSize, WebviewWindow};

#[derive(Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize, Type)]
pub enum Shape {
    #[default]
    Full,
    Compact,
    Mini,
}

impl Shape {
    /// Width and height at first, and the least of each.
    fn sizes(self) -> Option<[(f64, f64); 2]> {
        match self {
            Self::Full => None,
            Self::Compact => Some([(400.0, 760.0), (320.0, 480.0)]),
            Self::Mini => Some([(420.0, 128.0), (320.0, 104.0)]),
        }
    }
}

#[derive(Clone, Copy, Default, Serialize, Type)]
pub struct Look {
    pub shape: Shape,
    /// Stays in front of other windows.
    pub pinned: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Spot {
    x: i32,
    y: i32,
    width: u32,
    height: u32,
}

#[derive(Default)]
struct Places {
    look: Look,
    full: Option<Spot>,
    maximized: bool,
    compact: Option<Spot>,
    mini: Option<Spot>,
}

#[derive(Default)]
pub struct Frame(Mutex<Places>);

/// Where the space of a screen isn't taken by the taskbar.
fn area(monitor: &Monitor) -> Spot {
    let area = monitor.work_area();
    Spot {
        x: area.position.x,
        y: area.position.y,
        width: area.size.width,
        height: area.size.height,
    }
}

impl Spot {
    fn right(&self) -> i32 {
        self.x + self.width as i32
    }
    fn bottom(&self) -> i32 {
        self.y + self.height as i32
    }
    fn shared(&self, other: &Self) -> i64 {
        let side = |from: i32, to: i32| i64::from((to - from).max(0));
        side(self.x.max(other.x), self.right().min(other.right()))
            * side(self.y.max(other.y), self.bottom().min(other.bottom()))
    }
    fn within(self, area: &Self) -> Self {
        let width = self.width.min(area.width);
        let height = self.height.min(area.height);
        Self {
            x: self.x.clamp(area.x, area.right() - width as i32),
            y: self.y.clamp(area.y, area.bottom() - height as i32),
            width,
            height,
        }
    }
    /// A screen may be gone since the window was last here.
    fn reachable(self, screens: &[Self]) -> Self {
        let seen: i64 = screens.iter().map(|screen| self.shared(screen)).sum();
        match screens.first() {
            Some(first) if seen * 5 < i64::from(self.width) * i64::from(self.height) => {
                self.within(first)
            }
            _ => self,
        }
    }
}

/// The compact player opens where the window was, the miniplayer in the corner.
fn first_spot(shape: Shape, scale: f64, from: Option<Spot>, screen: &Spot) -> Option<Spot> {
    let [(width, height), _] = shape.sizes()?;
    let width = (width * scale).round() as u32;
    let height = (height * scale).round() as u32;
    let margin = (16.0 * scale).round() as i32;
    let corner = Spot {
        x: screen.right() - width as i32 - margin,
        y: screen.bottom() - height as i32 - margin,
        width,
        height,
    };
    let spot = match from {
        Some(from) if shape == Shape::Compact => Spot {
            x: from.right() - width as i32,
            y: from.y,
            ..corner
        },
        _ => corner,
    };
    // Its title bar isn't part of the height.
    let room = Spot {
        height: screen
            .height
            .saturating_sub((margin * 3) as u32)
            .max(height / 2),
        ..*screen
    };
    Some(spot.within(if shape == Shape::Compact {
        &room
    } else {
        screen
    }))
}

fn spot(window: &WebviewWindow) -> tauri::Result<Spot> {
    let position = window.outer_position()?;
    let size = window.inner_size()?;
    Ok(Spot {
        x: position.x,
        y: position.y,
        width: size.width,
        height: size.height,
    })
}

fn put(window: &WebviewWindow, spot: Spot) -> tauri::Result<()> {
    let position = PhysicalPosition::new(spot.x, spot.y);
    // Another screen may have another scale, which changes the size on the way.
    window.set_position(position)?;
    window.set_size(PhysicalSize::new(spot.width, spot.height))?;
    window.set_position(position)
}

/// Everything about a shape apart from its place.
fn dress(window: &WebviewWindow, look: Look) -> tauri::Result<()> {
    window.set_decorations(look.shape != Shape::Mini)?;
    window.set_maximizable(look.shape != Shape::Mini)?;
    let least = match look.shape.sizes() {
        Some([_, least]) => least,
        None => window
            .config()
            .app
            .windows
            .first()
            .map_or((460.0, 530.0), |w| {
                (w.min_width.unwrap_or(460.0), w.min_height.unwrap_or(530.0))
            }),
    };
    window.set_min_size(Some(LogicalSize::new(least.0, least.1)))?;
    window.set_always_on_top(look.pinned)
}

impl Frame {
    pub fn look(&self) -> Look {
        self.0.lock().map(|places| places.look).unwrap_or_default()
    }

    pub fn pin(&self, window: &WebviewWindow, pinned: bool) -> tauri::Result<Look> {
        window.set_always_on_top(pinned)?;
        let Ok(mut places) = self.0.lock() else {
            return Ok(Look::default());
        };
        places.look.pinned = pinned;
        Ok(places.look)
    }

    pub fn change(&self, window: &WebviewWindow, look: Look) -> tauri::Result<Look> {
        // Never held while the window changes, which can call back into the app.
        let old = self.look();
        if old.shape == look.shape {
            return self.pin(window, look.pinned);
        }
        let maximized = window.is_maximized()?;
        if maximized {
            window.unmaximize()?;
        }
        let from = spot(window)?;
        let kept = {
            let Ok(mut places) = self.0.lock() else {
                return Ok(old);
            };
            match old.shape {
                Shape::Full => {
                    places.full = Some(from);
                    places.maximized = maximized;
                }
                Shape::Compact => places.compact = Some(from),
                Shape::Mini => places.mini = Some(from),
            }
            places.look = look;
            match look.shape {
                Shape::Full => places.full,
                Shape::Compact => places.compact,
                Shape::Mini => places.mini,
            }
        };
        dress(window, look)?;
        self.place(window, look.shape, kept, Some(from))?;
        if look.shape == Shape::Full && self.0.lock().is_ok_and(|places| places.maximized) {
            window.maximize()?;
        }
        Ok(look)
    }

    fn place(
        &self,
        window: &WebviewWindow,
        shape: Shape,
        kept: Option<Spot>,
        from: Option<Spot>,
    ) -> tauri::Result<()> {
        let screen = match window.current_monitor()? {
            Some(monitor) => Some(monitor),
            None => window.primary_monitor()?,
        };
        let Some(screen) = screen else {
            return Ok(());
        };
        let mut screens = vec![area(&screen)];
        screens.extend(window.available_monitors()?.iter().map(area));
        screens.dedup();
        let spot = match kept {
            Some(kept) => Some(kept.reachable(&screens)),
            None => first_spot(shape, screen.scale_factor(), from, &screens[0]),
        };
        spot.map_or(Ok(()), |spot| put(window, spot))
    }

    /// The window was made again and is still the whole app.
    #[cfg(windows)]
    pub fn restore(&self, window: &WebviewWindow) -> tauri::Result<()> {
        let look = self.look();
        if look.shape == Shape::Full {
            return Ok(());
        }
        dress(window, look)?;
        let kept = self.0.lock().ok().and_then(|places| match look.shape {
            Shape::Mini => places.mini,
            _ => places.compact,
        });
        self.place(window, look.shape, kept, None)
    }
}

pub fn of(window: &WebviewWindow) -> tauri::State<'_, Frame> {
    window.state::<Frame>()
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Spot = Spot {
        x: 0,
        y: 0,
        width: 1920,
        height: 1040,
    };

    #[test]
    fn small_players_open_on_the_screen() {
        let window = Spot {
            x: 1500,
            y: 700,
            width: 960,
            height: 680,
        };
        let compact = first_spot(Shape::Compact, 1.0, Some(window), &SCREEN).unwrap();
        assert_eq!((compact.width, compact.height), (400, 760));
        assert_eq!((compact.x, compact.bottom()), (1520, 992));
        let mini = first_spot(Shape::Mini, 1.5, Some(window), &SCREEN).unwrap();
        assert_eq!((mini.width, mini.height), (630, 192));
        assert_eq!((mini.right(), mini.bottom()), (1896, 1016));
        assert!(first_spot(Shape::Full, 1.0, None, &SCREEN).is_none());
        // A screen that is smaller than the player.
        let short = Spot {
            height: 600,
            ..SCREEN
        };
        let compact = first_spot(Shape::Compact, 1.0, None, &short).unwrap();
        assert_eq!((compact.y, compact.height), (0, 552));
    }

    #[test]
    fn a_window_from_an_unplugged_screen_comes_back() {
        let spot = Spot {
            x: 2500,
            y: 200,
            width: 960,
            height: 680,
        };
        let second = Spot { x: 1920, ..SCREEN };
        assert_eq!(spot.reachable(&[SCREEN, second]), spot);
        assert_eq!(spot.reachable(&[SCREEN]).right(), 1920);
        // Partly outside is where the listener put it.
        let half = Spot { x: -400, ..spot };
        assert_eq!(half.reachable(&[SCREEN]), half);
    }
}

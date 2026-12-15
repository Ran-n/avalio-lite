/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 01:29:26.592095
+ Revised: 	2026/12/10 11:31:40.777681
*/

//! The screen query of the window's place: the work area of the monitor under the mouse, of the
//! monitor a saved window lies on, or of the one at a point, read from Windows (`avalio-lite-windows`)
//! and turned into what the fitting maths takes. Elsewhere it reports that the screen can't be read.

#[cfg(windows)]
use avalio_lite_windows::screen;

use super::fit::{Frame, WorkArea};
use avalio_lite_config::WindowPlace;

/// The primary monitor is the one at the origin.
pub const PRIMARY_SCREEN: (i32, i32) = (0, 0);

/// [`work_area_at`] the monitor under the mouse pointer (where the user just started the app), or
/// the primary monitor when the pointer can't be read.
#[cfg(windows)]
pub fn work_area() -> Result<(WorkArea, Frame), String> {
    let Some(point) = screen::cursor_position() else {
        log::warn!("couldn't read the mouse position, using the primary screen: GetCursorPos failed");
        return work_area_at(PRIMARY_SCREEN);
    };
    work_area_at(point)
}

/// The work area and scale of the monitor holding the screen point `(x, y)` (the primary one when
/// no monitor does), and the frame a normal window gets at that scale.
#[cfg(windows)]
pub fn work_area_at(point: (i32, i32)) -> Result<(WorkArea, Frame), String> {
    screen::monitor_at(point).map(fitted)
}

/// The work area and frame of the monitor that holds most of the saved window (its size taken at
/// 100 %, close enough to pick the monitor); `None` when it lies on none of them.
#[cfg(windows)]
pub fn work_area_of(saved: &WindowPlace) -> Result<Option<(WorkArea, Frame)>, String> {
    let reach = |start: i32, size: u32| start.saturating_add(i32::try_from(size).unwrap_or(i32::MAX));
    let area = screen::Rect {
        left: saved.x,
        top: saved.y,
        right: reach(saved.x, saved.width),
        bottom: reach(saved.y, saved.height),
    };
    screen::monitor_over(area).map(|monitor| monitor.map(fitted))
}

/// A monitor as the fitting maths takes it: its work area and scale, and the frame's thickness on each
/// side.
#[cfg(windows)]
fn fitted(monitor: screen::Monitor) -> (WorkArea, Frame) {
    let (work, outer) = (monitor.work_area, monitor.frame);
    let area = WorkArea {
        left: work.left,
        top: work.top,
        width: (work.right - work.left).max(0).unsigned_abs(),
        height: (work.bottom - work.top).max(0).unsigned_abs(),
        scale: monitor.dpi as f32 / 96.0,
    };
    let frame = Frame {
        left: outer.left.unsigned_abs(),
        top: outer.top.unsigned_abs(),
        right: outer.right.unsigned_abs(),
        bottom: outer.bottom.unsigned_abs(),
    };
    (area, frame)
}

/// Off Windows the screen can't be read, so the window keeps Slint's defaults.
#[cfg(not(windows))]
pub fn work_area() -> Result<(WorkArea, Frame), String> {
    Err("reading the work area is only implemented on Windows".to_owned())
}

/// Off Windows every point reads as the one screen [`work_area`] reports.
#[cfg(not(windows))]
pub fn work_area_at(_point: (i32, i32)) -> Result<(WorkArea, Frame), String> {
    work_area()
}

/// Off Windows the saved window is taken to be on the one screen [`work_area`] reports.
#[cfg(not(windows))]
pub fn work_area_of(_saved: &WindowPlace) -> Result<Option<(WorkArea, Frame)>, String> {
    work_area().map(Some)
}

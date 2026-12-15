/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.628317
+ Revised: 	2026/12/10 11:31:38.628317
*/

//! The screens: where the mouse pointer is, and the work area, scale and window frame of the monitor at
//! a point or under a rectangle.

use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    GetMonitorInfoW, HMONITOR, MONITOR_DEFAULTTONULL, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint,
    MonitorFromRect,
};
use windows_sys::Win32::UI::HiDpi::{AdjustWindowRectExForDpi, GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, WS_OVERLAPPEDWINDOW};

/// A rectangle in physical pixels on the whole desktop; `right` and `bottom` lie just outside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Rect {
    pub left: i32,
    pub top: i32,
    pub right: i32,
    pub bottom: i32,
}

/// What the window's placement needs to know of one monitor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Monitor {
    /// The monitor less the taskbar and other docked bars.
    pub work_area: Rect,
    /// Its effective dots per inch: 96 at 100 %.
    pub dpi: u32,
    /// The frame an ordinary top-level window gets around its content at that scale, as the content's
    /// rectangle grown by it from an empty one at the origin: `left` and `top` are negative.
    pub frame: Rect,
}

/// Where the mouse pointer is; `None` when Windows can't say.
pub fn cursor_position() -> Option<(i32, i32)> {
    let mut point = POINT { x: 0, y: 0 };
    // SAFETY: a POINT to fill.
    (unsafe { GetCursorPos(&mut point) } != 0).then_some((point.x, point.y))
}

/// The monitor holding the point `(x, y)`, or the primary one when no monitor does.
pub fn monitor_at((x, y): (i32, i32)) -> Result<Monitor, String> {
    // SAFETY: plain calls with a point and flags; with MONITOR_DEFAULTTOPRIMARY it always answers.
    let monitor = unsafe { MonitorFromPoint(POINT { x, y }, MONITOR_DEFAULTTOPRIMARY) };
    check(!monitor.is_null(), "MonitorFromPoint found no monitor")?;
    describe(monitor)
}

/// The monitor that holds most of `area`; `None` when it lies on none of them.
pub fn monitor_over(area: Rect) -> Result<Option<Monitor>, String> {
    let rect = RECT { left: area.left, top: area.top, right: area.right, bottom: area.bottom };
    // SAFETY: a RECT and a flag; with MONITOR_DEFAULTTONULL it answers null when no monitor overlaps.
    let monitor = unsafe { MonitorFromRect(&rect, MONITOR_DEFAULTTONULL) };
    if monitor.is_null() {
        return Ok(None);
    }
    describe(monitor).map(Some)
}

/// The work area, scale and window frame of `monitor`.
fn describe(monitor: HMONITOR) -> Result<Monitor, String> {
    let empty = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    let size = u32::try_from(size_of::<MONITORINFO>()).unwrap_or(u32::MAX);
    let mut info = MONITORINFO { cbSize: size, rcMonitor: empty, rcWork: empty, dwFlags: 0 };
    // SAFETY: a monitor handle Windows just gave, and a MONITORINFO with its size set.
    check(unsafe { GetMonitorInfoW(monitor, &mut info) } != 0, "GetMonitorInfoW failed")?;
    let (mut dpi, mut dpi_y) = (0, 0);
    // SAFETY: the same monitor handle and two numbers to fill.
    let result = unsafe { GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi, &mut dpi_y) };
    check(result == 0 && dpi != 0, &format!("GetDpiForMonitor failed ({result:#x})"))?;
    let mut outer = empty;
    // SAFETY: a RECT to grow by the frame of an ordinary top-level window.
    check(
        unsafe { AdjustWindowRectExForDpi(&mut outer, WS_OVERLAPPEDWINDOW, 0, 0, dpi) } != 0,
        "AdjustWindowRectExForDpi failed",
    )?;
    Ok(Monitor { work_area: rect(info.rcWork), dpi, frame: rect(outer) })
}

fn rect(from: RECT) -> Rect {
    Rect { left: from.left, top: from.top, right: from.right, bottom: from.bottom }
}

/// `Err(failure)` unless the Win32 call `succeeded`.
#[expect(clippy::fn_params_excessive_bools, reason = "a Win32 call's BOOL result, turned into a Result here")]
fn check(succeeded: bool, failure: &str) -> Result<(), String> {
    if succeeded { Ok(()) } else { Err(failure.to_owned()) }
}

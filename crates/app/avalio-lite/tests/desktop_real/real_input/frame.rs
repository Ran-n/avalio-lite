/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.373539
+ Revised: 	2026/12/10 00:00:09.862810
*/

//! The window's own frame, drawn by Windows: a point on its title bar and on its bottom-right
//! resize corner, found by asking the window what each point is (`WM_NCHITTEST`, a question, not
//! input), never by guessing borders, which differ between Windows versions and scales.

use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, HTBOTTOMRIGHT, HTCAPTION, SendMessageW, WM_NCHITTEST,
};

/// How far into the window the title bar and the corner are looked for, in physical pixels.
const SEARCH: i32 = 120;

/// A point on the title bar, a third of the way across (clear of the icon and the buttons).
pub fn caption_point(hwnd: HWND) -> POINT {
    let outer = outer(hwnd);
    let x = outer.left + (outer.right - outer.left) / 3;
    (outer.top..outer.top + SEARCH)
        .map(|y| POINT { x, y })
        .find(|&at| hit(hwnd, at) == HTCAPTION)
        .unwrap_or_else(|| panic!("no title bar found at x = {x}"))
}

/// A point on the bottom-right corner that resizes the window both ways.
pub fn corner_point(hwnd: HWND) -> POINT {
    let outer = outer(hwnd);
    (0..SEARCH)
        .map(|inset| POINT { x: outer.right - 1 - inset, y: outer.bottom - 1 - inset })
        .find(|&at| hit(hwnd, at) == HTBOTTOMRIGHT)
        .unwrap_or_else(|| panic!("no resize corner found near ({}, {})", outer.right, outer.bottom))
}

/// The window's rectangle on the screen, its invisible resize borders included.
pub fn outer(hwnd: HWND) -> RECT {
    let mut rect = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: the app's window handle and a RECT to fill.
    assert!(unsafe { GetWindowRect(hwnd, &mut rect) } != 0, "GetWindowRect failed");
    rect
}

/// What part of the window the screen point `at` is.
fn hit(hwnd: HWND, at: POINT) -> u32 {
    let lparam = ((at.y as u16 as u32) << 16 | (at.x as u16 as u32)) as LPARAM;
    // SAFETY: a hit-test question to the app's window; it changes nothing.
    (unsafe { SendMessageW(hwnd, WM_NCHITTEST, 0, lparam) }) as u32
}

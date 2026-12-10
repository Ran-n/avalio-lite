/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.202928
+ Revised: 	2026/12/10 00:00:09.701684
*/

//! The real mouse and keyboard, held for one test: `RealInput::take` brings the app's window to the
//! front and notes where the cursor is and what the clipboard holds; every gesture checks first that
//! it can only reach the app (`guard`); dropping it lets go of any key or button still down and puts
//! the cursor and the clipboard back, on a failed test too. The Win32 calls are in `send` (input),
//! `clipboard`, `front` (which window is active) and `frame` (the window's own title bar and border).

pub mod clipboard;
pub mod frame;
pub mod front;
mod guard;
mod send;

use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::ClientToScreen;
use windows_sys::Win32::UI::WindowsAndMessaging::{GetCursorPos, SetCursorPos};

use crate::desktop_support::App;
use crate::desktop_support::pixels::Rect;

pub use front::OtherWindow;

/// The mouse and keyboard, taken over for one test.
pub struct RealInput {
    hwnd: HWND,
    cursor: POINT,
    clipboard: clipboard::Saved,
}

impl RealInput {
    /// Takes the mouse and keyboard for `app`, whose window must be shown (`App::start_shown`).
    /// Hold it after the `App`, so it is dropped first and lets go before the app closes.
    pub fn take(app: &App) -> Self {
        let mut cursor = POINT { x: 0, y: 0 };
        // SAFETY: a POINT to fill.
        assert!(unsafe { GetCursorPos(&mut cursor) } != 0, "GetCursorPos failed");
        let clipboard = clipboard::save();
        let input = Self { hwnd: app.window.hwnd(), cursor, clipboard };
        input.to_front();
        input
    }

    /// Brings the app's window to the front, or stops the test: no input is sent to another window.
    pub fn to_front(&self) {
        front::bring(self.hwnd);
    }

    /// The screen point of a point in the window's client area (physical pixels).
    pub fn on_screen(&self, client: (i32, i32)) -> POINT {
        let mut point = POINT { x: client.0, y: client.1 };
        // SAFETY: the app's window handle and a POINT to convert in place.
        assert!(unsafe { ClientToScreen(self.hwnd, &mut point) } != 0, "ClientToScreen failed");
        point
    }

    /// The screen point in the middle of `control`.
    pub fn middle_of(&self, control: Rect) -> POINT {
        self.on_screen(((control.x + control.width / 2) as i32, (control.y + control.height / 2) as i32))
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

impl Drop for RealInput {
    fn drop(&mut self) {
        send::let_go();
        // SAFETY: moving the cursor back to where the test found it.
        unsafe { SetCursorPos(self.cursor.x, self.cursor.y) };
        clipboard::restore(&self.clipboard);
    }
}

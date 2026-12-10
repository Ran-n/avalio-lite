/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.439085
+ Revised: 	2026/12/10 00:00:09.924230
*/

//! The gestures a test makes, each checked before it is sent: the app's window must be the active
//! one, and the point under the cursor must be on it. A check that fails stops the test before
//! anything is sent, so a click or a Ctrl+V never reaches the user's own programs.

use std::time::Duration;

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::WindowsAndMessaging::{GA_ROOT, GetAncestor, WindowFromPoint};

use super::front::{OtherWindow, foreground};
use super::{RealInput, send};

/// How long a button is held for a click, as a quick user would.
const CLICK_HOLD: Duration = Duration::from_millis(60);
/// A drag moves this many physical pixels per step, a step every `STEP_PAUSE`.
const DRAG_STEP: i32 = 6;
const STEP_PAUSE: Duration = Duration::from_millis(10);

impl RealInput {
    /// A real left click at the screen point `at`.
    pub fn click(&self, at: POINT) {
        self.check_point(at);
        send::move_to(at);
        send::button_down();
        std::thread::sleep(CLICK_HOLD);
        send::button_up();
    }

    /// A real left click at `at` while `other`, not the app, is the active window: the first click.
    pub fn click_from_behind(&self, at: POINT, other: &OtherWindow) {
        assert_eq!(foreground(), other.hwnd(), "the other window is in front before the click");
        self.check_under(at);
        send::move_to(at);
        send::button_down();
        std::thread::sleep(CLICK_HOLD);
        send::button_up();
    }

    /// Presses the left button at `from`, moves to `to` in small steps and lets go there.
    pub fn drag(&self, from: POINT, to: POINT) {
        self.check_point(from);
        send::move_to(from);
        send::button_down();
        std::thread::sleep(CLICK_HOLD);
        let steps = ((to.x - from.x).abs().max((to.y - from.y).abs()) / DRAG_STEP).max(4);
        for step in 1..=steps {
            let at = POINT { x: from.x + (to.x - from.x) * step / steps, y: from.y + (to.y - from.y) * step / steps };
            send::move_to(at);
            std::thread::sleep(STEP_PAUSE);
        }
        std::thread::sleep(CLICK_HOLD);
        send::button_up();
    }

    /// Moves the cursor to `at` and leaves it there.
    pub fn hover(&self, at: POINT) {
        self.check_point(at);
        send::move_to(at);
    }

    /// Turns the wheel by `notches` (positive away from the user) with the cursor at `at`.
    pub fn wheel(&self, at: POINT, notches: i32) {
        self.check_point(at);
        send::move_to(at);
        send::wheel(notches);
    }

    /// Presses and lets go of `key` (a virtual-key code), with `modifiers` held around it.
    pub fn press(&self, modifiers: &[u16], key: u16) {
        self.check_front();
        modifiers.iter().copied().for_each(send::key_down);
        send::key_down(key);
        send::key_up(key);
        modifiers.iter().rev().copied().for_each(send::key_up);
    }

    /// Types `text` as the keyboard would, whatever its layout.
    pub fn type_text(&self, text: &str) {
        self.check_front();
        send::text(text);
    }

    fn check_front(&self) {
        let front = foreground();
        assert_eq!(front, self.hwnd, "the app's window isn't the active one ({front:?}): nothing was sent");
    }

    fn check_point(&self, at: POINT) {
        self.check_front();
        self.check_under(at);
    }

    /// The point `at` is on the app's window, not on one in front of it.
    fn check_under(&self, at: POINT) {
        // SAFETY: plain queries on a screen point and the window found there.
        let root = unsafe { GetAncestor(WindowFromPoint(at), GA_ROOT) };
        assert_eq!(root, self.hwnd, "({}, {}) isn't on the app's window: nothing was sent", at.x, at.y);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 10:59:13.646243
+ Revised: 	2026/12/21 14:01:26.343051
*/

//! Keeps this thread's next main window off the screen until it has painted while shown. Windows
//! shows a window before its first frame is presented, so for a moment it showed unpainted: a white
//! flash before a dark look. The window is cloaked as it is created and uncloaked once a `WM_PAINT`
//! it got while shown has been handled, and `PRESENTED` more (the frame reaches the screen a
//! moment after it is drawn); `show_now` uncloaks it whatever happened, so a caller that gives
//! up waiting can never leave it invisible.

use std::cell::Cell;
use std::io;

use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows_sys::Win32::System::Threading::GetCurrentThreadId;
use windows_sys::Win32::UI::Shell::{DefSubclassProc, RemoveWindowSubclass, SetWindowSubclass};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CWPSTRUCT, CallNextHookEx, GWL_STYLE, GetWindowLongPtrW, HHOOK, KillTimer, SetTimer, SetWindowsHookExW,
    UnhookWindowsHookEx, WH_CALLWNDPROC, WM_CREATE, WM_NCDESTROY, WM_PAINT, WM_TIMER, WS_CAPTION,
};

use crate::cloak::{is_cloaked, is_shown, set_cloaked};

/// The id this module's subclass of the window, and its timer, go by.
const SUBCLASS_ID: usize = 0x0a1a_f1ce;
/// How long after its first paint the window shows: the frame reaches the screen a vertical refresh
/// or two after it is drawn.
pub const PRESENTED_MS: u32 = 40;

thread_local! {
    /// The hook that sees windows created, while this thread waits for one.
    static HOOK: Cell<Option<HHOOK>> = const { Cell::new(None) };
    /// The window cloaked here, until it is shown again.
    static HIDDEN: Cell<Option<isize>> = const { Cell::new(None) };
    /// Whether the hidden window has painted while shown, so its timer runs.
    static PAINTED: Cell<bool> = const { Cell::new(false) };
    /// Why the window couldn't be cloaked or shown again, for `show_now` to hand over.
    static FAILED: Cell<Option<i32>> = const { Cell::new(None) };
}

/// Starts watching for the next window with a title bar this thread creates.
pub fn hide_until_painted() -> io::Result<()> {
    if HOOK.get().is_some() {
        return Ok(());
    }
    // SAFETY: a hook procedure in this module, on this thread only; removed by `stop_watching`.
    let hook =
        unsafe { SetWindowsHookExW(WH_CALLWNDPROC, Some(on_message), std::ptr::null_mut(), GetCurrentThreadId()) };
    if hook.is_null() {
        return Err(io::Error::last_os_error());
    }
    HOOK.set(Some(hook));
    Ok(())
}

/// Stops waiting: the window hidden here, if it still is, shows now. `Ok(true)` when it was still
/// hidden (its first paint never came); an error when it couldn't be hidden or shown again.
pub fn show_now() -> io::Result<bool> {
    stop_watching();
    let was_hidden = HIDDEN.get().is_some_and(|hwnd| {
        show(hwnd);
        true
    });
    match FAILED.take() {
        Some(code) => Err(io::Error::from_raw_os_error(code)),
        None => Ok(was_hidden),
    }
}

fn stop_watching() {
    if let Some(hook) = HOOK.take() {
        // SAFETY: the hook `hide_until_painted` installed on this thread.
        unsafe { UnhookWindowsHookEx(hook) };
    }
}

/// Uncloaks the window hidden here and stops following its messages.
fn show(hwnd: isize) {
    HIDDEN.take();
    PAINTED.set(false);
    // SAFETY: the subclass and timer this module set on this window; removing ones that are gone does
    // nothing.
    unsafe {
        KillTimer(hwnd as HWND, SUBCLASS_ID);
        RemoveWindowSubclass(hwnd as HWND, Some(on_window_message), SUBCLASS_ID);
    }
    if let Err(error) = set_cloaked(hwnd, false) {
        FAILED.set(error.raw_os_error());
    }
}

unsafe extern "system" fn on_message(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    // a non-negative code carries a message about to reach a window procedure
    if code >= 0 {
        // SAFETY: for WH_CALLWNDPROC, `lparam` points to the CWPSTRUCT of the message.
        let message = unsafe { &*(lparam as *const CWPSTRUCT) };
        if message.message == WM_CREATE {
            created(message.hwnd as isize);
        }
    }
    // SAFETY: passes the message on, as every hook must.
    unsafe { CallNextHookEx(std::ptr::null_mut(), code, wparam, lparam) }
}

/// A window was created: the first one with a title bar is the one to hide, unless something else
/// hides it already (the desktop tests hide theirs, which must stay hidden). Either way the watch
/// ends.
fn created(hwnd: isize) {
    if !has_title_bar(hwnd) {
        return;
    }
    stop_watching();
    let hidden = is_cloaked(hwnd).and_then(|already| {
        if already {
            return Ok(false);
        }
        set_cloaked(hwnd, true)?;
        Ok(true)
    });
    match hidden {
        Ok(true) => {
            HIDDEN.set(Some(hwnd));
            // SAFETY: a subclass procedure in this module on a window of this thread.
            if unsafe { SetWindowSubclass(hwnd as HWND, Some(on_window_message), SUBCLASS_ID, 0) } == 0 {
                FAILED.set(Some(io::Error::last_os_error().raw_os_error().unwrap_or(0)));
                show(hwnd);
            }
        }
        Ok(false) => {}
        Err(error) => FAILED.set(error.raw_os_error()),
    }
}

/// Every message of the hidden window passes here first: once a paint it got while shown is handled,
/// the window shows `PRESENTED_MS` later, when its frame is on the screen.
unsafe extern "system" fn on_window_message(
    hwnd: HWND,
    message: u32,
    wparam: WPARAM,
    lparam: LPARAM,
    _id: usize,
    _data: usize,
) -> LRESULT {
    // SAFETY: the window's own procedure, with the message as it came.
    let result = unsafe { DefSubclassProc(hwnd, message, wparam, lparam) };
    let presented = message == WM_TIMER && wparam == SUBCLASS_ID;
    if presented || message == WM_NCDESTROY {
        show(hwnd as isize);
    } else if message == WM_PAINT && is_shown(hwnd as isize) && !PAINTED.replace(true) {
        // SAFETY: a timer of this window, set once.
        if unsafe { SetTimer(hwnd, SUBCLASS_ID, PRESENTED_MS, None) } == 0 {
            show(hwnd as isize);
        }
    }
    result
}

fn has_title_bar(hwnd: isize) -> bool {
    // SAFETY: a window handle Windows is delivering a message to.
    let style = unsafe { GetWindowLongPtrW(hwnd as HWND, GWL_STYLE) } as u32;
    style & WS_CAPTION == WS_CAPTION
}

#[cfg(test)]
mod tests {
    use super::{HIDDEN, HOOK, PAINTED, created, hide_until_painted, on_message, show_now};
    use crate::cloak::{is_cloaked, set_cloaked};
    use crate::wide;
    use windows_sys::Win32::Graphics::Gdi::{RDW_INVALIDATE, RDW_UPDATENOW, RedrawWindow};
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, DispatchMessageW, MSG, PM_REMOVE, PeekMessageW, SW_SHOWNOACTIVATE,
        SendMessageW, ShowWindow, WM_PAINT, WS_OVERLAPPEDWINDOW, WS_POPUP,
    };

    /// Handles this thread's messages for `millis`, as an event loop would.
    fn pump(millis: u64) {
        let until = std::time::Instant::now() + std::time::Duration::from_millis(millis);
        while std::time::Instant::now() < until {
            // SAFETY: a message of this thread, read into a MSG and handed on.
            unsafe {
                let mut message: MSG = std::mem::zeroed();
                while PeekMessageW(&mut message, std::ptr::null_mut(), 0, 0, PM_REMOVE) != 0 {
                    DispatchMessageW(&message);
                }
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    /// A window of this test's thread, far off every screen; destroyed on drop.
    struct TestWindow(isize);

    impl TestWindow {
        fn new(style: u32) -> Self {
            let class = wide("STATIC");
            // SAFETY: a system window class, no parent, no menu, no creation data.
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    std::ptr::null(),
                    style,
                    -20_000,
                    -20_000,
                    100,
                    100,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            assert!(!hwnd.is_null(), "no test window: {}", std::io::Error::last_os_error());
            Self(hwnd as isize)
        }

        /// Shows it without taking the foreground, and paints it at once.
        fn show_and_paint(&self) {
            // SAFETY: the window this test created.
            unsafe {
                ShowWindow(self.0 as _, SW_SHOWNOACTIVATE);
                RedrawWindow(self.0 as _, std::ptr::null(), std::ptr::null_mut(), RDW_INVALIDATE | RDW_UPDATENOW);
            }
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            // SAFETY: the window this test created.
            unsafe { DestroyWindow(self.0 as _) };
        }
    }

    #[test]
    fn the_new_window_hides_until_it_paints_while_shown() {
        hide_until_painted().unwrap();
        hide_until_painted().unwrap();
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        assert!(is_cloaked(window.0).unwrap(), "hidden as it is created");
        assert!(HOOK.get().is_none(), "one window only");
        window.show_and_paint();
        assert!(is_cloaked(window.0).unwrap(), "painted: not on the screen yet");
        pump(u64::from(super::PRESENTED_MS) * 4);
        assert!(!is_cloaked(window.0).unwrap(), "shown once its frame is presented");
        assert!(!show_now().unwrap(), "nothing was left hidden");
    }

    #[test]
    fn a_window_that_never_paints_shows_when_waiting_stops() {
        hide_until_painted().unwrap();
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        assert!(is_cloaked(window.0).unwrap());
        assert!(show_now().unwrap(), "it was still hidden");
        assert!(!is_cloaked(window.0).unwrap());
    }

    #[test]
    fn a_window_without_a_title_bar_is_not_the_one() {
        hide_until_painted().unwrap();
        let popup = TestWindow::new(WS_POPUP);
        assert!(!is_cloaked(popup.0).unwrap());
        assert!(HOOK.get().is_some(), "still waiting for the main window");
        assert!(!show_now().unwrap());
        assert!(HOOK.get().is_none());
    }

    #[test]
    fn a_window_hidden_by_something_else_stays_hidden() {
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        set_cloaked(window.0, true).unwrap();
        created(window.0);
        assert!(HIDDEN.get().is_none(), "not hidden here");
        assert!(!show_now().unwrap());
        assert!(is_cloaked(window.0).unwrap(), "left as the desktop tests keep it");
    }

    #[test]
    fn a_window_that_is_gone_is_reported() {
        let gone = TestWindow::new(WS_OVERLAPPEDWINDOW).0;
        HIDDEN.set(Some(gone));
        assert!(show_now().is_err(), "it couldn't be shown again");
        assert!(show_now().is_ok(), "reported once");
    }

    #[test]
    fn a_paint_while_not_shown_does_not_count() {
        hide_until_painted().unwrap();
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        // SAFETY: a message to the window this test created, on its thread.
        unsafe { SendMessageW(window.0 as _, WM_PAINT, 0, 0) };
        assert!(!PAINTED.get(), "a window not shown has drawn nothing anyone sees");
        pump(u64::from(super::PRESENTED_MS) * 4);
        assert!(is_cloaked(window.0).unwrap(), "still waiting for a paint while shown");
        assert!(show_now().unwrap());
    }

    #[test]
    fn a_second_paint_before_the_frame_is_presented_changes_nothing() {
        hide_until_painted().unwrap();
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        window.show_and_paint();
        window.show_and_paint();
        assert!(is_cloaked(window.0).unwrap());
        pump(u64::from(super::PRESENTED_MS) * 4);
        assert!(!is_cloaked(window.0).unwrap(), "shown once, by the first paint's timer");
        assert!(!show_now().unwrap());
    }

    #[test]
    fn a_window_destroyed_while_hidden_is_let_go() {
        hide_until_painted().unwrap();
        let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
        assert!(HIDDEN.get().is_some());
        drop(window);
        assert!(HIDDEN.get().is_none(), "forgotten as it is destroyed");
        // uncloaking a window being destroyed may fail; either way nothing is left hidden
        assert!(!matches!(show_now(), Ok(true)));
    }

    #[test]
    fn a_window_of_another_thread_cannot_be_followed_so_it_shows_at_once() {
        let (made, handle) = std::sync::mpsc::channel();
        let (finish, finished) = std::sync::mpsc::channel::<()>();
        let owner = std::thread::spawn(move || {
            let window = TestWindow::new(WS_OVERLAPPEDWINDOW);
            made.send(window.0).unwrap();
            finished.recv().unwrap();
        });
        let hwnd = handle.recv().unwrap();
        created(hwnd);
        assert!(HIDDEN.get().is_none(), "let go");
        assert!(show_now().is_err(), "the subclass failure is reported");
        assert!(!is_cloaked(hwnd).unwrap(), "not left invisible");
        finish.send(()).unwrap();
        owner.join().unwrap();
    }

    #[test]
    fn a_message_a_hook_must_not_handle_is_passed_on() {
        // SAFETY: a negative code carries no message: `lparam` is never read.
        unsafe { on_message(-1, 0, 0) };
        assert!(HIDDEN.get().is_none());
    }
}

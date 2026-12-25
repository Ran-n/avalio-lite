/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:09:12.422399
+ Revised: 	2026/12/25 16:05:21.439000
*/

//! Bringing another process's window to the front: what a second start of the app does instead of opening.

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GWL_EXSTYLE, GetWindow, GetWindowLongPtrW, GetWindowThreadProcessId, IsIconic,
    IsWindowVisible, SW_RESTORE, SetForegroundWindow, ShowWindow, WS_EX_TOOLWINDOW,
};
use windows_sys::core::BOOL;

/// Brings the main window of `process` to the front, out of the taskbar if it was minimised. False when it
/// shows none.
pub fn bring_forward(process: u32) -> bool {
    let mut search = Search { process, found: None };
    // SAFETY: the callback gets a pointer to `search`, which outlives the call.
    unsafe { EnumWindows(Some(look_at), &raw mut search as LPARAM) };
    let Some(window) = search.found else { return false };
    // SAFETY: a window handle just found; the calls do nothing on one that has gone since.
    unsafe {
        if IsIconic(window) != 0 {
            ShowWindow(window, SW_RESTORE);
        }
        // Windows lets a program the user just started do this; when it doesn't, the taskbar button flashes
        SetForegroundWindow(window);
    }
    true
}

struct Search {
    process: u32,
    found: Option<HWND>,
}

/// Stops the search at the first main window of the process.
unsafe extern "system" fn look_at(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `search` is the pointer `bring_forward` passed, valid during the search.
    let search = unsafe { &mut *(search as *mut Search) };
    let mut process = 0;
    // SAFETY: `window` is the one Windows is listing.
    unsafe { GetWindowThreadProcessId(window, &raw mut process) };
    if process == search.process && is_main(window) {
        search.found = Some(window);
        return 0;
    }
    1
}

/// Visible, owned by no other window, and shown on the taskbar: the window library keeps a helper window that
/// counts as visible, with nothing to see, for as long as the process lives, also while the app is closing.
fn is_main(window: HWND) -> bool {
    // SAFETY: the calls only read, and say no of a window that has gone since.
    unsafe {
        IsWindowVisible(window) != 0
            && GetWindow(window, GW_OWNER).is_null()
            && GetWindowLongPtrW(window, GWL_EXSTYLE) as u32 & WS_EX_TOOLWINDOW == 0
    }
}

#[cfg(test)]
mod tests {
    use std::ptr::{null, null_mut};

    use windows_sys::Win32::Foundation::HWND;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, IsIconic, WS_EX_TOOLWINDOW, WS_MINIMIZE, WS_POPUP, WS_VISIBLE,
    };
    use windows_sys::w;

    /// A window with no size, so nothing shows, destroyed when dropped.
    struct TestWindow(HWND);

    impl TestWindow {
        fn new(extended: u32, style: u32, owner: HWND) -> Self {
            let (menu, instance, data) = (null_mut(), null_mut(), null());
            // SAFETY: a system window class, no menu or data; the thread that makes it destroys it.
            let window = unsafe {
                CreateWindowExW(
                    extended,
                    w!("STATIC"),
                    null(),
                    WS_POPUP | style,
                    0,
                    0,
                    0,
                    0,
                    owner,
                    menu,
                    instance,
                    data,
                )
            };
            assert!(!window.is_null(), "the window was made");
            Self(window)
        }
    }

    impl Drop for TestWindow {
        fn drop(&mut self) {
            // SAFETY: made by this thread in `new`.
            unsafe { DestroyWindow(self.0) };
        }
    }

    /// The helper window of the window library, which stays while the app closes with its own window hidden: a
    /// second start took it for the app, brought it "forward" and ended, and then the first one did too.
    #[test]
    fn regression_a_helper_window_is_not_the_apps() {
        let main = TestWindow::new(0, WS_VISIBLE, null_mut());
        assert!(super::is_main(main.0));
        assert!(!super::is_main(TestWindow::new(WS_EX_TOOLWINDOW, WS_VISIBLE, null_mut()).0), "a helper window");
        assert!(!super::is_main(TestWindow::new(0, WS_VISIBLE, main.0).0), "a dialog of another window");
        assert!(!super::is_main(TestWindow::new(0, 0, null_mut()).0), "a hidden one");
    }

    #[test]
    fn a_window_of_the_process_comes_forward_minimised_or_not() {
        for style in [WS_VISIBLE, WS_VISIBLE | WS_MINIMIZE] {
            let _window = TestWindow::new(0, style, null_mut());
            // another test's window may be the one found, but never none
            assert!(super::bring_forward(std::process::id()));
        }
        let minimised = TestWindow::new(0, WS_VISIBLE | WS_MINIMIZE, null_mut());
        // SAFETY: only reads the state of a window made above.
        assert!(unsafe { IsIconic(minimised.0) } != 0);
    }

    #[test]
    fn a_process_with_no_window_brings_nothing_forward() {
        // no process has this id: they are multiples of four
        assert!(!super::bring_forward(u32::MAX));
    }
}

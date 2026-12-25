/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:09:12.422399
+ Revised: 	2026/12/25 03:50:01.572535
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

    use windows_sys::Win32::UI::WindowsAndMessaging::{
        CreateWindowExW, DestroyWindow, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
    };
    use windows_sys::w;

    /// The helper window of the window library, which stays while the app closes with its own window hidden: a
    /// second start took it for the app, brought it "forward" and ended, and then the first one did too.
    #[test]
    fn regression_a_helper_window_is_not_the_apps() {
        for (style, main) in [(0, true), (WS_EX_TOOLWINDOW, false)] {
            // SAFETY: a system window class, no parent, menu or data; this thread makes and destroys it.
            let found = unsafe {
                let window = CreateWindowExW(
                    style,
                    w!("STATIC"),
                    null(),
                    WS_POPUP | WS_VISIBLE,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    null_mut(),
                    null(),
                );
                assert!(!window.is_null(), "the window was made");
                let found = super::is_main(window);
                DestroyWindow(window);
                found
            };
            assert_eq!(found, main, "extended style {style:#x}");
        }
    }

    #[test]
    fn a_process_with_no_window_brings_nothing_forward() {
        // no process has this id: they are multiples of four
        assert!(!super::bring_forward(u32::MAX));
    }
}

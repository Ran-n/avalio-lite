/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:09:12.422399
+ Revised: 	2026/12/24 23:02:58.607217
*/

//! Bringing another process's window to the front: what a second start of the app does instead of opening.

use windows_sys::Win32::Foundation::{HWND, LPARAM};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GW_OWNER, GetWindow, GetWindowThreadProcessId, IsIconic, IsWindowVisible, SW_RESTORE,
    SetForegroundWindow, ShowWindow,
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

/// Stops the search at the first visible window of the process that no other window owns.
unsafe extern "system" fn look_at(window: HWND, search: LPARAM) -> BOOL {
    // SAFETY: `search` is the pointer `bring_forward` passed, valid during the search.
    let search = unsafe { &mut *(search as *mut Search) };
    let mut process = 0;
    // SAFETY: `window` is the one Windows is listing.
    let is_main = unsafe {
        GetWindowThreadProcessId(window, &raw mut process);
        IsWindowVisible(window) != 0 && GetWindow(window, GW_OWNER).is_null()
    };
    if is_main && process == search.process {
        search.found = Some(window);
        return 0;
    }
    1
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_process_with_no_window_brings_nothing_forward() {
        // no process has this id: they are multiples of four
        assert!(!super::bring_forward(u32::MAX));
    }
}

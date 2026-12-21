/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/21 10:42:18.386593
+ Revised: 	2026/12/21 11:20:27.924102
*/

//! Keeping a window off the screen while it is still drawn: a cloaked window is composed and painted
//! as usual but not shown, nor in the taskbar or Alt+Tab, until it is uncloaked.

use std::io;

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::Graphics::Dwm::{DWMWA_CLOAK, DWMWA_CLOAKED, DwmGetWindowAttribute, DwmSetWindowAttribute};
use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;

/// Cloaks (`true`) or uncloaks the top-level window `hwnd` of this process.
#[expect(clippy::fn_params_excessive_bools, reason = "the state being set, not a switch between two behaviours")]
pub fn set_cloaked(hwnd: isize, cloaked: bool) -> io::Result<()> {
    let value = i32::from(cloaked);
    // SAFETY: a window handle and a BOOL of the size given.
    let result = unsafe {
        DwmSetWindowAttribute(hwnd as HWND, DWMWA_CLOAK as u32, (&raw const value).cast(), size_of::<i32>() as u32)
    };
    if result < 0 { Err(io::Error::from_raw_os_error(result)) } else { Ok(()) }
}

/// Whether the window `hwnd` is cloaked, by this process or by Windows.
pub fn is_cloaked(hwnd: isize) -> io::Result<bool> {
    let mut cloaked: u32 = 0;
    // SAFETY: a window handle and a u32 of the size given to fill.
    let result = unsafe {
        DwmGetWindowAttribute(hwnd as HWND, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), size_of::<u32>() as u32)
    };
    if result < 0 { Err(io::Error::from_raw_os_error(result)) } else { Ok(cloaked != 0) }
}

/// Whether the window `hwnd` is shown (cloaked or not): what it draws then reaches its surface.
pub fn is_shown(hwnd: isize) -> bool {
    // SAFETY: any window handle; a stale one answers false.
    unsafe { IsWindowVisible(hwnd as HWND) != 0 }
}

#[cfg(test)]
mod tests {
    use super::{is_cloaked, is_shown, set_cloaked};
    use crate::wide;
    use windows_sys::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, WS_OVERLAPPED};

    /// A top-level window of this test, never shown; destroyed on drop.
    struct Hidden(isize);

    impl Hidden {
        fn new() -> Self {
            let class = wide("STATIC");
            // SAFETY: a system window class, no parent, no menu, no creation data.
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    std::ptr::null(),
                    WS_OVERLAPPED,
                    0,
                    0,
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
    }

    impl Drop for Hidden {
        fn drop(&mut self) {
            // SAFETY: the window this test created.
            unsafe { DestroyWindow(self.0 as _) };
        }
    }

    #[test]
    fn a_window_is_cloaked_and_uncloaked() {
        let window = Hidden::new();
        assert!(!is_shown(window.0), "created hidden");
        assert!(!is_cloaked(window.0).unwrap());
        set_cloaked(window.0, true).unwrap();
        assert!(is_cloaked(window.0).unwrap());
        set_cloaked(window.0, false).unwrap();
        assert!(!is_cloaked(window.0).unwrap());
    }

    #[test]
    fn a_window_that_is_gone_is_an_error() {
        let gone = Hidden::new().0;
        assert!(is_cloaked(gone).is_err());
        assert!(set_cloaked(gone, true).is_err());
        assert!(!is_shown(gone));
    }
}

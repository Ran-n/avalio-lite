/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.405133
+ Revised: 	2026/12/10 00:00:09.893315
*/

//! Which window is active: bringing the app's to the front (Windows refuses a plain
//! `SetForegroundWindow` from a background process, so the test borrows the active window's input
//! queue for the call), and `OtherWindow`, a plain window of the test's own that is put in front of
//! the app for the first-click test, on a thread of its own that answers its messages.

use std::sync::mpsc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::Threading::{AttachThreadInput, GetCurrentThreadId};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    BringWindowToTop, CreateWindowExW, DestroyWindow, DispatchMessageW, GetForegroundWindow, GetMessageW,
    GetWindowThreadProcessId, IsIconic, MSG, PostThreadMessageW, SW_RESTORE, SetForegroundWindow, ShowWindow,
    TranslateMessage, WM_QUIT, WS_OVERLAPPEDWINDOW, WS_VISIBLE,
};

/// How long Windows may take to make a window the active one, and how often it is asked.
const FRONT_WAIT: Duration = Duration::from_secs(2);
const FRONT_ATTEMPTS: u32 = 3;

/// The active window.
pub fn foreground() -> HWND {
    // SAFETY: a plain query.
    unsafe { GetForegroundWindow() }
}

/// Makes `hwnd` the active window, or stops the test: nothing is sent to a window behind another.
pub fn bring(hwnd: HWND) {
    for _ in 0..FRONT_ATTEMPTS {
        ask_for_front(hwnd);
        let deadline = Instant::now() + FRONT_WAIT;
        while Instant::now() < deadline {
            if foreground() == hwnd {
                return;
            }
            std::thread::sleep(Duration::from_millis(20));
        }
    }
    panic!("Windows wouldn't bring the window to the front (the active one is {:?}): nothing was sent", foreground());
}

fn ask_for_front(hwnd: HWND) {
    // SAFETY: plain window and thread calls on handles Windows gave; the input queues are attached
    // only for the call and detached again.
    unsafe {
        let mine = GetCurrentThreadId();
        let theirs = GetWindowThreadProcessId(GetForegroundWindow(), std::ptr::null_mut());
        let attached = theirs != 0 && theirs != mine && AttachThreadInput(mine, theirs, 1) != 0;
        if IsIconic(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        }
        BringWindowToTop(hwnd);
        SetForegroundWindow(hwnd);
        if attached {
            AttachThreadInput(mine, theirs, 0);
        }
    }
}

/// A small window of the test's own, shown at `(x, y)` and made the active one.
pub struct OtherWindow {
    hwnd: HWND,
    thread_id: u32,
    thread: Option<JoinHandle<()>>,
}

impl OtherWindow {
    pub fn open(x: i32, y: i32) -> Self {
        let (sender, receiver) = mpsc::channel();
        let thread = std::thread::spawn(move || {
            let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
            let title: Vec<u16> = "avalio-lite test: another window\0".encode_utf16().collect();
            // SAFETY: a window of the system STATIC class, owned and destroyed by this thread.
            let hwnd = unsafe {
                CreateWindowExW(
                    0,
                    class.as_ptr(),
                    title.as_ptr(),
                    WS_OVERLAPPEDWINDOW | WS_VISIBLE,
                    x,
                    y,
                    320,
                    120,
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null_mut(),
                    std::ptr::null(),
                )
            };
            // SAFETY: a plain query.
            sender.send((hwnd as usize, unsafe { GetCurrentThreadId() })).expect("the test waits for the window");
            pump_until_quit();
            // SAFETY: the window this thread created.
            unsafe { DestroyWindow(hwnd) };
        });
        let (hwnd, thread_id) = receiver.recv().expect("the window's thread starts");
        let hwnd = hwnd as HWND;
        assert!(!hwnd.is_null(), "the other window wasn't created");
        let window = Self { hwnd, thread_id, thread: Some(thread) };
        bring(window.hwnd);
        window
    }

    pub fn hwnd(&self) -> HWND {
        self.hwnd
    }
}

/// Answers the window's messages (Windows sends it some when another window becomes active) until
/// the thread is asked to quit.
fn pump_until_quit() {
    // SAFETY: a zeroed MSG is a valid buffer for GetMessageW.
    let mut message: MSG = unsafe { std::mem::zeroed() };
    // SAFETY: the standard message loop on this thread's queue.
    while unsafe { GetMessageW(&mut message, std::ptr::null_mut(), 0, 0) } > 0 {
        // SAFETY: as above, on a message GetMessageW filled.
        unsafe {
            TranslateMessage(&message);
            DispatchMessageW(&message);
        }
    }
}

impl Drop for OtherWindow {
    fn drop(&mut self) {
        // SAFETY: asks the window's own thread to leave its loop; it destroys the window itself.
        unsafe { PostThreadMessageW(self.thread_id, WM_QUIT, 0, 0) };
        if let Some(thread) = self.thread.take()
            && thread.join().is_err()
            && !std::thread::panicking()
        {
            panic!("the other window's thread failed");
        }
    }
}

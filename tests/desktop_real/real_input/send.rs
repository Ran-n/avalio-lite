/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.473233
+ Revised: 	2026/12/10 00:00:09.953898
*/

//! The real input itself, through `SendInput`: the cursor moved to a screen point, the left button,
//! the wheel, keys by their virtual-key code, and text by its characters (so the keyboard layout
//! doesn't matter). `let_go` releases anything still held when a test ends.

use windows_sys::Win32::Foundation::POINT;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{
    GetAsyncKeyState, INPUT, INPUT_0, INPUT_KEYBOARD, INPUT_MOUSE, KEYBDINPUT, KEYEVENTF_KEYUP, KEYEVENTF_UNICODE,
    MOUSEEVENTF_ABSOLUTE, MOUSEEVENTF_LEFTDOWN, MOUSEEVENTF_LEFTUP, MOUSEEVENTF_MOVE, MOUSEEVENTF_VIRTUALDESK,
    MOUSEEVENTF_WHEEL, MOUSEINPUT, SendInput, VK_CONTROL, VK_LBUTTON, VK_MENU, VK_SHIFT,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetSystemMetrics, SM_CXVIRTUALSCREEN, SM_CYVIRTUALSCREEN, SM_XVIRTUALSCREEN, SM_YVIRTUALSCREEN, WHEEL_DELTA,
};

/// The keys a test may hold down: let go of when it ends.
const HELD_KEYS: [u16; 3] = [VK_CONTROL, VK_SHIFT, VK_MENU];

/// Moves the cursor to the screen point `at`.
pub fn move_to(at: POINT) {
    // SAFETY: plain queries of the virtual screen's bounds.
    let (left, top, width, height) = unsafe {
        (
            GetSystemMetrics(SM_XVIRTUALSCREEN),
            GetSystemMetrics(SM_YVIRTUALSCREEN),
            GetSystemMetrics(SM_CXVIRTUALSCREEN),
            GetSystemMetrics(SM_CYVIRTUALSCREEN),
        )
    };
    // absolute moves are in 0..=65535 across the whole virtual screen
    let scale =
        |offset: i32, size: i32| ((i64::from(offset) * 65535 + i64::from(size - 1) / 2) / i64::from(size - 1)) as i32;
    let flags = MOUSEEVENTF_MOVE | MOUSEEVENTF_ABSOLUTE | MOUSEEVENTF_VIRTUALDESK;
    send(mouse(scale(at.x - left, width), scale(at.y - top, height), 0, flags));
}

/// The left button pressed where the cursor is.
pub fn button_down() {
    send(mouse(0, 0, 0, MOUSEEVENTF_LEFTDOWN));
}

/// The left button let go where the cursor is.
pub fn button_up() {
    send(mouse(0, 0, 0, MOUSEEVENTF_LEFTUP));
}

/// The wheel turned by `notches`, where the cursor is.
pub fn wheel(notches: i32) {
    send(mouse(0, 0, (notches * WHEEL_DELTA as i32).cast_unsigned(), MOUSEEVENTF_WHEEL));
}

/// The key `virtual_key` pressed.
pub fn key_down(virtual_key: u16) {
    send(keyboard(virtual_key, 0, 0));
}

/// The key `virtual_key` let go.
pub fn key_up(virtual_key: u16) {
    send(keyboard(virtual_key, 0, KEYEVENTF_KEYUP));
}

/// Each character of `text`, pressed and let go.
pub fn text(text: &str) {
    for unit in text.encode_utf16() {
        send(keyboard(0, unit, KEYEVENTF_UNICODE));
        send(keyboard(0, unit, KEYEVENTF_UNICODE | KEYEVENTF_KEYUP));
    }
}

/// Lets go of the left button and of Ctrl, Shift and Alt if any is still down: a test that failed
/// half-way must not leave the user's keyboard or mouse held.
pub fn let_go() {
    // SAFETY: a plain query of the key's state.
    let is_down = |key: u16| unsafe { GetAsyncKeyState(i32::from(key)) } < 0;
    if is_down(VK_LBUTTON) {
        button_up();
    }
    HELD_KEYS.into_iter().filter(|&key| is_down(key)).for_each(key_up);
}

fn mouse(dx: i32, dy: i32, data: u32, flags: u32) -> INPUT {
    let mi = MOUSEINPUT { dx, dy, mouseData: data, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_MOUSE, Anonymous: INPUT_0 { mi } }
}

fn keyboard(virtual_key: u16, scan: u16, flags: u32) -> INPUT {
    let ki = KEYBDINPUT { wVk: virtual_key, wScan: scan, dwFlags: flags, time: 0, dwExtraInfo: 0 };
    INPUT { r#type: INPUT_KEYBOARD, Anonymous: INPUT_0 { ki } }
}

/// Sends one event; Windows refusing it (another desktop, a UAC prompt in front) fails the test.
fn send(input: INPUT) {
    // SAFETY: one INPUT, of the size Windows expects.
    let sent = unsafe { SendInput(1, &input, size_of::<INPUT>() as i32) };
    assert_eq!(sent, 1, "Windows refused the input: {}", std::io::Error::last_os_error());
    // let the event reach the window before the next one, as a person's input would
    std::thread::sleep(std::time::Duration::from_millis(2));
}

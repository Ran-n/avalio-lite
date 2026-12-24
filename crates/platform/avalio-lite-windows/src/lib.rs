/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.459006
+ Revised: 	2026/12/24 23:02:29.606563
*/

//! Every Win32 call the app makes, each wrapped in a small function named after what it does: reading
//! and writing registry values (`registry`), starting a program with administrator rights
//! (`elevation`), keeping a window off the screen while it is drawn (`cloak`) until its first paint
//! (`first_paint`), bringing another process's window to the front (`foreground`), opening a file or link with its default program and reaching the terminal
//! (`shell`), and the screens' work areas (`screen`). When to call them is decided where they are
//! used. Off Windows the crate is empty.

#[cfg(windows)]
pub mod cloak;
#[cfg(windows)]
pub mod elevation;
#[cfg(windows)]
pub mod first_paint;
#[cfg(windows)]
pub mod foreground;
#[cfg(windows)]
pub mod registry;
#[cfg(windows)]
pub mod screen;
#[cfg(windows)]
pub mod shell;

/// `text` as a NUL-terminated UTF-16 string, as the `W` functions take it.
#[cfg(windows)]
fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

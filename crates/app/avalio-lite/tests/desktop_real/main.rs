/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.169895
+ Revised: 	2026/12/10 00:00:09.672949
*/

//! What only the real mouse and keyboard can prove: the gestures where Windows or Slint reads the
//! real input rather than the message the desktop tests post (the title bar's move loop, the border's
//! resize, the wheel at the real cursor, the physical Ctrl key, a real drag and hover, Tab, and the
//! first click on a window that isn't active).
//!
//! They take over the mouse and keyboard while they run, so neither `cargo test` nor
//! `cargo test -- --ignored` runs them (Cargo.toml: `test = false`). Run them on purpose, and leave
//! the computer alone until they end:
//!   cargo test --test desktop_real -- --ignored --test-threads=1
//! The window is shown for these tests whatever `AVALIO_LITE_SHOW_TEST_WINDOW` says. Every key and
//! click first checks that the app's window is in front and under the cursor, and stops the test
//! otherwise, so nothing lands in another program; each test puts the cursor and the clipboard back.

#[path = "../common/mod.rs"]
mod common;
#[path = "../desktop_support/mod.rs"]
mod desktop_support;
#[expect(dead_code, reason = "the desktop tests' fixtures, of which these tests use only a few")]
#[path = "../desktop/fixtures.rs"]
mod fixtures;

mod real_input;

mod first_click;
mod sheet_keys;
mod sheet_mouse;
mod window_frame;

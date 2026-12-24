/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.307465
+ Revised: 	2026/12/10 11:31:53.995790
*/

//! The window's frame, which Windows itself moves and resizes: a drag on the title bar or on the
//! bottom-right corner runs Windows' own move or size loop, which follows the real cursor. A posted
//! button message on the frame starts no loop, so only real input proves these, and that the place
//! and size the user left are the ones saved for the next start. (The driver places the window afresh
//! at each start, for its screenshots, so the restoring itself is checked by `tests/placement.rs`.)

use windows_sys::Win32::Foundation::{POINT, RECT};

use avalio_lite_config::WindowPlace;

use crate::desktop_support::{self, App};
use crate::fixtures::{config, with_sample_class};
use crate::real_input::RealInput;
use crate::real_input::frame::{caption_point, corner_point, outer};
use avalio_lite_state::test_support::Fixture;

/// How far the tests drag, in physical pixels: clear of Snap, which only acts at a screen's edges.
const MOVE: (i32, i32) = (60, 40);
const GROW: (i32, i32) = (80, 60);
/// The window's logical size before the gesture: room to move and grow it on any screen.
const START: (u32, u32) = (1000, 680);
/// Windows rounds a moved or sized window to whole pixels at the screen's scale.
const TOLERANCE: i32 = 2;

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn the_title_bar_drag_moves_the_window_and_its_place_is_saved() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    app.resize(START.0, START.1);
    let input = RealInput::take(&app);
    let before = outer(input.hwnd());
    let grip = caption_point(input.hwnd());
    input.drag(grip, POINT { x: grip.x + MOVE.0, y: grip.y + MOVE.1 });
    app.settle();
    let after = outer(input.hwnd());
    assert_near((after.left - before.left, after.top - before.top), MOVE, "moved by the drag");
    assert_near(size(after), size(before), "a move keeps the size");
    drop(input);
    app.quit();
    let saved = saved_place(&fixture);
    assert_near((saved.x, saved.y), (after.left, after.top), "the place it was left at is saved");
}

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn the_corner_drag_resizes_the_window_and_its_size_is_saved() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    app.resize(START.0, START.1);
    let input = RealInput::take(&app);
    let before = outer(input.hwnd());
    let grip = corner_point(input.hwnd());
    input.drag(grip, POINT { x: grip.x + GROW.0, y: grip.y + GROW.1 });
    app.settle();
    let after = outer(input.hwnd());
    let grown = (size(after).0 - size(before).0, size(after).1 - size(before).1);
    assert_near(grown, GROW, "grown by the drag");
    assert_near((after.left, after.top), (before.left, before.top), "the top-left corner stays");
    let (width, height) = app.window.client_size();
    let content = ((f64::from(width) / app.scale).round() as i32, (f64::from(height) / app.scale).round() as i32);
    drop(input);
    app.quit();
    let saved = saved_place(&fixture);
    assert_near((saved.width as i32, saved.height as i32), content, "the size it was left at is saved");
}

/// The window's place as the app saved it on closing.
fn saved_place(fixture: &Fixture) -> WindowPlace {
    let config = fixture.store().load().unwrap().expect("the settings were saved");
    config.preferences.window.expect("the window's place was saved")
}

fn size(rect: RECT) -> (i32, i32) {
    (rect.right - rect.left, rect.bottom - rect.top)
}

fn assert_near(found: (i32, i32), wanted: (i32, i32), what: &str) {
    let close = (found.0 - wanted.0).abs() <= TOLERANCE && (found.1 - wanted.1).abs() <= TOLERANCE;
    assert!(close, "{what}: {found:?}, not {wanted:?}");
}

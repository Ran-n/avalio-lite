/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.274745
+ Revised: 	2026/12/24 03:18:53.316942
*/

//! The sheet under the real mouse: the wheel, which Windows sends to the active window and Slint
//! applies at the real cursor; a header and a group's band dragged with the button really held; and
//! a header under the real cursor, which Windows draws with the hand cursor Slint asked for. Posted
//! messages reach Slint's handlers directly, so they can't show what Windows and Slint do with the
//! real cursor and button state.

use windows_sys::Win32::UI::WindowsAndMessaging::{CURSORINFO, GetCursorInfo, IDC_HAND, LoadCursorW};

use crate::desktop_support::pixels::{Image, Rect, Rgb};
use crate::desktop_support::{self, App, ThemeColours};
use crate::fixtures::{MOVED, column_titles, config, with_group, with_sample_class};
use crate::real_input::RealInput;

/// A window short enough that the sample's rows don't all fit, so the sheet can scroll.
const SHORT: (u32, u32) = (1000, 330);

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn the_wheel_over_the_sheet_scrolls_it() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    app.minimum(SHORT.0, SHORT.1);
    app.resize(SHORT.0, SHORT.1);
    let input = RealInput::take(&app);
    assert!(app.locate("Uxía Fernández, Exam 1").is_empty(), "the last row starts below the window's edge");
    let over = input.middle_of(app.located("Ana Pérez, Exam 1"));
    // a capture waits for the resized window to be drawn: until then a turn of the wheel is lost, which
    // takes longer than `resize` waits on a machine without a graphics card
    app.window.capture();
    input.wheel(over, -3);
    app.settle();
    assert!(!app.locate("Uxía Fernández, Exam 1").is_empty(), "the wheel under the cursor scrolled the last row in");
    drop(input);
    app.quit();
}

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn a_header_dragged_with_the_real_mouse_moves_its_column() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    let input = RealInput::take(&app);
    let from = input.middle_of(app.located("Surname"));
    // from the middle of Surname (210px wide) to past the middle of Exam 1 (128px), just after it
    let to = windows_sys::Win32::Foundation::POINT { x: from.x + ((105.0 + 100.0) * app.scale) as i32, y: from.y };
    input.drag(from, to);
    app.settle();
    assert_eq!(column_titles(&app.state()), MOVED, "the real drag moved Surname after Exam 1");
    drop(input);
    app.quit();
}

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn a_group_s_band_dragged_with_the_real_mouse_moves_its_block() {
    let _turn = desktop_support::turn();
    let fixture = with_group();
    let mut app = App::start_shown(&config(&fixture), "en");
    let input = RealInput::take(&app);
    let from = input.middle_of(app.located("Group"));
    let exam = app.located("Exam 1");
    // the band dropped over the right half of Exam 1: its whole block goes after it
    let to = input.on_screen(((exam.x + exam.width * 3 / 4) as i32, (exam.y + exam.height / 2) as i32));
    input.drag(from, to);
    app.settle();
    let titles = column_titles(&app.state());
    let at = |title: &str| titles.iter().position(|shown| shown == title).unwrap();
    assert!(at("Exam 1") < at("Group 1") && at("Group 1") + 1 == at("Group"), "the block moved whole: {titles:?}");
    drop(input);
    app.quit();
}

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn a_header_under_the_real_cursor_lights_up_and_shows_the_hand() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    let input = RealInput::take(&app);
    let hover = ThemeColours::load().get("line", app.state()["dark"] == true);
    let header = app.located("Exam 1");
    input.hover(input.middle_of(app.located("Ana Pérez, Lab report")));
    app.settle();
    // the window's own picture: `App::capture` tells the app the mouse left, which ends a hover
    assert!(share_of(&app.window.capture(), header, hover) < 0.2, "not lit before the cursor is on it");
    input.hover(input.middle_of(header));
    app.settle();
    assert!(share_of(&app.window.capture(), header, hover) > 0.5, "lit under the cursor");
    assert!(cursor_is_the_hand(), "Windows shows the hand over a header");
    drop(input);
    app.quit();
}

/// The share of `area`'s pixels that are `colour`.
fn share_of(image: &Image, area: Rect, colour: Rgb) -> f64 {
    let pixels = (area.y..area.y + area.height).flat_map(|y| (area.x..area.x + area.width).map(move |x| (x, y)));
    let matching = pixels.clone().filter(|&(x, y)| image.pixel(x, y).near(colour, 6)).count();
    matching as f64 / pixels.count() as f64
}

/// Whether the cursor Windows shows now is the system's hand.
fn cursor_is_the_hand() -> bool {
    let mut info = CURSORINFO { cbSize: size_of::<CURSORINFO>() as u32, ..unsafe { std::mem::zeroed() } };
    // SAFETY: a CURSORINFO with its size set, to fill; and the shared system hand cursor.
    unsafe { GetCursorInfo(&mut info) != 0 && info.hCursor == LoadCursorW(std::ptr::null_mut(), IDC_HAND) }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 14:38:03.993460
+ Revised: 	2026/12/24 23:02:12.009807
*/

//! The smallest real-world screen (1366×768 at 125 %, taskbar out: 1092×582 logical, where the app
//! opens maximised with its minimum lowered): every screen's controls stay reachable, and the sheet,
//! its column panel, Settings and the lock screen each fit.

use crate::desktop_support::{self, App};
use avalio_lite_state::test_support::Fixture;

use super::fixtures::{PANEL_CONTROLS, PIN, config, relative_paths, with_sample_class};
use super::screens::assert_on_screen;

const SMALL: (u32, u32) = (1092, 582);

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_sheet_fits_a_small_screen() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    app.minimum(SMALL.0, SMALL.1);
    app.resize(SMALL.0, SMALL.1);
    app.theme(false);
    let image = app.snapshot(&format!("sheet-light-{}x{}", SMALL.0, SMALL.1));
    assert_eq!(
        (image.width, image.height),
        (app.px(SMALL.0 as f64), app.px(SMALL.1 as f64)),
        "the window took the size"
    );
    for control in ["+ Add column", "More actions", "Settings"] {
        assert_on_screen(&image, app.located(control), control);
    }
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_column_panel_fits_a_small_screen() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    app.minimum(SMALL.0, SMALL.1);
    app.resize(SMALL.0, SMALL.1);
    app.theme(false);
    app.click("Exam 1");
    let image = app.capture();
    for control in PANEL_CONTROLS.iter().chain(&["Bonus test"]) {
        assert_on_screen(&image, app.located(control), control);
    }
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_settings_page_fits_a_small_screen() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    app.minimum(SMALL.0, SMALL.1);
    app.resize(SMALL.0, SMALL.1);
    app.theme(false);
    app.click("Settings");
    let image = app.snapshot(&format!("settings-light-{}x{}", SMALL.0, SMALL.1));
    for control in ["Light", "Dark", "Language: English"] {
        assert_on_screen(&image, app.located(control), control);
    }
    app.scroll_main(-10);
    let image = app.capture();
    assert_on_screen(&image, app.located("Encrypt with this PIN"), "Encrypt with this PIN");
    app.show_folder_cards("Database: Move…", "Logs: Move…");
    let image = app.capture();
    assert_on_screen(&image, app.located("Open another database…"), "Open another database…");
    for button in ["Database: Move…", "Logs: Move…"] {
        assert_on_screen(&image, app.located(button), button);
    }
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_lock_screen_fits_a_small_screen() {
    let _turn = desktop_support::turn();
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin(PIN, PIN).unwrap();
    state.shutdown();
    relative_paths(&fixture);
    let mut app = App::start(&config(&fixture), "en");
    app.minimum(SMALL.0, SMALL.1);
    app.resize(SMALL.0, SMALL.1);
    let image = app.capture();
    for key in ["1", "5", "9", "0", "Letters", "Erase", "Unlock", "Forgot the PIN?"] {
        assert_on_screen(&image, app.located(key), key);
    }
    app.quit();
}

/// 1366×768 at 150 %, with the taskbar and title bar out.
const SMALLEST: (u32, u32) = (910, 470);

/// The lock and setup cards are taller than this window: they scroll, and their last buttons are reached.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_lock_and_setup_cards_scroll_on_the_smallest_screen() {
    let _turn = desktop_support::turn();
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin(PIN, PIN).unwrap();
    state.shutdown();
    relative_paths(&fixture);
    let mut app = App::start(&config(&fixture), "en");
    app.minimum(SMALLEST.0, SMALLEST.1);
    app.resize(SMALLEST.0, SMALLEST.1);
    app.theme(false);
    app.scroll_main(-10);
    let image = app.snapshot(&format!("lock-light-{}x{}", SMALLEST.0, SMALLEST.1));
    assert_on_screen(&image, app.located("Forgot the PIN?"), "Forgot the PIN?");
    app.click("Forgot the PIN?");
    app.scroll_main(-10);
    let image = app.capture();
    for button in ["Create database", "Back to the lock screen"] {
        assert_on_screen(&image, app.located(button), button);
    }
    app.quit();
}

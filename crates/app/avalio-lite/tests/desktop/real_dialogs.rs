/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 14:38:03.179649
+ Revised: 	2026/12/24 23:02:11.739331
*/

//! The app as users run it: the shipped exe, its real folder dialog and the real close button. It is the
//! one test whose window shows on the screen, for the few seconds it runs.

use std::time::Duration;

use crate::desktop_support::real_app::RealApp;
use crate::desktop_support::{self, ThemeColours};
use avalio_lite_state::test_support::Fixture;

/// How long the start is watched: past the first frame, which comes well within it.
const START_WATCHED: Duration = Duration::from_secs(3);

/// How long a closed dialog may take to go, and how often it is told to close meanwhile.
const DIALOG_CLOSE_WAIT: Duration = Duration::from_secs(10);

/// The app as users run it: `main`, `app::run` and the real Windows dialogs, which every other test
/// replaces. Tab to the first-run screen's "Browse…", press it, close the folder dialog that opens,
/// then close the window: the app must quit cleanly.
///
/// The one test whose window shows on the screen: it runs the shipped exe, which has no test
/// driver to keep its window hidden (Windows lets only the window's own process cloak it), and
/// the real folder dialog it opens. It is over in a few seconds.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_real_dialogs_open_and_close() {
    let _turn = desktop_support::turn();
    let fixture = Fixture::new();
    let app = RealApp::start(&fixture.path("config"), fixture.root.path());
    app.click_browse_for_database();
    let dialog = app.folder_dialog().expect("the folder dialog opens");
    assert!(app.owns(&dialog), "the dialog stays in front of the window, which waits for its answer");
    assert!(
        app.close_dialog(&dialog, DIALOG_CLOSE_WAIT),
        "closing it cancels it (still open after {DIALOG_CLOSE_WAIT:?})"
    );
    let status = app.close_window();
    assert!(status.success(), "a cancelled dialog and the close button quit cleanly: {status}");
}

/// Windows showed the shipped exe's window before its first frame was on it: for a moment it was
/// unpainted, a white flash before a dark look. Every look at the window while it is on the screen
/// must already show the dark canvas; while it is cloaked anything goes.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn regression_the_window_shows_only_once_its_first_frame_is_drawn() {
    let _turn = desktop_support::turn();
    let colours = ThemeColours::load();
    let fixture = Fixture::new();
    let config = fixture.path("config");
    std::fs::create_dir_all(&config).unwrap();
    let missing = fixture.path("missing").display().to_string();
    let settings =
        format!("database_path = '{missing}\\x.db'\nlog_dir = '{missing}'\n\n[preferences]\ntheme = \"dark\"\n");
    std::fs::write(config.join("config.toml"), settings).unwrap();
    let (app, looks) = RealApp::start_watched(&config, fixture.root.path(), START_WATCHED);
    let shown: Vec<_> = looks.iter().filter(|(cloaked, _)| !cloaked).map(|(_, image)| image).collect();
    assert!(!shown.is_empty(), "the window came on the screen");
    for (index, image) in shown.iter().enumerate() {
        let corner = image.pixel(8, image.height - 8);
        assert!(corner.near(colours.get("canvas", true), 12), "look {index} on the screen showed {corner:?}");
    }
    assert!(app.close_window().success());
}

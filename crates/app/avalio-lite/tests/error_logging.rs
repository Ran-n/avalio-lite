/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 15:53:07.102653
+ Revised: 	2026/12/24 15:02:36.839250
*/

//! Error paths must reach the log at the right level, not just the screen. The app's own logger
//! is installed, pointed at a scratch folder, and read back after each action.

mod common;

use std::fs;
use std::sync::Mutex;

use avalio_lite::app;
use avalio_lite_licence::{test_support::FakeLicence, test_support::KEY, test_support::Mode};
use avalio_lite_logging::LOG_FILE_NAME;
use avalio_lite_logging::{self as logging, FileLogger};
use avalio_lite_state::Startup;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::{Gradebook, Licence};
use avalio_lite_ui_texts::Language;
use common::Ui;
use slint::ComponentHandle;

/// The logger is process-wide, so tests that read it take turns.
static LOG_LOCK: Mutex<()> = Mutex::new(());

/// Runs `action` with the app's logger writing to a fresh folder, and returns what it logged.
fn logged(action: impl FnOnce()) -> String {
    let _turn = LOG_LOCK.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    let logger: &'static FileLogger = logging::install();
    let dir = tempfile::tempdir().unwrap();
    logger.open(dir.path()).unwrap();
    action();
    logger.close();
    fs::read_to_string(dir.path().join(LOG_FILE_NAME)).unwrap_or_default()
}

fn has_line(log: &str, level: &str, target: &str, text: &str) -> bool {
    log.lines().any(|line| line.contains(&format!("[{level:<8}] {target}:")) && line.contains(text))
}

#[test]
fn an_unreadable_settings_file_is_a_warning() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.path("config")).unwrap();
    fs::write(fixture.store().path(), "not = [valid").unwrap();
    let log = logged(|| {
        fixture.state().start();
    });
    assert!(has_line(&log, "WARN", "avalio_lite_state", "settings file unreadable"), "{log}");
}

#[test]
fn a_missing_database_is_a_warning() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    fs::remove_file(fixture.database()).unwrap();
    let log = logged(|| {
        fixture.state().start();
    });
    assert!(has_line(&log, "WARN", "avalio_lite_state", "database missing"), "{log}");
}

#[test]
fn a_database_that_cannot_be_read_is_an_error() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let _held = avalio_lite_storage::test_support::hold_exclusively(&fixture.database());
    let log = logged(|| {
        let startup = fixture.state().start();
        assert!(matches!(startup, Startup::NeedsSetup(_)));
    });
    assert!(has_line(&log, "ERROR", "avalio_lite_state", "could not read the database"), "{log}");
}

#[test]
fn a_failed_sheet_action_is_a_warning_naming_the_action() {
    let log = logged(|| {
        let ui = Ui::with_database();
        ui.session.window.global::<Gradebook>().invoke_create_class("".into());
    });
    assert!(has_line(&log, "WARN", "avalio_lite_ui_gradebook", "create class failed"), "{log}");
}

#[test]
fn an_unknown_language_from_the_picker_is_an_error() {
    let log = logged(|| {
        let ui = Ui::with_database();
        ui.session.window.invoke_choose_language("xx".into());
    });
    assert!(has_line(&log, "ERROR", "avalio_lite::app::settings", "unknown language code \"xx\""), "{log}");
}

#[test]
fn a_failed_unlock_other_than_a_wrong_pin_is_an_error() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin("2468", "2468").unwrap();
    state.shutdown();
    let log = logged(|| {
        let ui = Ui::open(fixture);
        // another program has the file open exclusively, so it can't be opened at all
        let _held = avalio_lite_storage::test_support::hold_exclusively(&ui.fixture.database());
        ui.session.window.invoke_unlock("2468".into());
        assert!(!ui.session.window.get_unlock_error().is_empty(), "the lock screen says so too");
    });
    assert!(has_line(&log, "ERROR", "avalio_lite_ui_lock", "unlocking failed"), "{log}");
}

/// A wrong PIN, and a try that has to wait, are the user's doing and no error of the app's.
#[test]
fn wrong_pins_are_warnings_never_errors() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin("2468", "2468").unwrap();
    state.shutdown();
    let log = logged(|| {
        let ui = Ui::open(fixture);
        for _ in 0..6 {
            ui.session.window.invoke_unlock("1111".into());
        }
    });
    assert!(has_line(&log, "WARN", "avalio_lite_lock", "wrong PIN entered (5 in a row)"), "{log}");
    assert!(!log.contains("unlocking failed"), "{log}");
}

/// The pupil view is logged without naming the pupil.
#[test]
fn the_pupil_view_is_logged_without_names() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    avalio_lite_gradebook::test_support::sample_class(state.connection().unwrap());
    state.shutdown();
    let log = logged(|| {
        let ui = Ui::open(fixture);
        let view = ui.session.window.global::<avalio_lite_ui_shared::ui::PupilView>();
        view.invoke_open();
        view.invoke_show_pupil(1);
        view.invoke_back_to_list();
        view.invoke_show_pupil(99);
        view.invoke_leave();
    });
    for (level, text) in
        [("INFO", "pupil view opened"), ("WARN", "no longer in the class"), ("INFO", "pupil view closed")]
    {
        assert!(has_line(&log, level, "avalio_lite_ui_pupil_view", text), "{text}: {log}");
    }
    assert!(!log.contains("Pérez") && !log.contains("Uxía"), "{log}");
}

#[test]
fn a_locked_database_that_is_gone_is_an_error() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin("2468", "2468").unwrap();
    state.shutdown();
    let log = logged(|| {
        let ui = Ui::open(fixture);
        fs::remove_file(ui.fixture.database()).unwrap();
        ui.session.window.invoke_unlock("2468".into());
        assert!(ui.session.window.get_setup_required());
    });
    assert!(has_line(&log, "ERROR", "avalio_lite_ui_lock", "the locked database is gone"), "{log}");
}

#[test]
fn a_refused_pin_change_is_a_warning() {
    let log = logged(|| {
        let ui = Ui::with_database();
        ui.session.window.set_pin_new("12".into());
        ui.session.window.set_pin_repeat("12".into());
        ui.session.window.invoke_set_pin();
    });
    assert!(has_line(&log, "WARN", "avalio_lite_ui_lock", "PIN change failed"), "{log}");
}

#[test]
fn a_failed_move_is_a_warning() {
    let log = logged(|| {
        let ui = Ui::with_database();
        let in_the_way = ui.fixture.path("taken");
        fs::create_dir_all(&in_the_way).unwrap();
        fs::write(in_the_way.join(LOG_FILE_NAME), b"other").unwrap();
        ui.dialogs.pick_folder_next(Some(&in_the_way));
        ui.session.window.invoke_move_logs();
    });
    assert!(has_line(&log, "WARN", "avalio_lite::app::settings", "move logs failed"), "{log}");
}

/// Setting, using, changing and removing a PIN logs what happened, never the PIN itself.
#[test]
fn the_pin_never_reaches_the_log() {
    const FIRST: &str = "583920";
    const SECOND: &str = "746351";
    let log = logged(|| {
        let fixture = Fixture::new();
        let mut state = fixture.set_up();
        state.set_pin(FIRST, FIRST).unwrap();
        assert!(state.lock());
        assert!(state.unlock(SECOND).is_err());
        state.unlock(FIRST).unwrap();
        state.change_pin(FIRST, SECOND, SECOND).unwrap();
        state.remove_pin(SECOND).unwrap();
        state.shutdown();
    });
    assert!(has_line(&log, "INFO", "avalio_lite_state", "database unlocked"), "{log}");
    assert!(!log.contains(FIRST) && !log.contains(SECOND), "{log}");
}

/// The user sees a friendly sentence; the log keeps the system's own details.
#[test]
fn regression_a_friendly_error_still_logs_its_technical_source() {
    let log = logged(|| {
        let ui = Ui::with_database();
        let config_dir = ui.fixture.path("config");
        fs::remove_dir_all(&config_dir).unwrap();
        fs::write(&config_dir, b"in the way").unwrap();
        ui.session.window.invoke_choose_theme(true);
        let shown = ui.session.window.get_error_message();
        assert!(!shown.is_empty() && !shown.contains("os error"), "{shown}");
    });
    let line = log.lines().find(|line| line.contains("saving the theme failed")).expect(&log);
    assert!(line.contains("could not"), "{line}");
}

#[test]
fn a_screen_that_cannot_be_read_is_a_warning_and_the_window_keeps_its_size() {
    let log = logged(|| {
        let ui = Ui::with_database();
        let before = ui.session.window.window().size();
        // a small screen (a CI runner's) has the window maximised already: whatever it was, it stays
        let maximized = ui.session.window.window().is_maximized();
        app::placement::apply_with(&ui.session.window, Err("GetMonitorInfoW failed".to_owned()));
        assert_eq!(ui.session.window.window().size(), before, "Slint's size stays");
        assert_eq!(ui.session.window.window().is_maximized(), maximized, "and so does being maximised");
        assert!(!ui.session.window.get_setup_required(), "the app still shows its sheet");
    });
    assert!(has_line(&log, "WARN", "avalio_lite::app::placement", "couldn't read the screen's work area"), "{log}");
    assert!(log.contains("GetMonitorInfoW failed"), "the failing call is named:\n{log}");
}

#[test]
fn a_licence_that_cannot_be_saved_is_an_error_and_the_key_never_reaches_the_log() {
    let log = logged(|| {
        let fixture = Fixture::new();
        fixture.set_up().shutdown();
        let computer = FakeLicence::new();
        let client = computer.failing_client();
        let ui = Ui::open_licensed(fixture, Language::English, computer, client);
        ui.session.window.global::<Licence>().invoke_activate(KEY.into());
    });
    assert!(has_line(&log, "ERROR", "avalio_lite_ui_licence", "the licence couldn't be saved"), "{log}");
    assert!(!log.contains(KEY) && !log.contains("BRN-"), "{log}");
}

#[test]
fn a_check_that_cannot_reach_the_server_is_a_warning() {
    let log = logged(|| {
        let computer = FakeLicence::activated();
        computer.advance(avalio_lite_licence::test_support::days(31));
        computer.server.set_mode(Mode::Offline);
        let fixture = Fixture::new();
        fixture.set_up().shutdown();
        let client = computer.client();
        let ui = Ui::open_licensed(fixture, Language::English, computer, client);
        ui.session.window.global::<Licence>().invoke_check_again();
    });
    assert!(has_line(&log, "WARN", "avalio_lite_ui_licence", "the licence check couldn't decide"), "{log}");
    assert!(has_line(&log, "INFO", "avalio_lite_ui_licence", "licence screen: Unreachable"), "{log}");
}

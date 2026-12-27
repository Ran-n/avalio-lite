/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:32.281265
+ Revised: 	2026/12/27 21:08:49.946847
*/

//! The lock screen (keypad, wrong PINs, a forgotten PIN), Settings › PIN, and the Ctrl+L
//! lock regressions.

use crate::common::Ui;
use crate::driver::{
    PIN, choose_language, click, english, error_text, gradebook, press_enter, shows, type_into, type_text, with_control,
};
use crate::fixtures::{encrypted, encrypted_fixture, open_pin_settings, seeded, type_pin_on_keypad, unlock, with_keys};
use avalio_lite_config::DATABASE_FILE_NAME;
use avalio_lite_db as db;
use avalio_lite_error::AppError;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::{AppWindow, SetupNotice};
use avalio_lite_ui_texts::{DataMessage, Message};
use avalio_lite_ui_workspace::screens::{Screens, SheetTask};
use slint::Model;
use std::fs;
use std::rc::Rc;

// ---------------------------------------------------------------------------------------------
// Lock screen

#[test]
fn the_keypad_unlocks_with_the_right_pin() {
    let ui = encrypted();
    type_pin_on_keypad(&ui, PIN);
    assert_eq!(ui.session.window.get_unlock_pin(), PIN);
    click(&ui, "Unlock");
    assert!(!ui.session.window.get_locked());
    assert!(ui.session.state.borrow().connection().is_some());
    assert!(ui.session.window.get_unlock_pin().is_empty(), "the PIN isn't kept in the field");
}

#[test]
fn typing_the_pin_and_enter_unlocks() {
    let ui = encrypted();
    type_text(&ui, PIN);
    press_enter(&ui);
    assert!(!ui.session.window.get_locked());
}

#[test]
fn erase_removes_the_last_digit() {
    let ui = encrypted();
    type_pin_on_keypad(&ui, "123");
    click(&ui, "Erase");
    assert_eq!(ui.session.window.get_unlock_pin(), "12");
    for _ in 0..3 {
        click(&ui, "Erase");
    }
    assert_eq!(ui.session.window.get_unlock_pin(), "", "erasing an empty PIN does nothing");
}

#[test]
fn a_wrong_pin_is_reported_and_keeps_the_lock() {
    let ui = encrypted();
    type_pin_on_keypad(&ui, "1111");
    click(&ui, "Unlock");
    assert!(ui.session.window.get_locked());
    assert_eq!(ui.session.window.get_unlock_error(), error_text(&AppError::WrongPin));
    assert!(ui.session.window.get_unlock_pin().is_empty());
}

/// The leave and return callbacks only act when they apply: no database chosen, or none locked.
#[test]
fn leaving_and_returning_to_the_lock_screen_need_a_locked_database() {
    let ui = Ui::open(Fixture::new());
    ui.session.window.invoke_forgot_pin();
    assert_eq!(ui.session.window.get_setup_notice(), SetupNotice::FirstRun, "still the first-run screen");
    drop(ui);
    let ui = seeded();
    ui.session.window.invoke_back_to_lock();
    assert!(!ui.session.window.get_locked(), "nothing is locked, so there is nothing to go back to");
}

/// Was: the lock screen said the file doesn't exist on every try, with no way off it.
#[test]
fn regression_a_database_gone_while_locked_asks_where_it_went() {
    let ui = encrypted();
    fs::remove_file(ui.fixture.database()).unwrap();
    type_pin_on_keypad(&ui, PIN);
    click(&ui, "Unlock");
    let window = &ui.session.window;
    assert!(window.get_setup_required(), "the setup screen replaces the lock screen");
    assert_eq!(window.get_setup_notice(), SetupNotice::DatabaseMissing);
    assert_eq!(window.get_setup_notice_detail(), ui.fixture.database().display().to_string());
    assert!(!ui.fixture.database().exists(), "no empty database was made in its place");
    assert!(shows(&ui, "Create database"));
}

#[test]
fn forgot_the_pin_leaves_the_lock_screen_for_setup_and_can_come_back() {
    let ui = encrypted();
    click(&ui, "Forgot the PIN?");
    let window = &ui.session.window;
    assert!(window.get_setup_required());
    assert_eq!(window.get_setup_notice(), SetupNotice::LeftLocked);
    assert_eq!(window.get_setup_notice_detail(), ui.fixture.database().display().to_string());
    assert!(db::is_encrypted(&ui.fixture.database()).unwrap(), "the locked file is left as it is");
    click(&ui, "Back to the lock screen");
    assert!(!window.get_setup_required());
    assert!(window.get_locked());
    unlock(&ui);
}

#[test]
fn after_forgetting_the_pin_a_new_database_can_be_started_elsewhere() {
    let ui = encrypted();
    click(&ui, "Forgot the PIN?");
    let window = &ui.session.window;
    window.set_setup_database_folder(ui.fixture.path("fresh").display().to_string().into());
    window.set_setup_log_folder(ui.fixture.path("logs").display().to_string().into());
    click(&ui, "Create database");
    assert!(!window.get_setup_required());
    assert!(!window.get_locked(), "the new database has no PIN");
    assert!(!window.get_pin_set());
    let saved = ui.fixture.store().load().unwrap().unwrap();
    assert_eq!(saved.database_path, ui.fixture.path("fresh").join(DATABASE_FILE_NAME));
    assert!(db::is_encrypted(&ui.fixture.database()).unwrap(), "the old file is still there, still encrypted");
}

#[test]
fn back_on_the_lock_screen_does_not_reset_the_wait() {
    let ui = encrypted();
    for _ in 0..5 {
        type_pin_on_keypad(&ui, "1111");
        click(&ui, "Unlock");
    }
    click(&ui, "Forgot the PIN?");
    click(&ui, "Back to the lock screen");
    type_pin_on_keypad(&ui, PIN);
    click(&ui, "Unlock");
    assert!(ui.session.window.get_locked(), "still waiting");
    let error = ui.session.window.get_unlock_error().to_string();
    let waits: Vec<String> = (1..=30).map(|seconds| error_text(&AppError::PinWait { seconds })).collect();
    assert!(waits.contains(&error), "the wait goes on: {error}");
}

#[test]
fn after_five_wrong_pins_even_the_right_one_waits() {
    let ui = encrypted();
    for _ in 0..5 {
        type_pin_on_keypad(&ui, "1111");
        click(&ui, "Unlock");
    }
    let error = ui.session.window.get_unlock_error().to_string();
    assert_eq!(error, error_text(&AppError::PinWait { seconds: 30 }), "the fifth miss starts a wait");
    type_pin_on_keypad(&ui, PIN);
    click(&ui, "Unlock");
    assert!(ui.session.window.get_locked(), "no tries while waiting");
}

#[test]
fn the_sidebar_lock_and_ctrl_l_lock_an_encrypted_database() {
    let ui = encrypted();
    unlock(&ui);
    click(&ui, "Lock (Ctrl+L)");
    assert!(ui.session.window.get_locked());
    assert!(ui.session.state.borrow().connection().is_none());

    unlock(&ui);
    with_control(&ui, "l");
    assert!(ui.session.window.get_locked(), "Ctrl+L locks too");
}

/// The sheet's last message can name a pupil ("The file has "Ana Pérez" twice…"), and the lock screen showed it.
#[test]
fn regression_locking_takes_the_sheets_message_away() {
    let ui = encrypted();
    unlock(&ui);
    ui.session.window.set_error_message("The file has \"Ana Pérez\" twice".into());
    with_keys(&ui, false, "l");
    assert!(ui.session.window.get_locked());
    assert_eq!(ui.session.window.get_error_message(), "");
}

#[test]
fn ctrl_l_without_a_pin_explains_how_to_lock() {
    let ui = seeded();
    assert!(!shows(&ui, "Lock (Ctrl+L)"), "no lock button without a PIN");
    with_control(&ui, "l");
    assert!(!ui.session.window.get_locked());
    assert_eq!(ui.session.window.get_error_message(), english(&Message::Data(DataMessage::LockNeedsPin)));
}

// ---------------------------------------------------------------------------------------------
// Settings: PIN

#[test]
fn setting_a_pin_encrypts_the_database() {
    let ui = seeded();
    open_pin_settings(&ui);
    type_into(&ui, "PIN", PIN);
    type_into(&ui, "Repeat PIN", PIN);
    click(&ui, "Encrypt with this PIN");
    assert!(ui.session.window.get_pin_set());
    assert_eq!(ui.session.window.get_status_message(), english(&Message::Data(DataMessage::PinTurnedOn)));
    assert!(ui.session.window.get_pin_new().is_empty(), "the fields are cleared");
    assert!(ui.session.state.borrow().is_protected());
    assert!(shows(&ui, "Lock (Ctrl+L)"));
}

#[test]
fn a_password_with_letters_and_spaces_locks_and_unlocks() {
    const PASSWORD: &str = "corvo azul 7";
    let ui = seeded();
    open_pin_settings(&ui);
    type_into(&ui, "PIN", PASSWORD);
    type_into(&ui, "Repeat PIN", PASSWORD);
    click(&ui, "Encrypt with this PIN");
    assert!(ui.session.window.get_pin_set(), "{}", ui.session.window.get_error_message());
    click(&ui, "Lock (Ctrl+L)");
    assert!(ui.session.window.get_locked());
    type_text(&ui, "corvo azul 8");
    press_enter(&ui);
    assert!(ui.session.window.get_locked(), "a near miss doesn't open it");
    type_text(&ui, PASSWORD);
    press_enter(&ui);
    assert!(!ui.session.window.get_locked());
    assert!(ui.session.state.borrow().connection().is_some());
}

#[test]
fn a_password_can_be_clicked_on_the_letter_keys() {
    const PASSWORD: &str = "Ñu 7xa";
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin(PASSWORD, PASSWORD).unwrap();
    state.shutdown();
    let ui = Ui::open(fixture);
    click(&ui, "Letters");
    assert!(!shows(&ui, "1"), "the letter keys replace the number keys");
    click(&ui, "Capital letters");
    click(&ui, "Ñ");
    click(&ui, "Capital letters");
    click(&ui, "u");
    click(&ui, "Space");
    click(&ui, "Numbers");
    click(&ui, "7");
    click(&ui, "Letters");
    for letter in ["x", "q", "Erase", "a"] {
        click(&ui, letter);
    }
    assert_eq!(ui.session.window.get_unlock_pin(), PASSWORD);
    click(&ui, "Unlock");
    assert!(!ui.session.window.get_locked());
    assert!(ui.session.state.borrow().connection().is_some());
}

#[test]
fn a_password_with_symbols_can_be_clicked_on_the_symbol_keys() {
    const PASSWORD: &str = "a#\\€¿b";
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin(PASSWORD, PASSWORD).unwrap();
    state.shutdown();
    let ui = Ui::open(fixture);
    click(&ui, "Letters");
    click(&ui, "a");
    click(&ui, "Symbols");
    assert!(!shows(&ui, "q"), "the symbol keys replace the letter keys");
    click(&ui, "#");
    click(&ui, "\\");
    click(&ui, "More symbols");
    assert!(!shows(&ui, "#"), "the second page of symbols");
    click(&ui, "€");
    click(&ui, "¿");
    click(&ui, "Letters");
    click(&ui, "b");
    assert_eq!(ui.session.window.get_unlock_pin(), PASSWORD);
    click(&ui, "Unlock");
    assert!(!ui.session.window.get_locked());
}

#[test]
fn the_lock_screen_opens_on_the_number_keys_again() {
    let ui = encrypted();
    click(&ui, "Letters");
    assert!(shows(&ui, "q"));
    type_text(&ui, PIN);
    press_enter(&ui);
    assert!(!ui.session.window.get_locked(), "the keyboard still types into the PIN field");
    click(&ui, "Lock (Ctrl+L)");
    assert!(shows(&ui, "1") && !shows(&ui, "q"), "a new lock screen starts on the numbers");
}

#[test]
fn mismatched_pins_are_refused() {
    let ui = seeded();
    open_pin_settings(&ui);
    type_into(&ui, "PIN", PIN);
    type_into(&ui, "Repeat PIN", "1357");
    click(&ui, "Encrypt with this PIN");
    assert!(!ui.session.window.get_pin_set());
    assert_eq!(ui.session.window.get_error_message(), error_text(&AppError::PinMismatch));
    assert!(!ui.session.state.borrow().is_protected());
}

#[test]
fn the_pin_can_be_changed_and_removed() {
    let ui = encrypted();
    unlock(&ui);
    open_pin_settings(&ui);

    type_into(&ui, "Current PIN", "0000");
    type_into(&ui, "New PIN", "13579");
    type_into(&ui, "Repeat PIN", "13579");
    click(&ui, "Change PIN");
    assert_eq!(ui.session.window.get_error_message(), error_text(&AppError::WrongPin));

    type_into(&ui, "Current PIN", PIN);
    type_into(&ui, "New PIN", "13579");
    type_into(&ui, "Repeat PIN", "13579");
    click(&ui, "Change PIN");
    assert_eq!(ui.session.window.get_status_message(), english(&Message::Data(DataMessage::PinChanged)));

    type_into(&ui, "Current PIN", "13579");
    click(&ui, "Remove PIN and encryption");
    assert_eq!(ui.session.window.get_status_message(), english(&Message::Data(DataMessage::PinTurnedOff)));
    assert!(!ui.session.window.get_pin_set());
    assert!(!ui.session.state.borrow().is_protected());
}

// ---------------------------------------------------------------------------------------------
// Regressions: each test failed before its fix. Run them alone with `cargo test regression`.

/// Ctrl+L only reaches the shortcut handler while something in the window has focus. After the
/// PIN field that unlocked the app went away, nothing had focus and Ctrl+L did nothing.
#[test]
fn regression_ctrl_l_locks_right_after_unlocking() {
    let ui = encrypted();
    unlock(&ui);
    with_control(&ui, "l");
    assert!(ui.session.window.get_locked());
}

/// Same cause: a database without a PIN opened straight onto the sheet with nothing focused,
/// so Ctrl+L didn't even show the hint about setting a PIN.
#[test]
fn regression_ctrl_l_answers_right_after_startup() {
    let ui = seeded();
    with_control(&ui, "l");
    assert_eq!(ui.session.window.get_error_message(), english(&Message::Data(DataMessage::LockNeedsPin)));
}

/// Same cause: typing in a settings field and then going back to the sheet destroyed the
/// focused field, and Ctrl+L stopped working until something else was clicked.
#[test]
fn regression_ctrl_l_locks_after_leaving_a_focused_settings_field() {
    let fixture = encrypted_fixture();
    let ui = Ui::open(fixture);
    unlock(&ui);
    type_into(&ui, "New class", "1A");
    press_enter(&ui);
    open_pin_settings(&ui);
    type_into(&ui, "Current PIN", "1");
    click(&ui, "1A");
    with_control(&ui, "l");
    assert!(ui.session.window.get_locked());
}

// ---------------------------------------------------------------------------------------------
// A change that failed and left the database closed

/// Leaves the database, which has no PIN, closed and unreadable, as a failed change does while another program
/// holds the file. Returns what was in it.
fn closed_by_a_failed_change(ui: &Ui) -> Vec<u8> {
    let previous = avalio_lite_storage::with_suffix(&ui.fixture.database(), ".previous");
    let kept = std::cell::RefCell::new(Vec::new());
    let failing = |_: &std::path::Path, _: Option<&str>| {
        *kept.borrow_mut() = fs::read(&previous).unwrap();
        fs::write(&previous, b"not readable for now").unwrap();
        Err(AppError::WrongPin)
    };
    ui.session.state.borrow_mut().replace_using(None, Some(PIN), &failing).unwrap_err();
    assert!(ui.session.state.borrow().is_locked(), "closed");
    kept.into_inner()
}

fn set_pin(ui: &Ui) {
    ui.session.window.set_pin_new(PIN.into());
    ui.session.window.set_pin_repeat(PIN.into());
    ui.session.window.invoke_set_pin();
}

/// The lock screen asked for a PIN the database doesn't have, and called every one wrong.
#[test]
fn regression_a_database_without_a_pin_never_ends_behind_the_lock_screen() {
    let ui = seeded();
    closed_by_a_failed_change(&ui);
    set_pin(&ui);
    assert!(!ui.session.window.get_locked());
    assert!(ui.session.window.get_setup_required());
    assert_eq!(ui.session.window.get_setup_notice(), SetupNotice::DatabaseUnusable);
    assert!(!ui.session.window.get_error_message().is_empty(), "and what went wrong is said");
    let english = ui.session.window.get_setup_notice_detail();
    choose_language(&ui, "Galego");
    assert_eq!(ui.session.window.get_setup_notice(), SetupNotice::DatabaseUnusable);
    assert_ne!(ui.session.window.get_setup_notice_detail(), english, "the reason follows the language");
}

#[test]
fn a_database_that_can_be_read_again_after_a_failed_change_stays_open() {
    let ui = seeded();
    let content = closed_by_a_failed_change(&ui);
    fs::write(ui.fixture.database(), content).unwrap();
    set_pin(&ui);
    assert!(!ui.session.window.get_locked() && !ui.session.window.get_setup_required());
    assert!(ui.session.state.borrow().connection().is_some());
    assert!(!ui.session.window.get_pin_set());
    assert_eq!(gradebook(&ui).get_rows().row_count(), 2, "Ana and Bea");
}

/// A restored backup that couldn't be opened, nor taken away again, can be what opens in the end. The window went
/// on showing the old sheet, so what was typed next went into the other database.
#[test]
fn regression_the_window_shows_the_database_that_opened_after_a_failed_change() {
    let ui = seeded();
    closed_by_a_failed_change(&ui);
    let other = Fixture::new();
    other.set_up().shutdown();
    fs::copy(other.database(), ui.fixture.database()).unwrap();
    set_pin(&ui);
    assert!(ui.session.state.borrow().connection().is_some());
    assert_eq!(gradebook(&ui).get_classes().row_count(), 0, "nothing of the old one");
    assert_eq!(gradebook(&ui).get_current_class_id(), -1, "and its sheet is closed");
}

/// The PIN was being removed, so the file left there has none, and the lock screen called every PIN wrong.
#[test]
fn regression_a_pin_removal_that_failed_late_opens_the_file_without_a_pin() {
    let ui = encrypted();
    unlock(&ui);
    closed_by_a_failed_change(&ui);
    let plain = Fixture::new();
    plain.set_up().shutdown();
    fs::copy(plain.database(), ui.fixture.database()).unwrap();
    ui.session.window.invoke_remove_pin();
    assert!(!ui.session.window.get_locked() && !ui.session.window.get_pin_set());
    assert!(ui.session.state.borrow().connection().is_some());
}

/// The database was only set aside, and the setup screen said it was missing.
#[test]
fn regression_a_database_set_aside_by_a_failed_change_goes_back_and_asks_for_its_pin() {
    let ui = encrypted();
    unlock(&ui);
    let content = closed_by_a_failed_change(&ui);
    fs::remove_file(ui.fixture.database()).unwrap();
    fs::write(avalio_lite_storage::with_suffix(&ui.fixture.database(), ".previous"), content).unwrap();
    ui.session.window.invoke_remove_pin();
    assert!(ui.session.window.get_locked() && !ui.session.window.get_setup_required());
    unlock(&ui);
    assert!(!ui.session.window.get_locked());
}

/// The error named a file that was back in its place, and said to move the real database away.
#[test]
fn regression_a_database_put_back_after_all_is_not_said_to_be_elsewhere() {
    let ui = seeded();
    let content = closed_by_a_failed_change(&ui);
    let path = ui.fixture.database();
    fs::write(&path, content).unwrap();
    let screens: avalio_lite_ui_workspace::screens::SharedScreens = Rc::new(NoScreens);
    let kept = avalio_lite_storage::with_suffix(&path, ".previous");
    let error = AppError::KeptAside { kept, path: path.clone() };
    let said = avalio_lite_ui_workspace::view::show_closed(&ui.session.window, &ui.session.state, &screens, error);
    assert!(matches!(&said, AppError::Io { path: named, .. } if *named == path), "{said:?}");
}

/// Screens that show nothing.
struct NoScreens;

impl Screens for NoScreens {
    fn show_database(&self, _: &AppWindow) -> bool {
        true
    }
    fn show_locked(&self, _: &AppWindow) {}
    fn redraw_sheet(&self, _: &AppWindow, _: Option<i64>) -> bool {
        true
    }
    fn mark_saved(&self, _: &AppWindow) {}
    fn run_on_sheet(&self, _: &AppWindow, _: &str, _: SheetTask<'_>) -> bool {
        true
    }
    fn with_everyone_shown(&self, _: &AppWindow, add: &mut dyn FnMut() -> bool) -> bool {
        add()
    }
}

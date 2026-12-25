/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:32.027769
+ Revised: 	2026/12/25 16:05:21.064499
*/

//! Licence while the app runs: revocation, the warnings before it ends, and Check now.

use crate::common::Ui;
use crate::driver::{click, count, english, gradebook, shows, shows_text, type_into};
use crate::fixtures::{cell_text, encrypted_fixture, scroll_settings_to, unlock, with_shortcut_config};
use crate::screens::{
    automatic_check, error_on_screen, licence, licence_calls, licence_text, next_version, open_licence_settings,
    release, seeded_with,
};
use crate::update_schedule::pass;
use avalio_lite_licence::test_support::{FakeLicence, Mode, days, local_day};
use avalio_lite_licence::{Notice, SUPPORT_EMAIL};
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_licence::{REFRESH, UNLOCK};
use avalio_lite_ui_texts::{self as i18n, Language, LicenceMessage, Message};
use clavren_client::Outcome;
use clavren_client::clock::Clock;
use jiff::Timestamp;
use std::time::Duration;

/// What the daily check would hand the window.
fn deliver(ui: &Ui, outcome: Outcome) {
    avalio_lite_ui_licence::show(&ui.session.window, &ui.licence.client(), &Ok(outcome));
}

fn valid() -> Outcome {
    Outcome::Licensed { licence_expires_at: None, offline_until: Timestamp::now() + days(30), test: false }
}

#[test]
fn a_revocation_while_open_shows_the_licence_page_and_a_renewal_brings_the_sheet_back() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    assert_eq!(gradebook(&ui).get_class_name(), "1A");
    deliver(&ui, Outcome::Revoked);
    assert!(!licence(&ui).get_licensed());
    assert!(shows_text(&ui, &licence_text(&Notice::Revoked)));
    assert!(!shows(&ui, "Settings"));

    deliver(&ui, valid());
    assert!(licence(&ui).get_licensed());
    assert!(shows(&ui, "Settings"));
    assert_eq!(gradebook(&ui).get_class_name(), "1A", "back on the same class");
}

#[test]
fn a_mark_being_typed_is_kept_when_the_licence_screen_appears() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    type_into(&ui, "Ana, Exam", "7");
    deliver(&ui, Outcome::Expired { at: None });
    assert_eq!(count(&ui, "SELECT COUNT(*) FROM cells"), 1, "the mark was saved as it was typed");
    deliver(&ui, valid());
    assert_eq!(cell_text(&ui, 0, 0), "7");
}

#[test]
fn the_sheet_warns_five_days_before_the_licence_needs_the_internet() {
    let computer = FakeLicence::at(Timestamp::now() - days(26)).activate();
    let ui = seeded_with(computer, Language::English);
    let status = ui.session.window.get_status_message().to_string();
    assert!(status.starts_with("Connect to the internet by "), "{status}");
    assert!(shows_text(&ui, &status), "on the sheet");
}

#[test]
fn the_sheet_warns_two_weeks_before_the_licence_ends() {
    let now = Timestamp::now();
    let computer = FakeLicence::at(now);
    computer.ends_at(Some(now + days(10)));
    let ui = seeded_with(computer.activate(), Language::English);
    let status = ui.session.window.get_status_message().to_string();
    assert!(status.starts_with("Your licence ends on ") && status.contains(SUPPORT_EMAIL), "{status}");
}

#[test]
fn a_licence_with_time_to_spare_shows_no_warning() {
    let ui = seeded_with(FakeLicence::at(Timestamp::now()).activate(), Language::English);
    assert!(ui.session.window.get_status_message().is_empty());
}

#[test]
fn the_licence_card_shows_permanent_and_until_when_it_works_offline() {
    let computer = FakeLicence::activated();
    let offline = computer.clock.now() + days(30);
    let ui = seeded_with(computer, Language::English);
    open_licence_settings(&ui);
    assert!(shows(&ui, "Check now"), "scrolled to the Licence card");
    assert!(shows_text(&ui, "Licensed"));
    assert_eq!(licence(&ui).get_term(), "Permanent");
    let day = i18n::licence_day(Language::English, local_day(offline));
    assert_eq!(licence(&ui).get_offline_until(), format!("Works offline until {day}"));
}

#[test]
fn the_licence_card_shows_the_day_a_licence_ends() {
    let computer = FakeLicence::new();
    let end = computer.clock.now() + days(200);
    computer.ends_at(Some(end));
    let ui = seeded_with(computer.activate(), Language::English);
    let day = i18n::licence_day(Language::English, local_day(end));
    assert_eq!(licence(&ui).get_term(), format!("Until {day}"));
}

#[test]
fn check_now_confirms_the_licence() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    open_licence_settings(&ui);
    let before = licence_calls(&ui);
    click(&ui, "Check now");
    assert!(licence_calls(&ui) > before, "it went online");
    assert_eq!(ui.session.window.get_status_message(), english(&Message::Licence(LicenceMessage::Confirmed)));
    assert!(licence(&ui).get_licensed());
    assert!(!licence(&ui).get_busy());
}

#[test]
fn check_now_without_internet_says_so_and_keeps_the_app_running() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    open_licence_settings(&ui);
    ui.licence.server.set_mode(Mode::Offline);
    click(&ui, "Check now");
    assert_eq!(error_on_screen(&ui), licence_text(&Notice::Unreachable));
    assert!(licence(&ui).get_licensed(), "the cached token still holds");
}

/// A request that failed says nothing about the licence saved here, whoever made it.
#[test]
fn regression_a_check_that_fails_never_locks_an_app_whose_licence_holds() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    let window = &ui.session.window;
    let failures = [
        (Err(Notice::Unreachable), Notice::Unreachable),
        (Err(Notice::NotSaved), Notice::NotSaved),
        (Ok(Outcome::Unreachable), Notice::Unreachable),
        (Ok(Outcome::InvalidKey), Notice::InvalidKey),
    ];
    for (answer, notice) in failures {
        avalio_lite_ui_licence::show(window, &ui.licence.client(), &answer);
        assert!(licence(&ui).get_licensed(), "{answer:?}");
        assert_eq!(error_on_screen(&ui), licence_text(&notice), "it is said");
    }
}

/// The warnings were worked out at the start and after an answer that changed: an app left open gave none.
#[test]
fn regression_the_warning_comes_while_the_app_stays_open_and_is_said_once() {
    let now = Timestamp::now();
    let ui = seeded_with(FakeLicence::at(now).activate(), Language::English);
    let window = &ui.session.window;
    let client = ui.licence.client();
    let _lines = avalio_lite_ui_licence::keep_current(window, &client);
    pass(REFRESH + Duration::from_secs(1));
    assert!(window.get_status_message().is_empty(), "time to spare");
    // the daily check brings an end two weeks away: still "licensed", so no answer reaches the window
    ui.licence.ends_at(Some(now + days(10)));
    assert!(client.check().unwrap().is_licensed());
    pass(REFRESH);
    assert!(window.get_status_message().starts_with("Your licence ends on "), "{}", window.get_status_message());
    assert!(licence(&ui).get_term().starts_with("Until "), "and the card is right");
    window.set_status_message("".into());
    pass(REFRESH);
    assert!(window.get_status_message().is_empty(), "not again every hour");
}

#[test]
fn a_licence_that_runs_out_while_the_app_is_open_shows_the_licence_page() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    let client = ui.licence.client();
    let _lines = avalio_lite_ui_licence::keep_current(&ui.session.window, &client);
    ui.licence.advance(days(31));
    pass(REFRESH + Duration::from_secs(1));
    assert!(!licence(&ui).get_licensed());
    assert!(shows_text(&ui, &licence_text(&Notice::NeedsInternet)));
    licence(&ui).set_notice("the last answer".into());
    pass(REFRESH);
    assert_eq!(licence(&ui).get_notice(), "the last answer", "the page itself is left alone");
    // the internet is back, and the check in the background renews it without a word to the window
    assert!(client.check().unwrap().is_licensed());
    licence(&ui).set_busy(true);
    pass(UNLOCK + Duration::from_secs(1));
    assert!(!licence(&ui).get_licensed(), "a request under way gives its own answer");
    licence(&ui).set_busy(false);
    pass(UNLOCK);
    assert!(licence(&ui).get_licensed(), "the app opens again by itself");
}

#[test]
fn check_now_finding_the_licence_revoked_locks_the_app() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    open_licence_settings(&ui);
    ui.licence.server.set_mode(Mode::Refuse("licence_revoked", 403));
    click(&ui, "Check now");
    assert!(!licence(&ui).get_licensed());
    assert!(shows(&ui, "Licence key"), "a revoked activation is cleared, so a new key can go in");
}

#[test]
fn the_licence_card_and_warning_are_in_galician() {
    let computer = FakeLicence::at(Timestamp::now() - days(26)).activate();
    let ui = seeded_with(computer, Language::Galician);
    let status = ui.session.window.get_status_message().to_string();
    assert!(status.starts_with("Conéctate a internet antes do "), "{status}");
    click(&ui, &crate::common::galician("Settings"));
    scroll_settings_to(&ui, &crate::common::galician("Check now"));
    assert!(shows_text(&ui, &crate::common::galician("Licensed")));
    assert_eq!(licence(&ui).get_term(), "Permanente");
    assert!(licence(&ui).get_offline_until().starts_with("Funciona sen conexión ata o "));
}

/// Said while the lock screen was up, or the pupil view, the warning was gone when the sheet came back.
#[test]
fn regression_the_warning_is_seen_after_the_pin_and_after_the_pupil_view() {
    let ending = || {
        let now = Timestamp::now();
        let computer = FakeLicence::at(now);
        computer.ends_at(Some(now + days(10)));
        computer.activate()
    };
    let licence = ending();
    let client = licence.client();
    let ui = Ui::open_licensed(encrypted_fixture(), Language::English, licence, client);
    unlock(&ui);
    assert!(shows(&ui, "Settings"));
    let warned = |ui: &Ui| ui.session.window.get_status_message().starts_with("Your licence ends on ");
    assert!(warned(&ui), "{}", ui.session.window.get_status_message());

    drop(ui);
    let ui = seeded_with(ending(), Language::English);
    crate::pupil_screens::open(&ui);
    assert!(!warned(&ui));
    crate::pupil_screens::pupil_view(&ui).invoke_leave();
    assert!(shows(&ui, "Settings"));
    assert!(warned(&ui), "{}", ui.session.window.get_status_message());
}

/// The bar stayed away as if a pupil were still at the screen, so the version it said was there couldn't go in.
#[test]
fn regression_an_update_can_go_in_from_the_licence_screen_that_ended_a_pupil_view() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    crate::pupil_screens::open(&ui);
    deliver(&ui, Outcome::Revoked);
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    assert!(shows(&ui, "Update and restart"));
}

/// A licence about to end put its warning over the start's error about the settings file, which is said only once.
#[test]
fn regression_a_licence_warning_at_the_start_leaves_an_error_on_screen() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    with_shortcut_config(&fixture, &[("lock", "Ctrl+")]);
    let now = Timestamp::now();
    let computer = FakeLicence::at(now);
    computer.ends_at(Some(now + days(10)));
    let computer = computer.activate();
    let client = computer.client();
    let ui = Ui::open_licensed(fixture, Language::English, computer, client);
    let error = ui.session.window.get_error_message().to_string();
    assert!(error.contains("lock = \"Ctrl+\""), "{error}");
}

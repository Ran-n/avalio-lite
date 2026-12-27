/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 22:00:49.030190
+ Revised: 	2026/12/27 21:12:16.443426
*/

//! A database made by a newer version (the old copy can't open it): the app looks for that version
//! at once, even with the automatic check off or the version skipped, so it can be updated from the
//! lock or setup screen without opening anything.

use crate::common::Ui;
use crate::driver::{click, with_control};
use crate::fixtures::{encrypted, seeded, unlock};
use crate::screens::{automatic_check, next_version, release, update};
use crate::update_schedule::pass;
use avalio_lite_db::migrations;
use avalio_lite_error::AppError;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::UpdateBanner;
use avalio_lite_ui_update::{NEWER_DATA_RETRY, look_for_newer_data};
use avalio_lite_update::release::CheckError;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::Duration;

/// The flag is one per process: these tests take turns with it.
static FLAG: Mutex<()> = Mutex::new(());

fn flag_turn() -> MutexGuard<'static, ()> {
    FLAG.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Meets a database from a newer version, as unlocking one does.
fn meet_newer_data() {
    let mut connection = rusqlite::Connection::open_in_memory().unwrap();
    let newer = i64::try_from(migrations::latest_version() + 1).unwrap();
    connection.pragma_update(None, "user_version", newer).unwrap();
    assert!(matches!(migrations::migrate(&mut connection), Err(AppError::NewerSchema { .. })));
}

fn with_a_skipped_version() -> (Ui, String) {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    click(&ui, "Skip this version");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    (ui, version)
}

#[test]
fn regression_newer_data_offers_the_new_version_even_when_it_was_skipped() {
    let _turn = flag_turn();
    let (ui, version) = with_a_skipped_version();
    meet_newer_data();
    avalio_lite_ui_update::look_for_newer_data(&ui.session.window, &ui.session.updater);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer, "Update and restart, on whatever screen");
    assert!(update(&ui).get_banner_text().contains(&version));
}

/// The next automatic check left the skipped version out again, so its offer went within the hour.
#[test]
fn regression_a_skipped_version_that_newer_data_needs_stays_on_offer() {
    let _turn = flag_turn();
    let (ui, version) = with_a_skipped_version();
    meet_newer_data();
    look_for_newer_data(&ui.session.window, &ui.session.updater);
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    click(&ui, "Skip this version");
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden, "skipped once more, knowing it");
    assert_eq!(update(&ui).get_skipped(), version.as_str());
}

/// The check that was to be made again offered the version just skipped.
#[test]
fn regression_skipping_ends_the_search_for_newer_data() {
    let _turn = flag_turn();
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    ui.releases.set(Err(CheckError::BrokeOff));
    meet_newer_data();
    look_for_newer_data(&ui.session.window, &ui.session.updater);
    click(&ui, "Skip this version");
    ui.releases.set(Ok(release(&next_version())));
    let asked = ui.releases.calls();
    pass(NEWER_DATA_RETRY * 2);
    assert_eq!(ui.releases.calls(), asked);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

/// A check on the PIN screen took the offer for one that ends there.
#[test]
fn regression_a_version_needed_in_the_app_stays_on_offer_after_unlocking() {
    let _turn = flag_turn();
    let ui = encrypted();
    unlock(&ui);
    ui.releases.set(Ok(release(&next_version())));
    let next = semver::Version::parse(&next_version()).unwrap();
    ui.session.state.borrow_mut().set_skipped_version(Some(&next)).unwrap();
    meet_newer_data();
    look_for_newer_data(&ui.session.window, &ui.session.updater);
    with_control(&ui, "l");
    automatic_check(&ui);
    unlock(&ui);
    pass(Duration::from_secs(1));
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

/// Without internet at that moment, the one check failed and nobody looked again for a day.
#[test]
fn regression_a_failed_check_for_newer_data_is_made_again_until_it_gets_an_answer() {
    const MOMENT: Duration = Duration::from_secs(1);
    let _turn = flag_turn();
    let ui = seeded();
    meet_newer_data();
    look_for_newer_data(&ui.session.window, &ui.session.updater);
    assert_eq!(ui.releases.calls(), 1, "it failed: nothing is set to answer");
    pass(NEWER_DATA_RETRY + MOMENT);
    assert_eq!(ui.releases.calls(), 2);
    pass(NEWER_DATA_RETRY + MOMENT);
    assert_eq!(ui.releases.calls(), 2, "each wait is twice the last");
    ui.releases.set(Ok(release(&next_version())));
    pass(NEWER_DATA_RETRY);
    assert_eq!(ui.releases.calls(), 3);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    pass(NEWER_DATA_RETRY * 60);
    assert_eq!(ui.releases.calls(), 3, "answered: no more checks for it");
}

#[test]
fn a_build_from_source_checks_nothing_for_newer_data() {
    let _turn = flag_turn();
    let ui = Ui::open_from_source(Fixture::new());
    meet_newer_data();
    look_for_newer_data(&ui.session.window, &ui.session.updater);
    assert_eq!(ui.releases.calls(), 0);
    assert!(!migrations::take_newer_schema_seen(), "the flag was looked at");
}

#[test]
fn without_newer_data_nothing_is_checked() {
    let _turn = flag_turn();
    let (ui, _) = with_a_skipped_version();
    let before = ui.releases.calls();
    // the flag is taken: a second look does nothing either
    while migrations::take_newer_schema_seen() {}
    avalio_lite_ui_update::look_for_newer_data(&ui.session.window, &ui.session.updater);
    assert_eq!(ui.releases.calls(), before);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

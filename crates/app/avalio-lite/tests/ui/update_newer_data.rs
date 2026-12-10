/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 22:00:49.030190
+ Revised: 	2026/11/30 22:19:16.040278
*/

//! A database made by a newer version (the old copy can't open it): the app looks for that version
//! at once, even with the automatic check off or the version skipped, so it can be updated from the
//! lock or setup screen without opening anything.

use crate::common::Ui;
use crate::driver::click;
use crate::fixtures::seeded;
use crate::screens::{automatic_check, next_version, release, update};
use avalio_lite::error::AppError;
use avalio_lite::platform::db::migrations;
use avalio_lite::ui::UpdateBanner;
use std::sync::{Mutex, MutexGuard, PoisonError};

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
    avalio_lite::update::ui::look_for_newer_data(&ui.session.window, &ui.session.updater);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer, "Update and restart, on whatever screen");
    assert!(update(&ui).get_banner_text().contains(&version));
}

#[test]
fn without_newer_data_nothing_is_checked() {
    let _turn = flag_turn();
    let (ui, _) = with_a_skipped_version();
    let before = ui.releases.calls();
    // the flag is taken: a second look does nothing either
    while migrations::take_newer_schema_seen() {}
    avalio_lite::update::ui::look_for_newer_data(&ui.session.window, &ui.session.updater);
    assert_eq!(ui.releases.calls(), before);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

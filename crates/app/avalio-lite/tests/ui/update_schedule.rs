/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 21:04:22.334497
+ Revised: 	2026/12/27 19:57:07.876193
*/

//! The automatic update checks: when the timers fire, what plans them again and what drops them.
//! Slint's mock clock is moved on; nothing waits.

use crate::common::Ui;
use crate::driver::{click, with_control};
use crate::fixtures::{encrypted_fixture, unlock};
use crate::screens::{next_version, release, update};
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::UpdateBanner;
use avalio_lite_ui_update::{after_start, start};
use avalio_lite_update::check::{AFTER_ANSWER, AFTER_FAILURE, FIRST_CHECK_DELAY};
use i_slint_core::animations::CURRENT_ANIMATION_DRIVER;
use i_slint_core::timers::TimerList;
use std::time::Duration;

/// The app with a database, checking by itself, as the real start leaves it.
fn started() -> Ui {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let ui = Ui::open_checking(fixture);
    start(&ui.session.window, &ui.session.updater);
    ui
}

/// Moves Slint's mock clock on by `time` and fires the timers due by then: the testing backend's own
/// `mock_elapsed_time`, which is only in builds from Slint's repository.
pub(crate) fn pass(time: Duration) {
    let now = CURRENT_ANIMATION_DRIVER.with(|driver| {
        let now = driver.current_tick() + time;
        driver.update_animations(now);
        now
    });
    TimerList::maybe_activate_timers(now);
}

const MOMENT: Duration = Duration::from_secs(1);

#[test]
fn the_first_check_comes_two_seconds_after_the_start_and_the_next_an_hour_later() {
    let ui = started();
    ui.releases.set(Ok(release(&next_version())));
    pass(FIRST_CHECK_DELAY - MOMENT);
    assert_eq!(ui.releases.calls(), 0, "not yet");
    pass(MOMENT * 2);
    assert_eq!(ui.releases.calls(), 1);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    pass(AFTER_ANSWER - MOMENT * 2);
    assert_eq!(ui.releases.calls(), 1, "once an hour");
    pass(MOMENT * 3);
    assert_eq!(ui.releases.calls(), 2);
}

#[test]
fn after_a_failed_check_the_next_comes_a_quarter_of_an_hour_later() {
    let ui = started();
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(ui.releases.calls(), 1, "it failed: nothing is set to answer");
    pass(AFTER_FAILURE + MOMENT);
    assert_eq!(ui.releases.calls(), 2);
}

/// A check in the last day put the first one off, so a new version could go unsaid for a day.
#[test]
fn regression_every_start_checks_however_recent_the_last_check_was() {
    let ui = started();
    pass(FIRST_CHECK_DELAY + MOMENT);
    ui.session.state.borrow_mut().set_last_check(jiff::Timestamp::now()).unwrap();
    ui.session.updater.quit();

    let ui = ui.restart_checking();
    start(&ui.session.window, &ui.session.updater);
    ui.releases.set(Ok(release(&next_version())));
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

/// Before the app, with Settings out of reach, automatic checks off and the version skipped: it is offered
/// all the same. Once in the app the skip counts again.
#[test]
fn the_lock_screen_offers_a_skipped_version_with_automatic_checks_off() {
    let ui = locked_with_the_next_version_skipped();
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(ui.releases.calls(), 1);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    unlock(&ui);
    pass(MOMENT);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden, "skipped, as in Settings");
    assert!(!update(&ui).get_available());
    pass(AFTER_ANSWER * 2);
    assert_eq!(ui.releases.calls(), 1, "automatic checks are off");
}

#[test]
fn a_version_skipped_on_the_lock_screen_stays_away_for_the_run() {
    let ui = locked_with_the_next_version_skipped();
    pass(FIRST_CHECK_DELAY + MOMENT);
    click(&ui, "Skip this version");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    pass(AFTER_ANSWER + MOMENT);
    assert_eq!(ui.releases.calls(), 2);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

/// The answer comes once the app is reached: a skipped version isn't offered there.
#[test]
fn an_answer_that_comes_after_unlocking_respects_the_skip() {
    let ui = locked_with_the_next_version_skipped();
    ui.worker.holding.set(true);
    pass(FIRST_CHECK_DELAY + MOMENT);
    ui.worker.holding.set(false);
    unlock(&ui);
    ui.worker.release(&ui.session.window);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

/// Whoever skipped a version and then can't get in needs just that version, so "Check for updates now" offers
/// it again; its offer goes the same way.
#[test]
fn the_link_offers_a_version_skipped_there_until_the_app_is_reached() {
    let ui = locked_with_the_next_version_skipped();
    pass(FIRST_CHECK_DELAY + MOMENT);
    click(&ui, "Skip this version");
    click(&ui, "Check for updates now");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    unlock(&ui);
    pass(MOMENT);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

#[test]
fn locking_again_offers_the_skipped_version_at_once() {
    let ui = locked_with_the_next_version_skipped();
    unlock(&ui);
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(ui.releases.calls(), 0, "in the app, with automatic checks off");
    with_control(&ui, "l");
    assert!(ui.session.window.get_locked());
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

/// The skip is for one version: a newer one offered on the lock screen stays on offer in the app, and
/// locking again has nothing left to look for.
#[test]
fn a_version_newer_than_the_skipped_one_stays_on_offer() {
    let ui = locked_with_the_next_version_skipped();
    let mut later = semver::Version::parse(&next_version()).unwrap();
    later.patch += 1;
    ui.releases.set(Ok(release(&later.to_string())));
    pass(FIRST_CHECK_DELAY + MOMENT);
    unlock(&ui);
    pass(MOMENT);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert!(update(&ui).get_banner_text().contains(&later.to_string()));
    with_control(&ui, "l");
    assert!(ui.session.window.get_locked());
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(ui.releases.calls(), 1, "already on offer");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

/// Asked in the app, which leaves the skipped version out, and answered once locked, where it is offered.
#[test]
fn an_answer_that_comes_after_locking_is_asked_again() {
    let ui = locked_with_the_next_version_skipped();
    unlock(&ui);
    pass(MOMENT);
    ui.worker.holding.set(true);
    update(&ui).invoke_check_now();
    ui.worker.holding.set(false);
    ui.session.window.invoke_lock_now();
    pass(MOMENT);
    ui.worker.release(&ui.session.window);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

/// On the lock screen, automatic checks off and the version the forges name skipped.
fn locked_with_the_next_version_skipped() -> Ui {
    let fixture = encrypted_fixture();
    let ui = Ui::open_checking(fixture);
    let next = semver::Version::parse(&next_version()).unwrap();
    ui.session.state.borrow_mut().set_skipped_version(Some(&next)).unwrap();
    ui.session.state.borrow_mut().set_check_automatically(false).unwrap();
    ui.releases.set(Ok(release(&next_version())));
    start(&ui.session.window, &ui.session.updater);
    ui
}

#[test]
fn switching_automatic_checks_off_stops_them_and_on_checks_at_once() {
    let ui = started();
    update(&ui).invoke_set_automatic(false);
    pass(FIRST_CHECK_DELAY * 2);
    assert_eq!(ui.releases.calls(), 0, "off");
    update(&ui).invoke_set_automatic(true);
    pass(FIRST_CHECK_DELAY + MOMENT);
    assert_eq!(ui.releases.calls(), 1, "on again");
}

#[test]
fn quitting_drops_the_timer() {
    let ui = started();
    ui.session.updater.quit();
    pass(FIRST_CHECK_DELAY * 2);
    assert_eq!(ui.releases.calls(), 0);
}

#[test]
fn a_build_from_source_plans_no_check() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let ui = Ui::open_from_source(fixture);
    start(&ui.session.window, &ui.session.updater);
    pass(AFTER_ANSWER * 2);
    assert_eq!(ui.releases.calls(), 0);
}

#[test]
fn a_check_under_way_is_not_started_again() {
    let ui = started();
    ui.releases.set(Ok(release(&next_version())));
    ui.worker.holding.set(true);
    update(&ui).invoke_check_now();
    assert!(update(&ui).get_checking());
    update(&ui).invoke_check_now();
    assert_eq!(ui.releases.calls(), 1, "the second ask starts nothing new");
    ui.worker.release(&ui.session.window);
    assert!(!update(&ui).get_checking());
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

/// `after_start` looks at this user's uninstall entry; a copy in a scratch folder isn't the
/// installed one, so it stays as it is.
#[test]
fn a_release_copy_that_was_not_installed_starts_without_an_error() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let exe = fixture.path("avalio-lite.exe");
    std::fs::write(&exe, b"this version").unwrap();
    let ui = Ui::open_release(fixture, exe);
    after_start(&ui.session.window, &ui.session.updater);
    assert!(ui.session.window.get_error_message().is_empty());
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:33.279437
+ Revised: 	2026/12/27 20:41:27.966938
*/

//! The update banner and Settings › Updates: what each check result shows.

use crate::common::Ui;
use crate::driver::{click, english, shows, shows_text, type_into};
use crate::fixtures::{open_settings, saved_preferences, scroll_settings_until, seeded};
use crate::screens::{
    automatic_check, break_saving_the_settings, error_on_screen, next_version, open_update_settings, release,
    seeded_with, update, with_a_worker_that_cannot_start,
};
use avalio_lite_licence::test_support::FakeLicence;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::{Update, UpdateBanner};
use avalio_lite_ui_texts::{self as i18n, Language, Message, UpdateMessage};
use avalio_lite_update::release::{CheckError, NetworkError, Release};

/// Checks that `line` is what `expected` says for the time of the check just made: this minute, or
/// the one before when the clock moved on meanwhile.
fn assert_checked_just_now(line: &str, expected: impl Fn(&str) -> String) {
    let now = jiff::ZonedDateTime::now();
    let times = [now.clone(), now - jiff::SignedDuration::from_mins(1)].map(|time| time.strftime("%H:%M").to_string());
    assert!(times.iter().any(|time| line == expected(time)), "{line:?} isn't {:?}", expected(&times[0]));
}

#[test]
fn a_newer_release_shows_the_banner_and_the_settings_line() {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert_eq!(update(&ui).get_banner_text(), english(&Message::Update(UpdateMessage::Offer { version: &version })));
    assert!(shows_text(&ui, &update(&ui).get_banner_text()));
    assert!(shows(&ui, "Update and restart") && shows(&ui, "Skip this version") && shows(&ui, "Hide"));
    assert_checked_just_now(&update(&ui).get_status_line(), |time| {
        english(&Message::Update(UpdateMessage::Available { version: &version, time }))
    });
    assert!(update(&ui).get_available());
    assert!(saved_preferences(&ui.fixture).last_check.is_some(), "noted; the next start looks again whatever it says");
    assert_eq!((ui.releases.calls(), ui.gitlab.calls()), (1, 1), "both forges were asked");
}

#[test]
fn the_banner_is_offered_from_gitlab_when_github_is_down() {
    let ui = seeded();
    let version = next_version();
    ui.gitlab.set(Ok(release(&version)));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

#[test]
fn up_to_date_and_no_build_show_no_banner_only_their_line() {
    let ui = seeded();
    ui.releases.set(Ok(release(env!("CARGO_PKG_VERSION"))));
    update(&ui).invoke_check_now();
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert_checked_just_now(&update(&ui).get_status_line(), |time| {
        english(&Message::Update(UpdateMessage::UpToDate { time }))
    });
    assert!(saved_preferences(&ui.fixture).last_check.is_some(), "a successful check is noted");
    let version = next_version();
    ui.releases.set(Ok(Release { assets: Vec::new(), ..release(&version) }));
    update(&ui).invoke_check_now();
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert_eq!(update(&ui).get_status_line(), english(&Message::Update(UpdateMessage::NoBuild { version: &version })));
    assert!(!update(&ui).get_available());
}

#[test]
fn before_any_check_settings_says_so() {
    let ui = seeded();
    assert_eq!(update(&ui).get_status_line(), english(&Message::Update(UpdateMessage::NotChecked)));
    let version = avalio_lite_update::target::current_version().to_string();
    let line = english(&Message::Update(UpdateMessage::Version { version: &version, target: Some("windows-x86_64") }));
    assert_eq!(update(&ui).get_version_line(), line);
    open_update_settings(&ui);
    assert!(shows_text(&ui, &line));
}

#[test]
fn a_failed_check_by_hand_is_shown_but_an_automatic_one_only_changes_the_line() {
    let ui = seeded();
    ui.releases.set(Err(CheckError::Network(NetworkError::Status(429))));
    automatic_check(&ui);
    assert!(ui.session.window.get_error_message().is_empty(), "only the line says it");
    let reasons = vec![
        ("GitHub".to_owned(), CheckError::Network(NetworkError::Status(429))),
        ("GitLab".to_owned(), CheckError::Network(NetworkError::ConnectionFailed)),
    ];
    let failed = english(&Message::Update(UpdateMessage::CheckFailed { reasons: &reasons }));
    assert_eq!(update(&ui).get_status_line(), failed);
    assert!(failed.contains("GitHub: the server answered 429; GitLab: the connection failed"), "{failed}");
    assert_eq!(saved_preferences(&ui.fixture).last_check, None, "a failed check isn't noted");
    open_update_settings(&ui);
    click(&ui, "Check for updates now");
    assert_eq!(error_on_screen(&ui), failed);
    assert!(!update(&ui).get_checking());
}

#[test]
fn a_failed_check_keeps_an_offer_already_known() {
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    ui.releases.set(Err(CheckError::Network(NetworkError::TimedOut)));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert!(update(&ui).get_available());
}

#[test]
fn skipping_a_version_hides_it_until_a_newer_one() {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    click(&ui, "Skip this version");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert_eq!(saved_preferences(&ui.fixture).skipped_version.as_deref(), Some(version.as_str()));
    assert_eq!(update(&ui).get_skipped(), version.as_str());
    assert_checked_just_now(&update(&ui).get_status_line(), |time| {
        english(&Message::Update(UpdateMessage::Skipped { version: &version, time }))
    });
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden, "the skipped version stays quiet");
    let mut later = semver::Version::parse(&version).unwrap();
    later.patch += 1;
    ui.releases.set(Ok(release(&later.to_string())));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer, "a newer one is offered");
}

/// The first-run screen has no settings to save the skip in yet, which showed an error.
#[test]
fn a_version_skipped_on_the_setup_screen_stays_skipped_once_a_database_is_made() {
    let ui = Ui::open(Fixture::new());
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    assert!(ui.session.window.get_setup_required());
    click(&ui, "Skip this version");
    assert!(ui.session.window.get_error_message().is_empty(), "{}", ui.session.window.get_error_message());
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden, "the next check heeds it");
    type_into(&ui, "Database folder", &ui.fixture.path("data").display().to_string());
    type_into(&ui, "Log folder", &ui.fixture.path("logs").display().to_string());
    click(&ui, "Create database");
    assert!(!ui.session.window.get_setup_required());
    assert_eq!(saved_preferences(&ui.fixture).skipped_version.as_deref(), Some(version.as_str()));
}

#[test]
fn stop_skipping_offers_the_version_again_at_once() {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    click(&ui, "Skip this version");
    open_update_settings(&ui);
    let label = format!("Stop skipping {version}");
    assert!(shows(&ui, &label));
    let asked = ui.releases.calls();
    click(&ui, &label);
    assert_eq!(ui.releases.calls(), asked + 1, "and checks at once");
    assert_eq!(saved_preferences(&ui.fixture).skipped_version, None);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert!(!shows(&ui, &label));
}

/// The check under way had started with the skip, answered "skipped", and the one asked for never ran.
#[test]
fn regression_stop_skipping_during_a_check_offers_the_version() {
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    click(&ui, "Skip this version");
    ui.worker.holding.set(true);
    automatic_check(&ui);
    ui.worker.holding.set(false);
    update(&ui).invoke_stop_skipping();
    ui.worker.release(&ui.session.window);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert!(!update(&ui).get_checking());
}

/// The check under way had started without the skip and put the version back on offer.
#[test]
fn regression_a_version_skipped_during_a_check_stays_skipped() {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    ui.worker.holding.set(true);
    automatic_check(&ui);
    ui.worker.holding.set(false);
    click(&ui, "Skip this version");
    ui.worker.release(&ui.session.window);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert_eq!(update(&ui).get_skipped(), version.as_str(), "and Settings can still stop skipping it");
}

#[test]
fn the_close_button_hides_the_banner_until_the_next_start_or_another_version() {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    click(&ui, "Hide");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert_eq!(saved_preferences(&ui.fixture).skipped_version, None, "not saved");
    assert!(update(&ui).get_available(), "Settings still offers it");
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden, "the same version stays hidden");
    let mut later = semver::Version::parse(&version).unwrap();
    later.patch += 1;
    ui.releases.set(Ok(release(&later.to_string())));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer, "another version shows again");
    let ui = ui.restart();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer, "and every version after a restart");
}

#[test]
fn a_build_from_source_shows_no_update_controls_and_asks_nobody() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let ui = Ui::open_from_source(fixture);
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    update(&ui).invoke_check_now();
    assert_eq!((ui.releases.calls(), ui.gitlab.calls()), (0, 0));
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    open_settings(&ui);
    let source_line = english(&Message::Update(UpdateMessage::SourceBuild));
    scroll_settings_until(&ui, &source_line, |ui| shows_text(ui, &source_line));
    for control in ["Check for updates now", "Check for updates automatically", "Update and restart"] {
        assert!(!shows(&ui, control), "{control}");
    }
    let version = avalio_lite_update::target::current_version().to_string();
    assert!(shows_text(&ui, &english(&Message::Update(UpdateMessage::Version { version: &version, target: None }))));
}

/// The banner and Settings are worded by the Rust side; a language chosen afterwards rewords them.
#[test]
fn choosing_a_language_rewords_the_banner_and_the_settings_line() {
    let ui = seeded_with(FakeLicence::activated(), Language::English);
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    ui.session.window.invoke_choose_language("gl".into());
    assert_eq!(
        update(&ui).get_banner_text(),
        i18n::text(Language::Galician, &Message::Update(UpdateMessage::Offer { version: &version }))
    );
    assert_checked_just_now(&update(&ui).get_status_line(), |time| {
        i18n::text(Language::Galician, &Message::Update(UpdateMessage::Available { version: &version, time }))
    });
}

#[test]
fn checking_automatically_is_saved() {
    let ui = seeded();
    open_update_settings(&ui);
    update(&ui).invoke_set_automatic(false);
    assert!(!saved_preferences(&ui.fixture).check_automatically);
    assert!(!update(&ui).get_automatic());
    update(&ui).invoke_set_automatic(true);
    assert!(saved_preferences(&ui.fixture).check_automatically);
}

#[test]
fn an_update_setting_that_cannot_be_saved_says_so_and_stays_as_it_was() {
    let ui = seeded();
    break_saving_the_settings(&ui);
    update(&ui).invoke_set_automatic(false);
    assert!(!ui.session.window.get_error_message().is_empty());
    assert!(update(&ui).get_automatic(), "the toggle shows what is saved");
}

#[test]
fn a_skip_that_cannot_be_saved_says_so_and_keeps_the_banner() {
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    break_saving_the_settings(&ui);
    click(&ui, "Skip this version");
    assert!(!ui.session.window.get_error_message().is_empty());
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

#[test]
fn a_check_whose_time_cannot_be_noted_still_shows_the_new_version() {
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    break_saving_the_settings(&ui);
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert!(ui.session.window.get_error_message().is_empty(), "that is only logged");
}

#[test]
fn the_update_buttons_do_nothing_with_no_offer() {
    let ui = seeded();
    for invoke in [Update::invoke_install, Update::invoke_skip, Update::invoke_dismiss, Update::invoke_cancel] {
        invoke(&update(&ui));
    }
    assert!(ui.session.window.get_error_message().is_empty());
    assert_eq!(saved_preferences(&ui.fixture).skipped_version, None);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert_eq!(ui.session.updater.restart(), None);
}

#[test]
fn a_check_that_cannot_be_started_ends_the_wait_and_says_so() {
    let ui = with_a_worker_that_cannot_start();
    ui.releases.set(Ok(release(&next_version())));
    open_update_settings(&ui);
    click(&ui, "Check for updates now");
    assert_eq!(ui.releases.calls(), 0, "nothing ran");
    assert!(!update(&ui).get_checking());
    assert!(error_on_screen(&ui).starts_with("Couldn't check for updates:"), "{}", error_on_screen(&ui));
}

#[test]
fn a_version_that_cannot_be_unskipped_says_so_and_stays_skipped() {
    let ui = seeded();
    let version = next_version();
    ui.releases.set(Ok(release(&version)));
    automatic_check(&ui);
    click(&ui, "Skip this version");
    let asked = ui.releases.calls();
    break_saving_the_settings(&ui);
    update(&ui).invoke_stop_skipping();
    assert!(!ui.session.window.get_error_message().is_empty());
    assert_eq!(ui.releases.calls(), asked, "no check");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
}

#[test]
fn the_banner_is_across_the_top_of_the_lock_screen_too() {
    let ui = Ui::open(crate::fixtures::encrypted_fixture());
    assert!(ui.session.window.get_locked());
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    assert!(shows(&ui, "Update and restart"), "a new version shows wherever the user is");
}

#[test]
fn the_banner_is_across_the_top_of_the_licence_screen_too() {
    let ui = crate::screens::unlicensed();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    assert!(shows(&ui, "Update and restart"));
}

#[test]
fn a_pupil_never_sees_the_banner() {
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    click(&ui, "1A");
    crate::pupil_screens::open(&ui);
    assert!(!shows(&ui, "Update and restart"), "a pupil could restart the app");
    click(&ui, "Back to the sheet");
    assert!(shows(&ui, "Update and restart"), "it is back with the teacher");
}

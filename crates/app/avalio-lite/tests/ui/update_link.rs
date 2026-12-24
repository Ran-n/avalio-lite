/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:12:57.271229
+ Revised: 	2026/12/24 23:02:57.743293
*/

//! "Check for updates now" on the screens before the app itself (lock, licence, setup), where Settings
//! can't be reached: a newer version may be what gets the user past them.

use crate::common::Ui;
use crate::driver::{click, english, shows, shows_text};
use crate::fixtures::{encrypted, seeded};
use crate::screens::{automatic_check, next_version, release, unlicensed, update};
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::UpdateBanner;
use avalio_lite_ui_texts::{Message, UpdateMessage};
use avalio_lite_update::release::{CheckError, NetworkError};

const LINK: &str = "Check for updates now";

/// A screen's name and what opens it.
type Screen = (&'static str, fn() -> Ui);

/// Each screen, opened one after the other: two apps can't be open in one test.
const SCREENS: [Screen; 3] = [("lock", encrypted), ("licence", unlicensed), ("setup", || Ui::open(Fixture::new()))];

#[test]
fn every_screen_before_the_app_looks_for_updates_and_offers_what_it_finds() {
    for (screen, open) in SCREENS {
        let ui = open();
        ui.releases.set(Ok(release(&next_version())));
        assert!(shows(&ui, LINK), "{screen}");
        click(&ui, LINK);
        assert_eq!(ui.releases.calls(), 1, "{screen}");
        assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer, "{screen}");
        assert!(shows(&ui, "Update and restart"), "{screen}");
        assert!(shows_text(&ui, &update(&ui).get_status_line()), "{screen}: the line under the link");
    }
}

#[test]
fn a_check_that_fails_there_is_said_under_the_link_only() {
    for (screen, open) in SCREENS {
        let ui = open();
        ui.releases.set(Err(CheckError::Network(NetworkError::TimedOut)));
        let line = english(&Message::Update(UpdateMessage::NotChecked));
        assert!(!shows_text(&ui, &line), "{screen}: nothing is said before the link is used");
        click(&ui, LINK);
        let shown = update(&ui).get_status_line();
        assert!(shown.contains("the request timed out") && shows_text(&ui, &shown), "{screen}: {shown}");
        assert!(ui.session.window.get_error_message().is_empty(), "{screen}: not twice");
        assert!(!update(&ui).get_checking(), "{screen}");
    }
}

/// Whoever skipped a version and then can't get in needs just that version.
#[test]
fn the_link_offers_a_skipped_version_too() {
    let ui = seeded();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    click(&ui, "Skip this version");
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden, "skipped");
    update(&ui).invoke_check_from_any_screen();
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
}

#[test]
fn a_build_from_source_has_no_link() {
    let ui = Ui::open_from_source(Fixture::new());
    assert!(shows(&ui, "Create database"));
    assert!(!shows(&ui, LINK));
}

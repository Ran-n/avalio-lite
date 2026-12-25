/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 21:43:28.039392
+ Revised: 	2026/12/25 10:33:02.797666
*/

//! The banner about an all-users copy an update left behind: what it says, that a new version comes
//! first, and its buttons. The uninstaller here doesn't exist, so nothing asks for administrator
//! rights: Windows refuses to start it, which is the failure the banner reports.

use crate::common::Ui;
use crate::driver::{click, english, shows, shows_text};
use crate::fixtures::seeded;
use crate::screens::{automatic_check, error_on_screen, next_version, release, update};
use avalio_lite_ui_shared::ui::UpdateBanner;
use avalio_lite_ui_texts::{Message, UpdateMessage};
use avalio_lite_update::registration::OldCopy;
use std::path::PathBuf;

const LOCATION: &str = r"C:\Program Files\avalio-lite";

fn with_an_old_copy() -> Ui {
    let ui = seeded();
    let missing = ui.fixture.path("no-such-uninstaller.exe");
    ui.session.updater.note_old_copy(Some(OldCopy { location: PathBuf::from(LOCATION), uninstaller: missing }));
    avalio_lite_ui_update::show(&ui.session.window, &ui.session.updater);
    ui
}

#[test]
fn an_old_all_users_copy_shows_where_it_is_and_how_to_remove_it() {
    let ui = with_an_old_copy();
    assert_eq!(update(&ui).get_banner(), UpdateBanner::OldCopy);
    let text = english(&Message::Update(UpdateMessage::OldCopy { location: LOCATION }));
    assert_eq!(update(&ui).get_banner_text(), text);
    assert!(shows_text(&ui, &text) && shows(&ui, "Remove the old copy") && shows(&ui, "Hide"));
    assert!(!shows(&ui, "Update and restart") && !shows(&ui, "Skip this version"));
}

#[test]
fn a_new_version_comes_first_and_the_old_copy_follows_once_it_is_hidden() {
    let ui = with_an_old_copy();
    ui.releases.set(Ok(release(&next_version())));
    automatic_check(&ui);
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Offer);
    click(&ui, "Hide");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::OldCopy);
}

#[test]
fn hide_puts_the_old_copy_away_until_the_next_start() {
    let ui = with_an_old_copy();
    click(&ui, "Hide");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::Hidden);
    assert!(!shows(&ui, "Remove the old copy"));
}

#[test]
fn an_uninstaller_that_cannot_start_is_reported_and_the_banner_stays() {
    let ui = with_an_old_copy();
    click(&ui, "Remove the old copy");
    let error = error_on_screen(&ui);
    assert!(error.starts_with("The old copy couldn't be removed. "), "{error}");
    assert!(error.contains("Windows Settings › Apps"), "{error}");
    assert_eq!(update(&ui).get_banner(), UpdateBanner::OldCopy, "so it can be tried again");
}

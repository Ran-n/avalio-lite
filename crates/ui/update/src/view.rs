/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 03:55:27.534111
+ Revised: 	2026/12/24 23:02:55.732856
*/

//! What the banner and Settings › Updates show, as the updater stands, in the current language.
//! Every change of the updater ends in `show`, which redraws both: the settings lines first, then
//! the banner, one function per banner state.

use slint::{ComponentHandle, SharedString};

use avalio_lite_ui_shared::ui::{AppWindow, Update, UpdateBanner};
use avalio_lite_ui_texts::{self as i18n, Language, Message, UpdateMessage};
use avalio_lite_update::check::{Offer, Status};
use avalio_lite_update::registration::OldCopy;
use avalio_lite_update::target::{Build, current_version};

use super::updater::{Inner, Step, Updater};

/// Shows the banner and Settings › Updates as the updater stands, in the current language: after
/// every change, and after the language changed.
pub fn show(window: &AppWindow, updater: &Updater) {
    let language = i18n::current();
    let update = window.global::<Update>();
    show_settings(&update, language, updater);
    show_banner(&update, language, updater);
}

/// Sets the lines and switches of Settings › Updates.
fn show_settings(update: &Update<'_>, language: Language, updater: &Updater) {
    let preferences = updater.state.borrow().preferences();
    let inner = updater.inner.borrow();
    let build = updater.updates.build;
    let version = current_version().to_string();
    let target = match build {
        Build::Release(target) => Some(target),
        Build::Source => None,
    };
    update.set_source_build(build == Build::Source);
    update.set_version_line(
        i18n::text(language, &Message::Update(UpdateMessage::Version { version: &version, target })).into(),
    );
    update.set_status_line(status_text(language, &inner, build).into());
    update.set_automatic(preferences.check_automatically);
    update.set_checking(inner.checking);
    update.set_skipped(preferences.skipped_version.clone().unwrap_or_default().into());
    // while the new version goes in place there is nothing to start or cancel
    let placing = inner.download.as_ref().is_some_and(|running| running.step == Step::Placing);
    update.set_available(inner.offer.is_some() && !placing);
    update.set_downloading(inner.download.is_some() && !placing);
}

/// The status line: the source build's note, the last check's result and its time, or that nothing
/// was checked yet.
fn status_text(language: Language, inner: &Inner, build: Build) -> String {
    match (&inner.status, build) {
        (_, Build::Source) => i18n::text(language, &Message::Update(UpdateMessage::SourceBuild)),
        (None, _) => i18n::text(language, &Message::Update(UpdateMessage::NotChecked)),
        (Some((status, at)), _) => status_line(language, status, &at.strftime("%H:%M").to_string()),
    }
}

/// The banner for what the updater has: the update under way, else the offer not dismissed,
/// else the old all-users copy left behind, else that this run is an update, else nothing. One
/// strip, so the most pressing shows and its × uncovers the next.
fn show_banner(update: &Update<'_>, language: Language, updater: &Updater) {
    let inner = updater.inner.borrow();
    let offer = inner.offer.as_ref().filter(|offer| inner.dismissed.as_ref() != Some(offer.version()));
    match (&inner.download, offer, &inner.old_copy) {
        (Some(running), _, _) if running.step == Step::Placing => show_installing(update, language, &running.version),
        (Some(running), _, _) => show_downloading(update, language, &running.version),
        (None, Some(offer), _) => show_offer(update, language, offer),
        (None, None, Some(old)) => show_old_copy(update, language, old),
        (None, None, None) if inner.updated => show_updated(update, language),
        (None, None, None) => hide_banner(update),
    }
}

/// The banner saying this run is the version just updated to.
fn show_updated(update: &Update<'_>, language: Language) {
    let version = current_version().to_string();
    let message = Message::Update(UpdateMessage::Updated { version: &version });
    update.set_banner_text(i18n::text(language, &message).into());
    update.set_banner(UpdateBanner::Updated);
}

/// The banner saying where the old all-users copy is, with Remove the old copy.
fn show_old_copy(update: &Update<'_>, language: Language, old: &OldCopy) {
    let location = old.location.display().to_string();
    let message = Message::Update(UpdateMessage::OldCopy { location: &location });
    update.set_banner_text(i18n::text(language, &message).into());
    update.set_banner(UpdateBanner::OldCopy);
}

/// The banner while a download runs. Once it is downloading, its text stays as the progress
/// reports left it.
fn show_downloading(update: &Update<'_>, language: Language, version: &semver::Version) {
    if update.get_banner() != UpdateBanner::Downloading {
        let version = version.to_string();
        let message = Message::Update(UpdateMessage::Downloading { version: &version, progress: None });
        update.set_banner_text(i18n::text(language, &message).into());
    }
    update.set_banner(UpdateBanner::Downloading);
}

/// The banner while the new version goes in place, which may be waiting for an answer to Windows' question.
fn show_installing(update: &Update<'_>, language: Language, version: &semver::Version) {
    let version = version.to_string();
    let message = Message::Update(UpdateMessage::Installing { version: &version });
    update.set_banner_text(i18n::text(language, &message).into());
    update.set_banner(UpdateBanner::Installing);
}

/// The banner offering the newer version.
fn show_offer(update: &Update<'_>, language: Language, offer: &Offer) {
    let version = offer.version().to_string();
    let message = Message::Update(UpdateMessage::Offer { version: &version });
    update.set_banner_text(i18n::text(language, &message).into());
    update.set_banner(UpdateBanner::Offer);
}

/// No banner: its text is cleared and it is hidden.
fn hide_banner(update: &Update<'_>) {
    update.set_banner_text(SharedString::new());
    update.set_banner(UpdateBanner::Hidden);
}

/// The text of one check's status, in the current language.
fn status_line(language: Language, status: &Status, time: &str) -> String {
    match status {
        Status::SourceBuild => i18n::text(language, &Message::Update(UpdateMessage::SourceBuild)),
        Status::UpToDate => i18n::text(language, &Message::Update(UpdateMessage::UpToDate { time })),
        Status::Available(offer) => {
            let version = offer.version().to_string();
            i18n::text(language, &Message::Update(UpdateMessage::Available { version: &version, time }))
        }
        Status::NoBuild(version) => {
            i18n::text(language, &Message::Update(UpdateMessage::NoBuild { version: &version.to_string() }))
        }
        Status::Skipped(version) => {
            i18n::text(language, &Message::Update(UpdateMessage::Skipped { version: &version.to_string(), time }))
        }
        Status::Failed(reasons) => i18n::text(language, &Message::Update(UpdateMessage::CheckFailed { reasons })),
    }
}

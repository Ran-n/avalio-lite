/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 21:43:27.974688
+ Revised: 	2026/11/30 22:19:16.012247
*/

//! A copy installed for all users that an update left behind: the installers of 0.11.0 to 0.13.0
//! couldn't upgrade one, so they put a per-user copy beside it, and the old copy's icons still
//! opened the old version, which can't read the newer database. Found at start; the banner offers
//! to run its uninstaller.

use slint::ComponentHandle;

use avalio_lite_ui_shared::ui::{AppWindow, Update};
use avalio_lite_ui_texts::{self as i18n, Message, UpdateMessage};
use avalio_lite_ui_workspace::{view, with_window};
use avalio_lite_update::registration::OldCopy;

use super::updater::Updater;
use super::view::show;

/// Notes the all-users copy this one left behind, if any, so the banner offers to remove it. Only
/// this user's installed copy looks: a portable copy, or the all-users copy itself, is on purpose.
#[cfg(windows)]
pub fn find(updater: &Updater, exe_folder: &std::path::Path) {
    use avalio_lite_update::windows::UninstallEntry;
    let own = UninstallEntry::default();
    let found = avalio_lite_update::registration::old_all_users_copy(&own, &UninstallEntry::all_users(), exe_folder);
    if let Some(old) = &found {
        log::warn!(target: "avalio_lite::update", "an old all-users copy is still in {}", old.location.display());
    }
    updater.note_old_copy(found);
}

/// Wires Remove the old copy and its ×.
pub fn wire(window: &AppWindow, updater: &Updater) {
    let shared = updater.clone();
    let remove_clicked = with_window(window, move |window| {
        let Some(old) = shared.inner.borrow().old_copy.clone() else { return };
        match remove(&old) {
            Ok(()) => {
                log::info!(target: "avalio_lite::update", "started the uninstaller of {}", old.location.display());
                shared.note_old_copy(None);
            }
            Err(error) => {
                log::warn!(target: "avalio_lite::update", "couldn't remove {}: {error}", old.location.display());
                let reason = error.to_string();
                let message = Message::Update(UpdateMessage::OldCopyNotRemoved { reason: &reason });
                view::show_error_text(window, i18n::text(i18n::current(), &message));
            }
        }
        show(window, &shared);
    });
    window.global::<Update>().on_remove_old_copy(remove_clicked);
    let shared = updater.clone();
    let dismiss = with_window(window, move |window| {
        shared.note_old_copy(None);
        show(window, &shared);
    });
    window.global::<Update>().on_dismiss_old_copy(dismiss);
}

/// Runs the old copy's uninstaller with administrator rights; Windows asks first.
fn remove(old: &OldCopy) -> std::io::Result<()> {
    #[cfg(windows)]
    {
        avalio_lite_update::elevated::run_elevated_uninstaller(&old.uninstaller)
    }
    #[cfg(not(windows))]
    {
        Err(std::io::Error::other(format!("{} can only be removed on Windows", old.uninstaller.display())))
    }
}

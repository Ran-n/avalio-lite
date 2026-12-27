/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.516106
+ Revised: 	2026/12/27 13:26:50.826023
*/

//! The parts of the window every feature shows: the setup screen, the folders in Settings, and the error and
//! status lines. The sheet itself is the gradebook crate's.

use std::path::Path;
use std::rc::Rc;

use slint::{ModelRc, SharedString, VecModel};

use avalio_lite_config::{self as config, AppConfig};
use avalio_lite_error::AppError;
use avalio_lite_state::SetupReason;
use avalio_lite_ui_shared::ui::{AppWindow, SetupNotice};
use avalio_lite_ui_texts as i18n;

pub fn show_setup(window: &AppWindow, reason: &SetupReason) {
    let default_folder = display(&config::default_data_dir());
    show_setup_reason(window, reason);
    window.set_setup_database_folder(default_folder.clone());
    window.set_setup_log_folder(default_folder);
    window.set_error_message(SharedString::new());
    window.set_setup_required(true);
}

/// What the setup screen says about why it is there, in the current language.
fn show_setup_reason(window: &AppWindow, reason: &SetupReason) {
    let in_words = |error| i18n::error_message(i18n::current(), error);
    let (notice, detail) = match reason {
        SetupReason::FirstRun => (SetupNotice::FirstRun, String::new()),
        SetupReason::DatabaseMissing(path) => (SetupNotice::DatabaseMissing, path.display().to_string()),
        SetupReason::ConfigUnreadable(error) => (SetupNotice::ConfigUnreadable, in_words(error)),
        SetupReason::DatabaseUnusable(error) => (SetupNotice::DatabaseUnusable, in_words(error)),
        SetupReason::LeftLocked(path) => (SetupNotice::LeftLocked, path.display().to_string()),
    };
    window.set_setup_notice(notice);
    window.set_setup_notice_detail(detail.into());
}

/// Says again, in the language just chosen, the error the app started with, while the setup screen is still
/// about it; the folders typed there stay.
pub fn reword_setup(window: &AppWindow, start: &SetupReason) {
    let about_an_error =
        matches!(window.get_setup_notice(), SetupNotice::ConfigUnreadable | SetupNotice::DatabaseUnusable);
    if window.get_setup_required() && about_an_error {
        show_setup_reason(window, start);
    }
}

pub fn show_main(window: &AppWindow, config: &AppConfig) {
    show_locations(window, config);
    window.set_error_message(SharedString::new());
    window.set_setup_required(false);
}

/// The database and log locations shown in Settings.
pub fn show_locations(window: &AppWindow, config: &AppConfig) {
    window.set_database_path(display(&config.database_path));
    window.set_log_folder(display(&config.log_dir));
}

/// The message of the last action is shown by whichever page is open (the sheet or Settings), so
/// it is always where the user is looking. The callers log the error with its details.
pub fn show_error(window: &AppWindow, error: &AppError) {
    show_error_text(window, i18n::error_message(i18n::current(), error));
}

/// A notice worded by the app itself rather than by an error, shown where errors are.
pub fn show_error_text(window: &AppWindow, text: String) {
    window.set_status_message(SharedString::new());
    window.set_error_message(text.into());
}

pub fn clear_error(window: &AppWindow) {
    window.set_error_message(SharedString::new());
}

pub fn clear_status(window: &AppWindow) {
    window.set_status_message(SharedString::new());
}

pub fn clear_messages(window: &AppWindow) {
    window.set_error_message(SharedString::new());
    window.set_status_message(SharedString::new());
}

pub fn show_status(window: &AppWindow, message: String) {
    window.set_error_message(SharedString::new());
    window.set_status_message(message.into());
}

pub fn display(path: &Path) -> SharedString {
    path.display().to_string().into()
}

/// A Slint list model holding `items`, for the properties that take one.
pub fn model<T: Clone + 'static>(items: Vec<T>) -> ModelRc<T> {
    ModelRc::from(Rc::new(VecModel::from(items)))
}

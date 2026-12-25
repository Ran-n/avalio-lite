/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.224094
+ Revised: 	2026/12/25 03:49:49.890414
*/

//! Starts the app and wires the features to the window: the composition root. The setup and
//! Settings screens live here; each feature's own wiring is in its crate (`crates/ui/`); what one asks of another goes through `screens`. The process around
//! the window (logging, `--version`, the start and the clean shutdown) is in `lifecycle`.

mod instance;
mod lifecycle;
pub mod placement;
mod screens;
mod settings;
mod setup;

pub use lifecycle::{print_version, run, run_with};

use screens::AppScreens;

use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use clavren_client::Client;
use slint::ComponentHandle;

use avalio_lite_config::{ConfigStore, Preferences};
use avalio_lite_lock::AttemptLimiter;
use avalio_lite_logging::FileLogger;
use avalio_lite_state::{AppState, Startup};
use avalio_lite_ui_shared::ui::AppWindow;
use avalio_lite_ui_texts::Language;
use avalio_lite_ui_update::{Updater, Updates};
use avalio_lite_ui_workspace::screens::{Screens, SharedScreens};
use avalio_lite_ui_workspace::worker::SharedWorker;
use avalio_lite_ui_workspace::{SharedDialogs, SharedState, keyboard, language, theme, view};

/// A window wired to its state and showing the screen startup chose, not yet running.
pub struct Session {
    pub window: AppWindow,
    pub state: SharedState,
    /// runs the licence checks; waited for at shutdown
    pub worker: SharedWorker,
    pub updater: Updater,
}

/// What the app uses of the world outside it, each behind a trait so the tests can stand in.
pub struct Ports {
    pub dialogs: SharedDialogs,
    /// the licence client (Clavren)
    pub licence: Arc<Client>,
    /// runs work off the UI thread
    pub worker: SharedWorker,
    /// where new versions are looked for, checked against and downloaded to
    pub updates: Updates,
    /// whether Windows is set to dark for apps: the look until the user picks one
    pub system_dark: bool,
}

/// Builds the window with the saved language (or `system_language` until one is chosen) and theme,
/// wires it to the app state, and shows the startup screen: the sheet, the lock screen or setup. The
/// licence screen covers the sheet until `licence` says this computer is licensed.
pub fn open(
    store: ConfigStore,
    logger: &'static FileLogger,
    ports: Ports,
    system_language: Language,
) -> Result<Session, String> {
    let Ports { dialogs, licence, worker, updates, system_dark } = ports;
    let preferences = saved_preferences(&store);
    let state = Rc::new(RefCell::new(AppState::new(store, logger)));
    let window = AppWindow::new().map_err(|error| error.to_string())?;
    dialogs.belong_to(&window);
    keyboard::wire(&window);
    language::list(&window);
    language::apply(&window, preferences.language.unwrap_or(system_language));
    theme::apply_preference(&window, &preferences, system_dark);
    avalio_lite_ui_pupil_view::show_pin_choice(&window, preferences.pupil_view_pin);
    setup::wire(&window, &state, &dialogs);
    let updater = Updater::new(&state, updates);
    wire_features(&window, &state, &dialogs, settings_reword(&updater, &licence));
    avalio_lite_ui_licence::wire(&window, &licence, &worker);
    avalio_lite_ui_update::wire(&window, &updater);
    show_screens(&window, &state, &updater, &licence);
    // before run() shows the window, so it appears in its place; every screen shares the window
    placement::apply(&window, preferences.window.as_ref());
    remember_placement_on_close(&window, &state);
    Ok(Session { window, state, worker, updater })
}

/// Wires the Settings screen and the features' screens. Settings gets `reword`, which redraws its
/// update and licence lines.
fn wire_features(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs, reword: settings::Reword) {
    settings::wire(window, state, dialogs, reword);
    let screens: SharedScreens = Rc::new(AppScreens::new(state));
    avalio_lite_ui_backup::wire(window, state, dialogs, &screens);
    avalio_lite_ui_about::wire(window, dialogs);
    avalio_lite_ui_gradebook::wire(window, state, dialogs);
    avalio_lite_ui_spreadsheet::wire(window, dialogs, &screens);
    // the lock screen and the pupil view ask for the same PIN, so they share the count of wrong ones
    let wrong_pins = Rc::new(RefCell::new(AttemptLimiter::default()));
    avalio_lite_ui_lock::wire(window, state, &wrong_pins, &screens);
    avalio_lite_ui_pupil_view::wire(window, state, &wrong_pins, &screens);
    avalio_lite_ui_shortcuts::wire(window, state);
}

/// What the Settings card redraws its update and licence lines with, from the saved state (offline).
fn settings_reword(updater: &Updater, licence: &Arc<Client>) -> settings::Reword {
    let (updater, licence) = (updater.clone(), licence.clone());
    Rc::new(move |window: &AppWindow| {
        avalio_lite_ui_update::show(window, &updater);
        // the card's lines and any warning on the sheet, from the saved state (offline)
        avalio_lite_ui_licence::show(window, &licence, &Ok(licence.status()));
    })
}

/// Shows the startup screen, then the update banner and the licence line on the sheet.
fn show_screens(window: &AppWindow, state: &SharedState, updater: &Updater, licence: &Arc<Client>) {
    show_startup(window, state);
    avalio_lite_ui_update::show(window, updater);
    // offline: only the saved state and the cached token are read. After the startup screen, so a
    // warning it puts on the sheet isn't cleared by it.
    avalio_lite_ui_licence::show(window, licence, &Ok(licence.status()));
}

/// Notes the window's place as it closes, by its close button, Alt+F4 or an update's restart (which
/// asks the window to close the same way).
fn remember_placement_on_close(window: &AppWindow, state: &SharedState) {
    let (weak, state) = (window.as_weak(), state.clone());
    window.window().on_close_requested(move || {
        if let Some(window) = weak.upgrade() {
            placement::remember(&window, &state);
        }
        slint::CloseRequestResponse::HideWindow
    });
}

/// Language and theme from the settings file, or the defaults (follow Windows) when there is none.
/// An unreadable file is reported later by `AppState::start`, so it is only logged here.
fn saved_preferences(store: &ConfigStore) -> Preferences {
    match store.load() {
        Ok(Some(config)) => config.preferences,
        Ok(None) => Preferences::default(),
        Err(error) => {
            log::warn!("settings file unreadable, following the Windows settings: {error}");
            Preferences::default()
        }
    }
}

fn show_startup(window: &AppWindow, state: &Rc<RefCell<AppState>>) {
    let startup = state.borrow_mut().start();
    if let (Startup::Ready | Startup::Locked, Some(config)) = (&startup, state.borrow().config()) {
        view::show_main(window, config);
    }
    match startup {
        Startup::Ready => {
            avalio_lite_ui_lock::show_unprotected(window);
            AppScreens::new(state).show_database(window);
        }
        // the classes load once the PIN has opened the database
        Startup::Locked => AppScreens::new(state).show_locked(window),
        Startup::NeedsSetup(reason) => view::show_setup(window, &reason),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 01:29:26.446699
+ Revised: 	2026/12/25 16:05:20.846309
*/

//! The process around the window: logging and panics, `--version`, the real ports the updater
//! uses, and the start to the event loop and the clean shutdown after it. What the window shows
//! and wires is in `app` itself.

use std::process::ExitCode;
use std::rc::Rc;

use slint::ComponentHandle;

use super::{Ports, instance, open};
use avalio_lite_config::{ConfigStore, config_dir_override};
use avalio_lite_logging::{self as logging, FileLogger};
use avalio_lite_ui_shared::ui::AppWindow;
use avalio_lite_ui_texts::{self as i18n, AppMessage, Language, Message};
use avalio_lite_ui_update::Updates;
use avalio_lite_ui_workspace::SharedDialogs;
use avalio_lite_ui_workspace::dialogs::NativeDialogs;
use avalio_lite_ui_workspace::worker::ThreadWorker;
use avalio_lite_ui_workspace::{theme, view};

/// The whole app with the native dialogs: see [`run_with`].
pub fn run() -> ExitCode {
    run_with(Rc::new(NativeDialogs::default()))
}

/// `--version`: prints `avalio lite X.Y.Z`. A release build is a windowed program with no console
/// of its own, so with no output to write to (started from a terminal, not piped) it writes to the
/// terminal it was started from.
pub fn print_version() -> ExitCode {
    #[cfg(windows)]
    avalio_lite_windows::shell::attach_to_parent_terminal();
    use std::io::Write;
    let mut out = std::io::stdout();
    match writeln!(out, "{} {}", avalio_lite_config::DISPLAY_NAME, env!("CARGO_PKG_VERSION")).and_then(|()| out.flush())
    {
        Ok(()) => ExitCode::SUCCESS,
        Err(_) => ExitCode::FAILURE,
    }
}

/// The whole app: logging, the window, the event loop, then a clean shutdown.
pub fn run_with(dialogs: SharedDialogs) -> ExitCode {
    let logger = logging::install();
    log_panics();
    log::info!("starting avalio-lite {}", env!("CARGO_PKG_VERSION"));
    // Until the settings file is read, anything shown follows the Windows language.
    let system_language = Language::from_system();
    i18n::set_current(system_language);
    match launch(logger, dialogs.clone(), system_language) {
        Ok(()) => ExitCode::SUCCESS,
        Err(reason) => {
            log::error!("avalio-lite could not start: {reason}");
            dialogs.show_fatal(&i18n::text(i18n::current(), &Message::App(AppMessage::WindowFailed)));
            ExitCode::FAILURE
        }
    }
}

/// Puts every panic in the log, with where it happened: a release build has no console, so the
/// default report (to stderr) would go nowhere. The default report still runs after it.
fn log_panics() {
    let default = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let location = info.location().map_or_else(|| "an unknown place".to_owned(), ToString::to_string);
        log::error!("panicked at {location}: {}", logging::panic_text(info.payload()));
        log::logger().flush();
        default(info);
    }));
}

/// The longest the window stays hidden waiting for its first frame.
const FIRST_FRAME_WAIT: std::time::Duration = std::time::Duration::from_secs(2);

/// Keeps the window hidden until its first frame is on it (Windows showed it unpainted for a moment: a
/// white flash before a dark look), at most `FIRST_FRAME_WAIT`. Only the real start does this: the
/// desktop tests keep their windows hidden their own way.
#[cfg(windows)]
fn hide_until_painted() {
    use avalio_lite_windows::first_paint;
    if let Err(error) = first_paint::hide_until_painted() {
        log::warn!("the window shows before its first frame: {error}");
        return;
    }
    slint::Timer::single_shot(FIRST_FRAME_WAIT, || match first_paint::show_now() {
        Ok(true) => log::warn!("the window's first frame took over {FIRST_FRAME_WAIT:?}; it shows anyway"),
        Ok(false) => {}
        Err(error) => log::warn!("couldn't keep the window hidden until its first frame: {error}"),
    });
}

#[cfg(not(windows))]
fn hide_until_painted() {}

/// Opens the window, runs the event loop, then shuts down in order: the checks, the updater and the
/// worker stop, the database closes, and only then a pending update is started.
fn launch(logger: &'static FileLogger, dialogs: SharedDialogs, system_language: Language) -> Result<(), String> {
    let store = ConfigStore::default_location().map_err(|error| i18n::error_message(i18n::current(), &error))?;
    // before anything reads or writes the settings; held until the new version may start
    let folder = store.path().parent().unwrap_or(store.path()).to_path_buf();
    let Some(instance) = instance::first(&folder, &dialogs) else { return Ok(()) };
    let client = avalio_lite_licence::windows_client(config_dir_override().as_deref());
    let ports = Ports {
        dialogs,
        licence: client.clone(),
        worker: Rc::new(ThreadWorker::waiting_at_most(QUIT_WAIT)),
        updates: real_updates(),
        system_dark: theme::windows_prefers_dark(),
    };
    let session = open(store, logger, ports, system_language)?;
    hide_until_painted();
    let checks = avalio_lite_ui_licence::start_checks(&session.window, &client);
    // they stop when dropped, as this function ends
    let _licence_lines = avalio_lite_ui_licence::keep_current(&session.window, &client);
    avalio_lite_ui_update::after_start(&session.window, &session.updater);
    // the first automatic check a minute after the window opens, then daily; stops with the window
    avalio_lite_ui_update::start(&session.window, &session.updater);
    if let Err(error) = &checks {
        licence_checks_failed(&session.window, error);
    }
    let result = session.window.run();
    // told to stop first, and waited for last, beside the rest
    let quitting = std::time::Instant::now();
    let checks = checks.ok().map(avalio_lite_ui_licence::stop_checks);
    // a download is cancelled and waited for (at most 5 s); a check is abandoned
    session.updater.quit();
    session.worker.join();
    if let Some(checks) = checks {
        checks.wait(QUIT_WAIT.saturating_sub(quitting.elapsed()));
    }
    let restart = session.updater.restart();
    if let Some(program) = &restart {
        log::info!("the new version starts once the app has shut down: {}", program.display());
    }
    session.state.borrow_mut().shutdown();
    drop(instance);
    // last, with the database closed: the new version opens it
    if let Some(program) = restart
        && let Err(error) = avalio_lite_update::install::relaunch(&program, &[])
    {
        session.updater.not_restarted(&error.to_string());
    }
    result.map_err(|error| error.to_string())
}

/// The daily licence check couldn't start: the window says so.
fn licence_checks_failed(window: &AppWindow, error: &std::io::Error) {
    log::error!("the daily licence check couldn't be started: {error}");
    view::show_error_text(window, i18n::text(i18n::current(), &Message::App(AppMessage::BackgroundFailed)));
}

/// The longest quitting waits for a licence request under way, which may take 15 s with a server that
/// doesn't answer; one cut short changes nothing that the next start doesn't ask again.
const QUIT_WAIT: std::time::Duration = std::time::Duration::from_secs(5);

/// The updater's ports in the real app: the two forges, the built-in keys, this build's target and
/// where it runs from.
fn real_updates() -> Updates {
    let (sources, http) = avalio_lite_update::source::configured();
    let keys = avalio_lite_signature::trusted_keys().unwrap_or_else(|error| {
        // the built-in keys are constants a test proves valid; with none, every download is refused
        log::error!("no release key to check updates with: {error}");
        Vec::new()
    });
    let exe = std::env::current_exe()
        .inspect_err(|error| log::warn!("couldn't tell where the app runs from, so it can't update itself: {error}"))
        .ok();
    Updates {
        sources,
        http,
        keys,
        build: avalio_lite_update::target::this_build(),
        exe,
        downloads: avalio_lite_update::install::download_folder(),
        bridge: avalio_lite_update::install::bridge_folder(),
        limits: avalio_lite_update::download::Limits::default(),
        automatic: true,
        worker: Rc::new(ThreadWorker::default()),
        replace: avalio_lite_update::install::replace,
    }
}

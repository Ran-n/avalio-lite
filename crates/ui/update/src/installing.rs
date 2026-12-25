/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 03:55:27.464308
+ Revised: 	2026/12/25 16:05:21.568505
*/

//! Update and restart: the download on its own thread, the verified file put in place of the
//! program on another (Windows may ask for permission, and the window must not freeze behind the
//! question), the window closed as every quit closes it, and the new version started. A failure at
//! any step is shown, and nothing is replaced after a Cancel or quit.

use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use slint::{ComponentHandle, SharedString};

use avalio_lite_ui_shared::ui::{AppWindow, Update, UpdateBanner};
use avalio_lite_ui_texts::{self as i18n, Message, UpdateMessage};
use avalio_lite_ui_workspace::view;
use avalio_lite_ui_workspace::worker::{self, AtQuit, Background, Named, Panicked};
use avalio_lite_update::check::Offer;
use avalio_lite_update::download::{self, Fetch, Progress, Saving, Verified};
use avalio_lite_update::release::UpdateError;
use avalio_lite_update::target::current_version;

use super::updater::{Running, Step, Updater};
use super::view::show;

/// An update about to start: the offer, the exe it replaces, and the flag a Cancel or quit sets.
struct Placing {
    offer: Offer,
    exe: PathBuf,
    cancel: Arc<AtomicBool>,
}

/// Update and restart: download and verify on its own thread (`avalio-lite-update-download`), then
/// replace the program, close as every quit does, and start the new one.
pub(super) fn install(window: &AppWindow, updater: &Updater) {
    let Some(offer) = updater.offer() else { return };
    if updater.inner.borrow().download.is_some() {
        return;
    }
    let Some(exe) = updater.updates.exe.clone() else {
        log::error!("this copy can't tell where it runs from, so it can't replace itself");
        let error = UpdateError::Replace { path: "avalio-lite.exe".to_owned(), denied: false };
        show_failure(window, &offer, &error);
        return;
    };
    view::clear_messages(window);
    // the lock screen shows it instead of why the update failed
    window.set_unlock_error(SharedString::new());
    let placing = Placing { offer, exe, cancel: Arc::new(AtomicBool::new(false)) };
    let finished = Arc::new(AtomicBool::new(false));
    let running = Running {
        version: placing.offer.version().clone(),
        step: Step::Downloading,
        cancel: placing.cancel.clone(),
        finished: finished.clone(),
    };
    updater.inner.borrow_mut().download = Some(running);
    show(window, updater);
    log::info!("downloading avalio-lite {}", placing.offer.version());
    start_download(window, updater, placing, finished);
}

/// Starts the download on its own thread; its result comes back to `downloaded`. A thread that
/// can't start is a failed download, shown here.
fn start_download(window: &AppWindow, updater: &Updater, placing: Placing, finished: Arc<AtomicBool>) {
    let updates = &updater.updates;
    let (http, keys, folder, limits) =
        (updates.http.clone(), updates.keys.clone(), updates.downloads.clone(), updates.limits);
    let (job_offer, job_cancel) = (placing.offer.clone(), placing.cancel.clone());
    let progress = progress_reporter(window, placing.offer.version().to_string());
    let job = move || {
        let fetch = Fetch { http: &http, offer: &job_offer, keys: &keys };
        let fetched = download::download(&fetch, &Saving { folder: &folder, limits, cancel: &job_cancel }, progress);
        finished.store(true, Ordering::SeqCst);
        fetched
    };
    let (offer, shared) = (placing.offer.clone(), updater.clone());
    let done = move |window: &AppWindow, fetched: Result<Result<Verified, UpdateError>, Panicked>| {
        let fetched = fetched.unwrap_or(Err(UpdateError::BrokeOff));
        downloaded(window, &shared, placing, fetched);
    };
    let on = Background {
        worker: updater.updates.worker.as_ref(),
        thread: Named { name: "avalio-lite-update-download", at_quit: AtQuit::Abandon },
    };
    let started = worker::run_named(on, window, job, done);
    if let Err(error) = started {
        log::error!("the download couldn't be started: {error}");
        updater.inner.borrow_mut().download = None;
        show(window, updater);
        show_failure(window, &offer, &UpdateError::BrokeOff);
    }
}

/// Sends the download's progress to the banner on the UI thread; a late report after the download
/// ended (or with no event loop, in the headless tests) is dropped.
fn progress_reporter(window: &AppWindow, version: String) -> impl FnMut(Progress) + Send + 'static {
    let weak = window.as_weak();
    move |progress| {
        let version = version.clone();
        let sent = weak.upgrade_in_event_loop(move |window| {
            let update = window.global::<Update>();
            if update.get_banner() == UpdateBanner::Downloading {
                let text = i18n::text(
                    i18n::current(),
                    &Message::Update(UpdateMessage::Downloading { version: &version, progress: Some(progress) }),
                );
                update.set_banner_text(text.into());
            }
        });
        if let Err(error) = sent {
            log::debug!("progress not shown: {error}");
        }
    }
}

/// A finished download: the verified file goes in place of the program, unless a Cancel or quit came
/// during the hash check: then it is removed and nothing is replaced.
fn downloaded(window: &AppWindow, updater: &Updater, placing: Placing, fetched: Result<Verified, UpdateError>) {
    match fetched {
        Ok(verified) if placing.cancel.load(Ordering::SeqCst) => {
            remove(&verified);
            ended(window, updater, &placing, Err(UpdateError::Cancelled));
        }
        // whatever stopped it after Cancel, nobody is waiting for it any more
        Err(_) if placing.cancel.load(Ordering::SeqCst) => {
            ended(window, updater, &placing, Err(UpdateError::Cancelled));
        }
        Ok(verified) => place(window, updater, placing, verified),
        Err(error) => ended(window, updater, &placing, Err(error)),
    }
}

/// Replaces the program with the verified download on a thread of its own
/// (`avalio-lite-update-install`): a copy installed for all users waits for the answer to Windows'
/// question there. What came of it comes back to `ended`.
fn place(window: &AppWindow, updater: &Updater, placing: Placing, verified: Verified) {
    log::info!("avalio-lite {} downloaded and verified", placing.offer.version());
    let finished = Arc::new(AtomicBool::new(false));
    updater.inner.borrow_mut().download = Some(Running {
        version: placing.offer.version().clone(),
        step: Step::Placing,
        cancel: placing.cancel.clone(),
        finished: finished.clone(),
    });
    show(window, updater);
    let (replace, exe, file) = (updater.updates.replace, placing.exe.clone(), verified.clone());
    let job = move || {
        let replaced = replace(&exe, &file);
        finished.store(true, Ordering::SeqCst);
        replaced
    };
    let placing = Rc::new(placing);
    let (shared, after) = (updater.clone(), placing.clone());
    let done = move |window: &AppWindow, replaced: Result<Result<(), UpdateError>, Panicked>| {
        ended(window, &shared, &after, replaced.unwrap_or(Err(UpdateError::BrokeOff)));
    };
    let on = Background {
        worker: updater.updates.worker.as_ref(),
        // the updater's `quit` waits for it itself
        thread: Named { name: "avalio-lite-update-install", at_quit: AtQuit::Abandon },
    };
    if let Err(error) = worker::run_named(on, window, job, done) {
        log::error!("the install couldn't be started: {error}");
        remove(&verified);
        ended(window, updater, &placing, Err(UpdateError::BrokeOff));
    }
}

/// Removes a download that won't be installed.
fn remove(verified: &Verified) {
    if let Err(error) = std::fs::remove_file(&verified.file) {
        log::warn!("couldn't remove the download: {error}");
    }
}

/// The update ended: it is no longer under way, and the app restarts as the new version, or the failure
/// is shown.
fn ended(window: &AppWindow, updater: &Updater, placing: &Placing, outcome: Result<(), UpdateError>) {
    let offer = &placing.offer;
    // told apart by its own flag, not its version: Cancel then Update again downloads the same one,
    // and the cancelled download's late result must not end the new one
    let still_ours =
        updater.inner.borrow().download.as_ref().is_some_and(|running| Arc::ptr_eq(&running.cancel, &placing.cancel));
    if still_ours {
        updater.inner.borrow_mut().download = None;
    }
    match outcome {
        Ok(()) => close_for_restart(window, updater, placing),
        Err(UpdateError::Cancelled) => {
            log::info!("the download was cancelled; nothing was installed");
            show(window, updater);
        }
        Err(error) => {
            log::error!("the update to {} failed: {error}", offer.version());
            show(window, updater);
            show_failure(window, offer, &error);
        }
    }
}

/// The new version is in place: notes this version, sets the program to start after the quit, and
/// closes the window as its close button does, so the normal quit path runs.
fn close_for_restart(window: &AppWindow, updater: &Updater, placing: &Placing) {
    log::info!("avalio-lite {} is installed; restarting", placing.offer.version());
    // the start that set up the database couldn't note its version (no settings were saved
    // yet), so a copy updated in its first session would take the new version for a first
    // run and never say "Updated to"; noting it here covers that
    if let Err(error) = updater.state.borrow_mut().note_version(&current_version().to_string()) {
        log::warn!("couldn't note the version before the update: {error}");
    }
    updater.inner.borrow_mut().restart = Some(placing.exe.clone());
    // closing the window as its close button does runs the normal quit path (its place is
    // noted, it hides); `launch` then starts the new version
    window.window().dispatch_event(slint::platform::WindowEvent::CloseRequested);
    if let Err(error) = slint::quit_event_loop() {
        log::info!("no event loop to leave for the update: {error}");
    }
}

/// Shows a failed update in the message area, with the offer's release page.
fn show_failure(window: &AppWindow, offer: &Offer, error: &UpdateError) {
    let version = offer.version().to_string();
    let message = Message::Update(UpdateMessage::Failed { version: &version, error, page: &offer.release.page });
    view::show_error_text(window, i18n::text(i18n::current(), &message));
}

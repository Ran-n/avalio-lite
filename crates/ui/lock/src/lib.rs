/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:52:42.253612
+ Revised: 	2026/12/25 03:50:02.394806
*/

//! Wires the PIN to the window: the lock screen, forgetting the PIN, and setting, changing or removing it in
//! Settings. The rules for a PIN are in `avalio-lite-lock`; re-encrypting the database in `avalio-lite-state`.

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use slint::{ComponentHandle, SharedString};

use avalio_lite_error::{AppError, Result};
use avalio_lite_lock::AttemptLimiter;
use avalio_lite_state::SetupReason;
use avalio_lite_ui_shared::ui::{AppWindow, Backup};
use avalio_lite_ui_texts::{self as i18n, DataMessage, Message};
use avalio_lite_ui_workspace::report_failure;
use avalio_lite_ui_workspace::screens::SharedScreens;
use avalio_lite_ui_workspace::{SharedState, view, with_window, with_window1};

/// What every callback here needs.
#[derive(Clone)]
struct Wiring {
    state: SharedState,
    screens: SharedScreens,
}

/// Wires the lock screen, the leaving of it and the PIN settings, in the order they were always wired.
/// `limiter` counts wrong PINs, here and on the pupil view's cover.
pub fn wire(window: &AppWindow, state: &SharedState, limiter: &Rc<RefCell<AttemptLimiter>>, screens: &SharedScreens) {
    let wiring = Wiring { state: state.clone(), screens: screens.clone() };
    wire_lock_now(window, &wiring);
    wire_unlock(window, &wiring, limiter);
    wire_forgot_pin(window, state);
    wire_back_to_lock(window, &wiring);
    wire_set_pin(window, &wiring);
    wire_change_pin(window, &wiring);
    wire_remove_pin(window, &wiring);
    wire_erase_last(window);
}

/// Shows the lock screen; the database is already closed (or was never opened). The app's `Screens` calls it
/// after putting away what the other features show.
pub fn show_locked(window: &AppWindow) {
    // a backup waiting for its PIN is dropped, so nothing of it stays open behind the lock
    window.global::<Backup>().invoke_pin_cancelled();
    window.set_unlock_pin(SharedString::new());
    window.set_unlock_error(SharedString::new());
    clear_pin_fields(window);
    window.set_pin_set(true);
    window.set_locked(true);
}

/// After a database was opened without a PIN: the lock button and Settings show "no PIN".
pub fn show_unprotected(window: &AppWindow) {
    window.set_pin_set(false);
    window.set_locked(false);
}

/// Locks the open database now. With no PIN set there is nothing to lock it with, and that is said.
fn wire_lock_now(window: &AppWindow, wiring: &Wiring) {
    let wiring = wiring.clone();
    window.on_lock_now(with_window(window, move |window| {
        if wiring.state.borrow_mut().lock() {
            // the sheet's last message may name a pupil, and the lock screen shows it
            view::clear_messages(window);
            wiring.screens.show_locked(window);
        } else {
            view::show_error_text(window, i18n::text(i18n::current(), &Message::Data(DataMessage::LockNeedsPin)));
        }
    }));
}

/// Tries the PIN typed on the lock screen. A wrong PIN is counted by the guess limiter, which
/// holds the next attempts back for a while.
fn wire_unlock(window: &AppWindow, wiring: &Wiring, limiter: &Rc<RefCell<AttemptLimiter>>) {
    let (wiring, limiter) = (wiring.clone(), limiter.clone());
    window.on_unlock(with_window1(window, move |window, pin: SharedString| {
        let outcome = limiter.borrow_mut().attempt(Instant::now(), || wiring.state.borrow_mut().unlock(&pin));
        window.set_unlock_pin(SharedString::new());
        match outcome {
            Ok(()) => {
                window.set_unlock_error(SharedString::new());
                window.set_locked(false);
                wiring.screens.show_database(window);
            }
            // the file went away while locked (e.g. its drive was unplugged): no PIN can open it, so
            // offer what a restart would, the setup screen saying it is missing
            Err(AppError::NotFound(path)) => {
                log::error!("the locked database is gone: {}", path.display());
                view::show_setup(window, &SetupReason::DatabaseMissing(path));
            }
            Err(error) => {
                // a wrong PIN is already logged by the limiter, as a warning
                if !matches!(error, AppError::WrongPin | AppError::PinWait { .. }) {
                    log::error!("unlocking failed: {error}");
                }
                window.set_unlock_error(i18n::error_message(i18n::current(), &error).into());
            }
        }
    }));
}

/// "Forgot the PIN?" leaves the lock screen for setup, where another database can be opened or a
/// new one created; the locked file is left exactly as it is. The guess limiter outlives
/// both screens, so leaving and coming back doesn't reset a wait.
fn wire_forgot_pin(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.on_forgot_pin(with_window(window, move |window| {
        let Some(path) = shared.borrow().config().map(|config| config.database_path.clone()) else {
            log::error!("\"Forgot the PIN?\" with no database chosen");
            return;
        };
        log::info!("left the lock screen to choose another database");
        view::show_setup(window, &SetupReason::LeftLocked(path));
    }));
}

/// "Back to the lock screen" returns from setup to the lock screen, the database still locked.
fn wire_back_to_lock(window: &AppWindow, wiring: &Wiring) {
    let wiring = wiring.clone();
    window.on_back_to_lock(with_window(window, move |window| {
        if !wiring.state.borrow().is_locked() {
            log::error!("back to the lock screen, but no database is locked");
            return;
        }
        wiring.screens.show_locked(window);
        window.set_error_message(SharedString::new());
        window.set_setup_required(false);
    }));
}

/// Turns the PIN on with the new PIN typed twice.
fn wire_set_pin(window: &AppWindow, wiring: &Wiring) {
    let wiring = wiring.clone();
    window.on_set_pin(with_window(window, move |window| {
        let result = wiring.state.borrow_mut().set_pin(&window.get_pin_new(), &window.get_pin_repeat());
        after_pin_change(window, &wiring, result, Message::Data(DataMessage::PinTurnedOn));
    }));
}

/// Changes the PIN: the current one, then the new one typed twice.
fn wire_change_pin(window: &AppWindow, wiring: &Wiring) {
    let wiring = wiring.clone();
    window.on_change_pin(with_window(window, move |window| {
        let result = wiring.state.borrow_mut().change_pin(
            &window.get_pin_current(),
            &window.get_pin_new(),
            &window.get_pin_repeat(),
        );
        after_pin_change(window, &wiring, result, Message::Data(DataMessage::PinChanged));
    }));
}

/// Turns the PIN off, given the current one.
fn wire_remove_pin(window: &AppWindow, wiring: &Wiring) {
    let wiring = wiring.clone();
    window.on_remove_pin(with_window(window, move |window| {
        let result = wiring.state.borrow_mut().remove_pin(&window.get_pin_current());
        after_pin_change(window, &wiring, result, Message::Data(DataMessage::PinTurnedOff));
    }));
}

/// Removes the last digit typed on the lock screen's keypad.
fn wire_erase_last(window: &AppWindow) {
    window.on_erase_last(|text| {
        let mut text = text.to_string();
        text.pop();
        text.into()
    });
}

fn after_pin_change(window: &AppWindow, wiring: &Wiring, result: Result<()>, done: Message) {
    clear_pin_fields(window);
    let (protected, locked) = {
        let state = wiring.state.borrow();
        (state.is_protected(), state.is_locked())
    };
    window.set_pin_set(protected);
    match result {
        Ok(()) => view::show_status(window, i18n::text(i18n::current(), &done)),
        Err(error) => {
            report_failure!(window, "PIN change", &error);
        }
    }
    // a failed re-key that couldn't reopen the file leaves it closed: ask for the PIN again
    if locked {
        wiring.screens.show_locked(window);
    }
}

fn clear_pin_fields(window: &AppWindow) {
    window.set_pin_current(SharedString::new());
    window.set_pin_new(SharedString::new());
    window.set_pin_repeat(SharedString::new());
}

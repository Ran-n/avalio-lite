/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 09:12:05.804233
+ Revised: 	2026/12/25 03:50:02.495404
*/

//! Wires the pupil view: the list of pupils, one pupil's grades over the whole window, and the PIN
//! between them. With a PIN, leaving for the sheet asks for it, and so does showing a pupil (picked
//! or next) unless Settings says only leaving should; going back to the list never does. What each page
//! holds is in `pages`, what a pupil may see in `avalio-lite-pupil-view`. Every callback first checks the stage it belongs to, so nothing skips the PIN.

mod pages;

use std::cell::RefCell;
use std::rc::Rc;
use std::time::Instant;

use slint::{ComponentHandle, SharedString};

use avalio_lite_config::PupilViewPin;
use avalio_lite_lock::AttemptLimiter;
use avalio_lite_ui_shared::ui::{AppWindow, PinAsked, PupilView, PupilViewStage, Update, UpdateBanner};
use avalio_lite_ui_texts::{self as i18n, Message, SheetMessage};
use avalio_lite_ui_workspace::screens::SharedScreens;
use avalio_lite_ui_workspace::{SharedState, report_failure, view, with_window, with_window1};

/// `PupilView.wanted-pupil` while the PIN is for leaving.
const LEAVING: i32 = -1;

/// What every callback here needs.
#[derive(Clone)]
struct Wiring {
    state: SharedState,
    screens: SharedScreens,
}

/// Wires the pupil view. `limiter` is the lock screen's, so both count the same wrong PINs.
pub fn wire(window: &AppWindow, state: &SharedState, limiter: &Rc<RefCell<AttemptLimiter>>, screens: &SharedScreens) {
    let at = &Wiring { state: state.clone(), screens: screens.clone() };
    let pupil_view = window.global::<PupilView>();
    let wiring = at.clone();
    pupil_view.on_open(with_window(window, move |window| open(window, &wiring)));
    let wiring = at.clone();
    pupil_view.on_show_pupil(with_window1(window, move |window, pupil_id| {
        if is_at(window, PupilViewStage::Menu) {
            show_pupil_after_pin(window, &wiring, pupil_id);
        }
    }));
    let wiring = at.clone();
    pupil_view.on_next(with_window(window, move |window| next(window, &wiring)));
    let wiring = at.clone();
    pupil_view.on_back_to_list(with_window(window, move |window| {
        if is_at(window, PupilViewStage::Grades) || is_at(window, PupilViewStage::Pin) {
            show_menu(window, &wiring);
        }
    }));
    let (wiring, limiter) = (at.clone(), limiter.clone());
    pupil_view.on_unlock(with_window1(window, move |window, pin: SharedString| {
        unlock(window, &wiring, &limiter, &pin);
    }));
    let wiring = at.clone();
    pupil_view.on_choose_pin_asked(with_window1(window, move |window, asked| choose_pin_asked(window, &wiring, asked)));
    let wiring = at.clone();
    pupil_view.on_leave(with_window(window, move |window| {
        if is_at(window, PupilViewStage::Menu) {
            leave_after_pin(window, &wiring);
        }
    }));
}

/// Shows when the pupil view asks for the PIN, as the saved settings say.
pub fn show_pin_choice(window: &AppWindow, pin: PupilViewPin) {
    window.global::<PupilView>().set_pin_asked(to_ui(pin));
}

/// Saves when the pupil view asks for the PIN; the choice shows once it is saved.
fn choose_pin_asked(window: &AppWindow, at: &Wiring, asked: PinAsked) {
    view::clear_messages(window);
    let pin = match asked {
        PinAsked::EachPupil => PupilViewPin::EachPupil,
        PinAsked::OnlyToLeave => PupilViewPin::OnlyToLeave,
    };
    match at.state.borrow_mut().set_pupil_view_pin(pin) {
        Ok(()) => {
            window.global::<PupilView>().set_pin_asked(asked);
            log::info!("the pupil view asks for the PIN: {pin:?}");
        }
        Err(error) => report_failure!(window, "saving when the pupil view asks for the PIN", &error),
    }
}

fn to_ui(pin: PupilViewPin) -> PinAsked {
    match pin {
        PupilViewPin::EachPupil => PinAsked::EachPupil,
        PupilViewPin::OnlyToLeave => PinAsked::OnlyToLeave,
    }
}

/// Puts the pupil view away and forgets what it showed: leaving it, and locking the app.
pub fn end(window: &AppWindow) {
    pages::forget(window);
    if is_at(window, PupilViewStage::Off) {
        return;
    }
    view::clear_messages(window);
    go_to(window, PupilViewStage::Off);
    log::info!("pupil view closed");
}

fn is_at(window: &AppWindow, stage: PupilViewStage) -> bool {
    window.global::<PupilView>().get_stage() == stage
}

fn go_to(window: &AppWindow, stage: PupilViewStage) {
    window.global::<PupilView>().set_stage(stage);
}

/// Says `message` where errors are.
fn say(window: &AppWindow, message: SheetMessage) {
    view::show_error_text(window, i18n::text(i18n::current(), &Message::Sheet(message)));
}

/// Covers the sheet with the list of pupils; no PIN, since the teacher is at the sheet. Not while an
/// update downloads or goes in: it ends in a restart, which without a PIN would open the sheet in front of the
/// pupil.
fn open(window: &AppWindow, at: &Wiring) {
    if !is_at(window, PupilViewStage::Off) {
        return;
    }
    let update = window.global::<Update>();
    if update.get_downloading() || update.get_banner() == UpdateBanner::Installing {
        say(window, SheetMessage::PupilViewWhileUpdating);
        return;
    }
    show_menu(window, at);
    log::info!("pupil view opened");
}

/// The list, with the class's pupils as they are now and nothing left of the last one. Pupils that
/// can't be read are said on it.
fn show_menu(window: &AppWindow, at: &Wiring) {
    view::clear_messages(window);
    pages::forget(window);
    go_to(window, PupilViewStage::Menu);
    if let Err(error) = pages::fill_menu(window, &at.state) {
        report_failure!(window, "listing the pupils", &error);
    }
}

/// Asks for the PIN, or goes straight to the pupil: with none set, or when Settings asks for it only
/// to leave.
fn show_pupil_after_pin(window: &AppWindow, at: &Wiring, pupil_id: i32) {
    let asks =
        at.state.borrow().is_protected() && at.state.borrow().preferences().pupil_view_pin == PupilViewPin::EachPupil;
    if !asks {
        show_pupil(window, at, pupil_id);
        return;
    }
    match pages::full_name(window, &at.state, pupil_id) {
        Ok(Some(name)) => ask_for_pin(window, pupil_id, &name),
        Ok(None) => pupil_is_gone(window, at),
        Err(error) => report_failure!(window, "showing a pupil's grades", &error),
    }
}

/// The pupil after the one on screen, by number. With none left (the list got shorter meanwhile),
/// the list.
fn next(window: &AppWindow, at: &Wiring) {
    if !is_at(window, PupilViewStage::Grades) {
        return;
    }
    let shown = window.global::<PupilView>().get_pupil().id;
    // first, so a failure is said on the list, never over the pupil's grades
    show_menu(window, at);
    match pages::next_pupil(window, &at.state, shown) {
        Ok(Some(pupil_id)) => show_pupil_after_pin(window, at, pupil_id),
        Ok(None) => log::info!("no pupil after the one shown"),
        Err(error) => report_failure!(window, "showing the next pupil", &error),
    }
}

fn leave_after_pin(window: &AppWindow, at: &Wiring) {
    if at.state.borrow().is_protected() {
        ask_for_pin(window, LEAVING, "");
    } else {
        end(window);
    }
}

/// Nothing but the PIN on screen, and the name of the pupil it is for.
fn ask_for_pin(window: &AppWindow, wanted: i32, name: &str) {
    view::clear_messages(window);
    pages::forget(window);
    let pupil_view = window.global::<PupilView>();
    pupil_view.set_wanted_pupil(wanted);
    pupil_view.set_wanted_name(name.into());
    go_to(window, PupilViewStage::Pin);
}

/// Tries the PIN; the right one does what it was asked for.
fn unlock(window: &AppWindow, at: &Wiring, limiter: &RefCell<AttemptLimiter>, pin: &str) {
    if !is_at(window, PupilViewStage::Pin) {
        return;
    }
    let outcome = limiter.borrow_mut().attempt(Instant::now(), || at.state.borrow().check_current_pin(pin));
    let pupil_view = window.global::<PupilView>();
    pupil_view.set_pin(SharedString::new());
    match outcome {
        Ok(()) if pupil_view.get_wanted_pupil() == LEAVING => end(window),
        Ok(()) => show_pupil(window, at, pupil_view.get_wanted_pupil()),
        Err(error) => pupil_view.set_pin_error(i18n::error_message(i18n::current(), &error).into()),
    }
}

/// Shows the pupil's grades, read afresh. A failure is said on the list.
fn show_pupil(window: &AppWindow, at: &Wiring, pupil_id: i32) {
    let loaded = pages::load_grades(window, &at.state, pupil_id);
    show_menu(window, at);
    match loaded {
        Ok(Some(shown)) => {
            pages::fill_grades(window, shown);
            go_to(window, PupilViewStage::Grades);
        }
        Ok(None) => pupil_is_gone(window, at),
        Err(error) => report_failure!(window, "showing a pupil's grades", &error),
    }
}

/// The pupil picked isn't in the class any more (another copy of the app removed them): the sheet
/// and the list catch up, and it is said.
fn pupil_is_gone(window: &AppWindow, at: &Wiring) {
    log::warn!("the pupil picked for the pupil view is no longer in the class");
    if at.screens.redraw_sheet(window, None) {
        show_menu(window, at);
        say(window, SheetMessage::PupilNotInClass);
    }
}

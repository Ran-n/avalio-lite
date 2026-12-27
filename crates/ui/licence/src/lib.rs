/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/07 20:25:34.463651
+ Revised: 	2026/12/27 20:41:28.388632
*/

//! The licence screen's wiring: what it shows for each answer of the licence client, activating a
//! key or checking again on the worker, so the window never waits for the network, the Settings
//! card, the sheet's warnings, and the daily check while the app runs.

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::mpsc::{self, Receiver};
use std::time::Duration;

use clavren_client::{Background, Client, Outcome};
use slint::{ComponentHandle, SharedString};

use avalio_lite_licence::{
    Notice, Reminder, asks_for_key, can_check_again, leaves_the_licence_as_it_was, notice_for, notice_for_failure,
    reminder, standing,
};
use avalio_lite_ui_shared::ui::{AppWindow, Licence};
use avalio_lite_ui_texts::{self as i18n, AppMessage, LicenceMessage, Message};
use avalio_lite_ui_workspace::worker::{self, Ending, SharedWorker};
use avalio_lite_ui_workspace::{view, with_window, with_window1};

thread_local! {
    /// What the licence screen says, to say it again in another language: a refused key isn't in the saved state.
    /// Only the UI thread uses it.
    static NOTICE: RefCell<Option<Notice>> = const { RefCell::new(None) };
}

/// What an activation or check came back with: the client's answer, or why there was none.
pub type Answer = Result<Outcome, Notice>;

pub fn wire(window: &AppWindow, client: &Arc<Client>, worker: &SharedWorker) {
    let licence = window.global::<Licence>();

    let (shared, work) = (client.clone(), worker.clone());
    licence.on_activate(with_window1(window, move |window, key: SharedString| {
        let (client, key) = (shared.clone(), key.to_string());
        let job = move || {
            client.activate(&key).map_err(|error| {
                log::error!("the licence couldn't be saved: {error}");
                Notice::NotSaved
            })
        };
        let client = shared.clone();
        start(window, &work, job, move |window, answer| show(window, &client, &answer));
    }));

    let (shared, work) = (client.clone(), worker.clone());
    licence.on_check_again(with_window(window, move |window| {
        let client = shared.clone();
        let job = move || check(&client);
        let client = shared.clone();
        start(window, &work, job, move |window, answer| show(window, &client, &answer));
    }));

    let (shared, work) = (client.clone(), worker.clone());
    licence.on_check_now(with_window(window, move |window| {
        let client = shared.clone();
        let job = move || check(&client);
        let client = shared.clone();
        start(window, &work, job, move |window, answer| checked_now(window, &client, &answer));
    }));

    let client = client.clone();
    licence.on_remind(with_window(window, move |window| remind(window, &client.status())));
}

/// The sheet is on screen again: a warning said while the lock screen or the pupil view was up was never seen.
/// Not over an error, which is said only once.
fn remind(window: &AppWindow, outcome: &Outcome) {
    if window.get_error_message().is_empty()
        && let Some(reminder) = reminder(outcome, jiff::Timestamp::now())
    {
        view::show_status(window, i18n::licence_reminder(i18n::current(), reminder));
    }
}

/// Shows the app for a valid licence, or the licence screen saying what is wrong. A request that failed,
/// or whose answer isn't about this computer's licence, never locks an app whose saved licence holds: it
/// is only reported.
pub fn show(window: &AppWindow, client: &Client, answer: &Answer) {
    let licence = window.global::<Licence>();
    licence.set_busy(false);
    let notice = match answer {
        Ok(outcome) => notice_for(outcome),
        Err(notice) => Some(notice.clone()),
    };
    let status = client.status();
    if let Some(notice) = &notice
        && status.is_licensed()
        && answer.as_ref().map_or(true, leaves_the_licence_as_it_was)
    {
        show(window, client, &Ok(status));
        view::show_error_text(window, i18n::licence_notice(i18n::current(), notice));
        return;
    }
    match (answer, notice) {
        (Ok(outcome), None) => {
            licence.set_key(SharedString::new());
            licence.set_notice(SharedString::new());
            // a backup made from the licence screen said so there; the sheet starts clean
            if !licence.get_licensed() {
                view::clear_messages(window);
            }
            licence.set_licensed(true);
            show_standing(window, outcome);
        }
        (_, notice) => {
            let notice = notice.unwrap_or(Notice::Unreachable);
            log::info!("licence screen: {notice:?}");
            licence.set_notice(i18n::licence_notice(i18n::current(), &notice).into());
            NOTICE.set(Some(notice));
            licence.set_asks_for_key(asks_for_key(&status));
            licence.set_can_check_again(can_check_again(&status));
            licence.set_licensed(false);
        }
    }
}

/// Says again what the licence screen, or the Settings card and the sheet, say about the licence, in the
/// language just chosen. A key being typed and a check under way stay as they are.
pub fn reword(window: &AppWindow, client: &Client) {
    let licence = window.global::<Licence>();
    if licence.get_licensed() {
        show_standing(window, &client.status());
        return;
    }
    NOTICE.with_borrow(|notice| {
        if let Some(notice) = notice {
            licence.set_notice(i18n::licence_notice(i18n::current(), notice).into());
        }
    });
}

/// The daily check while the app runs: whenever the last successful one is a day old, on the
/// client's own thread. A change of answer reaches the window through the event loop.
pub fn start_checks(window: &AppWindow, client: &Arc<Client>) -> std::io::Result<Background> {
    let weak = window.as_weak();
    let shared = client.clone();
    Background::spawn(client.clone(), move |outcome| {
        let client = shared.clone();
        let handed = weak.upgrade_in_event_loop(move |window| show(&window, &client, &Ok(outcome)));
        if let Err(error) = handed {
            log::info!("a licence check arrived after the window closed: {error}");
        }
    })
}

/// Tells the daily check to stop, without waiting: a request under way may take 15 s with a server that
/// doesn't answer.
pub fn stop_checks(checks: Background) -> Stopping {
    let (done, stopped) = mpsc::channel();
    let spawned = std::thread::Builder::new().name("licence-checks-stop".to_owned()).spawn(move || {
        checks.stop();
        // nobody listens any more once the wait has given up
        let _ = done.send(());
    });
    if let Err(error) = spawned {
        // the checks were dropped with the thread that didn't start, which stops them too
        log::warn!("the licence checks were stopped without a thread for it: {error}");
    }
    Stopping { stopped }
}

/// The daily check on its way to a stop.
pub struct Stopping {
    stopped: Receiver<()>,
}

impl Stopping {
    /// Waits for it, at most `limit`; past it, the check ends with the app. Whether it had stopped.
    pub fn wait(self, limit: Duration) -> bool {
        let stopped = !matches!(self.stopped.recv_timeout(limit), Err(mpsc::RecvTimeoutError::Timeout));
        if !stopped {
            log::warn!("a licence check is still under way as the app quits; it ends with the app");
        }
        stopped
    }
}

/// How often the licence's lines are worked out again while the app runs: an app left open for weeks
/// has to give its warnings too, and nobody needs a day to the minute.
pub const REFRESH: Duration = Duration::from_secs(60 * 60);

/// How often the licence screen looks whether a check in the background has renewed the licence.
pub const UNLOCK: Duration = Duration::from_secs(60);

/// Keeps the Settings card and the sheet's warning right while the app stays open, from the saved state
/// (offline), and takes the licence screen away once the licence holds again: the background check only tells
/// of a change from its own last answer, not of a lock made here. The timers stop when dropped. A warning is
/// said when it begins, not again every hour.
pub fn keep_current(window: &AppWindow, client: &Arc<Client>) -> [slint::Timer; 2] {
    let (weak, shared) = (window.as_weak(), client.clone());
    let unlock = slint::Timer::default();
    unlock.start(slint::TimerMode::Repeated, UNLOCK, move || {
        if let Some(window) = avalio_lite_ui_workspace::alive(&weak) {
            unlock_renewed(&window, &shared);
        }
    });
    let (weak, client) = (window.as_weak(), client.clone());
    // the start already said this one
    let said = Cell::new(reminder(&client.status(), jiff::Timestamp::now()));
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::Repeated, REFRESH, move || {
        if let Some(window) = avalio_lite_ui_workspace::alive(&weak) {
            refresh(&window, &client, &said);
        }
    });
    [timer, unlock]
}

/// Opens the app again when it shows the licence screen and the saved licence holds. Not during a request, whose
/// own answer comes next.
fn unlock_renewed(window: &AppWindow, client: &Client) {
    let licence = window.global::<Licence>();
    if licence.get_licensed() || licence.get_busy() {
        return;
    }
    let status = client.status();
    if status.is_licensed() {
        show(window, client, &Ok(status));
    }
}

/// One look at the saved licence: locks an app whose licence ran out meanwhile. The licence screen itself
/// stays as it is: its notice is the last answer, and a key may be half typed.
fn refresh(window: &AppWindow, client: &Client, said: &Cell<Option<Reminder>>) {
    if !window.global::<Licence>().get_licensed() {
        return;
    }
    let status = client.status();
    let now = reminder(&status, jiff::Timestamp::now());
    if status.is_licensed() && now == said.replace(now) {
        show_card(window, &status);
    } else {
        show(window, client, &Ok(status));
    }
}

/// Settings → Licence → Check now: a definitive answer applies as anywhere else; one that can't
/// decide (no internet, say) is only reported, and the app keeps running on its token.
fn checked_now(window: &AppWindow, client: &Client, answer: &Answer) {
    match answer {
        Ok(_) => {
            show(window, client, answer);
            if window.global::<Licence>().get_licensed() {
                view::show_status(window, i18n::text(i18n::current(), &Message::Licence(LicenceMessage::Confirmed)));
            }
        }
        Err(notice) => {
            window.global::<Licence>().set_busy(false);
            view::show_error_text(window, i18n::licence_notice(i18n::current(), notice));
        }
    }
}

/// The Settings card's lines and the sheet's warning for a valid licence.
fn show_standing(window: &AppWindow, outcome: &Outcome) {
    show_card(window, outcome);
    remind(window, outcome);
}

/// The Settings card's lines for a valid licence.
fn show_card(window: &AppWindow, outcome: &Outcome) {
    let licence = window.global::<Licence>();
    let language = i18n::current();
    if let Some(standing) = standing(outcome) {
        let term = match standing.ends_on {
            Some(day) => i18n::text(
                language,
                &Message::Licence(LicenceMessage::Until { date: &i18n::licence_day(language, day) }),
            ),
            None => i18n::text(language, &Message::Licence(LicenceMessage::Permanent)),
        };
        licence.set_term(term.into());
        let offline = i18n::licence_day(language, standing.offline_until);
        licence.set_offline_until(
            i18n::text(language, &Message::Licence(LicenceMessage::OfflineUntil { date: &offline })).into(),
        );
    }
}

fn check(client: &Client) -> Answer {
    client.check().map_err(|failure| {
        log::warn!("the licence check couldn't decide: {failure}");
        notice_for_failure(&failure)
    })
}

/// Marks the screen busy and runs `job` on the worker; `done` gets its answer.
fn start(
    window: &AppWindow,
    worker: &SharedWorker,
    job: impl FnOnce() -> Answer + Send + 'static,
    done: impl FnOnce(&AppWindow, Answer) + 'static,
) {
    let licence = window.global::<Licence>();
    licence.set_busy(true);
    view::clear_messages(window);
    worker::run_or(worker.as_ref(), window, ("the licence check", job), Ending { done, failed });
}

/// The check couldn't run (it couldn't start, or it broke off): the screen stops waiting and says so.
fn failed(window: &AppWindow) {
    window.global::<Licence>().set_busy(false);
    view::show_error_text(window, i18n::text(i18n::current(), &Message::App(AppMessage::BackgroundFailed)));
}

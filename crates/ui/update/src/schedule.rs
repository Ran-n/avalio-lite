/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 03:55:27.395480
+ Revised: 	2026/12/27 20:52:31.139907
*/

//! The timers and the checks: the first check after the window opens, the next one planned after
//! each check (2 s after every start, then 1 h after an answer, 15 min after a failure), and the check's result as the
//! updater records and reports it. The startup housekeeping of an earlier run is here too.

use std::time::{Duration, SystemTime};

use jiff::{Timestamp, ZonedDateTime};
use slint::ComponentHandle;

use avalio_lite_ui_shared::ui::{AppWindow, Licence};
use avalio_lite_ui_texts::{self as i18n, Message, UpdateMessage};
use avalio_lite_ui_workspace::view;
use avalio_lite_ui_workspace::worker::{self, AtQuit, Background, Named, Panicked};
use avalio_lite_update::check::{self, AFTER_ANSWER, FIRST_CHECK_DELAY, Status, next_check_in};
use avalio_lite_update::install::{Leftovers, clean_leftovers};
use avalio_lite_update::release::CheckError;
use avalio_lite_update::target::{Build, current_version};

use super::updater::{NewerData, Updater};
use super::view::show;

/// Whether a check was asked for by the user or by the timer.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Asked {
    /// by itself: a failure only changes the Settings line
    Automatically,
    /// by itself, on a screen where Settings can't be opened: a skipped version is offered there too, since
    /// nothing else leads to it
    BeforeSettings,
    /// Check now, or Stop skipping: a failure is shown too
    ByTheUser,
    /// the link on the lock, licence or setup screen: a skipped or hidden version is offered again, and
    /// the link's own line says how it went
    FromAnyScreen,
    /// a database made by a newer version was met: a skipped or hidden version is offered again,
    /// and a failure only changes the Settings line, so the database's own message stays in view
    ForNewerData,
}

impl Asked {
    /// Whoever can't get past a screen may need just the version that was skipped.
    fn looks_at_skipped_versions(self) -> bool {
        matches!(self, Self::ForNewerData | Self::FromAnyScreen | Self::BeforeSettings)
    }

    /// Whether what it finds is offered past a skip only until the app is reached. Newer data can also be met
    /// in Settings, where its version stays on offer.
    #[expect(clippy::fn_params_excessive_bools, reason = "where the window is as the answer comes")]
    fn before_settings(self, in_the_app: bool) -> bool {
        match self {
            Self::BeforeSettings | Self::FromAnyScreen => true,
            Self::ForNewerData => !in_the_app,
            Self::Automatically | Self::ByTheUser => false,
        }
    }
}

/// What an earlier run left: download files and the old updater's leftovers are cleaned up, an
/// installed copy's uninstall entry is brought to this version (and an all-users copy it left
/// behind is offered for removal), and "Updated to …" (in the banner, until its ×) or that the
/// restart failed is said once. The real app only.
pub fn after_start(window: &AppWindow, updater: &Updater) {
    let updates = &updater.updates;
    let left = Leftovers { downloads: &updates.downloads, exe: updates.exe.as_deref(), bridge: &updates.bridge };
    clean_leftovers(&left, SystemTime::now());
    #[cfg(windows)]
    if let (Build::Release(_), Some(folder)) = (updates.build, updates.exe.as_deref().and_then(|exe| exe.parent())) {
        update_uninstall_entries(folder);
        super::old_copy::find(updater, folder);
        super::view::show(window, updater);
    }
    let failed = updater.state.borrow().preferences().update_failed;
    if let Some(reason) = failed {
        log::warn!("the last update didn't restart: {reason}");
        view::show_error_text(window, i18n::text(i18n::current(), &Message::Update(UpdateMessage::NotRestarted)));
        if let Err(error) = updater.state.borrow_mut().set_update_failed(None) {
            log::warn!("couldn't clear the note of the failed restart: {error}");
        }
    }
    note_version(window, updater);
}

/// Notes the version that runs, once there are settings to note it in, and says "Updated to …" when the last
/// run was another.
fn note_version(window: &AppWindow, updater: &Updater) {
    if updater.state.borrow().config().is_none() {
        return;
    }
    let version = current_version().to_string();
    let noted = updater.state.borrow_mut().note_version(&version);
    match noted {
        // a first run (nothing noted yet) is no update
        Ok(Some(_)) => {
            log::info!("updated to avalio-lite {version}");
            updater.inner.borrow_mut().updated = true;
            show(window, updater);
        }
        Ok(None) => {}
        Err(error) => log::warn!("couldn't note the version that ran: {error}"),
    }
}

/// Brings the uninstall entry of the copy in `folder` to this version: the user's own, and the one for
/// all users, which only administrator rights can write (the updater's helper does it with them; this
/// covers an all-users folder the user may write to, when the app runs with those rights).
#[cfg(windows)]
fn update_uninstall_entries(folder: &std::path::Path) {
    use avalio_lite_update::windows::UninstallEntry;
    for (whose, mut entry) in [("own", UninstallEntry::default()), ("all-users", UninstallEntry::all_users())] {
        match avalio_lite_update::registration::bring_up_to_date(&mut entry, folder, &current_version()) {
            Ok(outcome) => log::info!("{whose} uninstall entry: {outcome:?}"),
            Err(error) => {
                log::warn!("couldn't update the {whose} uninstall entry: {error}");
            }
        }
    }
}

/// Starts the automatic checks, the first one `FIRST_CHECK_DELAY` after the window opens.
pub fn start(window: &AppWindow, updater: &Updater) {
    show(window, updater);
    schedule(window, updater, FIRST_CHECK_DELAY);
    let (weak, shared) = (window.as_weak(), updater.clone());
    let watch = slint::Timer::default();
    watch.start(slint::TimerMode::Repeated, NEWER_DATA_POLL, move || {
        if let Some(window) = avalio_lite_ui_workspace::alive(&weak) {
            look_for_newer_data(&window, &shared);
        }
    });
    updater.inner.borrow_mut().newer_data_watch = Some(watch);
}

/// How often the flag of a newer database is looked at.
const NEWER_DATA_POLL: Duration = Duration::from_millis(500);

/// When a database made by a newer version was met since the last look: checks now, whatever the
/// automatic setting, so the banner offers that version even on the lock or setup screen; a check that
/// fails is made again until one gets an answer. Public for the headless tests, which have no event
/// loop for the timer.
pub fn look_for_newer_data(window: &AppWindow, updater: &Updater) {
    // a check under way may have left out a skipped version: the flag stays for the look after it
    if updater.inner.borrow().checking {
        return;
    }
    if avalio_lite_db::migrations::take_newer_schema_seen() && updater.updates.build != Build::Source {
        log::warn!("a database from a newer version: checking for it now");
        updater.inner.borrow_mut().dismissed = None;
        updater.inner.borrow_mut().newer_data = NewerData::ToFind(0);
        check_now(window, updater, Asked::ForNewerData);
    }
}

/// The first wait after a failed check for newer data; each further failure doubles it, up to
/// `NEWER_DATA_LONGEST`.
pub const NEWER_DATA_RETRY: Duration = Duration::from_secs(60);
const NEWER_DATA_LONGEST: Duration = Duration::from_secs(60 * 60);

/// While the version for a newer database is to be found, plans another check after any that ended without
/// saying: one that failed, or an automatic one, which leaves a skipped version out.
fn retry_for_newer_data(window: &AppWindow, updater: &Updater, asked: Asked, ended: Ended) {
    let mut inner = updater.inner.borrow_mut();
    let NewerData::ToFind(tries) = inner.newer_data else { return };
    if ended == Ended::Answered && asked.looks_at_skipped_versions() {
        inner.newer_data = NewerData::Answered;
        inner.newer_data_retry = None;
        return;
    }
    let wait = NEWER_DATA_RETRY.saturating_mul(2u32.saturating_pow(tries)).min(NEWER_DATA_LONGEST);
    inner.newer_data = NewerData::ToFind(tries.saturating_add(1));
    let (weak, shared) = (window.as_weak(), updater.clone());
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::SingleShot, wait, move || {
        if let Some(window) = avalio_lite_ui_workspace::alive(&weak) {
            check_now(&window, &shared, Asked::ForNewerData);
        }
    });
    inner.newer_data_retry = Some(timer);
    log::info!("the check for the newer version is made again in {wait:?}");
}

/// How a check ended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Ended {
    /// at least one source answered
    Answered,
    Failed,
}

/// Whether the user is past the screens before the app (setup, lock, licence), so Settings can be opened.
pub(super) fn settings_reachable(window: &AppWindow) -> bool {
    !window.get_setup_required() && !window.get_locked() && window.global::<Licence>().get_licensed()
}

/// (Re)plans the next automatic check, after `wait`. Any timer planned before is dropped. The timer runs
/// with automatic checks off too: whether to check is decided when it is due (`check_due`).
pub(super) fn schedule(window: &AppWindow, updater: &Updater, wait: Duration) {
    let mut inner = updater.inner.borrow_mut();
    inner.generation += 1;
    inner.timer = None;
    if !updater.updates.automatic || updater.updates.build == Build::Source {
        return;
    }
    let generation = inner.generation;
    let (weak, shared) = (window.as_weak(), updater.clone());
    let timer = slint::Timer::default();
    timer.start(slint::TimerMode::SingleShot, wait, move || {
        if shared.inner.borrow().generation != generation {
            return;
        }
        if let Some(window) = avalio_lite_ui_workspace::alive(&weak) {
            check_due(&window, &shared);
        }
    });
    inner.timer = Some(timer);
    log::info!("next automatic check in {wait:?}");
}

/// What the timer runs. With automatic checks off it only looks where Settings can't be opened, since a
/// newer version may be what gets the user further.
fn check_due(window: &AppWindow, updater: &Updater) {
    if settings_reachable(window) && !updater.state.borrow().preferences().check_automatically {
        schedule(window, updater, AFTER_ANSWER);
    } else {
        automatic_check(window, updater);
    }
}

/// A check whose failure only changes the Settings line. Public for the headless tests, which have no event
/// loop for the timer to fire on.
pub fn automatic_check(window: &AppWindow, updater: &Updater) {
    let asked = if settings_reachable(window) { Asked::Automatically } else { Asked::BeforeSettings };
    check_now(window, updater, asked);
}

/// Back on a screen before the app (locked again, or the licence ended): what the checks in the app left
/// out, by a skip or with automatic checks off, is looked for at once.
pub(super) fn app_left(window: &AppWindow, updater: &Updater) {
    let preferences = updater.state.borrow().preferences();
    let left_out = !preferences.check_automatically || preferences.skipped_version.is_some();
    if left_out && updater.inner.borrow().offer.is_none() {
        schedule(window, updater, FIRST_CHECK_DELAY);
    }
}

/// The app is reached: a version offered on a screen before it although it was skipped goes back to being
/// skipped, as in Settings. Not once its download has begun.
pub(super) fn app_reached(window: &AppWindow, updater: &Updater) {
    let skipped = skipped_version(updater);
    let mut inner = updater.inner.borrow_mut();
    if !std::mem::take(&mut inner.offered_before_settings) || inner.download.is_some() {
        return;
    }
    let version = inner.offer.as_ref().map(|offer| offer.version().clone());
    let Some(version) = version.filter(|version| skipped.is_some_and(|skipped| *version <= skipped)) else { return };
    inner.skip_offer(version);
    inner.newer_data = NewerData::NotMet;
    drop(inner);
    show(window, updater);
}

/// Checks now, on its own thread (`avalio-lite-update`), abandoned at quit.
pub(super) fn check_now(window: &AppWindow, updater: &Updater, asked: Asked) {
    if updater.inner.borrow().checking {
        return;
    }
    if asked == Asked::ByTheUser {
        view::clear_messages(window);
    }
    updater.inner.borrow_mut().checking = true;
    show(window, updater);
    let sources = updater.updates.sources.clone();
    let build = updater.updates.build;
    let skipped = if looks_past_skips(updater, asked) { None } else { skipped_version(updater) };
    let shared = updater.clone();
    let on = Background {
        worker: updater.updates.worker.as_ref(),
        thread: Named { name: "avalio-lite-update", at_quit: AtQuit::Abandon },
    };
    let started = worker::run_named(
        on,
        window,
        move || check::check(&sources, build, &current_version(), skipped.as_ref()),
        move |window, status| checked(window, &shared, asked, status),
    );
    if let Err(error) = started {
        log::error!("the check couldn't be started: {error}");
        checked(window, updater, asked, Err(Panicked));
    }
}

/// Whether a skipped version is offered all the same: by how the check was asked for, or because a database met
/// in this run needs it.
fn looks_past_skips(updater: &Updater, asked: Asked) -> bool {
    asked.looks_at_skipped_versions() || updater.inner.borrow().newer_data != NewerData::NotMet
}

/// The version saved as skipped.
fn skipped_version(updater: &Updater) -> Option<semver::Version> {
    updater.state.borrow().preferences().skipped_version.and_then(|text| semver::Version::parse(&text).ok())
}

/// The answer as the skip saved by now has it, since a version can be skipped while the check runs.
fn heed_skip(updater: &Updater, asked: Asked, status: Status) -> Status {
    match status {
        Status::Available(offer)
            if !looks_past_skips(updater, asked)
                && skipped_version(updater).is_some_and(|skipped| *offer.version() <= skipped) =>
        {
            Status::Skipped(offer.version().clone())
        }
        status => status,
    }
}

/// A check's result: recorded, reported, the next check planned and the view redrawn.
fn checked(window: &AppWindow, updater: &Updater, asked: Asked, status: Result<Status, Panicked>) {
    // a check whose thread broke off counts as failed everywhere
    let status = heed_skip(updater, asked, status.unwrap_or_else(|Panicked| broke_off(updater)));
    let ended = if matches!(status, Status::Failed(_)) { Ended::Failed } else { Ended::Answered };
    let in_the_app = settings_reachable(window);
    if ended == Ended::Answered {
        updater.inner.borrow_mut().offered_before_settings = asked.before_settings(in_the_app);
    }
    record(updater, &status);
    if matches!(status, Status::Skipped(_)) && skipped_version(updater).is_none() {
        // Stop skipping, pressed while the check ran, asked for a check that couldn't start then
        check_now(window, updater, Asked::ByTheUser);
        return;
    }
    let mut wait = next_check_in(&status);
    if in_the_app {
        // the user got past the screens before the app while it was under way, if it was asked there
        app_reached(window, updater);
    } else if matches!(status, Status::Skipped(_)) {
        // asked in the app, answered on a screen before it, where a skipped version is offered
        wait = FIRST_CHECK_DELAY;
    }
    report(window, updater, asked, &status);
    schedule(window, updater, wait);
    retry_for_newer_data(window, updater, asked, ended);
    show(window, updater);
}

/// A check whose thread broke off: every source failed with `BrokeOff`.
fn broke_off(updater: &Updater) -> Status {
    let reasons =
        updater.updates.sources.iter().map(|source| (source.name().to_owned(), CheckError::BrokeOff)).collect();
    Status::Failed(reasons)
}

/// Notes the result in the updater: the check is no longer running, the offer is set or cleared,
/// and the status line gets the result and its time.
fn record(updater: &Updater, status: &Status) {
    let mut inner = updater.inner.borrow_mut();
    inner.checking = false;
    match status {
        Status::Available(offer) => inner.offer = Some(offer.clone()),
        Status::UpToDate | Status::NoBuild(_) | Status::Skipped(_) | Status::SourceBuild => inner.offer = None,
        // a failed check never removes an offer already known
        Status::Failed(_) => {}
    }
    inner.status = Some((status.clone(), ZonedDateTime::now()));
}

/// Logs the result; a failure is said when the user asked for the check in Settings, and a successful
/// check's time is saved as the last check, once there are settings to save it in.
fn report(window: &AppWindow, updater: &Updater, asked: Asked, status: &Status) {
    match status {
        Status::Failed(reasons) => {
            log::warn!("the check failed: {reasons:?}");
            if asked == Asked::ByTheUser {
                view::show_error_text(
                    window,
                    i18n::text(i18n::current(), &Message::Update(UpdateMessage::CheckFailed { reasons })),
                );
            }
        }
        other => {
            log::info!("check finished: {other:?}");
            let mut state = updater.state.borrow_mut();
            if state.config().is_some()
                && let Err(error) = state.set_last_check(Timestamp::now())
            {
                log::warn!("couldn't note when updates were last checked: {error}");
            }
        }
    }
}

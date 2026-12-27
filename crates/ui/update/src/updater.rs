/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 03:55:27.325306
+ Revised: 	2026/12/27 21:12:16.634889
*/

//! The updater's state, shared by the other UI modules: what the check found, the offer, the
//! download under way and the program to restart. Quitting and the restart note are here too.

use std::cell::RefCell;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use ed25519_dalek::VerifyingKey;
use jiff::ZonedDateTime;

use avalio_lite_ui_workspace::SharedState;
use avalio_lite_ui_workspace::worker::SharedWorker;
use avalio_lite_update::check::{Offer, Status};
use avalio_lite_update::download::{Limits, Verified};
use avalio_lite_update::registration::OldCopy;
use avalio_lite_update::release::UpdateError;
use avalio_lite_update::source::{Http, SharedSource};
use avalio_lite_update::target::Build;

/// How long quitting waits for a cancelled download's thread.
pub const QUIT_WAIT: Duration = Duration::from_secs(5);

/// Where updates come from and go to.
pub struct Updates {
    /// GitHub first, then GitLab
    pub sources: Vec<SharedSource>,
    /// the client the proof and the download use
    pub http: Http,
    /// the release keys this build trusts
    pub keys: Vec<VerifyingKey>,
    pub build: Build,
    /// the running program, read at start; replaced by an update
    pub exe: Option<PathBuf>,
    pub downloads: PathBuf,
    /// where the updater of 0.6.0 to 0.10.0 left its files, cleaned up at start
    pub bridge: PathBuf,
    pub limits: Limits,
    /// automatic checks; always off under the UI test driver
    pub automatic: bool,
    /// runs the check, the download and the install off the UI thread (at once, in the headless tests)
    pub worker: SharedWorker,
    /// puts the verified download in place of the program: `install::replace` in the app, a plain
    /// move of scratch files in the tests (never the test's own exe)
    pub replace: fn(&std::path::Path, &Verified) -> Result<(), UpdateError>,
}

/// What an update under way is doing.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Step {
    /// Cancel and quitting stop it
    Downloading,
    /// the verified download is going in place: nothing stops it any more
    Placing,
}

/// An update under way.
pub(super) struct Running {
    /// the version being downloaded or put in place
    pub(super) version: semver::Version,
    pub(super) step: Step,
    /// set by Cancel or quit; the download stops at its next check
    pub(super) cancel: Arc<AtomicBool>,
    /// set by its thread when it has ended
    pub(super) finished: Arc<AtomicBool>,
}

/// A database from a newer version met in this run. Once there is one, a skipped version is offered all the
/// same, until it is skipped again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct NewerData {
    /// the version that reads it is still to be found: how many checks have ended without an answer about it
    pub(super) to_find: Option<u32>,
    /// met past the screens before the app, so its version stays on offer there
    pub(super) in_the_app: bool,
}

/// Everything the updater remembers while the window is open.
#[derive(Default)]
pub(super) struct Inner {
    /// what the last check of this run found, and when it ended
    pub(super) status: Option<(Status, ZonedDateTime)>,
    /// the newer version on offer; a failed check never removes it
    pub(super) offer: Option<Offer>,
    /// the offer came from a check on a screen before the app, which looks past a skipped version
    pub(super) offered_before_settings: bool,
    /// ×, or a skip, hid the banner for this version until the next start
    pub(super) dismissed: Option<semver::Version>,
    /// whether a check is running
    pub(super) checking: bool,
    /// the update under way, if any
    pub(super) download: Option<Running>,
    /// counts schedule changes, so a timer from before one does nothing
    pub(super) generation: u64,
    /// the timer for the next automatic check
    pub(super) timer: Option<slint::Timer>,
    /// the program to start once the app has shut down: the update is in place
    pub(super) restart: Option<PathBuf>,
    /// an all-users copy this one left behind, while its banner isn't dismissed or acted on
    pub(super) old_copy: Option<OldCopy>,
    /// this run is a newer version than the last: the banner says so until its × (or a restart)
    pub(super) updated: bool,
    /// the timer that looks for a database from a newer version (`schedule::look_for_newer_data`)
    pub(super) newer_data_watch: Option<slint::Timer>,
    pub(super) newer_data: Option<NewerData>,
    /// the timer for the next check for the version that reads such a database
    pub(super) newer_data_retry: Option<slint::Timer>,
}

impl Inner {
    /// The offer of `version` goes, and the status line says it is skipped.
    pub(super) fn skip_offer(&mut self, version: semver::Version) {
        let checked = self.status.as_ref().map_or_else(ZonedDateTime::now, |(_, at)| at.clone());
        self.status = Some((Status::Skipped(version), checked));
        self.offer = None;
    }

    /// The version that newer data needs was skipped: it isn't looked for any more.
    pub(super) fn forget_newer_data(&mut self) {
        self.newer_data = None;
        self.newer_data_retry = None;
    }
}

/// The updater as the window holds it: the state, the settings and the mutable part behind a cell.
#[derive(Clone)]
pub struct Updater {
    /// the app's saved state, where the update settings and the last check are kept
    pub(super) state: SharedState,
    /// the fixed inputs of the updater
    pub(super) updates: Rc<Updates>,
    /// the mutable part
    pub(super) inner: Rc<RefCell<Inner>>,
}

impl Updater {
    /// An updater for the window's state, with nothing checked or downloaded yet.
    pub fn new(state: &SharedState, updates: Updates) -> Self {
        Self { state: state.clone(), updates: Rc::new(updates), inner: Rc::default() }
    }

    /// The program to start once the app has shut down, when an update was put in place.
    pub fn restart(&self) -> Option<PathBuf> {
        self.inner.borrow().restart.clone()
    }

    /// Notes the all-users copy this one left behind (`None`: none), which the banner offers to
    /// remove once nothing about a new version is showing. Shown at the next `show`.
    pub fn note_old_copy(&self, old: Option<OldCopy>) {
        self.inner.borrow_mut().old_copy = old;
    }

    /// The newer version on offer.
    pub fn offer(&self) -> Option<Offer> {
        self.inner.borrow().offer.clone()
    }

    /// As the app quits: no more timers; a download is cancelled (its file deleted), and it or the
    /// install is waited for up to `QUIT_WAIT`, so the app never exits halfway through it. A check is
    /// abandoned: it only reads.
    pub fn quit(&self) {
        let mut inner = self.inner.borrow_mut();
        inner.generation += 1;
        inner.timer = None;
        inner.newer_data_watch = None;
        inner.newer_data_retry = None;
        if let Some(running) = &inner.download {
            running.cancel.store(true, Ordering::SeqCst);
            let deadline = Instant::now() + QUIT_WAIT;
            while !running.finished.load(Ordering::SeqCst) && Instant::now() < deadline {
                std::thread::sleep(Duration::from_millis(20));
            }
            if !running.finished.load(Ordering::SeqCst) {
                log::warn!("the update under way didn't end within {QUIT_WAIT:?}");
            }
        }
    }

    /// Keeps that the new version couldn't be started, for the next start to say.
    pub fn not_restarted(&self, reason: &str) {
        log::error!("the new version couldn't be started: {reason}");
        if let Err(error) = self.state.borrow_mut().set_update_failed(Some(reason.to_owned())) {
            log::error!("couldn't keep that the update didn't restart ({reason}): {error}");
        }
    }
}

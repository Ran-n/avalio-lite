/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:09:12.477876
+ Revised: 	2026/12/24 23:02:57.353280
*/

//! Starting the app a second time: the copy already open comes to the front, and the new one ends.

use std::path::Path;
use std::time::{Duration, Instant};

use avalio_lite_storage::instance::{Claim, Held, claim};
use avalio_lite_ui_texts::{self as i18n, AppMessage, Message};
use avalio_lite_ui_workspace::SharedDialogs;

/// How long a start waits for a copy that shows no window: it may be closing, with a licence check or a
/// download to end first.
const CLOSING_WAIT: Duration = Duration::from_secs(8);
const POLL: Duration = Duration::from_millis(100);

/// The one running app of a settings folder, until dropped.
pub struct Instance {
    /// `None` where the folder can't be locked, and the app runs without the guard
    _held: Option<Held>,
}

/// Claims the settings folder `dir`. `None` when another copy has it: its window is in front now, or the user
/// was told it couldn't be found.
pub fn first(dir: &Path, dialogs: &SharedDialogs) -> Option<Instance> {
    let deadline = Instant::now() + CLOSING_WAIT;
    loop {
        match claim(dir) {
            Ok(Claim::First(held)) => return Some(Instance { _held: Some(held) }),
            Ok(Claim::Taken(process)) if process.is_some_and(bring_forward) => {
                log::info!("already open; its window was brought forward");
                return None;
            }
            Ok(Claim::Taken(_)) if Instant::now() < deadline => std::thread::sleep(POLL),
            Ok(Claim::Taken(process)) => {
                log::error!("already open (process {process:?}), with no window to bring forward");
                dialogs.show_fatal(&i18n::text(i18n::current(), &Message::App(AppMessage::AlreadyOpen)));
                return None;
            }
            Err(error) => {
                log::warn!("can't tell whether the app is already open: {error}");
                return Some(Instance { _held: None });
            }
        }
    }
}

#[cfg(windows)]
fn bring_forward(process: u32) -> bool {
    avalio_lite_windows::foreground::bring_forward(process)
}

#[cfg(not(windows))]
fn bring_forward(_process: u32) -> bool {
    false
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 00:26:07.590541
+ Revised: 	2026/12/24 23:02:36.772446
*/

//! The texts the whole app shows when something outside a screen fails, in English.

use crate::messages::AppMessage;

/// An app-level text in English.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite couldn't start. Close it and open it again; if that keeps happening, the log has the details."
                .to_owned()
        }
        AppMessage::AlreadyOpen => {
            "avalio lite is already open, but its window couldn't be found. Close it and try again.".to_owned()
        }
        AppMessage::BackgroundFailed => "That couldn't be started. Try again; the log has the details.".to_owned(),
        AppMessage::LinkFailed { address } => format!("{address} couldn't be opened. Copy it into your browser."),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:55.390180
+ Revised: 	2026/12/24 23:02:42.569932
*/

//! The texts the whole app shows when something outside a screen fails, in German.

use crate::messages::AppMessage;

/// An app-level text in German.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite konnte nicht gestartet werden. Schließen Sie es und öffnen Sie es erneut; wenn das weiter passiert, enthält das Protokoll die Details."
                .to_owned()
        }
        AppMessage::AlreadyOpen => {
            "avalio lite ist bereits geöffnet, aber das Fenster wurde nicht gefunden. Schließen Sie es und versuchen Sie es erneut.".to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Konnte nicht gestartet werden. Versuchen Sie es erneut; das Protokoll enthält die Details.".to_owned()
        }
        AppMessage::LinkFailed { address } => {
            format!("{address} konnte nicht geöffnet werden. Kopieren Sie die Adresse in den Browser.")
        }
    }
}

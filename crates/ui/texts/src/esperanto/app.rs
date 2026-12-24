/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:32.258902
+ Revised: 	2026/12/24 13:15:08.143815
*/

//! The texts the whole app shows when something outside a screen fails, in Esperanto.

use crate::messages::AppMessage;

/// An app-level text in Esperanto.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite ne povis komenciĝi. Fermu ĝin kaj malfermu denove; se tio daŭre okazas, la protokolo enhavas la detalojn."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Tio ne povis komenciĝi. Provu denove; la protokolo enhavas la detalojn.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("{address} ne povis malfermiĝi. Kopiu ĝin en vian retumilon."),
    }
}

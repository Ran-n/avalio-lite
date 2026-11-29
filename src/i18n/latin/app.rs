// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:15.201295
//+ Revised: 	2026/11/28 21:28:15.201295
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Latin.

use crate::i18n::messages::AppMessage;

/// An app-level text in Latin.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite incipere non potuit. Claude et iterum aperi; si id saepius accidit, commentarius rationes continet."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Hoc incipi non potuit. Iterum conare; commentarius rationes continet.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("{address} aperiri non potuit. Copia in retiacula tua."),
    }
}

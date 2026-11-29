// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:38.634798
//+ Revised: 	2026/11/28 21:26:38.634798
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Basque.

use crate::i18n::messages::AppMessage;

/// An app-level text in Basque.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "Ezin izan da avalio lite hasi. Itxi eta berriro ireki; jarraitzen badu, erregistroak xehetasunak ditu."
                .to_owned()
        }
        AppMessage::BackgroundFailed => "Ezin izan da hasi. Saiatu berriro; erregistroak xehetasunak ditu.".to_owned(),
        AppMessage::LinkFailed { address } => {
            format!("Ezin izan da {address} ireki. Kopiatu nabigatzailean.")
        }
    }
}

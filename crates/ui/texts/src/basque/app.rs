/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:38.634798
+ Revised: 	2026/12/24 23:02:33.237502
*/

//! The texts the whole app shows when something outside a screen fails, in Basque.

use crate::messages::AppMessage;

/// An app-level text in Basque.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "Ezin izan da avalio lite hasi. Itxi eta berriro ireki; jarraitzen badu, erregistroak xehetasunak ditu."
                .to_owned()
        }
        AppMessage::AlreadyOpen => {
            "avalio lite irekita dago dagoeneko, baina ezin izan da haren leihoa aurkitu. Itxi eta saiatu berriro."
                .to_owned()
        }
        AppMessage::BackgroundFailed => "Ezin izan da hasi. Saiatu berriro; erregistroak xehetasunak ditu.".to_owned(),
        AppMessage::LinkFailed { address } => {
            format!("Ezin izan da {address} ireki. Kopiatu nabigatzailean.")
        }
    }
}

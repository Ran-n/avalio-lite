// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:42.088449
//+ Revised: 	2026/11/28 21:27:42.088449
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in French.

use crate::i18n::messages::AppMessage;

/// An app-level text in French.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite n'a pas pu démarrer. Ferme-le et rouvre-le ; si cela se reproduit, le journal contient les détails."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Impossible de lancer cette action. Réessaie ; le journal contient les détails.".to_owned()
        }
        AppMessage::LinkFailed { address } => {
            format!("Impossible d'ouvrir {address}. Copie-le dans ton navigateur.")
        }
    }
}

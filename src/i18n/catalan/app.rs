// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:52.270971
//+ Revised: 	2026/11/28 21:26:52.270971
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Catalan.

use crate::i18n::messages::AppMessage;

/// An app-level text in Catalan.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "No s'ha pogut iniciar avalio lite. Tanca-la i torna-la a obrir; si continua passant, el registre té els detalls."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "No s'ha pogut iniciar. Torna-ho a provar; el registre té els detalls.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("No s'ha pogut obrir {address}. Copia-ho al navegador."),
    }
}

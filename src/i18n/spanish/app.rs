// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:42.339307
//+ Revised: 	2026/11/28 21:28:42.339307
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Spanish.

use crate::i18n::messages::AppMessage;

/// An app-level text in Spanish.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "No se pudo iniciar avalio lite. Ciérrala y ábrela de nuevo; si sigue pasando, el registro tiene los detalles."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "No se pudo iniciar. Inténtalo de nuevo; el registro tiene los detalles.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("No se pudo abrir {address}. Cópialo en el navegador."),
    }
}

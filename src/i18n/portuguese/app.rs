// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:24.089552
//+ Revised: 	2026/11/28 21:28:24.089552
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Portuguese.

use crate::i18n::messages::AppMessage;

/// An app-level text in Portuguese.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "Não foi possível iniciar o avalio lite. Fecha-o e abre-o de novo; se continuar a acontecer, o registo tem os detalhes."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Não foi possível iniciar. Tenta de novo; o registo tem os detalhes.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("Não foi possível abrir {address}. Copia-o para o navegador."),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:42.339307
+ Revised: 	2026/12/24 23:02:52.319436
*/

//! The texts the whole app shows when something outside a screen fails, in Spanish.

use crate::messages::AppMessage;

/// An app-level text in Spanish.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "No se pudo iniciar avalio lite. Ciérralo y ábrelo de nuevo; si sigue pasando, el registro tiene los detalles."
                .to_owned()
        }
        AppMessage::AlreadyOpen => {
            "avalio lite ya está abierto, pero no se encontró su ventana. Ciérralo e inténtalo de nuevo.".to_owned()
        }
        AppMessage::BackgroundFailed => {
            "No se pudo iniciar. Inténtalo de nuevo; el registro tiene los detalles.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("No se pudo abrir {address}. Cópialo en el navegador."),
    }
}

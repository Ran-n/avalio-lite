// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:05.679207
//+ Revised: 	2026/11/28 21:28:05.679207
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Italian.

use crate::i18n::messages::AppMessage;

/// An app-level text in Italian.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite non è riuscito ad avviarsi. Chiudilo e riaprilo; se succede ancora, il registro contiene i dettagli."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Impossibile avviare l'operazione. Riprova; il registro contiene i dettagli.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("Impossibile aprire {address}. Copialo nel browser."),
    }
}

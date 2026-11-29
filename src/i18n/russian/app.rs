// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:33.291646
//+ Revised: 	2026/11/28 21:28:33.291646
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Russian.

use crate::i18n::messages::AppMessage;

/// An app-level text in Russian.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "Не удалось запустить avalio lite. Закройте программу и откройте её снова; если это повторяется, подробности есть в журнале."
                .to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Не удалось запустить фоновую задачу. Попробуйте снова; подробности есть в журнале.".to_owned()
        }
        AppMessage::LinkFailed { address } => {
            format!("Не удалось открыть {address}. Скопируйте адрес и откройте его в браузере.")
        }
    }
}

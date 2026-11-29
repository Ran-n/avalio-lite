// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:53.721707
//+ Revised: 	2026/11/28 21:28:53.721707
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in High Valyrian.

use crate::i18n::messages::AppMessage;

/// An app-level text in High Valyrian.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite ōvi nē pōte. Lōrvi ēs pe ōvi anōn; jaqi ke ēs kēpa ōdi, rekordi ir ēs dātagor.".to_owned()
        }
        AppMessage::BackgroundFailed => "Ēs nē pōte ōvi. Tāzi anōn; rekordi ir ēs dātagor.".to_owned(),
        AppMessage::LinkFailed { address } => format!("{address} nē ōvi pōte. Kopi ēs ir ēs retumilōr."),
    }
}

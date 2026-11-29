// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:11.454830
//+ Revised: 	2026/11/28 21:28:11.454830
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Italian.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Italian.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} ora è {keys}."),
        ShortcutsMessage::ShortcutsReset => {
            "Tutte le scorciatoie da tastiera sono tornate ai valori predefiniti.".to_owned()
        }
    }
}

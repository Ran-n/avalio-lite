// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:01.168813
//+ Revised: 	2026/11/28 21:28:01.168813
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in German.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in German.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} ist jetzt {keys}."),
        ShortcutsMessage::ShortcutsReset => {
            "Alle Tastenkürzel sind wieder auf die Standardwerte zurückgesetzt.".to_owned()
        }
    }
}

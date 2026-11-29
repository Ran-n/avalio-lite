// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:29.755475
//+ Revised: 	2026/11/28 21:28:29.755475
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Portuguese.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Portuguese.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} passa a ser {keys}."),
        ShortcutsMessage::ShortcutsReset => "Todos os atalhos de teclado voltaram aos predefinidos.".to_owned(),
    }
}

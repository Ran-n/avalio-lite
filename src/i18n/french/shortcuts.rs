// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:50.555583
//+ Revised: 	2026/11/28 21:27:50.555583
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in French.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in French.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} est maintenant {keys}."),
        ShortcutsMessage::ShortcutsReset => {
            "Tous les raccourcis clavier sont revenus à leurs valeurs par défaut.".to_owned()
        }
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:21.180797
//+ Revised: 	2026/11/28 21:28:21.180797
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Latin.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Latin.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} nunc est {keys}."),
        ShortcutsMessage::ShortcutsReset => "Omnia compendia claviaturae ad initialia redierunt.".to_owned(),
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:57.539557
//+ Revised: 	2026/11/28 21:28:57.539557
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in High Valyrian.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in High Valyrian.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} nūn ir {keys}."),
        ShortcutsMessage::ShortcutsReset => "Ōmi kessa-kōri ir zirāni ō ēs initiāl.".to_owned(),
    }
}

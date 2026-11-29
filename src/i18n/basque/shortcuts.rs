// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:47.027570
//+ Revised: 	2026/11/28 21:26:47.027570
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Basque.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Basque.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} orain {keys} da."),
        ShortcutsMessage::ShortcutsReset => "Teklatuko lasterbide guztiak jatorrizkoak dira berriro.".to_owned(),
    }
}

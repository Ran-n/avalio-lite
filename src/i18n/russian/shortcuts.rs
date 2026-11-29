// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:38.957514
//+ Revised: 	2026/11/28 21:28:38.957514
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Russian.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Russian.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} теперь: {keys}."),
        ShortcutsMessage::ShortcutsReset => "Все сочетания клавиш возвращены к значениям по умолчанию.".to_owned(),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:51.170157
+ Revised: 	2026/12/24 13:15:13.108575
*/

//! The texts about keyboard shortcuts, in Spanish.

use crate::messages::ShortcutsMessage;

/// A shortcut text in Spanish.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} ahora es {keys}."),
        ShortcutsMessage::ShortcutsReset => "Todos los atajos de teclado vuelven a ser los predeterminados.".to_owned(),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:07.957963
+ Revised: 	2026/12/24 13:15:06.608251
*/

//! The texts about keyboard shortcuts, in Catalan.

use crate::messages::ShortcutsMessage;

/// A shortcut text in Catalan.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} ara és {keys}."),
        ShortcutsMessage::ShortcutsReset => "Totes les dreceres de teclat tornen a ser les predeterminades.".to_owned(),
    }
}

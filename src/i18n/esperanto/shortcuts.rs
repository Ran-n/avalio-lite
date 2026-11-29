// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:37.790222
//+ Revised: 	2026/11/28 21:27:37.790222
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Esperanto.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Esperanto.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} nun estas {keys}."),
        ShortcutsMessage::ShortcutsReset => "Ĉiuj klavaraj mallongigoj revenis al siaj defaŭltoj.".to_owned(),
    }
}

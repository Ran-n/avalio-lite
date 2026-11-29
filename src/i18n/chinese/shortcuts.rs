// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:25.986808
//+ Revised: 	2026/11/28 21:27:25.986808
// -----------------------------------------------------------------------------

//! The texts about keyboard shortcuts, in Chinese.

use crate::i18n::messages::ShortcutsMessage;

/// A shortcut text in Chinese.
pub(super) fn message(message: &ShortcutsMessage) -> String {
    match message {
        ShortcutsMessage::ShortcutChanged { action, keys } => format!("{action} 现在是 {keys}。"),
        ShortcutsMessage::ShortcutsReset => "所有键盘快捷键已恢复为默认设置。".to_owned(),
    }
}

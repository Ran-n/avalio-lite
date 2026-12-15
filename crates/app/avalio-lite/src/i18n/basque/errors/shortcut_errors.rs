/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:42.455061
+ Revised: 	2026/12/10 11:31:43.133133
*/

//! The errors about keyboard shortcuts, in Basque: a bad entry in the settings file, or a key that
//! can't be used.

use crate::i18n::Language;
use crate::i18n::basque::labels::action_label;
use crate::i18n::errors::entries;
use crate::i18n::shortcuts::display;
use crate::shortcuts::{ShortcutChangeError, ShortcutError};

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(in crate::i18n) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "config.toml-ko teklatu-lasterbide batzuk baliogabeak ziren eta lehenetsiak erabiltzen dituzte: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Tekla hori ezin da lasterbide batean erabili.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Gehitu Ctrl edo Alt: letra bakar bat gelaxkan idatziko litzateke.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt AltGr tekla da teklatu askotan, beraz ezin da erabili.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} testua editatzeko erabiltzen da.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!(
                "{} dagoeneko erabilia da ekintza honetarako: {}.",
                display(Language::Basque, keys),
                action_label(*taken_by)
            )
        }
        ShortcutChangeError::App(error) => super::error(error),
    }
}

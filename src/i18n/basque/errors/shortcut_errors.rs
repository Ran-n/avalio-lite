// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:42.455061
//+ Revised: 	2026/11/28 21:26:42.455061
// -----------------------------------------------------------------------------

//! The errors about keyboard shortcuts, in Basque: a bad entry in the settings file, or a key that
//! can't be used.

use crate::error::AppError;
use crate::i18n::Language;
use crate::i18n::basque::labels::action_label;
use crate::i18n::errors::entries;
use crate::i18n::shortcuts::display;
use crate::shortcuts::ShortcutError;

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(super) fn shortcuts(error: &AppError) -> String {
    match error {
        AppError::InvalidShortcuts(problems) => format!(
            "config.toml-ko teklatu-lasterbide batzuk baliogabeak ziren eta lehenetsiak erabiltzen dituzte: {}.",
            entries(problems)
        ),
        AppError::Shortcut(ShortcutError::UnknownKey) => "Tekla hori ezin da lasterbide batean erabili.".to_owned(),
        AppError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Gehitu Ctrl edo Alt: letra bakar bat gelaxkan idatziko litzateke.".to_owned()
        }
        AppError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt AltGr tekla da teklatu askotan, beraz ezin da erabili.".to_owned()
        }
        AppError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} testua editatzeko erabiltzen da.")
        }
        AppError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!(
                "{} dagoeneko erabilia da ekintza honetarako: {}.",
                display(Language::Basque, keys),
                action_label(*taken_by)
            )
        }
        _ => unreachable!("error() sends only shortcut errors to shortcuts()"),
    }
}

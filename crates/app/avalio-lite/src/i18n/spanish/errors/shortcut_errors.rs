/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:48.157006
+ Revised: 	2026/12/10 11:31:50.097736
*/

//! The errors about keyboard shortcuts, in Spanish: a bad entry in the settings file, or a key that
//! can't be used.

use crate::i18n::Language;
use crate::i18n::errors::entries;
use crate::i18n::shortcuts::display;
use crate::i18n::spanish::labels::action_label;
use crate::shortcuts::{ShortcutChangeError, ShortcutError};

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(in crate::i18n) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Algunos atajos de teclado de config.toml no eran válidos y usan los predeterminados: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Esa tecla no se puede usar en un atajo.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Añade Ctrl o Alt: una letra sola se escribiría en la celda.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt es la tecla AltGr en muchos teclados, así que no se puede usar.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} se usa para editar texto.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} ya se usa para {}.", display(Language::Spanish, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => super::error(error),
    }
}

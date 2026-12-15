/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:57.369109
+ Revised: 	2026/12/10 11:31:43.331732
*/

//! The errors about keyboard shortcuts, in Catalan: a bad entry in the settings file, or a key that
//! can't be used.

use crate::i18n::Language;
use crate::i18n::catalan::labels::action_label;
use crate::i18n::errors::entries;
use crate::i18n::shortcuts::display;
use crate::shortcuts::{ShortcutChangeError, ShortcutError};

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(in crate::i18n) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Algunes dreceres de teclat de config.toml no eren vàlides i fan servir les predeterminades: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Aquesta tecla no es pot fer servir en una drecera.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Afegeix Ctrl o Alt: una lletra sola s'escriuria a la cel·la.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt és la tecla AltGr en molts teclats, així que no es pot fer servir.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} s'usa per editar text.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} ja s'usa per a {}.", display(Language::Catalan, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => super::error(error),
    }
}

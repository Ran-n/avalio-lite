// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:57.369109
//+ Revised: 	2026/11/28 21:26:57.369109
// -----------------------------------------------------------------------------

//! The errors about keyboard shortcuts, in Catalan: a bad entry in the settings file, or a key that
//! can't be used.

use crate::error::AppError;
use crate::i18n::Language;
use crate::i18n::catalan::labels::action_label;
use crate::i18n::errors::entries;
use crate::i18n::shortcuts::display;
use crate::shortcuts::ShortcutError;

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(super) fn shortcuts(error: &AppError) -> String {
    match error {
        AppError::InvalidShortcuts(problems) => format!(
            "Algunes dreceres de teclat de config.toml no eren vàlides i fan servir les predeterminades: {}.",
            entries(problems)
        ),
        AppError::Shortcut(ShortcutError::UnknownKey) => {
            "Aquesta tecla no es pot fer servir en una drecera.".to_owned()
        }
        AppError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Afegeix Ctrl o Alt: una lletra sola s'escriuria a la cel·la.".to_owned()
        }
        AppError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt és la tecla AltGr en molts teclats, així que no es pot fer servir.".to_owned()
        }
        AppError::Shortcut(ShortcutError::EditingKey(letter)) => format!("Ctrl+{letter} s'usa per editar text."),
        AppError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} ja s'usa per a {}.", display(Language::Catalan, keys), action_label(*taken_by))
        }
        _ => unreachable!("error() sends only shortcut errors to shortcuts()"),
    }
}

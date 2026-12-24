/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/29 02:54:46.754890
+ Revised: 	2026/12/24 13:15:12.525798
*/

//! The name of each shortcut's action and of its keys, in the interface language. What a shortcut does is
//! in `avalio-lite-shortcuts`.

use super::{Language, words_of};
use avalio_lite_shortcuts::{Action, KeyCombo};

/// What the shortcut does, as Settings lists it.
pub fn action_label(language: Language, action: Action) -> &'static str {
    (words_of(language).action_label)(action)
}

/// One name per key, as on a keyboard: Shift is "Maiús" on Galician keyboards; Ctrl, Alt and the
/// keys themselves are the same in every language.
pub fn key_names(language: Language, combo: &KeyCombo) -> Vec<String> {
    let shift = words_of(language).shift;
    [(combo.ctrl(), "Ctrl"), (combo.shift(), shift), (combo.alt(), "Alt")]
        .into_iter()
        .filter(|(held, _)| *held)
        .map(|(_, name)| name.to_owned())
        .chain([combo.key().name()])
        .collect()
}

/// The keys joined with "+", for labels such as "Lock (Ctrl+L)".
pub fn display(language: Language, combo: &KeyCombo) -> String {
    key_names(language, combo).join("+")
}

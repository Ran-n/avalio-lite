/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/29 02:54:46.632108
+ Revised: 	2026/12/24 13:14:59.146731
*/

//! Keyboard shortcuts: which keys run which action, their text form in `config.toml`, and the
//! rules a shortcut must follow. No file access, so the rules can be tested on their own; `avalio-lite-ui-shortcuts` wires them to
//! the window.

mod action;
mod change_error;
mod combo;
mod key;
mod set;

pub use action::Action;
pub use change_error::ShortcutChangeError;
pub use combo::{KeyCombo, Modifiers, ShortcutError};
pub use key::Key;
pub use set::{ProblemKind, ShortcutProblem, Shortcuts};

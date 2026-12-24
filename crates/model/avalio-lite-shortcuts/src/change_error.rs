/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:37.321721
+ Revised: 	2026/12/24 13:14:59.107072
*/

//! `ShortcutChangeError`: why a change to the keyboard shortcuts didn't happen. Kept apart from the
//! app's `AppError`, which is a platform crate and can't name the shortcuts' own types.

use avalio_lite_error::AppError;

use super::{ShortcutError, ShortcutProblem};

/// Display text is English and meant for the log; the UI shows the texts crate's `shortcut_error_message` instead.
#[derive(Debug, thiserror::Error)]
pub enum ShortcutChangeError {
    /// the keys asked for can't be used
    #[error("that shortcut can't be used: {0}")]
    Shortcut(ShortcutError),

    /// entries of `[shortcuts]` in config.toml that were ignored, so their actions keep the defaults
    #[error("invalid keyboard shortcuts in config.toml, using their defaults: {}", list(.0))]
    Invalid(Vec<ShortcutProblem>),

    /// the change was fine, but saving it failed
    #[error(transparent)]
    App(#[from] AppError),
}

fn list(problems: &[ShortcutProblem]) -> String {
    problems.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
}

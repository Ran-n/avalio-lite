/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 09:31:17.615582
+ Revised: 	2026/12/10 11:31:43.598365
*/

//! What an error says in the interface language, and which texts the causes of a file or database failure
//! get. The texts are in each language's `errors.rs`.

use std::io;

use super::{Language, words_of};
use avalio_lite_error::AppError;

use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutProblem};

/// The error as shown to the user, in their language. Paths are passed through as they are; the
/// system's own error text never is (it is English and technical): errors from files, the
/// database and the settings are worded by what went wrong, and their details go to the log.
pub fn error_message(language: Language, error: &AppError) -> String {
    (words_of(language).error)(error)
}

/// A refused shortcut change, or the ignored `[shortcuts]` entries, as shown to the user; a failure
/// to save the change reads as `error_message` says.
pub fn shortcut_error_message(language: Language, error: &ShortcutChangeError) -> String {
    (words_of(language).shortcut_error)(error)
}

/// The ignored entries as written in `config.toml`, the same in every language.
pub(super) fn entries(problems: &[ShortcutProblem]) -> String {
    problems.iter().map(|problem| problem.entry.as_str()).collect::<Vec<_>>().join(", ")
}

/// What went wrong with a file, as far as the user can act on it.
pub(super) enum IoProblem {
    NotFound,
    Denied,
    InUse,
    Full,
    Other,
}

impl IoProblem {
    pub(super) fn of(error: &io::Error) -> Self {
        // Windows: 32 and 33 are sharing and lock violations, 39 and 112 a full disk
        match (error.kind(), error.raw_os_error()) {
            (io::ErrorKind::NotFound, _) => Self::NotFound,
            (_, Some(32 | 33)) => Self::InUse,
            (io::ErrorKind::PermissionDenied, _) => Self::Denied,
            (io::ErrorKind::StorageFull, _) | (_, Some(39 | 112)) => Self::Full,
            _ => Self::Other,
        }
    }
}

/// What went wrong with the database, as far as the user can act on it.
pub(super) enum DatabaseProblem {
    Busy,
    Damaged,
    Full,
    Other,
}

impl DatabaseProblem {
    pub(super) fn of(error: &rusqlite::Error) -> Self {
        use rusqlite::ErrorCode;
        match error.sqlite_error_code() {
            Some(ErrorCode::DatabaseBusy | ErrorCode::DatabaseLocked) => Self::Busy,
            Some(ErrorCode::NotADatabase | ErrorCode::DatabaseCorrupt) => Self::Damaged,
            Some(ErrorCode::DiskFull) => Self::Full,
            _ => Self::Other,
        }
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:30.190729
+ Revised: 	2026/12/25 03:50:01.021287
*/

//! The app's one error type, `AppError`: what failed, with the details a person needs. How an error reads
//! in each language is in the texts crate's `errors`. A platform crate, so every crate can use it: it names
//! no model or UI type (the shortcut errors are the shortcuts code's `ShortcutChangeError`).

use std::io;
use std::path::{Path, PathBuf};

pub type Result<T> = std::result::Result<T, AppError>;

/// Which folder an `EmptyPath` error is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Folder {
    Database,
    Logs,
}

/// Which setting an `InvalidNumber` error is about.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NumberField {
    Weight,
    MaxScore,
    Decimals,
    RoundUpFrom,
}

/// Display text is English and meant for the log; the UI shows the texts crate's `error_message` instead.
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("could not access {path}: {source}")]
    Io { path: PathBuf, source: io::Error },

    #[error("database error: {0}")]
    Database(#[from] rusqlite::Error),

    #[error("could not read the settings file {path}: {source}")]
    ConfigParse { path: PathBuf, source: toml::de::Error },

    #[error("could not write the settings file: {0}")]
    ConfigSerialize(#[from] toml::ser::Error),

    #[error("could not find the user settings folder")]
    NoConfigDir,

    #[error("no folder was chosen for the {0:?}")]
    EmptyPath(Folder),

    /// a folder typed without its drive ("Marks"), which would land wherever the app happened to
    /// be started from
    #[error("the folder for the {0:?} isn't a full path")]
    RelativePath(Folder),

    #[error("{0} does not exist")]
    NotFound(PathBuf),

    #[error("{0} already exists")]
    AlreadyExists(PathBuf),

    #[error(
        "this database was made by a newer version of avalio-lite \
         (schema {found}, this version supports up to {supported})"
    )]
    NewerSchema { found: usize, supported: usize },

    #[error("the database at {0} failed its integrity check")]
    IntegrityCheckFailed(PathBuf),

    #[error("{0} is not an avalio-lite backup or database")]
    NotADatabase(PathBuf),

    /// the file chosen as a backup is the database the app has open
    #[error("{0} is the open database, not a backup of it")]
    OpenDatabaseAsBackup(PathBuf),

    #[error("the change failed and the database could not be put back; it is kept as {kept}")]
    KeptAside { kept: PathBuf, path: PathBuf },

    #[error("no database is open")]
    NoDatabaseOpen,

    #[error("a name can't be empty")]
    EmptyName,

    /// what was typed is for the user's message only, here and in the next two: a title or a number box can
    /// hold a pupil's name, and this text goes to the log
    #[error("there is already a class of that name")]
    DuplicateClassName(String),

    #[error("the evaluation already has a column of that title")]
    DuplicateColumnTitle(String),

    #[error("what was typed is not a valid {field:?}")]
    InvalidNumber { field: NumberField, value: String },

    #[error("that value can't be edited")]
    NotEditable,

    #[error("a rounded column can only round a test, group, final grade or average column of the same class")]
    InvalidRoundSource,

    #[error("a PIN must be 4 to 128 characters, without control characters")]
    InvalidPin,

    #[error("the two PINs don't match")]
    PinMismatch,

    #[error("wrong PIN")]
    WrongPin,

    #[error("too many wrong PINs; wait {seconds} s")]
    PinWait { seconds: u64 },

    #[error("could not write {path}: {reason}")]
    SpreadsheetWrite { path: PathBuf, reason: String },

    #[error("could not read {path}: {reason}")]
    SpreadsheetRead { path: PathBuf, reason: String },

    /// the path is for the user's message only: a photo's file is often named after the pupil, and
    /// this text goes to the log
    #[error("could not read a picture: {reason}")]
    PictureRead { path: PathBuf, reason: String },

    #[error("{0} has no pupils under a first-name header or in its first column")]
    NoPupilsInFile(PathBuf),

    /// the name is for the user's message only: this text, which goes to the log, leaves it out
    #[error("the file has a pupil's name more than once")]
    DuplicatePupilInFile(String),

    /// the name is left out of this text as above
    #[error("the class has more than one pupil of the same name, so the file doesn't say whose row it is")]
    AmbiguousPupilInFile(String),
}

/// Builds a `map_err` adapter that tags an I/O error with the path it happened on.
pub fn io_at(path: &Path) -> impl FnOnce(io::Error) -> AppError + '_ {
    move |source| AppError::Io { path: path.to_path_buf(), source }
}

#[cfg(test)]
mod tests {
    use super::{AppError, NumberField};

    /// The log is a plain text file, also beside an encrypted database.
    #[test]
    fn regression_no_error_puts_a_pupils_name_in_the_log() {
        let name = || "Uxía Fernández".to_owned();
        let named = [
            AppError::DuplicatePupilInFile(name()),
            AppError::AmbiguousPupilInFile(name()),
            AppError::DuplicateClassName(name()),
            AppError::DuplicateColumnTitle(name()),
            AppError::InvalidNumber { field: NumberField::Weight, value: name() },
            AppError::PictureRead { path: "Uxía Fernández.jpg".into(), reason: "it is too large".to_owned() },
        ];
        for error in named {
            assert!(!error.to_string().contains("Uxía"), "{error}");
        }
    }
}

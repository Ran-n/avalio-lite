/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:52:44.148390
+ Revised: 	2026/12/27 21:46:18.193601
*/

//! Locking, unlocking and changing the PIN that encrypts the open database. The file swap every
//! PIN change goes through is in `swap`.

mod swap;

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::AppState;
use super::file_kind::existing_kind;
use avalio_lite_db as db;
use avalio_lite_error::{AppError, Result, io_at};
use avalio_lite_lock::{Pin, pins_match, validate_new_pin};
use avalio_lite_storage::with_suffix;

const REKEY_SUFFIX: &str = ".rekey";
const BACKUP_SUFFIX: &str = ".previous";
/// An empty file saying that `.previous` is the only copy of the data, and not a leftover (`keep_marked`).
const KEEP_MARK_SUFFIX: &str = ".previous-is-the-data";
/// Followed by the time: a file set aside that a new database took the place of.
const KEPT_SUFFIX: &str = ".kept-";
/// A database being moved, until its copy is whole.
pub(super) const PARTIAL_SUFFIX: &str = ".partial";

/// A crash or power cut in the middle of a PIN change or restore, after the old file was set aside and
/// before the new one took its place, leaves no database at `path` and the whole old one at
/// `.previous`: it goes back, so the next start opens it as if the change had not been asked for. A file
/// there that can't be an avalio-lite database is left alone.
pub(super) fn put_back_interrupted(path: &Path) {
    let previous = with_suffix(path, BACKUP_SUFFIX);
    if path.exists() || !previous.is_file() {
        return;
    }
    if let Err(error) = existing_kind(&previous) {
        log::warn!("{} is not put back: {error}", previous.display());
        return;
    }
    match fs::rename(&previous, path) {
        Ok(()) => log::warn!("a change was interrupted; the database set aside was put back at {}", path.display()),
        Err(error) => log::error!("couldn't put {} back: {error}", previous.display()),
    }
}

/// Before another database goes in at `path`: a file still set aside there (`.previous`, which couldn't be put
/// back) may be the only copy of the one that went missing, and the new database's clean-up would delete it
/// as a leftover of its own. It gets a name nothing deletes, which is returned; when it can't, no database is
/// made.
pub(super) fn keep_for_good(path: &Path) -> Result<Option<PathBuf>> {
    let previous = with_suffix(path, BACKUP_SUFFIX);
    if !previous.exists() {
        return Ok(None);
    }
    let stamp = jiff::ZonedDateTime::now().strftime("%Y%m%d-%H%M%S%3f");
    let kept = with_suffix(path, &format!("{KEPT_SUFFIX}{stamp}"));
    fs::rename(&previous, &kept).map_err(io_at(&previous))?;
    log::warn!("the database set aside as {} is kept as {}", previous.display(), kept.display());
    Ok(Some(kept))
}

/// Removes what a crash or power cut in the middle of a PIN change or a backup could leave next to
/// the database at `path`: the half-made copy (`.rekey`), the file set aside (`.previous`), the
/// copy of a backup (`.restore`) and that of a move (`.partial`). Any of them may be an unencrypted copy of the data. Only called
/// once the database itself is open (unlocked, when it has a PIN): until then `.previous` may be
/// the one good copy, which the error of the failed change named. A failure is logged; the next
/// open tries again.
fn clear_leftovers(path: &Path) {
    let mut leftovers: Vec<_> = [REKEY_SUFFIX, BACKUP_SUFFIX, super::backups::RESTORE_SUFFIX, PARTIAL_SUFFIX]
        .iter()
        .map(|suffix| with_suffix(path, suffix))
        .collect();
    // the copy kept before an update stays, unless it is readable beside a database that has a PIN
    // (a PIN set since, whose clean-up couldn't delete it)
    let kept = with_suffix(path, db::BEFORE_UPDATE_SUFFIX);
    if kept.exists() && db::is_encrypted(path).unwrap_or(false) && !db::is_encrypted(&kept).unwrap_or(true) {
        leftovers.push(kept);
    }
    for leftover in leftovers.iter().filter(|leftover| leftover.exists()) {
        match db::remove_files(leftover) {
            Ok(()) => log::info!("removed {} left by an interrupted change", leftover.display()),
            // a backup open for restoring holds its `.restore` copy until it is answered
            Err(error) => log::warn!("couldn't remove {} yet, the next open tries again: {error}", leftover.display()),
        }
    }
}

impl AppState {
    /// `clear_leftovers`, unless `.previous` is marked as the only copy of the data and can't be renamed yet.
    pub(super) fn clear_leftovers(&mut self, path: &Path) {
        match self.keep_marked(path) {
            Ok(()) => clear_leftovers(path),
            Err(error) => log::error!("the database set aside can't be renamed yet, so it stays: {error}"),
        }
    }

    /// Gives a `.previous` that a failed change marked as the only copy of the data, in this run or an earlier
    /// one, a name nothing deletes. The mark goes last, so a crash in between does no harm.
    fn keep_marked(&mut self, path: &Path) -> Result<()> {
        let mark = with_suffix(path, KEEP_MARK_SUFFIX);
        if !mark.exists() {
            return Ok(());
        }
        if let Some(kept) = keep_for_good(path)? {
            self.kept_as = Some(kept);
        }
        fs::remove_file(&mark).map_err(io_at(&mark))
    }

    /// The change's `error` as it stands once the database was opened again. `KeptAside` names the file's new
    /// name if it got one, and is an ordinary failure if the file went back in its place.
    pub fn settled(&self, error: AppError) -> AppError {
        /// `ERROR_SHARING_VIOLATION`: another program had the file open
        const IN_USE: i32 = 32;
        match error {
            AppError::KeptAside { kept, path } if !kept.exists() => match &self.kept_as {
                Some(kept) => AppError::KeptAside { kept: kept.clone(), path },
                None => AppError::Io { path, source: std::io::Error::from_raw_os_error(IN_USE) },
            },
            error => error,
        }
    }

    /// The database is encrypted with a PIN (whether it is open or locked right now).
    pub fn is_protected(&self) -> bool {
        self.key.is_some() || self.is_locked()
    }

    /// A database is chosen but closed, waiting for its PIN.
    pub fn is_locked(&self) -> bool {
        self.config.is_some() && self.connection.is_none()
    }

    /// Opens the locked database with `pin`. A wrong PIN is `WrongPin` and changes nothing.
    pub fn unlock(&mut self, pin: &str) -> Result<()> {
        let path = self.open_config()?.database_path.clone();
        if !path.is_file() {
            return Err(AppError::NotFound(path));
        }
        let connection = db::open_upgrading(&path, Some(pin))?;
        self.connection = Some(connection);
        self.key = Some(Pin::new(pin));
        log::info!("database unlocked");
        self.clear_leftovers(&path);
        self.clear_cut_off_move();
        Ok(())
    }

    /// Closes an encrypted database so nothing readable stays open. Returns false (and does
    /// nothing) when the database has no PIN, since there would be nothing to unlock with.
    pub fn lock(&mut self) -> bool {
        if self.key.is_none() {
            return false;
        }
        self.close_connection();
        log::info!("database locked");
        true
    }

    /// Encrypts the open, unencrypted database with a new PIN.
    pub fn set_pin(&mut self, pin: &str, confirmation: &str) -> Result<()> {
        if self.key.is_some() {
            return Err(AppError::NotEditable);
        }
        validate_new_pin(pin, confirmation)?;
        self.rekey(Some(pin))?;
        log::info!("database encrypted with a PIN");
        Ok(())
    }

    /// Re-encrypts the database with a new PIN after checking the current one.
    pub fn change_pin(&mut self, current: &str, pin: &str, confirmation: &str) -> Result<()> {
        self.check_current_pin(current)?;
        validate_new_pin(pin, confirmation)?;
        self.rekey(Some(pin))?;
        log::info!("database PIN changed");
        Ok(())
    }

    /// Decrypts the database after checking the current PIN.
    pub fn remove_pin(&mut self, current: &str) -> Result<()> {
        self.check_current_pin(current)?;
        self.rekey(None)?;
        log::info!("database PIN removed; the file is no longer encrypted");
        Ok(())
    }

    /// Whether `current` is the PIN the open database is encrypted with; `NotEditable` when it has none.
    pub fn check_current_pin(&self, current: &str) -> Result<()> {
        match &self.key {
            Some(key) if pins_match(key.as_str(), current) => Ok(()),
            Some(_) => Err(AppError::WrongPin),
            None => Err(AppError::NotEditable),
        }
    }

    fn rekey(&mut self, new_key: Option<&str>) -> Result<()> {
        self.replace_with(None, new_key)
    }

    /// Writes the contents of `source` (the open database itself when `None`), encrypted with
    /// `new_key`, next to the database, checks the copy opens, then swaps it in. Changing the PIN
    /// and restoring a backup both go through here. The original is renamed aside until the new
    /// file is in place, so a failure at any step leaves one complete, openable database: at the
    /// usual path, or, when another program holds the files so it can't go back, kept aside and
    /// named in the error (`KeptAside`).
    pub(super) fn replace_with(&mut self, source: Option<&Connection>, new_key: Option<&str>) -> Result<()> {
        self.replace_using(source, new_key, &db::open_existing)
    }
}

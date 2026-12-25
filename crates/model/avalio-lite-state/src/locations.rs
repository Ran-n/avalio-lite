/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/02 22:29:57.689707
+ Revised: 	2026/12/25 16:05:21.348364
*/

//! Moving the database or the log file to another folder, never leaving the settings pointing
//! at something that isn't there.

use std::fs;
use std::path::{Path, PathBuf};

use rusqlite::Connection;

use super::AppState;
use avalio_lite_config::{AppConfig, ConfigStore, DATABASE_FILE_NAME};
use avalio_lite_db as db;
use avalio_lite_error::{AppError, Result, io_at};
use avalio_lite_lock::Pin;
use avalio_lite_logging as logging;
use avalio_lite_logging::LOG_FILE_NAME;
use avalio_lite_storage as storage;

/// Where a moved database is now, and the original's path when it couldn't be deleted (in use by
/// another program, say): the move worked, but the old copy is still there for the user to delete.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Moved {
    pub path: PathBuf,
    pub left_behind: Option<PathBuf>,
}

impl AppState {
    /// Copies the database to `destination_dir`, verifies the copy, switches to it,
    /// and only then deletes the original.
    pub fn move_database(&mut self, destination_dir: &Path) -> Result<Moved> {
        let current = self.open_config()?.clone();
        let destination = destination_dir.join(DATABASE_FILE_NAME);
        if storage::same_location(&current.database_path, &destination) {
            return Ok(Moved { path: destination, left_behind: None });
        }
        if destination.exists() {
            return Err(AppError::AlreadyExists(destination));
        }
        super::protection::keep_for_good(&destination)?;
        // written first, so the copy a power cut leaves there is found and deleted at the next open
        self.save_config(AppConfig { unfinished_move: Some(destination.clone()), ..current.clone() })?;
        let new_connection = match self.copy_and_switch(&current, &destination) {
            Ok(connection) => connection,
            Err(error) => {
                self.undo_failed_move(current, &destination);
                return Err(error);
            }
        };
        self.replace_connection(new_connection);
        log::info!("moved database from {} to {}", current.database_path.display(), destination.display());
        move_kept_copy(&current.database_path, &destination);
        let left_behind = remove_original(current.database_path);
        // one that can't be deleted now is named to the user, who may put something else there
        self.forget_move(|config| config.moved_from = None);
        Ok(Moved { path: destination, left_behind })
    }

    /// The copy step of a move: exports the open database beside `destination`, checks that it opens, saves
    /// the settings to point at it and only then gives it its name, returning the connection to it. In that
    /// order a power cut at any point leaves settings that tell which of the two files is the database
    /// (`undo_unfinished_switch`), and never half a database under its name. A failure leaves the copy for the caller to discard.
    fn copy_and_switch(&mut self, current: &AppConfig, destination: &Path) -> Result<Connection> {
        let connection = self.open_connection()?;
        let pin = self.key.clone();
        let key = pin.as_ref().map(Pin::as_str);
        let partial = partial_of(destination);
        db::remove_files(&partial)?;
        let switched = AppConfig {
            database_path: destination.to_path_buf(),
            moved_from: Some(current.database_path.clone()),
            ..current.clone()
        };
        // a log left there by a database that has gone would be read into this one as soon as it opens
        db::export(connection, &partial, key)
            .and_then(|()| db::verify(&partial, key))
            .and_then(|()| db::remove_sidecars(destination))
            .and_then(|()| self.save_config(switched))
            .and_then(|()| fs::rename(&partial, destination).map_err(io_at(&partial)))
            .and_then(|()| db::open(destination, key))
    }

    /// The settings go back before the copy goes, so they never name a file that is gone. When they can't be
    /// saved, the copy stays, half-made by its name, which is how the next start knows that the original is the
    /// database (`undo_unfinished_switch`).
    fn undo_failed_move(&mut self, current: AppConfig, destination: &Path) {
        let partial = partial_of(destination);
        let named = AppConfig { unfinished_move: Some(destination.to_path_buf()), ..current.clone() };
        let Err(unsaved) = self.save_config(current) else {
            // whichever name the copy has by now: something else may have come to be at the final one
            db::discard(if partial.exists() { &partial } else { destination });
            return;
        };
        log::warn!("the settings file still names the move that failed: {unsaved}");
        self.config = Some(named);
        if !partial.exists()
            && destination.exists()
            && let Err(error) = fs::rename(destination, &partial)
        {
            // under its own name it would be opened at the next start instead of the original
            log::error!("couldn't set the copy {} aside: {error}", destination.display());
            db::discard(destination);
        }
    }

    pub(super) fn unfinished_move(&self) -> Option<PathBuf> {
        self.settings().and_then(|config| config.unfinished_move.clone())
    }

    /// Clears what a move cut off by a crash or power cut left, now that the database is open: the half-made
    /// copy in the folder it was going to, or the original of one that got there.
    pub(super) fn clear_cut_off_move(&mut self) {
        self.clear_half_made_copy();
        self.clear_original();
    }

    /// While the folder can't be reached (a drive not plugged in) or the copy can't be deleted, the
    /// settings keep naming it, so the next open tries again.
    fn clear_half_made_copy(&mut self) {
        let Some(destination) = self.unfinished_move() else { return };
        if !destination.parent().is_some_and(Path::is_dir) {
            log::warn!("a move to {} was interrupted, and that folder can't be reached now", destination.display());
            return;
        }
        // the file may still name the move as made (`undo_failed_move`), which only the copy can tell isn't so
        if let Some(config) = self.config.clone()
            && let Err(error) = self.save_config(config)
        {
            log::warn!("{} stays until the settings can be saved: {error}", destination.display());
            return;
        }
        let partial = partial_of(&destination);
        if let Err(error) = db::remove_files(&partial) {
            log::warn!("couldn't remove {} yet, the next open tries again: {error}", partial.display());
            return;
        }
        log::info!("cleared what an interrupted move left at {}", destination.display());
        self.forget_move(|config| config.unfinished_move = None);
    }

    fn clear_original(&mut self) {
        let Some(config) = self.config.clone() else { return };
        let Some(original) = config.moved_from else { return };
        if !storage::same_location(&original, &config.database_path) {
            finish_moving_kept_copy(&original, &config.database_path);
            if remove_original(original).is_some() {
                return;
            }
        }
        self.forget_move(|config| config.moved_from = None);
    }

    /// Saves the settings without what `forget` takes out of them.
    fn forget_move(&mut self, forget: impl FnOnce(&mut AppConfig)) {
        let Some(mut config) = self.config.clone() else { return };
        forget(&mut config);
        if let Err(error) = self.save_config(config) {
            log::warn!("the settings still name the move: {error}");
        }
    }

    pub fn move_logs(&mut self, destination_dir: &Path) -> Result<()> {
        let current = self.open_config()?.clone();
        if storage::same_location(&current.log_dir, destination_dir) {
            return Ok(());
        }
        let source = current.log_dir.join(LOG_FILE_NAME);
        self.logger.close();
        let moved =
            if source.is_file() { storage::move_file(&source, &destination_dir.join(LOG_FILE_NAME)) } else { Ok(()) };
        if let Err(error) = moved {
            self.reopen_logger(&current.log_dir);
            return Err(error);
        }
        let destination_file = destination_dir.join(LOG_FILE_NAME);
        if let Err(error) = self.save_config(AppConfig { log_dir: destination_dir.to_path_buf(), ..current.clone() }) {
            // the settings still name the old folder, so the log goes back there
            if destination_file.is_file()
                && let Err(undo) = storage::move_file(&destination_file, &source)
            {
                log::error!("could not move the log back to {}: {undo}", source.display());
                self.reopen_logger(destination_dir);
            } else {
                self.reopen_logger(&current.log_dir);
            }
            return Err(error);
        }
        // the old log goes first: reopening sets a large log aside under the same `.1` name
        self.move_rotated_log(&current.log_dir, destination_dir);
        self.reopen_logger(destination_dir);
        log::info!("moved logs from {} to {}", current.log_dir.display(), destination_dir.display());
        Ok(())
    }

    /// Takes the old log (`.1`) along to the new folder. It is only history, so a failure is logged
    /// and leaves it where it was.
    fn move_rotated_log(&self, from: &Path, to: &Path) {
        let (old, moved) = (logging::rotated_path(from), logging::rotated_path(to));
        if old.is_file()
            && let Err(error) = storage::move_file(&old, &moved)
        {
            log::warn!("the old log {} stayed where it was: {error}", old.display());
        }
    }
}

/// The half-made copy of a database that is being moved to `destination`.
fn partial_of(destination: &Path) -> PathBuf {
    storage::with_suffix(destination, super::protection::PARTIAL_SUFFIX)
}

/// A power cut after a move had switched the settings but before the copy got its name: the original is still
/// the database, and the copy, left half-made, is for `clear_cut_off_move` to delete. The copy must be there
/// for that: a new folder that can't be reached (a drive not plugged in) says nothing of the kind. So the
/// settings are saved at once, and while they can't be, nothing names the copy for deletion.
pub(super) fn undo_unfinished_switch(config: AppConfig, store: &ConfigStore) -> AppConfig {
    let Some(original) = config.moved_from.clone() else { return config };
    let destination = config.database_path.clone();
    if destination.exists() || !partial_of(&destination).is_file() || !original.is_file() {
        return config;
    }
    log::warn!("a move to {} was interrupted; the database is still {}", destination.display(), original.display());
    let undone = AppConfig { database_path: original, unfinished_move: Some(destination), moved_from: None, ..config };
    match store.save(&undone) {
        Ok(()) => undone,
        Err(error) => {
            log::warn!("the settings still name the interrupted move: {error}");
            AppConfig { unfinished_move: None, ..undone }
        }
    }
}

/// The copy kept before the last update, when a power cut ended its own move: what got to the new folder may be
/// cut short, so it goes over again from the whole one.
fn finish_moving_kept_copy(from: &Path, to: &Path) {
    if storage::with_suffix(from, db::BEFORE_UPDATE_SUFFIX).is_file() {
        db::discard(&storage::with_suffix(to, db::BEFORE_UPDATE_SUFFIX));
        move_kept_copy(from, to);
    }
}

/// Moves the copy kept before the last update (`.before-update`) along with the database. A
/// failure is logged: the database has moved already.
fn move_kept_copy(from: &Path, to: &Path) {
    let kept = storage::with_suffix(from, db::BEFORE_UPDATE_SUFFIX);
    if kept.is_file()
        && let Err(error) = storage::move_file(&kept, &storage::with_suffix(to, db::BEFORE_UPDATE_SUFFIX))
    {
        log::warn!("the copy kept before the last update stays at {}: {error}", kept.display());
    }
}

/// Deletes the original database once the app uses the new file. A failed delete doesn't undo the
/// move: it is logged, and the original's path is returned so the user can delete it.
fn remove_original(original: PathBuf) -> Option<PathBuf> {
    match db::remove_files(&original) {
        Ok(()) => None,
        Err(error) => {
            log::error!("the moved database's original {} couldn't be deleted: {error}", original.display());
            Some(original)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::Fixture;
    use avalio_lite_storage::test_support::hold_against_removal;

    /// A move that failed once the settings named the new place, which can't be put back: the next start must
    /// know that the original, in use until then, is the database.
    #[test]
    fn a_failed_move_whose_settings_stay_keeps_the_copy_as_half_made() {
        for given_its_name in [true, false] {
            let fixture = Fixture::new();
            let mut state = fixture.set_up();
            let current = state.config().unwrap().clone();
            let destination = fixture.path("moved").join(DATABASE_FILE_NAME);
            let partial = partial_of(&destination);
            fs::create_dir_all(fixture.path("moved")).unwrap();
            fs::write(if given_its_name { &destination } else { &partial }, b"a copy").unwrap();
            let switched = AppConfig {
                database_path: destination.clone(),
                moved_from: Some(current.database_path.clone()),
                ..current.clone()
            };
            state.save_config(switched).unwrap();

            let held = hold_against_removal(fixture.store().path());
            state.undo_failed_move(current.clone(), &destination);
            assert_eq!(state.config().unwrap().database_path, current.database_path);
            assert!(partial.exists() && !destination.exists());
            state.shutdown();
            drop(held);

            let mut restarted = fixture.state();
            assert!(matches!(restarted.start(), crate::Startup::Ready));
            assert_eq!(restarted.config(), Some(&current));
            assert!(!partial.exists());
            restarted.shutdown();
        }
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.365284
+ Revised: 	2026/12/27 21:24:52.659262
*/

//! The app's core: the settings, the open database and its PIN, data moves and backups. No UI
//! code lives here; the UI layer wires it to the window.

mod backups;
mod file_kind;
mod locations;
mod preferences;
mod protection;
mod startup;
#[cfg(feature = "test-support")]
pub mod test_support;

pub use locations::Moved;
pub use startup::{Opened, SetupReason, Startup};

use std::path::{Path, PathBuf};

use rusqlite::Connection;

use avalio_lite_config::{AppConfig, ConfigStore, Language};
use avalio_lite_db as db;
use avalio_lite_error::{AppError, Result};
use avalio_lite_lock::Pin;
use avalio_lite_logging::FileLogger;
use avalio_lite_shortcuts::{ShortcutProblem, Shortcuts};

/// Owns the settings, the open database and the log file. All data-location
/// changes go through here so the settings file never points at something
/// that doesn't exist.
pub struct AppState {
    store: ConfigStore,
    logger: &'static FileLogger,
    config: Option<AppConfig>,
    connection: Option<Connection>,
    /// The PIN the open database is encrypted with; `None` when it isn't encrypted or is locked.
    /// Wiped from memory as soon as it is dropped.
    key: Option<Pin>,
    /// The settings file as last read, even when it pointed at a database that is gone: its
    /// preferences and shortcuts carry over to whatever database is chosen next.
    read: Option<AppConfig>,
    /// The version to skip (or `Some(None)`: none) as chosen on the first-run screen, where there are
    /// no settings to save it in yet; it goes into the first ones saved.
    pending_skip: Option<Option<String>>,
    /// The language picked on the first-run screen, kept the same way.
    pending_language: Option<Language>,
    /// The database whose only copy a failed change left as `.previous`, which the next open would delete as a
    /// leftover, because it couldn't get a lasting name either.
    aside_of: Option<PathBuf>,
    /// The lasting name that copy got since.
    kept_as: Option<PathBuf>,
    shortcuts: Shortcuts,
    /// Shortcut entries from the settings file that were ignored, until they have been shown.
    shortcut_problems: Vec<ShortcutProblem>,
}

impl AppState {
    pub fn new(store: ConfigStore, logger: &'static FileLogger) -> Self {
        Self {
            store,
            logger,
            config: None,
            connection: None,
            key: None,
            read: None,
            pending_skip: None,
            pending_language: None,
            aside_of: None,
            kept_as: None,
            shortcuts: Shortcuts::defaults(),
            shortcut_problems: Vec::new(),
        }
    }

    pub fn config(&self) -> Option<&AppConfig> {
        self.config.as_ref()
    }

    pub fn connection(&self) -> Option<&Connection> {
        self.connection.as_ref()
    }

    /// Closes the database and the log file; called on every quit path.
    pub fn shutdown(&mut self) {
        self.close_connection();
        self.keep_what_is_aside();
        log::info!("shut down");
        self.logger.close();
    }

    fn activate(&mut self, config: AppConfig, connection: Connection) -> Result<()> {
        let log_dir = config.log_dir.clone();
        self.save_config(config)?;
        self.reopen_logger(&log_dir);
        self.key = None;
        self.replace_connection(connection);
        Ok(())
    }

    /// Closes the database (and forgets its key), logging rather than failing: used on
    /// quit, on lock, and when switching away from a database.
    fn close_connection(&mut self) {
        self.key = None;
        if let Some(connection) = self.connection.take()
            && let Err(error) = db::close(connection)
        {
            log::error!("database did not close cleanly: {error}");
        }
    }

    /// The chosen database's settings; `NoDatabaseOpen` before one is chosen.
    fn open_config(&self) -> Result<&AppConfig> {
        self.config.as_ref().ok_or(AppError::NoDatabaseOpen)
    }

    /// The open database; `NoDatabaseOpen` when none is open (or it is locked).
    fn open_connection(&self) -> Result<&Connection> {
        self.connection.as_ref().ok_or(AppError::NoDatabaseOpen)
    }

    /// Changes a copy of the settings and saves it; `NoDatabaseOpen` before a database is chosen.
    fn update_config(&mut self, change: impl FnOnce(&mut AppConfig)) -> Result<()> {
        let mut config = self.open_config()?.clone();
        change(&mut config);
        self.save_config(config)
    }

    fn save_config(&mut self, config: AppConfig) -> Result<()> {
        self.store.save(&config)?;
        self.config = Some(config);
        // the settings of a newly chosen database were built from `preferences()`, which has both
        self.pending_skip = None;
        self.pending_language = None;
        Ok(())
    }

    /// Switches to `connection`. The previous one is closed; a failure to close it is logged, not
    /// returned, since the switch has happened and the new database is the one in use.
    fn replace_connection(&mut self, connection: Connection) {
        if let Some(previous) = self.connection.replace(connection)
            && let Err(error) = db::close(previous)
        {
            log::error!("the previous database did not close cleanly: {error}");
        }
    }

    fn reopen_logger(&self, log_dir: &Path) {
        self.logger.close();
        if let Err(error) = self.logger.open(log_dir) {
            log::error!("could not open the log file in {}: {error}", log_dir.display());
        }
    }
}

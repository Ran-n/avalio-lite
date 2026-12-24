/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:34.007792
+ Revised: 	2026/12/24 13:29:08.544656
*/

//! Helpers for the tests of every crate that needs the app's state (the `test-support` feature): a scratch
//! folder with its settings, database and logs.

use std::path::PathBuf;

use avalio_lite_config::{ConfigStore, DATABASE_FILE_NAME};
use avalio_lite_logging::FileLogger;
use log::LevelFilter;
use tempfile::TempDir;

use crate::AppState;

/// A scratch folder holding the settings, database and logs of one test.
pub struct Fixture {
    pub root: TempDir,
}

impl Default for Fixture {
    fn default() -> Self {
        Self::new()
    }
}

impl Fixture {
    pub fn new() -> Self {
        Self { root: avalio_lite_storage::test_support::scratch_dir() }
    }

    pub fn path(&self, name: &str) -> PathBuf {
        self.root.path().join(name)
    }

    pub fn store(&self) -> ConfigStore {
        ConfigStore::in_dir(&self.path("config"))
    }

    /// Automatic update checks off, for tests that run the real `launch`: it would otherwise ask
    /// the real GitHub, and no test touches the network.
    pub fn without_update_checks(&self) {
        let mut config = self.store().load().unwrap().unwrap();
        config.preferences.check_automatically = false;
        self.store().save(&config).unwrap();
    }

    /// Where `set_up` puts the database.
    pub fn database(&self) -> PathBuf {
        self.path("data").join(DATABASE_FILE_NAME)
    }

    pub fn state(&self) -> AppState {
        AppState::new(self.store(), leaked_logger())
    }

    /// A state with a fresh, unencrypted database in `data` and logs in `logs`.
    pub fn set_up(&self) -> AppState {
        let mut state = self.state();
        state.create_database(&self.path("data"), &self.path("logs")).unwrap();
        state
    }
}

/// A logger of its own for each state; `AppState` needs a `'static` one.
pub fn leaked_logger() -> &'static FileLogger {
    Box::leak(Box::new(FileLogger::new(LevelFilter::Info)))
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:37.414225
+ Revised: 	2026/12/10 11:31:56.016526
*/

//! The app while it runs: shutdown releases its files and it keeps working after a restart.

use avalio_lite_logging::LOG_FILE_NAME;
use avalio_lite_state::test_support::Fixture;
use std::fs;

#[test]
fn shutdown_releases_database_and_log_files() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let config = state.config().unwrap().clone();
    state.shutdown();
    assert!(state.connection().is_none());
    // Windows refuses to delete files that are still open, so this proves both were released.
    avalio_lite_db::remove_files(&config.database_path).unwrap();
    fs::remove_file(config.log_dir.join(LOG_FILE_NAME)).unwrap();
}

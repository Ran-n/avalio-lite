/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:37.259198
+ Revised: 	2026/12/25 16:05:21.378925
*/

//! Moving the database and the logs: where they go, what is refused, and what is kept when a move fails.

use crate::support::{add_pupil, pupil_count};
use avalio_lite_config::{AppConfig, DATABASE_FILE_NAME, ThemeChoice};
use avalio_lite_error::AppError;
use avalio_lite_logging::LOG_FILE_NAME;
use avalio_lite_shortcuts::{Action, ShortcutChangeError};
use avalio_lite_state::Startup;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_storage::test_support::hold_against_removal;
use avalio_lite_ui_texts::Language;
use std::fs;
use std::path::{Path, PathBuf};

#[test]
fn move_database_keeps_data_updates_settings_and_removes_original() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let original = state.config().unwrap().database_path.clone();

    let moved = state.move_database(&fixture.path("moved")).unwrap();
    assert_eq!(moved.left_behind, None);
    let moved = moved.path;
    assert_eq!(moved, fixture.path("moved").join(DATABASE_FILE_NAME));
    assert!(!original.exists());
    assert_eq!(pupil_count(&state), 1);
    assert_eq!(fixture.store().load().unwrap().unwrap().database_path, moved);
}

#[test]
fn move_database_to_same_folder_does_nothing() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let original = state.config().unwrap().database_path.clone();
    assert_eq!(state.move_database(&fixture.path("data")).unwrap().path, original);
    assert!(original.is_file());
}

#[test]
fn move_database_refuses_existing_file_and_leaves_both_untouched() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let blocker = fixture.path("taken").join(DATABASE_FILE_NAME);
    fs::create_dir_all(blocker.parent().unwrap()).unwrap();
    fs::write(&blocker, b"someone else's file").unwrap();

    assert!(matches!(state.move_database(&fixture.path("taken")), Err(AppError::AlreadyExists(_))));
    assert_eq!(fs::read(&blocker).unwrap(), b"someone else's file");
    assert_eq!(pupil_count(&state), 1);
}

/// The folder may hold the only copy of a database that went missing there, and half a copy of a move that a
/// power cut ended.
#[test]
fn regression_a_move_keeps_a_database_set_aside_there_and_replaces_half_a_copy() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let folder = fixture.path("moved");
    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{DATABASE_FILE_NAME}.previous")), b"the only copy").unwrap();
    fs::write(folder.join(format!("{DATABASE_FILE_NAME}.partial")), b"half a co").unwrap();
    state.move_database(&folder).unwrap();
    assert_eq!(pupil_count(&state), 1);
    state.shutdown();
    let _ = fixture.state().start();
    let mut names: Vec<String> =
        fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names.retain(|name| !name.ends_with("-wal") && !name.ends_with("-shm"));
    assert_eq!(names.len(), 2, "{names:?}");
    assert_eq!(names[0], DATABASE_FILE_NAME);
    assert!(names[1].contains(".kept-"));
    assert_eq!(fs::read(folder.join(&names[1])).unwrap(), b"the only copy");
}

/// A power cut during a move left half a copy, readable by anyone, in the folder the database was going to,
/// and nothing looked there again. One on a drive that isn't plugged in is still remembered.
#[test]
fn regression_what_a_move_cut_off_left_is_deleted_at_the_next_open() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let original = state.config().unwrap().database_path.clone();
    state.shutdown();
    let folder = fixture.path("moved");
    let store = fixture.store();
    let mut config = store.load().unwrap().unwrap();
    config.unfinished_move = Some(folder.join(DATABASE_FILE_NAME));
    store.save(&config).unwrap();

    let mut unplugged = fixture.state();
    assert!(matches!(unplugged.start(), Startup::Ready));
    unplugged.shutdown();
    assert_eq!(store.load().unwrap().unwrap().unfinished_move, config.unfinished_move, "looked for next time");

    fs::create_dir_all(&folder).unwrap();
    fs::write(folder.join(format!("{DATABASE_FILE_NAME}.partial")), b"half a co").unwrap();
    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0, "the half-made copy is gone");
    assert_eq!(store.load().unwrap().unwrap().unfinished_move, None);
    assert_eq!(restarted.config().unwrap().database_path, original);
    assert_eq!(pupil_count(&restarted), 1);
    restarted.shutdown();
}

/// The same with a PIN, where the database opens later, from the lock screen.
#[test]
fn what_a_move_cut_off_left_is_deleted_once_a_locked_database_opens() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin("2468", "2468").unwrap();
    state.shutdown();
    let folder = fixture.path("moved");
    fs::create_dir_all(&folder).unwrap();
    let half = folder.join(format!("{DATABASE_FILE_NAME}.partial"));
    fs::write(&half, b"half a co").unwrap();
    let store = fixture.store();
    let mut config = store.load().unwrap().unwrap();
    config.unfinished_move = Some(folder.join(DATABASE_FILE_NAME));
    store.save(&config).unwrap();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Locked));
    assert!(half.exists());
    restarted.unlock("2468").unwrap();
    assert!(!half.exists());
    assert_eq!(store.load().unwrap().unwrap().unfinished_move, None);
    restarted.shutdown();
}

/// The power went once the settings named the new place, before the copy there got its name.
#[test]
fn a_move_cut_off_before_the_copy_has_its_name_goes_back_to_the_original() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let original = state.config().unwrap().database_path.clone();
    state.shutdown();
    let folder = fixture.path("moved");
    fs::create_dir_all(&folder).unwrap();
    let destination = folder.join(DATABASE_FILE_NAME);
    let store = fixture.store();
    let mut config = store.load().unwrap().unwrap();
    config.database_path = destination.clone();
    config.moved_from = Some(original.clone());
    store.save(&config).unwrap();
    assert!(matches!(fixture.state().start(), Startup::NeedsSetup(_)), "a missing database is still reported");

    fs::copy(&original, folder.join(format!("{DATABASE_FILE_NAME}.partial"))).unwrap();
    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert_eq!(pupil_count(&restarted), 1);
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 0, "the copy is gone");
    let saved = store.load().unwrap().unwrap();
    assert_eq!((saved.database_path, saved.moved_from, saved.unfinished_move), (original, None, None));
    restarted.shutdown();
}

/// With a PIN the copy goes only once the database is unlocked, and the drive it is on may be gone by then: the
/// settings must name the original already, or the next start finds no database.
#[test]
fn a_move_undone_at_the_lock_screen_is_saved_at_once() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_pin("2468", "2468").unwrap();
    let original = state.config().unwrap().database_path.clone();
    state.shutdown();
    let folder = fixture.path("moved");
    fs::create_dir_all(&folder).unwrap();
    fs::copy(&original, folder.join(format!("{DATABASE_FILE_NAME}.partial"))).unwrap();
    let store = fixture.store();
    let mut config = store.load().unwrap().unwrap();
    config.database_path = folder.join(DATABASE_FILE_NAME);
    config.moved_from = Some(original.clone());
    store.save(&config).unwrap();

    assert!(matches!(fixture.state().start(), Startup::Locked));
    assert_eq!(store.load().unwrap().unwrap().database_path, original);
    fs::remove_dir_all(&folder).unwrap();
    let mut later = fixture.state();
    assert!(matches!(later.start(), Startup::Locked));
    later.unlock("2468").unwrap();
    later.shutdown();
}

/// The power went between the switch and the deletion of the original, which stayed for ever, whole and readable.
#[test]
fn regression_the_original_of_a_move_cut_off_is_deleted_at_the_next_open() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let original = state.config().unwrap().database_path.clone();
    state.shutdown();
    let folder = fixture.path("moved");
    fs::create_dir_all(&folder).unwrap();
    let destination = folder.join(DATABASE_FILE_NAME);
    fs::copy(&original, &destination).unwrap();
    let kept = |database: &std::path::Path| database.with_file_name(format!("{DATABASE_FILE_NAME}.before-update"));
    fs::write(kept(&original), b"as it was").unwrap();
    fs::write(kept(&destination), b"as i").unwrap();
    let store = fixture.store();
    let mut config = store.load().unwrap().unwrap();
    config.database_path = destination.clone();
    config.moved_from = Some(original.clone());
    store.save(&config).unwrap();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert_eq!(pupil_count(&restarted), 1);
    assert!(!original.exists() && !kept(&original).exists(), "nothing is left in the old folder");
    assert_eq!(fs::read(kept(&destination)).unwrap(), b"as it was");
    assert_eq!(store.load().unwrap().unwrap().moved_from, None);
    restarted.shutdown();
}

/// A database in its folder, and the folder it was being moved to when the power went.
struct CutOff {
    fixture: Fixture,
    original: PathBuf,
    destination: PathBuf,
    settings: AppConfig,
}

impl CutOff {
    fn new() -> Self {
        let fixture = Fixture::new();
        let mut state = fixture.set_up();
        add_pupil(&state);
        let settings = state.config().unwrap().clone();
        state.shutdown();
        fs::create_dir_all(fixture.path("moved")).unwrap();
        let destination = fixture.path("moved").join(DATABASE_FILE_NAME);
        Self { fixture, original: settings.database_path.clone(), destination, settings }
    }

    fn partial(&self) -> PathBuf {
        self.destination.with_file_name(format!("{DATABASE_FILE_NAME}.partial"))
    }

    fn save(&self, settings: &AppConfig) {
        self.fixture.store().save(settings).unwrap();
    }

    fn saved(&self) -> AppConfig {
        self.fixture.store().load().unwrap().unwrap()
    }

    /// The next start, which must show the pupil, while `held` can be neither replaced nor deleted.
    fn open_holding(&self, held: &Path) {
        let held = hold_against_removal(held);
        self.open();
        drop(held);
    }

    fn open(&self) {
        let mut state = self.fixture.state();
        assert!(matches!(state.start(), Startup::Ready));
        assert_eq!(pupil_count(&state), 1);
        state.shutdown();
    }
}

/// Nothing the next start needs may go while the settings can't be written.
#[test]
fn a_move_cut_off_is_left_as_it_is_while_the_settings_cannot_be_saved() {
    let cut_off = CutOff::new();
    fs::copy(&cut_off.original, cut_off.partial()).unwrap();
    let switched = AppConfig {
        database_path: cut_off.destination.clone(),
        moved_from: Some(cut_off.original.clone()),
        ..cut_off.settings.clone()
    };
    let unfinished = AppConfig { unfinished_move: Some(cut_off.destination.clone()), ..cut_off.settings.clone() };
    for settings in [switched, unfinished] {
        cut_off.save(&settings);
        cut_off.open_holding(cut_off.fixture.store().path());
        assert!(cut_off.partial().exists() && cut_off.original.exists());
        assert_eq!(cut_off.saved(), settings);
    }
}

/// With the original gone too, the copy isn't taken for the database: it was never finished.
#[test]
fn a_move_cut_off_without_its_original_asks_for_setup() {
    let cut_off = CutOff::new();
    fs::rename(&cut_off.original, cut_off.partial()).unwrap();
    cut_off.save(&AppConfig {
        database_path: cut_off.destination.clone(),
        moved_from: Some(cut_off.original.clone()),
        ..cut_off.settings.clone()
    });
    assert!(matches!(cut_off.fixture.state().start(), Startup::NeedsSetup(_)));
    assert!(cut_off.partial().exists(), "and it stays");
}

/// Settings changed by hand, say: the database in use is never taken for an original to delete.
#[test]
fn the_database_in_use_is_never_deleted_as_the_original_of_a_move() {
    let cut_off = CutOff::new();
    cut_off.save(&AppConfig { moved_from: Some(cut_off.original.clone()), ..cut_off.settings.clone() });
    cut_off.open();
    assert!(cut_off.original.exists());
    assert_eq!(cut_off.saved().moved_from, None);
}

/// Something in the way of the copy once it is made: a folder where its log would go.
#[test]
fn a_move_that_fails_after_the_copy_is_made_removes_it() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let before = state.config().unwrap().clone();
    let folder = fixture.path("moved");
    fs::create_dir_all(folder.join(format!("{DATABASE_FILE_NAME}-wal"))).unwrap();
    assert!(state.move_database(&folder).is_err());
    assert_eq!(fs::read_dir(&folder).unwrap().count(), 1, "only the folder that was there");
    assert_eq!(fixture.store().load().unwrap(), Some(before));
}

#[test]
fn a_half_made_copy_in_use_goes_at_a_later_open() {
    let cut_off = CutOff::new();
    fs::copy(&cut_off.original, cut_off.partial()).unwrap();
    let unfinished = AppConfig { unfinished_move: Some(cut_off.destination.clone()), ..cut_off.settings.clone() };
    cut_off.save(&unfinished);
    cut_off.open_holding(&cut_off.partial());
    assert_eq!(cut_off.saved(), unfinished, "still named");
    cut_off.open();
    assert!(!cut_off.partial().exists());
}

#[test]
fn the_original_of_a_move_cut_off_goes_at_a_later_open_when_it_is_in_use() {
    let cut_off = CutOff::new();
    fs::copy(&cut_off.original, &cut_off.destination).unwrap();
    let switched = AppConfig {
        database_path: cut_off.destination.clone(),
        moved_from: Some(cut_off.original.clone()),
        ..cut_off.settings.clone()
    };
    cut_off.save(&switched);
    cut_off.open_holding(&cut_off.original);
    assert_eq!(cut_off.saved(), switched, "still named");
    cut_off.open();
    assert!(!cut_off.original.exists());
}

#[test]
fn a_finished_or_failed_move_is_not_remembered_as_cut_off() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    // a file where the folder should be
    fs::write(fixture.path("file"), b"").unwrap();
    assert!(state.move_database(&fixture.path("file")).is_err());
    assert_eq!(fixture.store().load().unwrap().unwrap().unfinished_move, None);
    state.move_database(&fixture.path("moved")).unwrap();
    let saved = fixture.store().load().unwrap().unwrap();
    assert_eq!((saved.unfinished_move, saved.moved_from), (None, None));
}

/// SQLite reads a write-ahead log into whatever database has its name, and the one a crash left in the folder
/// belonged to another: its old pages went over the ones just moved there.
#[test]
fn regression_a_move_ignores_the_log_another_database_left_there() {
    let old = Fixture::new();
    let mut old_state = old.set_up();
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let folder = fixture.path("moved");
    fs::create_dir_all(&folder).unwrap();
    // as a crash leaves it: the database is still open, so its log is whole
    let log = format!("{DATABASE_FILE_NAME}-wal");
    fs::copy(old.path("data").join(&log), folder.join(&log)).unwrap();
    assert!(fs::metadata(folder.join(&log)).unwrap().len() > 0);
    state.move_database(&folder).unwrap();
    assert_eq!(pupil_count(&state), 1);
    old_state.shutdown();
}

#[test]
fn move_logs_moves_file_and_updates_settings() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.move_logs(&fixture.path("new-logs")).unwrap();
    assert!(!fixture.path("logs").join(LOG_FILE_NAME).exists());
    assert!(fixture.path("new-logs").join(LOG_FILE_NAME).is_file());
    assert_eq!(fixture.store().load().unwrap().unwrap().log_dir, fixture.path("new-logs"));
}

#[test]
fn move_logs_refuses_existing_file_and_keeps_old_folder() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    fs::create_dir_all(fixture.path("busy")).unwrap();
    fs::write(fixture.path("busy").join(LOG_FILE_NAME), b"other").unwrap();
    assert!(matches!(state.move_logs(&fixture.path("busy")), Err(AppError::AlreadyExists(_))));
    assert_eq!(state.config().unwrap().log_dir, fixture.path("logs"));
}

#[test]
fn moves_before_setup_are_refused() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    assert!(matches!(state.move_database(&fixture.path("x")), Err(AppError::NoDatabaseOpen)));
    assert!(matches!(state.move_logs(&fixture.path("x")), Err(AppError::NoDatabaseOpen)));
}

#[test]
fn an_unusable_log_folder_still_opens_the_database_and_logs_can_move_later() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let mut config = fixture.store().load().unwrap().unwrap();
    // the log folder became a file, so there is no log file to write or move
    config.log_dir = fixture.path("blocked");
    fs::write(&config.log_dir, b"in the way").unwrap();
    fixture.store().save(&config).unwrap();

    let mut state = fixture.state();
    assert!(matches!(state.start(), Startup::Ready));
    state.move_logs(&fixture.path("logs-again")).unwrap();
    assert!(fixture.path("logs-again").join(LOG_FILE_NAME).is_file(), "logging starts in the new folder");
}

#[test]
fn a_new_database_with_an_unusable_log_folder_still_opens() {
    let fixture = Fixture::new();
    let blocked = fixture.path("blocked");
    fs::write(&blocked, b"a file where the folder should be").unwrap();
    let mut state = fixture.state();
    state.create_database(&fixture.path("data"), &blocked).unwrap();
    assert!(state.connection().is_some(), "logging falls back to stderr; the data still opens");
    assert_eq!(fixture.store().load().unwrap().unwrap().log_dir, blocked);
    state.shutdown();
}

#[test]
fn moving_logs_to_the_same_folder_does_nothing() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let logs = fixture.path("logs");
    state.move_logs(&logs).unwrap();
    assert!(logs.join(LOG_FILE_NAME).is_file());
    assert_eq!(state.config().unwrap().log_dir, logs);
}

#[test]
fn a_database_move_whose_settings_cannot_be_saved_leaves_no_copy_and_keeps_the_original() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    add_pupil(&state);
    let destination = fixture.path("moved");
    let config_dir = fixture.path("config");
    fs::remove_dir_all(&config_dir).unwrap();
    fs::write(&config_dir, b"in the way").unwrap();
    assert!(state.move_database(&destination).is_err());
    assert!(!destination.join(DATABASE_FILE_NAME).exists());
    assert!(!destination.join(format!("{DATABASE_FILE_NAME}.partial")).exists());
    assert!(fixture.database().is_file());
    assert_eq!(pupil_count(&state), 1, "the original stays open and intact");
}

#[test]
fn regression_a_failed_settings_save_does_not_leave_the_log_moved_away_from_the_settings() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    // a directory where the temporary settings file goes makes saving fail
    fs::create_dir(fixture.path("config").join("config.toml.tmp")).unwrap();
    let result = state.move_logs(&fixture.path("new-logs"));
    assert!(matches!(result, Err(AppError::Io { .. })));
    assert_eq!(state.config().unwrap().log_dir, fixture.path("logs"));
    assert_eq!(fixture.store().load().unwrap().unwrap().log_dir, fixture.path("logs"));
    assert!(fixture.path("logs").join(LOG_FILE_NAME).is_file(), "the log is back where the settings say");
    assert!(!fixture.path("new-logs").join(LOG_FILE_NAME).exists());
}

#[test]
fn moving_the_logs_takes_the_old_rotated_log_along() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let old = avalio_lite_logging::rotated_path(&fixture.path("logs"));
    fs::write(&old, b"history").unwrap();
    state.move_logs(&fixture.path("new-logs")).unwrap();
    assert!(!old.exists());
    assert_eq!(fs::read(avalio_lite_logging::rotated_path(&fixture.path("new-logs"))).unwrap(), b"history");
}

#[test]
fn an_old_log_that_cannot_be_taken_along_stays_behind() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let old = avalio_lite_logging::rotated_path(&fixture.path("logs"));
    fs::write(&old, b"history").unwrap();
    // something already has the old log's name in the new folder
    let taken = avalio_lite_logging::rotated_path(&fixture.path("new-logs"));
    fs::create_dir_all(&taken).unwrap();
    state.move_logs(&fixture.path("new-logs")).unwrap();
    assert_eq!(fs::read(&old).unwrap(), b"history", "the history stays where it was");
    assert_eq!(state.config().unwrap().log_dir, fixture.path("new-logs"), "the move itself went through");
}

#[test]
fn regression_a_large_log_moved_with_its_old_log_strands_nothing() {
    // the moved log, past the size limit after a long session, was set aside as `.1` on reopening
    // before the old `.1` was taken along, which then found its name taken and stayed behind
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let logs = fixture.path("logs");
    fs::write(avalio_lite_logging::rotated_path(&logs), b"history").unwrap();
    let mut log = fs::OpenOptions::new().append(true).open(logs.join(LOG_FILE_NAME)).unwrap();
    let limit = usize::try_from(avalio_lite_logging::MAX_LOG_BYTES).unwrap();
    std::io::Write::write_all(&mut log, &vec![b'x'; limit + 1]).unwrap();
    drop(log);
    state.move_logs(&fixture.path("new-logs")).unwrap();
    assert!(!avalio_lite_logging::rotated_path(&logs).exists(), "nothing is left in the old folder");
    assert!(avalio_lite_logging::rotated_path(&fixture.path("new-logs")).is_file());
}

#[test]
fn preference_changes_without_a_database_are_refused() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    assert!(matches!(state.set_theme(ThemeChoice::Dark), Err(AppError::NoDatabaseOpen)));
    assert!(matches!(state.set_language(Language::Galician), Err(AppError::NoDatabaseOpen)));
    assert!(matches!(state.set_show_column_settings(false), Err(AppError::NoDatabaseOpen)));
    assert!(matches!(
        state.set_shortcut(Action::Lock, "Ctrl+K".parse().unwrap()),
        Err(ShortcutChangeError::App(AppError::NoDatabaseOpen))
    ));
    assert_eq!(fixture.store().load().unwrap(), None, "no settings file is written");
}

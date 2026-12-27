/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:52:46.184372
+ Revised: 	2026/12/27 21:47:05.979105
*/

//! The PIN encrypts the database file (SQLCipher). These tests look at the real file on disk.

use std::fs;
use std::path::Path;

use avalio_lite_state::test_support::Fixture;

use avalio_lite_config::DATABASE_FILE_NAME;
use avalio_lite_db as db;
use avalio_lite_error::AppError;
use avalio_lite_state::{AppState, Opened, Startup};

const SECRET: &str = "Ana Pérez secret note";

/// A database with one recognisable value in it.
fn set_up(fixture: &Fixture) -> AppState {
    let mut state = fixture.state();
    assert_eq!(state.create_database(&fixture.path("data"), &fixture.path("logs")).unwrap(), Opened::Ready);
    state.connection().unwrap().execute("INSERT INTO pupils (first_name) VALUES (?1)", [SECRET]).unwrap();
    state
}

fn file_contains(path: &Path, text: &str) -> bool {
    let bytes = fs::read(path).unwrap();
    bytes.windows(text.len()).any(|window| window == text.as_bytes())
}

fn pupil_names(state: &AppState) -> Vec<String> {
    let mut statement = state.connection().unwrap().prepare("SELECT first_name FROM pupils").unwrap();
    statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

#[test]
fn without_a_pin_the_file_is_plain_sqlite() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.shutdown();
    assert!(!db::is_encrypted(&fixture.database()).unwrap());
    assert!(file_contains(&fixture.database(), SECRET), "plain SQLite keeps text readable");
}

#[test]
fn setting_a_pin_encrypts_the_whole_file() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    assert!(state.is_protected());
    assert_eq!(pupil_names(&state), [SECRET], "the open database still works");
    state.shutdown();

    assert!(db::is_encrypted(&fixture.database()).unwrap());
    assert!(!file_contains(&fixture.database(), SECRET), "the text must not be readable in the file");
    assert!(!file_contains(&fixture.database(), "SQLite format 3"));
    assert!(matches!(db::open(&fixture.database(), None), Err(AppError::WrongPin)));
}

#[test]
fn an_encrypted_database_starts_locked_and_only_the_right_pin_opens_it() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Locked));
    assert!(restarted.connection().is_none(), "nothing is opened before the PIN");
    assert!(matches!(restarted.unlock("111111"), Err(AppError::WrongPin)));
    assert!(restarted.connection().is_none());
    restarted.unlock("246810").unwrap();
    assert_eq!(pupil_names(&restarted), [SECRET]);
    restarted.shutdown();
}

#[test]
fn locking_closes_the_database_and_forgets_the_pin() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    assert!(!state.lock(), "without a PIN there is nothing to lock with");
    assert!(state.connection().is_some());

    state.set_pin("246810", "246810").unwrap();
    assert!(state.lock());
    assert!(state.is_locked());
    assert!(state.connection().is_none());
    assert!(matches!(state.change_pin("246810", "135790", "135790"), Err(AppError::NotEditable)), "key forgotten");
    state.unlock("246810").unwrap();
    assert_eq!(pupil_names(&state), [SECRET]);
}

#[test]
fn changing_the_pin_re_encrypts_with_the_new_one() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    assert!(matches!(state.change_pin("000000", "135790", "135790"), Err(AppError::WrongPin)));
    assert!(matches!(state.change_pin("246810", "135790", "135791"), Err(AppError::PinMismatch)));
    state.change_pin("246810", "135790", "135790").unwrap();
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Locked));
    assert!(matches!(restarted.unlock("246810"), Err(AppError::WrongPin)), "the old PIN no longer works");
    restarted.unlock("135790").unwrap();
    assert_eq!(pupil_names(&restarted), [SECRET]);
}

#[test]
fn removing_the_pin_decrypts_the_file() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    assert!(matches!(state.remove_pin("000000"), Err(AppError::WrongPin)));
    state.remove_pin("246810").unwrap();
    assert!(!state.is_protected());
    state.shutdown();
    assert!(!db::is_encrypted(&fixture.database()).unwrap());
    assert!(file_contains(&fixture.database(), SECRET));
}

#[test]
fn re_keying_leaves_no_temporary_files_behind() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    state.change_pin("246810", "135790", "135790").unwrap();
    state.shutdown();
    let mut names: Vec<String> = fs::read_dir(fixture.path("data"))
        .unwrap()
        .map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, [DATABASE_FILE_NAME]);
}

#[test]
fn the_schema_version_survives_re_keying() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    let before = db::migrations::schema_version(state.connection().unwrap()).unwrap();
    state.set_pin("246810", "246810").unwrap();
    assert_eq!(db::migrations::schema_version(state.connection().unwrap()).unwrap(), before);
}

/// A crash in the middle of a PIN change or a restore leaves copies beside the database, possibly
/// unencrypted; they go once the database is open again, and not before (while it is locked, the
/// `.previous` file may be the one good copy).
#[test]
fn copies_left_by_an_interrupted_change_go_once_the_database_is_unlocked() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    state.shutdown();
    let database = fixture.database();
    let leftovers: Vec<std::path::PathBuf> = [".rekey", ".previous", ".restore"]
        .iter()
        .map(|suffix| std::path::PathBuf::from(format!("{}{suffix}", database.display())))
        .collect();
    for leftover in &leftovers {
        fs::write(leftover, SECRET).unwrap();
    }
    let mut state = fixture.state();
    assert!(matches!(state.start(), Startup::Locked));
    assert!(leftovers.iter().all(|leftover| leftover.exists()), "kept while locked");
    state.unlock("246810").unwrap();
    for leftover in &leftovers {
        assert!(!leftover.exists(), "{} is removed once unlocked", leftover.display());
    }
}

/// The copy kept before an update is under the old PIN (or none): changing the PIN removes it, so
/// no readable copy stays beside an encrypted database.
#[test]
fn setting_a_pin_removes_the_copy_kept_before_an_update() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    let copy = std::path::PathBuf::from(format!("{}{}", fixture.database().display(), db::BEFORE_UPDATE_SUFFIX));
    fs::write(&copy, SECRET).unwrap();
    state.set_pin("246810", "246810").unwrap();
    assert!(!copy.exists());
}

#[test]
fn a_moved_encrypted_database_stays_encrypted() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    let moved = state.move_database(&fixture.path("elsewhere")).unwrap().path;
    assert_eq!(pupil_names(&state), [SECRET]);
    state.shutdown();
    assert!(db::is_encrypted(&moved).unwrap());
    assert!(!file_contains(&moved, SECRET));
}

#[test]
fn opening_an_encrypted_file_from_settings_asks_for_its_pin() {
    let fixture = Fixture::new();
    let mut first = set_up(&fixture);
    first.set_pin("246810", "246810").unwrap();
    first.shutdown();

    let other = Fixture::new();
    let mut state = other.set_up();
    assert_eq!(state.open_existing(&fixture.database(), &other.path("logs")).unwrap(), Opened::Locked);
    assert!(state.is_locked());
    state.unlock("246810").unwrap();
    assert_eq!(pupil_names(&state), [SECRET]);
}

#[test]
fn a_pin_can_only_be_set_once_without_the_current_one() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    assert!(matches!(state.set_pin("135790", "135790"), Err(AppError::NotEditable)));
}

#[test]
fn a_pin_change_that_cannot_swap_the_files_keeps_the_old_pin_working() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    // another program has the database open, so it can't be renamed aside
    let _held = avalio_lite_storage::test_support::hold_against_removal(&fixture.database());
    let result = state.change_pin("246810", "135790", "135790");
    assert!(matches!(result, Err(AppError::Io { .. })), "{result:?}");
    assert_eq!(pupil_names(&state), [SECRET], "the database is open again with the old PIN");
    assert!(!fixture.path("data").join(format!("{DATABASE_FILE_NAME}.rekey")).exists(), "the new copy is removed");
    drop(_held);
    state.shutdown();
    let mut reopened = fixture.state();
    assert!(matches!(reopened.start(), Startup::Locked));
    reopened.unlock("246810").unwrap();
}

#[test]
fn regression_a_pin_change_that_cannot_clear_the_sidecars_puts_the_database_back() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    assert_eq!(pupil_names(&state), [SECRET]);
    // another program holds the WAL file, so it survives the close and can't be deleted
    let wal = fixture.path("data").join(format!("{DATABASE_FILE_NAME}-wal"));
    let _held = avalio_lite_storage::test_support::hold_against_removal(&wal);
    let result = state.change_pin("246810", "135790", "135790");
    assert!(matches!(result, Err(AppError::Io { .. })), "{result:?}");
    assert_eq!(pupil_names(&state), [SECRET], "the real database is back and open, not an empty new one");
    assert!(!fixture.path("data").join(format!("{DATABASE_FILE_NAME}.previous")).exists());
    drop(_held);
    state.shutdown();
    let mut reopened = fixture.state();
    assert!(matches!(reopened.start(), Startup::Locked));
    reopened.unlock("246810").unwrap();
    assert_eq!(pupil_names(&reopened), [SECRET]);
}

#[test]
fn a_pin_change_whose_new_copy_cannot_be_written_keeps_the_old_pin() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    // another program holds the new copy's journal, so writing the copy fails part way
    let journal = fixture.path("data").join(format!("{DATABASE_FILE_NAME}.rekey-journal"));
    fs::write(&journal, b"").unwrap();
    let held = avalio_lite_storage::test_support::hold_exclusively(&journal);
    let result = state.change_pin("246810", "135790", "135790");
    assert!(result.is_err(), "the change fails");
    assert!(!fixture.path("data").join(format!("{DATABASE_FILE_NAME}.rekey")).exists(), "the copy is removed");
    assert_eq!(pupil_names(&state), [SECRET], "the database stays open with the old PIN");
    drop(held);
    state.shutdown();
    let mut reopened = fixture.state();
    assert!(matches!(reopened.start(), Startup::Locked));
    reopened.unlock("246810").unwrap();
}

#[test]
fn a_leftover_rekey_file_that_cannot_be_removed_stops_the_pin_change() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    let leftover = fixture.path("data").join(format!("{DATABASE_FILE_NAME}.rekey"));
    fs::write(&leftover, b"from a crash").unwrap();
    let _held = avalio_lite_storage::test_support::hold_exclusively(&leftover);
    assert!(matches!(state.set_pin("246810", "246810"), Err(AppError::Io { .. })));
    assert!(!state.is_protected());
    assert_eq!(pupil_names(&state), [SECRET]);
}

/// Where a re-key keeps the old file while the new one is put in place.
fn kept_aside(path: &Path) -> std::path::PathBuf {
    avalio_lite_storage::with_suffix(path, ".previous")
}

#[test]
fn regression_a_new_file_that_will_not_open_leaves_the_old_database_in_use() {
    // the old file (kept aside) was deleted even when the new one then failed to open, losing the
    // only intact copy
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    let path = fixture.path("data").join(DATABASE_FILE_NAME);
    let calls = std::cell::Cell::new(0);
    let failing_once = |path: &Path, key: Option<&str>| {
        calls.set(calls.get() + 1);
        if calls.get() == 1 { Err(AppError::WrongPin) } else { db::open_existing(path, key) }
    };
    let result = state.replace_using(None, Some("1234"), &failing_once);
    assert!(matches!(result, Err(AppError::WrongPin)), "{result:?}");
    assert!(!state.is_protected(), "back on the old, unencrypted file");
    assert!(!db::is_encrypted(&path).unwrap());
    assert!(!kept_aside(&path).exists());
    let secrets: i64 = state
        .connection()
        .unwrap()
        .query_row("SELECT count(*) FROM pupils WHERE first_name = ?1", [SECRET], |row| row.get(0))
        .unwrap();
    assert_eq!(secrets, 1, "the old data is intact and open");
}

#[test]
fn the_old_file_is_kept_and_named_when_it_cannot_be_put_back() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    let path = fixture.path("data").join(DATABASE_FILE_NAME);
    let blocker = path.clone();
    let failing = move |_: &Path, _: Option<&str>| {
        // a folder where the new file was makes removing it fail, so the old one can't go back
        fs::remove_file(&blocker).unwrap();
        fs::create_dir(&blocker).unwrap();
        Err(AppError::WrongPin)
    };
    let result = state.replace_using(None, Some("1234"), &failing);
    let Err(AppError::KeptAside { kept, path: target }) = &result else { panic!("where is the data? {result:?}") };
    assert_eq!(*target, path);
    // `.previous` goes at the next open, as a leftover of the file that is in the way
    assert!(kept.to_string_lossy().contains(".kept-") && !kept_aside(&path).exists(), "{}", kept.display());
    assert!(file_contains(kept, SECRET), "the old copy is still there, data and all");
    let message =
        avalio_lite_ui_texts::error_message(avalio_lite_ui_texts::Language::English, result.as_ref().unwrap_err());
    assert!(
        message.contains(&kept.display().to_string()) && message.contains(&path.display().to_string()),
        "{message}"
    );
    let galician =
        avalio_lite_ui_texts::error_message(avalio_lite_ui_texts::Language::Galician, result.as_ref().unwrap_err());
    assert!(galician.contains(&kept.display().to_string()) && galician.starts_with("Non funcionou"), "{galician}");
}

/// What happens after a failed change left the only copy of the data as `.previous`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Then {
    /// the other program lets go before the database is opened again
    LetGo,
    /// it still holds the files then, and the change is asked for again
    AnotherChange,
    /// it still holds them then, and the app is started again
    AnotherStart,
}

/// Another program holds both files, so neither goes back nor gets a lasting name. The next open, or the next
/// change, deleted the old one as a leftover, though it was the only copy of the data.
#[test]
fn regression_the_only_copy_left_aside_is_never_deleted_as_a_leftover() {
    for then in [Then::LetGo, Then::AnotherChange, Then::AnotherStart] {
        let fixture = Fixture::new();
        let mut state = set_up(&fixture);
        let path = fixture.path("data").join(DATABASE_FILE_NAME);
        let holds = std::cell::RefCell::new(Vec::new());
        let failing = |path: &Path, _: Option<&str>| {
            let hold = avalio_lite_storage::test_support::hold_against_removal;
            holds.borrow_mut().extend([hold(path), hold(&kept_aside(path))]);
            Err(AppError::WrongPin)
        };
        let error = state.replace_using(None, None, &failing).unwrap_err();
        let first = matches!(&error, AppError::KeptAside { kept, .. } if *kept == kept_aside(&path));
        assert!(first, "{error:?}");
        if then == Then::LetGo {
            holds.borrow_mut().clear();
        }
        assert!(matches!(state.open_again(), Startup::Ready), "{then:?}");
        if then == Then::AnotherChange {
            let refused = state.set_pin("246810", "246810").unwrap_err();
            assert!(matches!(refused, AppError::KeptAside { .. }), "not while the copy can't be renamed: {refused:?}");
            assert!(state.connection().is_some(), "and the database stays open");
        }
        holds.borrow_mut().clear();
        if then == Then::AnotherChange {
            state.set_pin("246810", "246810").unwrap();
        }
        if then == Then::AnotherStart {
            state.shutdown();
            assert!(matches!(fixture.state().start(), Startup::Ready));
        }
        if then == Then::LetGo {
            let settled = state.settled(error);
            assert!(matches!(&settled, AppError::KeptAside { kept, .. } if file_contains(kept, SECRET)), "{settled:?}");
        }
        let folder = fs::read_dir(fixture.path("data")).unwrap().flatten().map(|entry| entry.path());
        let kept: Vec<_> = folder.filter(|path| path.to_string_lossy().contains(".kept-")).collect();
        assert!(kept.len() == 1 && file_contains(&kept[0], SECRET), "{then:?}: {kept:?}");
        assert!(!kept_aside(&path).exists(), "{then:?}");
    }
}

/// Whole pages of another program's encrypted database look like ours until they are unlocked: unlocking one
/// must not turn it into an avalio-lite database.
#[test]
fn regression_unlocking_another_programs_encrypted_database_leaves_it_alone() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.path("data")).unwrap();
    let foreign = rusqlite::Connection::open(fixture.database()).unwrap();
    foreign.execute_batch("PRAGMA key = '246810'; CREATE TABLE theirs (id INTEGER)").unwrap();
    drop(foreign);
    let before = fs::read(fixture.database()).unwrap();
    let mut state = fixture.state();
    assert_eq!(state.open_existing(&fixture.database(), &fixture.path("logs")).unwrap(), Opened::Locked);
    assert!(matches!(state.unlock("246810"), Err(AppError::NotADatabase(path)) if path == fixture.database()));
    assert!(state.is_locked());
    assert_eq!(fs::read(fixture.database()).unwrap(), before);
}

/// The copy kept before an update, made while the database had no PIN, can be read by anyone. If a
/// PIN was set since and that clean-up couldn't delete it, the next unlock does.
#[test]
fn a_readable_copy_kept_before_an_update_goes_once_a_database_with_a_pin_is_unlocked() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    state.shutdown();
    let copy = std::path::PathBuf::from(format!("{}{}", fixture.database().display(), db::BEFORE_UPDATE_SUFFIX));
    fs::write(&copy, format!("SQLite format 3\0{SECRET}")).unwrap();
    let mut state = fixture.state();
    assert!(matches!(state.start(), Startup::Locked));
    assert!(copy.exists(), "kept while locked");
    state.unlock("246810").unwrap();
    assert!(!copy.exists());
}

/// A copy kept under the PIN stays: it is what the user would go back to.
#[test]
fn an_encrypted_copy_kept_before_an_update_stays_when_the_database_is_unlocked() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    state.set_pin("246810", "246810").unwrap();
    state.shutdown();
    let copy = std::path::PathBuf::from(format!("{}{}", fixture.database().display(), db::BEFORE_UPDATE_SUFFIX));
    fs::copy(fixture.database(), &copy).unwrap();
    let mut state = fixture.state();
    assert!(matches!(state.start(), Startup::Locked));
    state.unlock("246810").unwrap();
    assert!(copy.exists());
}

#[test]
fn the_open_databases_pin_can_be_checked() {
    let fixture = Fixture::new();
    let mut state = set_up(&fixture);
    assert!(matches!(state.check_current_pin("246810"), Err(AppError::NotEditable)), "there is no PIN");
    state.set_pin("246810", "246810").unwrap();
    assert!(state.check_current_pin("246810").is_ok());
    for wrong in ["246811", "24681", "", "2468100"] {
        assert!(matches!(state.check_current_pin(wrong), Err(AppError::WrongPin)), "{wrong:?}");
    }
    assert!(state.connection().is_some(), "checking closes nothing");
}

#[test]
fn a_file_that_is_not_there_is_not_encrypted() {
    let fixture = Fixture::new();
    assert!(!db::is_encrypted(&fixture.path("nothing.db")).unwrap());
}

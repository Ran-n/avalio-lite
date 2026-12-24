/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.660497
+ Revised: 	2026/12/24 23:02:28.757481
*/

//! Brings a database up to the current schema, one numbered file of `migrations/` after another, all in one
//! transaction. Opening and closing the database is in the crate's root.

use std::sync::atomic::{AtomicBool, Ordering};

use rusqlite::{Connection, OptionalExtension, Transaction};

use avalio_lite_error::{AppError, Result};

/// Where a migration writes what it had to change and the teacher should know about, one message a
/// row; the runner logs them once the migration is committed. Made fresh for each migration.
const NOTES_TABLE_SQL: &str = "CREATE TEMP TABLE migration_notes (message TEXT NOT NULL)";

/// Schema migrations, applied in order. The database's `user_version` pragma
/// records how many have run. Never edit a shipped migration; add a new one.
const MIGRATIONS: &[&str] = &[
    include_str!("../migrations/001_initial.sql"),
    include_str!("../migrations/002_bonus_tests.sql"),
    include_str!("../migrations/003_enforce_class_membership.sql"),
    include_str!("../migrations/004_cells_only_in_typed_columns.sql"),
    include_str!("../migrations/005_column_widths.sql"),
    include_str!("../migrations/006_pupil_surnames.sql"),
    include_str!("../migrations/007_name_columns.sql"),
    include_str!("../migrations/008_split_comma_names.sql"),
    include_str!("../migrations/009_column_limits.sql"),
    include_str!("../migrations/010_names_required.sql"),
    include_str!("../migrations/011_round_sources.sql"),
    include_str!("../migrations/012_pupil_pictures.sql"),
    include_str!("../migrations/013_class_pictures.sql"),
    include_str!("../migrations/014_test_groups.sql"),
    include_str!("../migrations/015_group_blocks.sql"),
    include_str!("../migrations/016_round_up_from.sql"),
    include_str!("../migrations/017_pupil_rounding.sql"),
    include_str!("../migrations/018_evaluations.sql"),
    include_str!("../migrations/019_year_grade.sql"),
];

pub fn latest_version() -> usize {
    MIGRATIONS.len()
}

pub fn schema_version(connection: &Connection) -> Result<usize> {
    let version: i64 = connection.pragma_query_value(None, "user_version", |row| row.get(0))?;
    Ok(usize::try_from(version).unwrap_or(usize::MAX))
}

pub fn migrate(connection: &mut Connection) -> Result<()> {
    migrate_to(connection, latest_version())
}

/// Set when a database made by a newer version was met, wherever (the lock screen, setup, a
/// restore, the start); the updater takes it and looks for that version at once, so the app can be
/// updated without opening anything.
static NEWER_SCHEMA_SEEN: AtomicBool = AtomicBool::new(false);

/// Whether a newer database was met since the last call; the flag is cleared.
pub fn take_newer_schema_seen() -> bool {
    NEWER_SCHEMA_SEEN.swap(false, Ordering::Relaxed)
}

/// Applies the migrations up to and including `target`; never goes back down.
pub fn migrate_to(connection: &mut Connection, target: usize) -> Result<()> {
    let current = schema_version(connection)?;
    if current > latest_version() {
        NEWER_SCHEMA_SEEN.store(true, Ordering::Relaxed);
        return Err(AppError::NewerSchema { found: current, supported: latest_version() });
    }
    let pending: Vec<(usize, &str)> =
        MIGRATIONS.iter().enumerate().take(target).skip(current).map(|(index, sql)| (index + 1, *sql)).collect();
    apply(connection, &pending)
}

/// Runs `sql` as migration `version` through the same checks as the real ones, without recording
/// it; for the tests of the migration runner itself.
#[cfg(feature = "test-support")]
pub fn apply_unrecorded(connection: &mut Connection, version: usize, sql: &str) -> Result<()> {
    with_foreign_keys_off(connection, |connection| apply_together(connection, &[(version, sql)], Record::Nothing))
}

/// Runs `pending` as the real migrations run; for the tests of the migration runner itself.
#[cfg(feature = "test-support")]
pub fn apply_recorded(connection: &mut Connection, pending: &[(usize, &str)]) -> Result<()> {
    apply(connection, pending)
}

fn apply(connection: &mut Connection, pending: &[(usize, &str)]) -> Result<()> {
    if pending.is_empty() {
        return Ok(());
    }
    with_foreign_keys_off(connection, |connection| apply_together(connection, pending, Record::Version))
}

/// Runs `task` with foreign keys off, then puts them back as they were, on every path.
///
/// A migration that rebuilds a table (SQLite's way to change a constraint) drops the old one, and
/// with foreign keys on that would delete every row pointing at it through ON DELETE CASCADE.
/// SQLite ignores the pragma inside a transaction, so it is set here, around the migrations.
fn with_foreign_keys_off(connection: &mut Connection, task: impl FnOnce(&mut Connection) -> Result<()>) -> Result<()> {
    let enforced: bool = connection.pragma_query_value(None, "foreign_keys", |row| row.get(0))?;
    connection.pragma_update(None, "foreign_keys", false)?;
    let done = task(connection);
    let restored = connection.pragma_update(None, "foreign_keys", enforced);
    done?;
    restored?;
    Ok(())
}

/// Whether applying a migration also sets `user_version` to it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Record {
    Version,
    #[cfg(feature = "test-support")]
    Nothing,
}

/// What one migration did, for the log once it is committed.
struct Applied {
    version: usize,
    changed: u64,
    notes: Vec<String>,
}

/// All of `pending` in one transaction, so an update that fails or is cut off leaves the file as it
/// was, at the version its `.before-update` copy was made from. What they did is logged only once
/// it is committed, since migrations rolled back changed nothing.
fn apply_together(connection: &mut Connection, pending: &[(usize, &str)], record: Record) -> Result<()> {
    let transaction = connection.transaction()?;
    let done = pending
        .iter()
        .map(|(version, sql)| apply_one(&transaction, *version, sql, record))
        .collect::<Result<Vec<_>>>()?;
    transaction.commit()?;
    for Applied { version, changed, notes } in done {
        log::info!("applied schema migration {version} ({changed} rows changed)");
        for note in notes {
            log::warn!("schema migration {version}: {note}");
        }
    }
    Ok(())
}

/// One migration, good only when `foreign_key_check` finds no dangling reference (foreign keys
/// being off meanwhile, nothing else would catch one).
fn apply_one(transaction: &Transaction, version: usize, sql: &str, record: Record) -> Result<Applied> {
    let before = transaction.total_changes();
    transaction.execute_batch(NOTES_TABLE_SQL)?;
    transaction.execute_batch(sql)?;
    let changed = transaction.total_changes() - before;
    let notes = take_notes(transaction)?;
    let broken: Option<String> = transaction
        .query_row("SELECT \"table\" FROM pragma_foreign_key_check LIMIT 1", [], |row| row.get(0))
        .optional()?;
    if let Some(table) = broken {
        // the caller drops the transaction, which rolls every pending migration back
        log::error!("schema migration {version} left a dangling reference in table {table}; rolled back");
        let code = rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_CONSTRAINT_FOREIGNKEY);
        let message = format!("schema migration {version} left a dangling reference in table {table}");
        return Err(AppError::Database(rusqlite::Error::SqliteFailure(code, Some(message))));
    }
    if record == Record::Version {
        transaction.pragma_update(None, "user_version", version as i64)?;
    }
    Ok(Applied { version, changed, notes })
}

/// The notes a migration left in `temp.migration_notes`, which are then dropped.
fn take_notes(transaction: &Transaction) -> Result<Vec<String>> {
    let notes = {
        let mut statement = transaction.prepare("SELECT message FROM temp.migration_notes ORDER BY rowid")?;
        statement.query_map([], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?
    };
    transaction.execute_batch("DROP TABLE temp.migration_notes")?;
    Ok(notes)
}

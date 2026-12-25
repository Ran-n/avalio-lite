/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.812550
+ Revised: 	2026/12/25 03:50:00.727189
*/

//! The database file. SQLite through SQLCipher: without a key it is a plain SQLite file;
//! with one (the user's PIN) every page is encrypted on disk. `migrations` brings its schema up to date
//! from the numbered files in `migrations/`; `test_support` (the `test-support` feature) has small
//! queries the tests of every crate share.

pub mod migrations;
#[cfg(feature = "test-support")]
pub mod test_support;

use std::fs::{self, File};
use std::io::Read;
use std::path::{Path, PathBuf};

use rusqlite::{Connection, ErrorCode, OpenFlags};
use zeroize::Zeroizing;

use avalio_lite_error::{AppError, Result, io_at};
use avalio_lite_storage as storage;

const WAL_SUFFIX: &str = "-wal";
const SIDECAR_SUFFIXES: &[&str] = &[WAL_SUFFIX, "-shm"];
/// Every unencrypted SQLite file starts with these 16 bytes; an encrypted one starts with random salt.
const PLAINTEXT_HEADER: &[u8; 16] = b"SQLite format 3\0";
/// SQLCipher's name for "no encryption" when attaching another database.
const NO_KEY: &str = "";
/// SQLite's smallest page size; every database file, encrypted or not, is a whole number of pages.
pub const SMALLEST_PAGE: u64 = 512;

/// Next to a database, the copy of it as it was before an update changed its schema.
pub const BEFORE_UPDATE_SUFFIX: &str = ".before-update";

/// Opens (creating if needed) the database at `path`, unlocking it with `key` when it is
/// encrypted, and brings its schema up to date. A wrong or missing key is `WrongPin`.
pub fn open(path: &Path, key: Option<&str>) -> Result<Connection> {
    let connection = connect(path, key)?;
    finish_opening(path, key, connection)
}

/// `open` for the teacher's own database: when this version is about to change its schema (the
/// first start after an update), it first keeps a copy as it was, at `<path>.before-update`
/// (encrypted like the database; replacing the copy an earlier update left). A migration that
/// rewrites data (008 splits names) can then be undone by hand. Backups and scratch copies don't
/// need one: the file they were copied from is left as it was. A file already there must have the app's own
/// tables, or it is another program's (an encrypted one can only be told once it is unlocked) and is left
/// alone.
pub fn open_upgrading(path: &Path, key: Option<&str>) -> Result<Connection> {
    let is_new = !path.exists();
    let connection = connect(path, key)?;
    if !is_new && !has_own_tables(&connection)? {
        return Err(AppError::NotADatabase(path.to_path_buf()));
    }
    let version = migrations::schema_version(&connection)?;
    if version > 0 && version < migrations::latest_version() {
        let copy = storage::with_suffix(path, BEFORE_UPDATE_SUFFIX);
        remove_files(&copy)?;
        // without its copy the update doesn't go ahead (008 rewrites names); a part-made copy goes
        if let Err(error) = export(&connection, &copy, key) {
            discard(&copy);
            return Err(error);
        }
        log::info!("kept a copy of the database at schema {version} as {} before updating it", copy.display());
    }
    finish_opening(path, key, connection)
}

/// The connection to `path`, unlocked with `key`, before any pragma or migration.
fn connect(path: &Path, key: Option<&str>) -> Result<Connection> {
    storage::ensure_parent(path)?;
    let connection = Connection::open(path)?;
    apply_key(&connection, key).map_err(|error| match (error, key) {
        // a plain file had no PIN to get wrong: it is damaged, or not a database at all; and a file
        // that can't even be read to tell is reported as that, not as a wrong PIN
        (AppError::WrongPin, None) => match is_encrypted(path) {
            Ok(true) => AppError::WrongPin,
            Ok(false) => AppError::NotADatabase(path.to_path_buf()),
            Err(unreadable) => unreadable,
        },
        (error, _) => error,
    })?;
    Ok(connection)
}

/// Foreign keys on, WAL, and the schema brought up to date.
fn finish_opening(path: &Path, key: Option<&str>, mut connection: Connection) -> Result<Connection> {
    connection.pragma_update(None, "foreign_keys", true)?;
    connection.pragma_update(None, "journal_mode", "WAL")?;
    migrations::migrate(&mut connection)?;
    log::info!("opened database {} ({})", path.display(), if key.is_some() { "encrypted" } else { "not encrypted" });
    Ok(connection)
}

/// Opens a database that must already exist; never creates an empty one in its place.
pub fn open_existing(path: &Path, key: Option<&str>) -> Result<Connection> {
    if !path.is_file() {
        return Err(AppError::NotFound(path.to_path_buf()));
    }
    open(path, key)
}

/// True when the file is encrypted (it doesn't start with SQLite's plain header).
/// A missing or still empty file is not encrypted.
pub fn is_encrypted(path: &Path) -> Result<bool> {
    let mut header = [0u8; 16];
    let read = match File::open(path) {
        // read_exact: a single read may legally stop short of 16 bytes
        Ok(mut file) => match file.read_exact(&mut header) {
            Ok(()) => true,
            Err(error) if error.kind() == std::io::ErrorKind::UnexpectedEof => false,
            Err(error) => return Err(io_at(path)(error)),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(false),
        Err(error) => return Err(io_at(path)(error)),
    };
    Ok(read && &header != PLAINTEXT_HEADER)
}

/// Writes a complete copy of the open database to `destination`, encrypted with `key`
/// (or not encrypted when `key` is `None`). This is how a database is encrypted, decrypted,
/// re-keyed and moved: SQLCipher's export, which copies every table, index and trigger.
pub fn export(connection: &Connection, destination: &Path, key: Option<&str>) -> Result<()> {
    if destination.exists() {
        return Err(AppError::AlreadyExists(destination.to_path_buf()));
    }
    storage::ensure_parent(destination)?;
    let version = migrations::schema_version(connection)?;
    connection.execute(
        "ATTACH DATABASE ?1 AS export KEY ?2",
        [destination.to_string_lossy().as_ref(), key.unwrap_or(NO_KEY)],
    )?;
    let exported = connection
        .query_row("SELECT sqlcipher_export('export')", [], |_| Ok(()))
        // the export doesn't carry the schema version, which the migrations rely on
        .and_then(|()| connection.execute_batch(&format!("PRAGMA export.user_version = {version}")));
    let detached = connection.execute("DETACH DATABASE export", []);
    exported?;
    detached?;
    Ok(())
}

/// Checks a database file opens with `key` and passes SQLite's integrity check.
pub fn verify(path: &Path, key: Option<&str>) -> Result<()> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    apply_key(&connection, key)?;
    let result: String = connection.query_row("PRAGMA integrity_check", [], |row| row.get(0))?;
    if result != "ok" {
        return Err(AppError::IntegrityCheckFailed(path.to_path_buf()));
    }
    Ok(())
}

/// The schema version stored in a database file, read without changing it: 0 for a file that was never
/// an avalio-lite database, be it empty or another program's. Other programs number their schemas in the
/// same place, so the number counts only with the tables every version has had.
pub fn stored_version(path: &Path, key: Option<&str>) -> Result<usize> {
    let connection = Connection::open_with_flags(path, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
    apply_key(&connection, key)?;
    if has_own_tables(&connection)? { migrations::schema_version(&connection) } else { Ok(0) }
}

fn has_own_tables(connection: &Connection) -> Result<bool> {
    const EVER_SINCE: [&str; 2] = ["classes", "pupils"];
    let found: i64 = connection.query_row(
        "SELECT count(*) FROM sqlite_master WHERE type = 'table' AND name IN (?1, ?2)",
        EVER_SINCE,
        |row| row.get(0),
    )?;
    Ok(usize::try_from(found) == Ok(EVER_SINCE.len()))
}

pub fn close(connection: Connection) -> Result<()> {
    connection.close().map_err(|(_, error)| AppError::Database(error))
}

/// Deletes a closed database file together with its WAL sidecar files.
pub fn remove_files(path: &Path) -> Result<()> {
    remove_if_present(path)?;
    remove_sidecars(path)
}

/// Deletes a copy left by a step that just failed, logging (not hiding) a failure to delete it:
/// the caller is already returning the first error, and the copy may hold readable data.
pub fn discard(path: &Path) {
    if let Err(error) = remove_files(path) {
        log::error!("could not remove {}: {error}", path.display());
    }
}

/// Copies a closed database file with its write-ahead log, if a crash left one beside it: the latest changes
/// may be only there, and SQLite takes them in when the copy opens.
pub fn copy_files(from: &Path, to: &Path) -> Result<()> {
    remove_files(to)?;
    copy_writable(from, to)?;
    let log = storage::with_suffix(from, WAL_SUFFIX);
    if log.is_file() { copy_writable(&log, &storage::with_suffix(to, WAL_SUFFIX)) } else { Ok(()) }
}

fn copy_writable(from: &Path, to: &Path) -> Result<()> {
    fs::copy(from, to).and_then(|_| storage::make_writable(to)).map_err(io_at(from))
}

/// Deletes only the WAL sidecar files (`-wal`, `-shm`) of a closed database.
pub fn remove_sidecars(path: &Path) -> Result<()> {
    sidecar_paths(path).try_for_each(|file| remove_if_present(&file))
}

fn remove_if_present(file: &Path) -> Result<()> {
    match fs::remove_file(file) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(io_at(file)(error)),
    }
}

/// Sets the key, then reads once so a wrong key shows up now rather than on some later query.
/// SQLCipher reports a wrong (or missing) key as "file is not a database", either when the key
/// is set or on that first read, so both steps translate it to `WrongPin`.
fn apply_key(connection: &Connection, key: Option<&str>) -> Result<()> {
    let wrong_key_or = |error: rusqlite::Error| match error.sqlite_error_code() {
        Some(ErrorCode::NotADatabase) => AppError::WrongPin,
        _ => AppError::Database(error),
    };
    // SQLCipher then overwrites the memory it frees, so the key it derives and its copies of
    // the PIN don't linger in the process after a lock or a re-key.
    connection.execute_batch("PRAGMA cipher_memory_security = ON")?;
    if let Some(key) = key {
        // A plain statement on purpose: rusqlite's pragma_update doesn't key SQLCipher correctly
        // (the file then reads as "not a database" even with the right key).
        connection.execute_batch(&key_statement(key)).map_err(wrong_key_or)?;
    }
    connection.query_row("SELECT count(*) FROM sqlite_master", [], |_| Ok(())).map_err(wrong_key_or)
}

/// `PRAGMA key = '…'` with quotes doubled. It holds the PIN, so it is built in one allocation
/// big enough from the start (growing would leave unwiped copies behind) and wiped when dropped.
pub fn key_statement(key: &str) -> Zeroizing<String> {
    const START: &str = "PRAGMA key = '";
    let mut statement = Zeroizing::new(String::with_capacity(START.len() + 2 * key.len() + 1));
    statement.push_str(START);
    for character in key.chars() {
        statement.push(character);
        if character == '\'' {
            statement.push(character);
        }
    }
    statement.push('\'');
    statement
}

fn sidecar_paths(path: &Path) -> impl Iterator<Item = PathBuf> + '_ {
    SIDECAR_SUFFIXES.iter().map(move |suffix| storage::with_suffix(path, suffix))
}

/// Whether the file at `path` is a whole number of pages, as any database is; an encrypted file
/// can't be read without its key, so this is the one check it allows.
pub fn has_whole_pages(path: &Path) -> Result<bool> {
    let length = fs::metadata(path).map_err(io_at(path))?.len();
    Ok(length % SMALLEST_PAGE == 0)
}

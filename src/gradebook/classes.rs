// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/10/27 23:00:53.782114
//+ Revised: 	2026/11/29 01:41:20.830332
// -----------------------------------------------------------------------------

//! Classes: listing, adding, renaming, duplicating and deleting them. A class's columns are in `columns`,
//! its pupils in `pupils`.

use rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE;
use rusqlite::{Connection, params};

use super::model::{ClassSummary, DuplicateContents, clean_name, name_sort_key};
use super::{cells, columns, pictures, pupils, sheet, update_one};
use crate::error::{AppError, Result};

pub fn list_classes(connection: &Connection) -> Result<Vec<ClassSummary>> {
    let mut statement = connection.prepare(
        "SELECT c.id, c.name, COUNT(cp.pupil_id)
         FROM classes c LEFT JOIN class_pupils cp ON cp.class_id = c.id
         GROUP BY c.id
         ORDER BY c.id",
    )?;
    let mut classes: Vec<ClassSummary> = statement
        .query_map([], |row| Ok(ClassSummary { id: row.get(0)?, name: row.get(1)?, pupil_count: row.get(2)? }))?
        .collect::<rusqlite::Result<_>>()?;
    // sorted here: SQLite's NOCASE only folds A to Z, which put "Árabe" after "Zoo"
    classes.sort_by_cached_key(|class| name_sort_key(&class.name));
    Ok(classes)
}

pub fn class_name(connection: &Connection, class_id: i64) -> Result<String> {
    Ok(connection.query_row("SELECT name FROM classes WHERE id = ?1", [class_id], |row| row.get(0))?)
}

/// Makes a class with its first-name and surname columns, which the database adds to every class.
pub fn create_class(connection: &Connection, name: &str) -> Result<i64> {
    let name = clean_name(name)?;
    connection
        .execute("INSERT INTO classes (name) VALUES (?1)", [&name])
        .map_err(|error| duplicate_or(error, &name))?;
    let id = connection.last_insert_rowid();
    log::info!("created class {id} \"{name}\"");
    Ok(id)
}

/// `name` if no class has it yet, else `name (n)` with the lowest free n from 2 up.
pub fn free_class_name(connection: &Connection, name: &str) -> Result<String> {
    let name = clean_name(name)?;
    let taken = |candidate: &str| -> Result<bool> {
        let count: i64 =
            connection.query_row("SELECT COUNT(*) FROM classes WHERE name = ?1", [candidate], |row| row.get(0))?;
        Ok(count > 0)
    };
    if !taken(&name)? {
        return Ok(name);
    }
    let mut number = 2;
    loop {
        let candidate = format!("{name} ({number})");
        if !taken(&candidate)? {
            return Ok(candidate);
        }
        number += 1;
    }
}

/// Copies a class into a new one named by `free_class_name` ("1A (2)"), with its columns and,
/// depending on `contents`, its pupils (shared, not new ones) and typed marks. All or nothing.
/// Returns the copy's id.
pub fn duplicate_class(connection: &Connection, class_id: i64, contents: DuplicateContents) -> Result<i64> {
    let transaction = connection.unchecked_transaction()?;
    let name = free_class_name(&transaction, &class_name(&transaction, class_id)?)?;
    let new_id = create_class(&transaction, &name)?;
    let original = sheet::load_sheet(&transaction, class_id)?;

    let column_ids = columns::copy_columns(&transaction, new_id, &original.columns)?;
    // the copy looks like the class it came from
    if let Some(picture) = pictures::class_picture(&transaction, class_id)? {
        pictures::set_class_picture(&transaction, new_id, &picture)?;
    }

    if contents != DuplicateContents::Columns {
        // enrolling appends, so this keeps the row order
        for row in &original.rows {
            pupils::add_existing_pupil(&transaction, new_id, row.pupil.id)?;
        }
    }
    if contents == DuplicateContents::Everything {
        for row in &original.rows {
            cells::copy_row_marks(&transaction, (&original.columns, &row.values), &column_ids, row.pupil.id)?;
        }
    }
    transaction.commit()?;
    log::info!("duplicated class {class_id} as {new_id} ({contents:?})");
    Ok(new_id)
}

pub fn rename_class(connection: &Connection, class_id: i64, name: &str) -> Result<()> {
    let name = clean_name(name)?;
    let changed = connection
        .execute("UPDATE classes SET name = ?2 WHERE id = ?1", params![class_id, name])
        .map_err(|error| duplicate_or(error, &name))?;
    if changed == 0 {
        return Err(AppError::NotEditable);
    }
    log::info!("renamed class {class_id}");
    Ok(())
}

/// The position `delta` steps from `current` in a list of `len` classes, going round at either end;
/// with nothing selected, the first (forwards) or last (backwards). `None` when there are none.
pub fn adjacent_index(len: usize, current: Option<usize>, delta: i32) -> Option<usize> {
    let len_signed = i64::try_from(len).ok().filter(|len| *len > 0)?;
    let start = match current {
        Some(index) => i64::try_from(index).ok()?,
        None if delta > 0 => -1,
        None => len_signed,
    };
    usize::try_from((start + i64::from(delta)).rem_euclid(len_signed)).ok()
}

pub fn delete_class(connection: &Connection, class_id: i64) -> Result<()> {
    update_one(connection, "DELETE FROM classes WHERE id = ?1", [class_id])?;
    log::info!("deleted class {class_id}");
    Ok(())
}

/// A broken UNIQUE constraint is a name already taken; any other failure, a broken rule of
/// another kind included (the triggers of migration 010), is the database's own.
fn duplicate_or(error: rusqlite::Error, name: &str) -> AppError {
    match &error {
        rusqlite::Error::SqliteFailure(failure, _) if failure.extended_code == SQLITE_CONSTRAINT_UNIQUE => {
            AppError::DuplicateClassName(name.to_owned())
        }
        _ => AppError::Database(error),
    }
}

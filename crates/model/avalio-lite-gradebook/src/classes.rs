/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.782114
+ Revised: 	2026/12/23 19:51:48.659944
*/

//! Classes: listing, adding, renaming, duplicating and deleting them. A class's evaluations are in
//! `evaluations`, its pupils in `pupils`.

use std::collections::HashSet;

use rusqlite::ffi::SQLITE_CONSTRAINT_UNIQUE;
use rusqlite::{Connection, params};

use super::model::{ClassSummary, DuplicateContents, clean_name, name_match_key, name_sort_key};
use super::{cells, evaluations, pictures, pupils, update_one, year};
use avalio_lite_error::{AppError, Result};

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

/// Makes a class with its first evaluation, whose sheet has the first-name and surname columns; the
/// database adds them to every class.
pub fn create_class(connection: &Connection, name: &str) -> Result<i64> {
    let name = clean_name(name)?;
    refuse_taken(connection, &name, None)?;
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
    let keys: HashSet<String> = list_classes(connection)?.iter().map(|class| name_match_key(&class.name)).collect();
    let free = |candidate: &String| !keys.contains(&name_match_key(candidate));
    if free(&name) {
        return Ok(name);
    }
    Ok((2..).map(|number| format!("{name} ({number})")).find(free).expect("the numbers never run out"))
}

/// Refuses a name that is another class's, ignoring case and spaces as pupils' names do: "1a" is
/// "1A". (The database's own rule only knows the exact text. Two such classes made before this rule
/// both stay, until one is renamed.)
fn refuse_taken(connection: &Connection, name: &str, renamed: Option<i64>) -> Result<()> {
    let key = name_match_key(name);
    let others = list_classes(connection)?;
    let taken = others.iter().any(|class| Some(class.id) != renamed && name_match_key(&class.name) == key);
    if taken { Err(AppError::DuplicateClassName(name.to_owned())) } else { Ok(()) }
}

/// Copies a class into a new one named by `free_class_name` ("1A (2)"), with all its evaluations
/// and their columns and, depending on `contents`, its pupils (shared, not new ones) and typed marks. All or nothing.
/// Returns the copy's id.
pub fn duplicate_class(connection: &Connection, class_id: i64, contents: DuplicateContents) -> Result<i64> {
    let transaction = connection.unchecked_transaction()?;
    let name = free_class_name(&transaction, &class_name(&transaction, class_id)?)?;
    let new_id = create_class(&transaction, &name)?;
    let copies = evaluations::copy_evaluations(&transaction, new_id, &transaction, class_id)?;
    // the copy looks like the class it came from
    if let Some(picture) = pictures::class_picture(&transaction, class_id)? {
        pictures::set_class_picture(&transaction, new_id, &picture)?;
    }

    let shared = pupils::list_class_pupils(&transaction, class_id)?;
    if contents != DuplicateContents::Columns {
        // enrolling appends, so this keeps the row order
        for pupil in &shared {
            pupils::add_existing_pupil(&transaction, new_id, pupil.id)?;
        }
    }
    if contents == DuplicateContents::Everything {
        for copy in &copies {
            for row in &copy.original.rows {
                cells::copy_row_marks(
                    &transaction,
                    (&copy.original.columns, &row.values),
                    &copy.columns,
                    row.pupil.id,
                )?;
            }
        }
        let same_pupils = shared.iter().map(|pupil| (pupil.id, pupil.id)).collect();
        year::copy_year_marks(&transaction, new_id, (&transaction, class_id), &same_pupils)?;
    }
    transaction.commit()?;
    log::info!("duplicated class {class_id} as {new_id} ({contents:?})");
    Ok(new_id)
}

pub fn rename_class(connection: &Connection, class_id: i64, name: &str) -> Result<()> {
    let name = clean_name(name)?;
    refuse_taken(connection, &name, Some(class_id))?;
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

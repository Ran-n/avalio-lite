/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.093509
+ Revised: 	2026/12/24 23:02:19.388746
*/

//! A class's evaluations (first, second, third...): listing, adding, naming and deleting them. Each
//! has a sheet of its own (`columns`, `sheet`) over the class's one list of pupils (`pupils`). The
//! first comes with the class, and a class always keeps one.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use super::columns::{copy_columns, list_columns};
use super::model::{Evaluation, Sheet};
use super::sheet::load_sheet;
use super::update_one;
use super::year::copy_year;
use avalio_lite_error::{AppError, Result};

/// The class's evaluations in order, numbered from 1; never empty for a class that exists.
pub fn list_evaluations(connection: &Connection, class_id: i64) -> Result<Vec<Evaluation>> {
    let mut statement =
        connection.prepare("SELECT id, title FROM evaluations WHERE class_id = ?1 ORDER BY position, id")?;
    let stored: Vec<(i64, String)> =
        statement.query_map([class_id], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok((1..).zip(stored).map(|(number, (id, title))| Evaluation { id, number, title }).collect())
}

/// The class's first evaluation, the one it came with unless that was deleted.
pub fn first_evaluation(connection: &Connection, class_id: i64) -> Result<i64> {
    let first = list_evaluations(connection, class_id)?.first().map(|evaluation| evaluation.id);
    first.ok_or(AppError::NotEditable)
}

/// The class an evaluation belongs to; `NotEditable` when there is no such evaluation.
pub fn class_of(connection: &Connection, evaluation_id: i64) -> Result<i64> {
    connection
        .query_row("SELECT class_id FROM evaluations WHERE id = ?1", [evaluation_id], |row| row.get(0))
        .optional()?
        .ok_or(AppError::NotEditable)
}

/// Adds an evaluation after the class's last one, with the same columns, settings and widths and no
/// marks: the next one is usually graded the same way, and each can be changed on its own from then
/// on. One transaction. Returns its id.
pub fn add_evaluation(connection: &Connection, class_id: i64) -> Result<i64> {
    let last = list_evaluations(connection, class_id)?.last().map(|evaluation| evaluation.id);
    let last = last.ok_or(AppError::NotEditable)?;
    let transaction = connection.unchecked_transaction()?;
    let id = insert_evaluation(&transaction, class_id, "")?;
    copy_columns(&transaction, id, &list_columns(&transaction, last)?)?;
    transaction.commit()?;
    log::info!("added evaluation {id} to class {class_id}, with the columns of {last}");
    Ok(id)
}

/// Adds an evaluation at the end with only its name columns, for a copy to fill. Callers hold a
/// transaction.
pub(crate) fn insert_evaluation(connection: &Connection, class_id: i64, title: &str) -> Result<i64> {
    connection.execute(
        "INSERT INTO evaluations (class_id, position, title)
         VALUES (?1, (SELECT COALESCE(MAX(position), 0) + 1 FROM evaluations WHERE class_id = ?1), ?2)",
        params![class_id, title],
    )?;
    Ok(connection.last_insert_rowid())
}

/// An evaluation copied into another class: the original's sheet, and its columns' ids mapped to
/// their copies' (what `cells::copy_row_marks` takes).
pub struct CopiedEvaluation {
    pub original: Sheet,
    pub columns: HashMap<i64, i64>,
}

/// Gives class `class_id`, newly made (so it has only its first, empty evaluation), copies of every
/// evaluation of `source_class` in `source` (the same database or another one): names, columns,
/// settings, widths and how they make the year, but no pupils or marks, which the caller copies. Callers hold a transaction.
pub fn copy_evaluations(
    connection: &Connection,
    class_id: i64,
    source: &Connection,
    source_class: i64,
) -> Result<Vec<CopiedEvaluation>> {
    let mut copies = Vec::new();
    for evaluation in list_evaluations(source, source_class)? {
        let copy = if evaluation.number == 1 {
            let own = first_evaluation(connection, class_id)?;
            rename_evaluation(connection, own, &evaluation.title)?;
            own
        } else {
            insert_evaluation(connection, class_id, &evaluation.title)?
        };
        let original = load_sheet(source, evaluation.id)?;
        let columns = copy_columns(connection, copy, &original.columns)?;
        copies.push(CopiedEvaluation { original, columns });
    }
    copy_year(connection, class_id, source, source_class)?;
    Ok(copies)
}

/// Names an evaluation; an empty name puts it back to the one that follows its place.
pub fn rename_evaluation(connection: &Connection, evaluation_id: i64, title: &str) -> Result<()> {
    // runs of spaces become one: the name is short and shown on a tab
    let title = title.split_whitespace().collect::<Vec<_>>().join(" ");
    update_one(connection, "UPDATE evaluations SET title = ?2 WHERE id = ?1", params![evaluation_id, title])?;
    log::info!("renamed evaluation {evaluation_id}");
    Ok(())
}

/// Deletes an evaluation with its columns and marks; the pupils stay in the class. A class's only
/// evaluation can't be deleted (`NotEditable`).
pub fn delete_evaluation(connection: &Connection, evaluation_id: i64) -> Result<()> {
    if list_evaluations(connection, class_of(connection, evaluation_id)?)?.len() == 1 {
        return Err(AppError::NotEditable);
    }
    update_one(connection, "DELETE FROM evaluations WHERE id = ?1", [evaluation_id])?;
    log::info!("deleted evaluation {evaluation_id}");
    Ok(())
}

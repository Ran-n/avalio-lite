/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.654243
+ Revised: 	2026/12/24 23:02:18.233848
*/

//! The marks typed in a sheet, and a pupil's own rounding: storing one, and copying a pupil's. Reading a whole sheet is in `sheet`;
//! what the marks add up to is in `compute`.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, params};

use super::columns::parse_round_up_from;
use super::model::{Column, ColumnType};
use super::update_one;

use avalio_lite_error::{AppError, Result};

/// Copies one pupil's typed marks from a sheet row (`values`, under `columns`) into another evaluation,
/// as pupil `pupil_id` there: `copied` maps each original column's id to its copy's (what
/// `columns::copy_columns` returns), their own roundings included. The other computed columns and the
/// name columns hold no cells, so they are skipped.
pub fn copy_row_marks(
    connection: &Connection,
    (columns, values): (&[Column], &[String]),
    copied: &HashMap<i64, i64>,
    pupil_id: i64,
) -> Result<()> {
    for (column, value) in columns.iter().zip(values) {
        let holds_one = column.kind.holds_cells() || column.kind.column_type() == ColumnType::Round;
        if holds_one && !value.is_empty() {
            let copy = copied.get(&column.id).ok_or(AppError::NotEditable)?;
            store(connection, *copy, pupil_id, value)?;
        }
    }
    Ok(())
}

/// Stores what was typed in an info, test or part cell; an empty value clears the cell.
/// Calculated columns can't be typed into, and only pupils of the column's class have cells.
pub fn set_cell(connection: &Connection, column_id: i64, pupil_id: i64, value: &str) -> Result<()> {
    let holds_cells =
        matches!(column_type(connection, column_id)?, Some(ColumnType::Info | ColumnType::Test | ColumnType::Part));
    if !holds_cells {
        return Err(AppError::NotEditable);
    }
    store(connection, column_id, pupil_id, value)
}

/// Gives one pupil their own place to round up from in a rounded column, typed as the column's is
/// ("0.4"); an empty text puts them back to the column's.
pub fn set_own_round_up_from(connection: &Connection, column_id: i64, pupil_id: i64, text: &str) -> Result<()> {
    if column_type(connection, column_id)? != Some(ColumnType::Round) {
        return Err(AppError::NotEditable);
    }
    let value = if text.trim().is_empty() { String::new() } else { parse_round_up_from(text)?.to_string() };
    store(connection, column_id, pupil_id, &value)?;
    log::info!("set pupil {pupil_id}'s own rounding in column {column_id} to \"{value}\" hundredths");
    Ok(())
}

/// What type of column it is; `None` when there is no such column.
fn column_type(connection: &Connection, column_id: i64) -> Result<Option<ColumnType>> {
    let code: Option<String> = connection
        .query_row("SELECT kind FROM sheet_columns WHERE id = ?1", [column_id], |row| row.get(0))
        .optional()?;
    Ok(code.and_then(|code| ColumnType::from_code(&code)))
}

/// Writes the cell, or clears it when `value` is empty.
fn store(connection: &Connection, column_id: i64, pupil_id: i64, value: &str) -> Result<()> {
    if value.trim().is_empty() {
        connection.execute("DELETE FROM cells WHERE column_id = ?1 AND pupil_id = ?2", params![column_id, pupil_id])?;
    } else {
        // a cell for a pupil outside the class would never show, and would come back if they joined it later
        update_one(
            connection,
            "INSERT INTO cells (column_id, pupil_id, value)
             SELECT ?1, ?2, ?3 WHERE EXISTS (
                 SELECT 1 FROM sheet_columns sc
                 JOIN evaluations e ON e.id = sc.evaluation_id
                 JOIN class_pupils cp ON cp.class_id = e.class_id
                 WHERE sc.id = ?1 AND cp.pupil_id = ?2)
             ON CONFLICT (column_id, pupil_id) DO UPDATE SET value = excluded.value",
            params![column_id, pupil_id, value],
        )?;
    }
    Ok(())
}

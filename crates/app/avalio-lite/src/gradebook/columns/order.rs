/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 11:49:16.590060
+ Revised: 	2026/12/23 17:18:51.150643
*/

//! The order of an evaluation's columns: moving one column a place, or to a place, and numbering the places
//! again. A group and its parts move as one block and nothing else comes between them (`blocks`).
//! Each move is one transaction, so the order is never half-moved.

use rusqlite::{Connection, OptionalExtension};

use super::blocks::{dropped, stepped};
use super::list_columns;
use avalio_lite_error::{AppError, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Direction {
    Left,
    Right,
}

/// Gives the columns positions 1..n in the order of `ids`.
pub(super) fn renumber(connection: &Connection, ids: &[i64]) -> Result<()> {
    for (position, id) in (1_i64..).zip(ids) {
        connection.execute("UPDATE sheet_columns SET position = ?2 WHERE id = ?1", rusqlite::params![id, position])?;
    }
    Ok(())
}

/// Moves the column one place left or right: a part among its group's parts, any other column past
/// the whole block beside it, a group with its parts. Does nothing at either end.
pub fn move_column(connection: &Connection, column_id: i64, direction: Direction) -> Result<()> {
    let columns = list_columns(connection, column_evaluation(connection, column_id)?)?;
    let order = stepped(&columns, column_id, direction).ok_or(AppError::NotEditable)?;
    save_order(connection, &columns.iter().map(|column| column.id).collect::<Vec<_>>(), &order, column_id)
}

/// Moves the column to place `index` of its evaluation's columns (counting from 0, with the column
/// taken out first), past the end meaning last, and numbers the positions 1..n again; all in one
/// transaction. A group takes its parts along, a part stays among its group's parts, and any other
/// column dropped inside a block goes to the block's nearer edge. A column that doesn't exist is
/// `NotEditable`. Moving it to where it is writes nothing.
pub fn move_column_to(connection: &Connection, column_id: i64, index: usize) -> Result<()> {
    let columns = list_columns(connection, column_evaluation(connection, column_id)?)?;
    let order = dropped(&columns, column_id, index).ok_or(AppError::NotEditable)?;
    save_order(connection, &columns.iter().map(|column| column.id).collect::<Vec<_>>(), &order, column_id)
}

/// Saves `order` when it differs from `current`, in one transaction.
fn save_order(connection: &Connection, current: &[i64], order: &[i64], column_id: i64) -> Result<()> {
    if order == current {
        return Ok(());
    }
    let transaction = connection.unchecked_transaction()?;
    renumber(&transaction, order)?;
    transaction.commit()?;
    log::info!("moved column {column_id}");
    Ok(())
}

/// The evaluation of column `column_id`; `NotEditable` when there is no such column.
fn column_evaluation(connection: &Connection, column_id: i64) -> Result<i64> {
    connection
        .query_row("SELECT evaluation_id FROM sheet_columns WHERE id = ?1", [column_id], |row| row.get(0))
        .optional()?
        .ok_or(AppError::NotEditable)
}

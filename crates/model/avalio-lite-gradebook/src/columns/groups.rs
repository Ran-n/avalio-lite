/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:58.474000
+ Revised: 	2026/12/24 23:02:18.648353
*/

//! Grouped tests: a group's parts, added one at a time next to it, linked to it in `group_parts`,
//! shown or folded away, and kept as tests when the group goes.

use rusqlite::{Connection, OptionalExtension, params};

use super::kinds::{kind_fields, part_title};
use super::order::renumber;
use super::{DEFAULT_MAX_SCORE, insert_column, list_columns};
use crate::model::{Column, ColumnKind, ColumnType};
use crate::update_one;
use avalio_lite_error::{AppError, Result};

/// Adds a part to group `group_id`, right before the group, so the parts read left to right into
/// it. Its maximum is the group's last part's (parts of one group are usually marked alike), out
/// of 10 for the first; its title is the group's, numbered. One transaction. A column that isn't a
/// group is `NotEditable`. Returns the part's id.
pub fn add_part(connection: &Connection, group_id: i64) -> Result<i64> {
    let transaction = connection.unchecked_transaction()?;
    let id = add_part_in(&transaction, group_id)?;
    transaction.commit()?;
    Ok(id)
}

/// `add_part` inside a transaction the caller holds.
pub(super) fn add_part_in(connection: &Connection, group_id: i64) -> Result<i64> {
    let evaluation_id = column_evaluation(connection, group_id, ColumnType::Group)?.ok_or(AppError::NotEditable)?;
    let existing = list_columns(connection, evaluation_id)?;
    let group = existing.iter().find(|column| column.id == group_id).ok_or(AppError::NotEditable)?;
    let parts: Vec<&Column> = parts_of(&existing, group_id).collect();
    let max_score = parts.last().and_then(|part| kind_fields(part.kind).1).unwrap_or(DEFAULT_MAX_SCORE);
    let title = part_title(&group.title, parts.len(), &existing);
    let id = insert_column(connection, evaluation_id, &title, ColumnKind::Part { max_score, group: Some(group_id) })?;
    // the new part goes in the group's place, which moves one to the right
    let mut order: Vec<i64> = existing.iter().map(|column| column.id).collect();
    let at = order.iter().position(|column| *column == group_id).ok_or(AppError::NotEditable)?;
    order.insert(at, id);
    renumber(connection, &order)?;
    log::info!("added part {id} to group {group_id}");
    Ok(id)
}

/// The parts of group `group_id` among `columns`, in sheet order.
pub fn parts_of(columns: &[Column], group_id: i64) -> impl Iterator<Item = &Column> {
    columns
        .iter()
        .filter(move |column| matches!(column.kind, ColumnKind::Part { group: Some(group), .. } if group == group_id))
}

/// Shows a group's parts on the sheet, or folds them away so only the group shows.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the yes/no value being saved or shown, not a switch between two behaviours"
)]
pub fn set_parts_hidden(connection: &Connection, group_id: i64, hidden: bool) -> Result<()> {
    update_one(
        connection,
        "UPDATE sheet_columns SET parts_hidden = ?2 WHERE id = ?1 AND kind = 'group'",
        params![group_id, hidden],
    )?;
    log::info!("set the parts of group {group_id} hidden: {hidden}");
    Ok(())
}

/// Links part `part_id` to group `group_id`. A part and a group of the same evaluation only: anything
/// else is `NotEditable`, checked before the file's triggers would refuse it.
pub(super) fn set_part_group(connection: &Connection, part_id: i64, group_id: i64) -> Result<()> {
    const LINK: &str = "INSERT OR REPLACE INTO group_parts (column_id, group_column_id) VALUES (?1, ?2)";
    let evaluation_id = column_evaluation(connection, part_id, ColumnType::Part)?.ok_or(AppError::NotEditable)?;
    require_group(connection, evaluation_id, group_id)?;
    connection.execute(LINK, params![part_id, group_id])?;
    Ok(())
}

/// Refuses a group that isn't a group of `evaluation_id` (`NotEditable`).
pub(super) fn require_group(connection: &Connection, evaluation_id: i64, group_id: i64) -> Result<()> {
    match column_evaluation(connection, group_id, ColumnType::Group)? {
        Some(evaluation) if evaluation == evaluation_id => Ok(()),
        _ => Err(AppError::NotEditable),
    }
}

/// Before group `group_id` is deleted: its parts become tests weighing 0 %, so their marks stay
/// and nothing changes in the final grade until the teacher gives them a weight. The caller holds
/// the transaction the delete is in. Not a group: nothing to do.
pub(super) fn release_parts(connection: &Connection, group_id: i64) -> Result<()> {
    let parts: Vec<i64> = {
        let mut statement = connection.prepare("SELECT column_id FROM group_parts WHERE group_column_id = ?1")?;
        statement.query_map([group_id], |row| row.get(0))?.collect::<rusqlite::Result<_>>()?
    };
    connection.execute("DELETE FROM group_parts WHERE group_column_id = ?1", [group_id])?;
    for part in &parts {
        connection
            .execute("UPDATE sheet_columns SET kind = 'test', weight = 0 WHERE id = ?1 AND kind = 'part'", [part])?;
    }
    if !parts.is_empty() {
        log::info!("kept the {} parts of group {group_id} as tests weighing 0 %", parts.len());
    }
    Ok(())
}

/// The evaluation of column `column_id` when it is of the `wanted` type; `None` when there is no such column.
fn column_evaluation(connection: &Connection, column_id: i64, wanted: ColumnType) -> Result<Option<i64>> {
    let evaluation_id = connection
        .query_row(
            "SELECT evaluation_id FROM sheet_columns WHERE id = ?1 AND kind = ?2",
            params![column_id, wanted.code()],
            |row| row.get(0),
        )
        .optional()?;
    Ok(evaluation_id)
}

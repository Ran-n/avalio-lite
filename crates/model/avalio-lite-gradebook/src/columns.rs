/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.917995
+ Revised: 	2026/12/24 23:02:18.473405
*/

//! An evaluation's columns: listing, adding, copying, renaming, width and deleting them. The settings each
//! kind takes are in `settings`; the kinds' defaults and their storage are in `kinds`; their order in
//! `order`; a group's parts in `groups`.

mod blocks;
mod groups;
mod kinds;
mod order;
mod settings;

pub use blocks::can_step;
pub use groups::{add_part, parts_of, set_parts_hidden};
pub use order::{Direction, move_column, move_column_to};
pub use settings::{
    parse_round_up_from, set_bonus, set_decimals, set_max_score, set_round_source, set_round_up_from, set_weight,
};

use std::collections::HashMap;

use rusqlite::{Connection, params};

use super::model::{
    Column, ColumnKind, ColumnTitles, ColumnType, MIN_COLUMN_WIDTH, clamp_width, clean_name, name_match_key,
};
use super::update_one;
use avalio_lite_error::{AppError, Result};
use groups::{add_part_in, release_parts, require_group, set_part_group};
use kinds::{
    column_from_row, default_kind, default_title, kind_fields, kind_flags, part_group, round_source, round_up_from,
};
use order::renumber;
use settings::require_round_source;

pub(crate) const DEFAULT_MAX_SCORE: f64 = 10.0;
pub(crate) const MAX_DECIMALS: u8 = 3;
/// Where a new rounded column rounds up from, in hundredths of its last place: half up.
pub const DEFAULT_ROUND_UP_FROM: u8 = 50;
/// The range a rounded column rounds up from, in hundredths of its last place: from 0.01 to 0.99.
pub(crate) const ROUND_UP_FROM_RANGE: std::ops::RangeInclusive<u8> = 1..=99;
/// The largest weight a test takes, in %: ten times the whole grade is already far past any real
/// use, and a bound keeps the sums finite.
pub const MAX_WEIGHT: f64 = 1000.0;
/// The largest maximum score a test, final grade or average takes.
pub const MAX_SCORE_LIMIT: f64 = 10_000.0;

pub fn list_columns(connection: &Connection, evaluation_id: i64) -> Result<Vec<Column>> {
    let mut statement = connection.prepare(
        "SELECT sheet_columns.id, title, kind, weight, max_score, round_sources.source_column_id,
                decimals, bonus, width, parts_hidden, group_parts.group_column_id, round_up_from
         FROM sheet_columns
         LEFT JOIN round_sources ON round_sources.column_id = sheet_columns.id
         LEFT JOIN group_parts ON group_parts.column_id = sheet_columns.id
         WHERE sheet_columns.evaluation_id = ?1 ORDER BY position",
    )?;
    let columns = statement.query_map([evaluation_id], column_from_row)?.collect::<rusqlite::Result<_>>()?;
    Ok(columns)
}

/// Adds a column at the end with defaults: a test or a group takes the weight still missing to
/// reach 100 %, a rounded column rounds the last numeric column. A group comes with its first part,
/// in one transaction. `titles` words the title, which can be renamed. Name columns can't be added
/// (`NotEditable`): every evaluation has its two from the start; nor can a part on its own, which is
/// added to its group (`add_part`).
pub fn add_column(
    connection: &Connection,
    evaluation_id: i64,
    column_type: ColumnType,
    titles: impl ColumnTitles,
) -> Result<i64> {
    if column_type == ColumnType::Part {
        return Err(AppError::NotEditable);
    }
    // a name column is refused by `insert_column`: the evaluation came with its two
    let existing = list_columns(connection, evaluation_id)?;
    let transaction = connection.unchecked_transaction()?;
    let id = insert_column(
        &transaction,
        evaluation_id,
        &default_title(column_type, &existing, &titles),
        default_kind(column_type, &existing),
    )?;
    if column_type == ColumnType::Group {
        add_part_in(&transaction, id)?;
    }
    transaction.commit()?;
    Ok(id)
}

/// Adds a column at the end with exactly these title and settings. Not a name column: those come
/// with the evaluation (`NotEditable`). A rounded column's source and a part's group are checked before
/// anything is written, so one that doesn't fit adds nothing (`InvalidRoundSource`, `NotEditable`).
pub fn insert_column(connection: &Connection, evaluation_id: i64, title: &str, kind: ColumnKind) -> Result<i64> {
    if kind.is_name() {
        return Err(AppError::NotEditable);
    }
    let title = clean_name(title)?;
    let (source, group) = (round_source(kind), part_group(kind));
    if let Some(source) = source {
        require_round_source(connection, evaluation_id, source)?;
    }
    if let Some(group) = group {
        require_group(connection, evaluation_id, group)?;
    }
    let (weight, max_score, decimals) = kind_fields(kind);
    let up_from = round_up_from(kind);
    let (bonus, parts_hidden) = kind_flags(kind);
    let code = kind.column_type().code();
    connection.execute(
        "INSERT INTO sheet_columns
             (evaluation_id, position, title, kind, weight, max_score, decimals, bonus, parts_hidden, round_up_from)
         VALUES (?1, (SELECT COALESCE(MAX(position), 0) + 1 FROM sheet_columns WHERE evaluation_id = ?1),
                 ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        params![evaluation_id, title, code, weight, max_score, decimals, bonus, parts_hidden, up_from],
    )?;
    let id = connection.last_insert_rowid();
    if let Some(source) = source {
        set_round_source(connection, id, Some(source))?;
    }
    if let Some(group) = group {
        set_part_group(connection, id, group)?;
    }
    log::info!("added {code} column {id} to evaluation {evaluation_id}");
    Ok(id)
}

/// Renames a column; a name column's title follows the interface language, so it is refused
/// (`NotEditable`). So is a title another column of the evaluation has (`DuplicateColumnTitle`): the import
/// and a rounded column's list of sources tell columns apart by it.
pub fn rename_column(connection: &Connection, column_id: i64, title: &str) -> Result<()> {
    let title = clean_name(title)?;
    refuse_taken(connection, column_id, &title)?;
    update_one(
        connection,
        "UPDATE sheet_columns SET title = ?2 WHERE id = ?1 AND kind NOT IN ('first_name', 'surname')",
        params![column_id, title],
    )?;
    log::info!("renamed column {column_id}");
    Ok(())
}

/// Refuses a title another column of `column_id`'s evaluation has, compared as every name is. (Two such
/// columns from before this rule both stay, until one is renamed.)
fn refuse_taken(connection: &Connection, column_id: i64, title: &str) -> Result<()> {
    let mut statement = connection.prepare(
        "SELECT other.title FROM sheet_columns other JOIN sheet_columns renamed USING (evaluation_id)
         WHERE renamed.id = ?1 AND other.id <> ?1",
    )?;
    let titles = statement.query_map([column_id], |row| row.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    let key = name_match_key(title);
    if titles.iter().any(|other| name_match_key(other) == key) {
        return Err(AppError::DuplicateColumnTitle(title.to_owned()));
    }
    Ok(())
}

/// Gives evaluation `evaluation_id`, newly made (so it has only its two name columns), copies of `columns`
/// (from another evaluation or another database) in their order, with every setting and width: its own
/// name columns take the place and width of the originals', the rest are added. A rounded column
/// may round a column to its right, and a part comes before its group, so sources and groups are set
/// once every copy exists; one that isn't among `columns` is left unset. A group's parts land right
/// before it, as on every sheet. Callers hold a transaction.
/// Returns original column id -> copy id.
pub fn copy_columns(connection: &Connection, evaluation_id: i64, columns: &[Column]) -> Result<HashMap<i64, i64>> {
    let own_names = list_columns(connection, evaluation_id)?;
    let own_name = |kind: ColumnKind| {
        own_names.iter().find(|column| column.kind == kind).map(|column| column.id).ok_or(AppError::NotEditable)
    };
    let mut ids = HashMap::new();
    for column in columns {
        let copy = match column.kind {
            ColumnKind::FirstName | ColumnKind::Surname => own_name(column.kind)?,
            ColumnKind::Round { decimals, up_from, .. } => insert_column(
                connection,
                evaluation_id,
                &column.title,
                ColumnKind::Round { source: None, decimals, up_from },
            )?,
            ColumnKind::Part { max_score, .. } => {
                insert_column(connection, evaluation_id, &column.title, ColumnKind::Part { max_score, group: None })?
            }
            kind => insert_column(connection, evaluation_id, &column.title, kind)?,
        };
        if column.width.is_some() {
            set_column_width(connection, copy, column.width)?;
        }
        ids.insert(column.id, copy);
    }
    // a group's parts gathered before it, should the source have them apart
    let order: Vec<i64> = blocks::grouped(columns).iter().map(|id| ids[id]).collect();
    // a source missing its name columns (none should be) keeps the evaluation's own at the end
    let rest = own_names.iter().map(|column| column.id).filter(|id| !order.contains(id));
    renumber(connection, &order.iter().copied().chain(rest).collect::<Vec<_>>())?;
    for column in columns {
        match column.kind {
            ColumnKind::Round { source: Some(source), .. } => {
                set_round_source(connection, ids[&column.id], ids.get(&source).copied())?;
            }
            ColumnKind::Part { group: Some(group), .. } if ids.contains_key(&group) => {
                set_part_group(connection, ids[&column.id], ids[&group])?;
            }
            _ => {}
        }
    }
    Ok(ids)
}

/// Sets the width the column is shown at, clamped to the limits; `None` puts it back to the
/// default for its kind.
pub fn set_column_width(connection: &Connection, column_id: i64, width: Option<u16>) -> Result<()> {
    let width = clamp_width(width, MIN_COLUMN_WIDTH);
    update_one(connection, "UPDATE sheet_columns SET width = ?2 WHERE id = ?1", params![column_id, width])?;
    log::info!("set the width of column {column_id} to {width:?}");
    Ok(())
}

/// Deletes a column and its cells, in one transaction. A group's parts stay, as tests weighing 0 %
/// with their marks. Name columns can't be deleted (`NotEditable`).
pub fn delete_column(connection: &Connection, column_id: i64) -> Result<()> {
    let transaction = connection.unchecked_transaction()?;
    release_parts(&transaction, column_id)?;
    update_one(
        &transaction,
        "DELETE FROM sheet_columns WHERE id = ?1 AND kind NOT IN ('first_name', 'surname')",
        [column_id],
    )?;
    transaction.commit()?;
    log::info!("deleted column {column_id}");
    Ok(())
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 01:29:26.313662
+ Revised: 	2026/12/24 13:15:04.052009
*/

//! The sheet's column headers, updated in place: a column's title, tags and width change without the
//! rows being rebuilt. They change with the columns' settings, not with the cells, so they are kept
//! apart from the rest of the sheet's redraw. A group's block shares one band over its headers.

use avalio_lite_ui_workspace::sheet::current_evaluation_id;
use rusqlite::Connection;
use slint::{ComponentHandle, Model};

use super::show_sheet;
use crate::items::{column_items, column_title};
use crate::shown::shown_columns;
use avalio_lite_error::Result;
use avalio_lite_gradebook::columns;
use avalio_lite_gradebook::model::{Column, ColumnKind};
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook, HeaderBlock};
use avalio_lite_ui_workspace::view::model;

/// Updates the headers' widths in place; the rows aren't rebuilt.
pub fn refresh_widths(window: &AppWindow, connection: &Connection) -> Result<()> {
    refresh_headers(window, connection).map(|_| ())
}

/// Puts each shown column's current item in the header model, changing only the items that differ.
/// The columns (all of them), or `None` when the shown ones changed in number or in which they are
/// (a group's parts were shown or hidden) and the whole sheet was reloaded instead.
pub fn refresh_headers(window: &AppWindow, connection: &Connection) -> Result<Option<Vec<Column>>> {
    let columns = columns::list_columns(connection, current_evaluation_id(window))?;
    let items = window.global::<Gradebook>().get_columns();
    let wanted = column_items(&columns);
    let same_columns = items.row_count() == wanted.len()
        && wanted
            .iter()
            .enumerate()
            .all(|(index, item)| items.row_data(index).is_some_and(|shown| shown.id == item.id));
    if !same_columns {
        show_sheet(window, connection, current_evaluation_id(window))?;
        return Ok(None);
    }
    for (index, item) in wanted.into_iter().enumerate() {
        if items.row_data(index).as_ref() != Some(&item) {
            items.set_row_data(index, item);
        }
    }
    refresh_header_blocks(window, &columns);
    Ok(Some(columns))
}

/// Puts the header's blocks in the window anew, with the sheet: every header is made again, so the
/// ones that keep themselves in view when made (a moved column, the panel's) do.
pub(super) fn show_header_blocks(window: &AppWindow, columns: &[Column]) {
    window.global::<Gradebook>().set_header_blocks(model(header_blocks(columns)));
}

/// Puts the header's blocks in the window when they changed (a group renamed); the headers stay.
fn refresh_header_blocks(window: &AppWindow, columns: &[Column]) {
    let wanted = header_blocks(columns);
    if window.global::<Gradebook>().get_header_blocks().iter().ne(wanted.iter().cloned()) {
        show_header_blocks(window, columns);
    }
}

/// The header's blocks over the shown columns, left to right: a group with the shown parts right
/// before it under its title, every other column alone.
fn header_blocks(columns: &[Column]) -> Vec<HeaderBlock> {
    let shown = shown_columns(columns);
    let mut blocks: Vec<HeaderBlock> = Vec::with_capacity(shown.len());
    for (index, column) in shown.iter().enumerate() {
        let ColumnKind::Group { .. } = column.kind else {
            blocks.push(HeaderBlock { first: to_int(index), count: 1, group: false, title: Default::default() });
            continue;
        };
        let parts = shown[..index]
            .iter()
            .rev()
            .take_while(|other| matches!(other.kind, ColumnKind::Part { group: Some(group), .. } if group == column.id))
            .count();
        // the parts were pushed as columns of their own: they join the group's block
        blocks.truncate(blocks.len() - parts);
        blocks.push(HeaderBlock {
            first: to_int(index - parts),
            count: to_int(parts + 1),
            group: true,
            title: column_title(column).into(),
        });
    }
    blocks
}

/// A column index as the window counts it.
fn to_int(index: usize) -> i32 {
    i32::try_from(index).unwrap_or(i32::MAX)
}

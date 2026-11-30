/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 01:29:26.313662
+ Revised: 	2026/11/30 08:21:08.109373
*/

//! The sheet's column headers, updated in place: a column's title, tags and width change without the
//! rows being rebuilt. They change with the columns' settings, not with the cells, so they are kept
//! apart from the rest of the sheet's redraw.

use rusqlite::Connection;
use slint::{ComponentHandle, Model};

use super::{current_class_id, show_sheet};
use crate::error::Result;
use crate::gradebook::columns;
use crate::gradebook::model::Column;
use crate::gradebook::ui::items::column_items;
use crate::ui::{AppWindow, Gradebook};

/// Updates the headers' widths in place; the rows aren't rebuilt.
pub fn refresh_widths(window: &AppWindow, connection: &Connection) -> Result<()> {
    refresh_headers(window, connection).map(|_| ())
}

/// Puts each shown column's current item in the header model, changing only the items that differ.
/// The columns (all of them), or `None` when the shown ones changed in number or in which they are
/// (a group's parts were shown or hidden) and the whole sheet was reloaded instead.
pub fn refresh_headers(window: &AppWindow, connection: &Connection) -> Result<Option<Vec<Column>>> {
    let columns = columns::list_columns(connection, current_class_id(window))?;
    let items = window.global::<Gradebook>().get_columns();
    let wanted = column_items(&columns);
    let same_columns = items.row_count() == wanted.len()
        && wanted
            .iter()
            .enumerate()
            .all(|(index, item)| items.row_data(index).is_some_and(|shown| shown.id == item.id));
    if !same_columns {
        show_sheet(window, connection, current_class_id(window))?;
        return Ok(None);
    }
    for (index, item) in wanted.into_iter().enumerate() {
        if items.row_data(index).as_ref() != Some(&item) {
            items.set_row_data(index, item);
        }
    }
    Ok(Some(columns))
}

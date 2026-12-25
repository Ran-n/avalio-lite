/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:52:43.679671
+ Revised: 	2026/12/25 10:33:10.596749
*/

//! The column panel: opening it on a column, and keeping it showing that column as the sheet changes. What
//! its fields do is in `column_settings`.

use avalio_lite_ui_workspace::sheet::{current_evaluation_id, ui_id};
use slint::{ComponentHandle, Model};

use super::items::column_item;
use super::shown::shown_columns;
use super::{SharedState, run, view::Refresh};
use avalio_lite_gradebook::columns::list_columns;
use avalio_lite_gradebook::model::Column;
use avalio_lite_ui_shared::ui::{AppWindow, ColumnItem, Gradebook, YearSheet};
use avalio_lite_ui_workspace::view::model;
use avalio_lite_ui_workspace::{with_window, with_window1};

const CLOSED: i32 = -1;

pub fn wire(window: &AppWindow, state: &SharedState) {
    let gradebook = window.global::<Gradebook>();

    let shared = state.clone();
    gradebook.on_open_column_panel(with_window1(window, move |window, index| {
        let evaluation_id = current_evaluation_id(window);
        run(window, &shared, "open column settings", |connection| {
            let columns = list_columns(connection, evaluation_id)?;
            let shown = shown_columns(&columns);
            if let Some(column) = usize::try_from(index).ok().and_then(|index| shown.get(index)) {
                super::pupil_panel::close(window);
                // a value refused in the panel it replaces goes with it
                super::saved::clear_not_saved(window);
                show(window, column, &columns, index);
            }
            Ok(Refresh::Nothing)
        });
    }));

    gradebook.on_close_column_panel(with_window(window, |window| {
        // a value refused in one of its fields goes with the panel, and so does its error
        avalio_lite_ui_workspace::view::clear_error(window);
        close(window);
    }));
}

/// Opens the panel for `column`. The one-item model is replaced each time, so the panel is
/// rebuilt and its fields show this column's values rather than what was typed for another.
fn show(window: &AppWindow, column: &Column, columns: &[Column], index: i32) {
    let gradebook = window.global::<Gradebook>();
    gradebook.set_panel_index(index);
    gradebook.set_panel_column(model(vec![column_item(column, columns)]));
}

/// Closes the panel, and the year's settings, which take the same place. The keyboard was in the panel, so
/// the window takes it, or no shortcut would work.
pub fn close(window: &AppWindow) {
    let gradebook = window.global::<Gradebook>();
    let was_open = gradebook.get_panel_index() != CLOSED || window.global::<YearSheet>().get_panel_open();
    gradebook.set_panel_index(CLOSED);
    gradebook.set_panel_column(model(Vec::<ColumnItem>::new()));
    window.global::<YearSheet>().set_panel_open(false);
    if was_open {
        // a value refused in it goes with it, and so does "Not saved"
        super::saved::clear_not_saved(window);
        window.invoke_take_keyboard();
    }
}

/// After the sheet is reloaded (a column moved, added or deleted, a group's parts shown or hidden),
/// keeps the panel on the same column at its new position, or closes it when that column is gone
/// or hidden. The panel isn't made anew: it would take the keyboard from a name being typed in the sheet.
pub fn keep_in_sync(window: &AppWindow, columns: &[Column]) {
    let gradebook = window.global::<Gradebook>();
    let Some(open) = gradebook.get_panel_column().row_data(0) else { return };
    let shown = shown_columns(columns);
    match shown.iter().position(|column| ui_id(column.id) == open.id) {
        Some(index) => {
            gradebook.set_panel_index(i32::try_from(index).unwrap_or(CLOSED));
            gradebook.get_panel_column().set_row_data(0, column_item(shown[index], columns));
        }
        None => close(window),
    }
}

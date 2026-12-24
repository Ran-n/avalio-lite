/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.012344
+ Revised: 	2026/12/24 23:02:30.130352
*/

//! Adding, moving and deleting columns from the sheet's header, and a group's parts. A column's own
//! settings are in `column_settings`, the panel that shows them in `panel`, the rules in
//! `gradebook::columns`.

use avalio_lite_ui_workspace::sheet::current_evaluation_id;
use rusqlite::Connection;
use slint::{ComponentHandle, Model};

use super::items::from_ui_type;
use super::shown::full_place;
use super::view::Refresh;
use super::{SharedState, confirmed, run};
use avalio_lite_error::{AppError, Result};
use avalio_lite_gradebook::columns;
use avalio_lite_ui_shared::ui::ColumnType;
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook};
use avalio_lite_ui_texts::{self as i18n, Message, SheetMessage, Wording};
use avalio_lite_ui_workspace::{SharedDialogs, with_window1, with_window2};

/// Wires the column structure callbacks: adding, moving and deleting columns. The settings of a
/// column are wired by `column_settings`.
pub fn wire(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    wire_add_column(window, state);
    wire_move_column(window, state);
    wire_move_column_to(window, state);
    wire_delete_column(window, state, dialogs);
    wire_add_part(window, state);
    wire_set_parts_hidden(window, state);
}

/// Adds a column of the type picked to the open class.
fn wire_add_column(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_add_column(with_window1(window, move |window, column_type| {
        let evaluation_id = current_evaluation_id(window);
        run(window, &shared, "add column", |connection| {
            columns::add_column(connection, evaluation_id, from_ui_type(column_type), Wording(i18n::current()))?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// Moves a column one place left or right by the sign of `step`: a part among its group's parts,
/// any other column past the whole block beside it (`columns::move_column`). Nothing at either end.
fn wire_move_column(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_move_column(with_window2(window, move |window, column_id, step| {
        run(window, &shared, "move column", |connection| {
            let direction = if step < 0 { columns::Direction::Left } else { columns::Direction::Right };
            columns::move_column(connection, i64::from(column_id), direction)?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// Moves a column to the place among the shown columns it was dropped on.
fn wire_move_column_to(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_move_column_to(with_window2(window, move |window, column_id, index| {
        let evaluation_id = current_evaluation_id(window);
        run(window, &shared, "move column", |connection| {
            // a place before the first can't come from the sheet; it is reported, not moved to the front
            let index = usize::try_from(index).map_err(|_| AppError::NotEditable)?;
            move_to_shown_place(connection, evaluation_id, i64::from(column_id), index)?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// Moves `column_id` to `place` among the shown columns (counted with it taken out).
fn move_to_shown_place(connection: &Connection, evaluation_id: i64, column_id: i64, place: usize) -> Result<()> {
    let all = columns::list_columns(connection, evaluation_id)?;
    let index = full_place(&all, column_id, place).ok_or(AppError::NotEditable)?;
    columns::move_column_to(connection, column_id, index)
}

/// Adds a part to a group, right before it.
fn wire_add_part(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_add_part(with_window1(window, move |window, group_id| {
        run(window, &shared, "add part", |connection| {
            columns::add_part(connection, i64::from(group_id))?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// Shows a group's parts on the sheet or folds them away.
fn wire_set_parts_hidden(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_set_parts_hidden(with_window2(window, move |window, group_id, hidden| {
        run(window, &shared, "show or hide parts", |connection| {
            columns::set_parts_hidden(connection, i64::from(group_id), hidden)?;
            Ok(Refresh::Sheet)
        });
    }));
}

/// Deletes a column, once confirmed.
fn wire_delete_column(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_delete_column(with_window1(window, move |window, column_id| {
        let shown = window.global::<Gradebook>().get_columns().iter().find(|column| column.id == column_id);
        // a column the sheet no longer shows: said, rather than asking about a nameless one
        let Some(shown) = shown else {
            run(window, &shared, "delete column", |_| Err(AppError::NotEditable));
            return;
        };
        let column = shown.title.as_str();
        // a group's parts stay, as tests: the question says so, since they show up again
        let question = if shown.kind == ColumnType::Group && shown.part_count > 0 {
            SheetMessage::ConfirmDeleteGroup { column }
        } else {
            SheetMessage::ConfirmDeleteColumn { column }
        };
        if !confirmed(window, &dialogs, &i18n::text(i18n::current(), &Message::Sheet(question))) {
            return;
        }
        run(window, &shared, "delete column", |connection| {
            columns::delete_column(connection, i64::from(column_id))?;
            Ok(Refresh::Sheet)
        });
    }));
}

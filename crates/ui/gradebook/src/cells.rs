/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:52.749638
+ Revised: 	2026/12/25 16:05:21.474048
*/

//! Typing a mark in the sheet, or a pupil's own rounding in the box under their rounded mark. Storing
//! them is in `gradebook::cells`.

use slint::{ComponentHandle, Model, SharedString};

use super::view::Refresh;
use super::{SharedState, run};
use avalio_lite_error::AppError;
use avalio_lite_gradebook::cells;
use avalio_lite_gradebook::columns::parse_round_up_from;
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook};
use avalio_lite_ui_texts as i18n;
use avalio_lite_ui_workspace::with_window3;

pub fn wire(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_cell_edited(with_window3(
        window,
        move |window, row, column, text: SharedString| {
            let cell = cell_at(window, row, column);
            run(window, &shared, "save cell", |connection| {
                let cell = cell.ok_or(AppError::NotEditable)?;
                cells::set_cell(connection, cell.column_id, cell.pupil_id, &text)?;
                Ok(Refresh::Row(cell.row))
            });
        },
    ));
    let shared = state.clone();
    window.global::<Gradebook>().on_set_own_rounding(with_window3(
        window,
        move |window, row, column, text: SharedString| {
            // on its way to "0.4": nothing to save yet, and nothing wrong with it either
            if matches!(text.trim(), "0" | "0." | "0," | "." | "," | "0.0" | "0,0" | ".0" | ",0") {
                window.global::<Gradebook>().set_own_rounding_error("".into());
                return;
            }
            // said in the box, beside the field, so it goes with the box however that is closed
            let refused = (!text.trim().is_empty()).then(|| parse_round_up_from(&text).err()).flatten();
            let said = refused.as_ref().map(|error| i18n::error_message(i18n::current(), error)).unwrap_or_default();
            window.global::<Gradebook>().set_own_rounding_error(said.into());
            if refused.is_some() {
                return;
            }
            let cell = cell_at(window, row, column);
            run(window, &shared, "save own rounding", |connection| {
                let cell = cell.ok_or(AppError::NotEditable)?;
                cells::set_own_round_up_from(connection, cell.column_id, cell.pupil_id, &text)?;
                Ok(Refresh::Row(cell.row))
            });
        },
    ));
}

/// A cell of the sheet as the database knows it.
struct CellPlace {
    row: usize,
    column_id: i64,
    pupil_id: i64,
}

/// `None` for a cell the sheet doesn't have (a stale row or column), which is then reported, never
/// dropped.
fn cell_at(window: &AppWindow, row: i32, column: i32) -> Option<CellPlace> {
    let gradebook = window.global::<Gradebook>();
    let row = usize::try_from(row).ok()?;
    let pupil = gradebook.get_rows().row_data(row)?;
    let column = gradebook.get_columns().row_data(usize::try_from(column).ok()?)?;
    Some(CellPlace { row, column_id: i64::from(column.id), pupil_id: i64::from(pupil.pupil_id) })
}

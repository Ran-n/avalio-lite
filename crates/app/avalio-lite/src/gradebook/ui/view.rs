/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.393948
+ Revised: 	2026/12/21 00:42:19.464933
*/

//! Draws the open class: the class list, the sheet's rows and what an action must redraw (`Refresh`). The
//! column headers are in `headers`, the weight total in `totals`; converting to the window's types is in
//! `items`.

mod headers;
mod totals;

use rusqlite::Connection;
use slint::{ComponentHandle, Model, SharedString};

use super::avatars::{Size, class_avatar, class_avatars, class_initials, initials};
use super::items::{cell_items, column_items, number, round_sources, row_item, short_class_name};
use super::{filter, panel, pupil_panel, saved};
use crate::gradebook::compute::{
    DISPLAY_DECIMALS, Standing, grade_summary, judges_standing, passes_by_rounding, round_to, rounds_final_grade,
    standing,
};
use crate::gradebook::model::{ClassSummary, Column, SheetRow};
use crate::gradebook::{classes, pupils, sheet};
use crate::ui::{AddablePupil, AppWindow, ClassItem, Gradebook, RowItem};
use crate::window::view::model;
use avalio_lite_config::SheetFilter;
use avalio_lite_error::Result;
use headers::{refresh_headers, refresh_widths};
use totals::{show_summary, show_weight_total};

const NO_CLASS: i32 = -1;

/// What has to be redrawn after a successful action. In-place refreshes keep the
/// cell being typed in alive, so typing is never interrupted.
pub enum Refresh {
    Nothing,
    /// the open class was renamed: the sidebar, and the name confirmations quote
    ClassName,
    /// a pupil was renamed: their row's names, and the full name confirmations and screen readers use
    PupilName(i64),
    Row(usize),
    /// column settings changed: recalculate cells and update the headers' tags in place
    Columns,
    /// a column was resized: only the widths change, no cell is touched
    Widths,
    Sheet,
    /// the class list and the home page's figures, without touching the open sheet
    Classes,
    All {
        select: Option<i64>,
    },
}

pub fn apply(window: &AppWindow, connection: &Connection, refresh: Refresh) -> Result<()> {
    match refresh {
        Refresh::Nothing => Ok(()),
        Refresh::ClassName => show_class_name(window, connection),
        Refresh::PupilName(pupil_id) => show_pupil_name(window, connection, pupil_id),
        Refresh::Row(row) => refresh_rows(window, connection, Some(row)),
        Refresh::Columns => refresh_columns(window, connection),
        Refresh::Widths => refresh_widths(window, connection),
        Refresh::Sheet => show_sheet(window, connection, current_class_id(window)),
        Refresh::Classes => show_class_list(window, connection).map(|_| ()),
        Refresh::All { select } => show_all(window, connection, select),
    }
}

/// Called when a database is opened: forgets the class selected in the previous one and opens
/// `remembered` (the class open when the app last showed this database), or the first when it is
/// gone or there is none.
pub fn show_new_database(window: &AppWindow, connection: &Connection, remembered: Option<i64>) -> Result<()> {
    saved::forget_saved(window);
    // the panels belong to a column or pupil of the previous database; the same row id there is another
    panel::close(window);
    pupil_panel::close(window);
    window.global::<Gradebook>().set_current_class_id(NO_CLASS);
    show_all(window, connection, remembered)
}

pub fn current_class_id(window: &AppWindow) -> i64 {
    i64::from(window.global::<Gradebook>().get_current_class_id())
}

pub fn ui_id(id: i64) -> i32 {
    i32::try_from(id).expect("row ids stay far below i32::MAX")
}

fn show_all(window: &AppWindow, connection: &Connection, select: Option<i64>) -> Result<()> {
    let class_list = show_class_list(window, connection)?;
    let wanted = select.unwrap_or_else(|| current_class_id(window));
    let current =
        class_list.iter().find(|class| class.id == wanted).or_else(|| class_list.first()).map(|class| class.id);
    match current {
        Some(class_id) => show_sheet(window, connection, class_id),
        None => {
            panel::close(window);
            pupil_panel::close(window);
            window.global::<Gradebook>().set_current_class_id(NO_CLASS);
            Ok(())
        }
    }
}

fn show_class_list(window: &AppWindow, connection: &Connection) -> Result<Vec<ClassSummary>> {
    let class_list = classes::list_classes(connection)?;
    let items = class_list.iter().map(|class| class_item(connection, class)).collect::<Result<Vec<ClassItem>>>()?;
    window.global::<Gradebook>().set_classes(model(items));
    Ok(class_list)
}

/// One class as the sidebar and the home page show it, with its average and pass / fail counts.
fn class_item(connection: &Connection, class: &ClassSummary) -> Result<ClassItem> {
    let loaded = sheet::load_sheet(connection, class.id)?;
    let values: Vec<Vec<String>> = loaded.rows.iter().map(|row| row.values.clone()).collect();
    let summary = grade_summary(&loaded.columns, &values);
    let count = |count: usize| i32::try_from(count).unwrap_or(i32::MAX);
    Ok(ClassItem {
        picture: class_avatar(connection, class.id, Size::Card)?,
        initials: class_initials(&class.name).into(),
        id: ui_id(class.id),
        name: class.name.as_str().into(),
        short_name: short_class_name(&class.name).into(),
        pupil_count: i32::try_from(class.pupil_count).unwrap_or(i32::MAX),
        has_summary: summary.is_some(),
        average: summary
            .as_ref()
            .map(|summary| number(round_to(summary.average, DISPLAY_DECIMALS)))
            .unwrap_or_default()
            .into(),
        passing: summary.as_ref().map_or(0, |summary| count(summary.passing)),
        failing: summary.as_ref().map_or(0, |summary| count(summary.failing)),
    })
}

fn show_sheet(window: &AppWindow, connection: &Connection, class_id: i64) -> Result<()> {
    let loaded = sheet::load_sheet(connection, class_id)?;
    let no_class: Vec<i64> = pupils::pupils_in_no_class(connection)?.into_iter().map(|pupil| pupil.id).collect();
    let addable: Vec<AddablePupil> = pupils::pupils_not_in_class(connection, class_id)?
        .into_iter()
        .map(|pupil| AddablePupil { no_class: no_class.contains(&pupil.id), name: pupil.listed_name().into() })
        .collect();
    let gradebook = window.global::<Gradebook>();
    gradebook.set_current_class_id(ui_id(class_id));
    let name = classes::class_name(connection, class_id)?;
    gradebook.set_class_initials(class_initials(&name).into());
    gradebook.set_class_name(name.into());
    gradebook.set_class_picture(class_avatar(connection, class_id, Size::Card)?);
    gradebook.set_columns(model(column_items(&loaded.columns)));
    headers::show_header_blocks(window, &loaded.columns);
    let mut avatars = class_avatars(connection, class_id, Size::Row)?;
    let filter = applied_filter(&loaded.columns, filter::current(window));
    gradebook.set_rows_filtered(filter != SheetFilter::All);
    gradebook.set_pupil_count(i32::try_from(loaded.rows.len()).unwrap_or(i32::MAX));
    let rows = loaded.rows.iter().filter(|row| keeps(filter, &loaded.columns, row)).map(|row| {
        let avatar = avatars.remove(&row.pupil.id).unwrap_or_default();
        row_item(row, &loaded.columns, avatar)
    });
    gradebook.set_rows(model(rows.collect()));
    keep_the_keyboard(window);
    gradebook.set_addable_pupils(model(addable));
    show_round_sources(window, &loaded.columns);
    show_weight_total(window, &loaded.columns);
    show_summary(window, &loaded);
    panel::keep_in_sync(window, &loaded.columns);
    pupil_panel::keep_in_sync(window, connection)
}

/// New rows take away the cell that was being typed in, and the focus with it. Without a focus the
/// window gets no keys at all, so the window takes it back and the shortcuts go on working.
fn keep_the_keyboard(window: &AppWindow) {
    let gradebook = window.global::<Gradebook>();
    if !gradebook.get_focused_cell().is_empty() {
        gradebook.set_focused_cell(SharedString::new());
        window.invoke_take_keyboard();
    }
}

/// The typed-in name field already shows the new name; this updates what the rest of the window
/// knows it by. (Typing broke the field's binding, so this never moves its caret.)
fn show_class_name(window: &AppWindow, connection: &Connection) -> Result<()> {
    show_class_list(window, connection)?;
    let name = classes::class_name(connection, current_class_id(window))?;
    window.global::<Gradebook>().set_class_initials(class_initials(&name).into());
    window.global::<Gradebook>().set_class_name(name.into());
    Ok(())
}

/// The typed-in field already shows the new name; this updates the row's names (as stored, so
/// trimmed) and its full name. (Typing broke the field's binding, so this never moves its caret.)
fn show_pupil_name(window: &AppWindow, connection: &Connection, pupil_id: i64) -> Result<()> {
    let pupil = pupils::pupil_name(connection, pupil_id)?;
    let rows = window.global::<Gradebook>().get_rows();
    let found = rows.iter().enumerate().find(|(_, row)| i64::from(row.pupil_id) == pupil_id);
    if let Some((index, row)) = found {
        let named = RowItem {
            first_name: pupil.first_name.as_str().into(),
            surname: pupil.surname.as_str().into(),
            full_name: pupil.full_name().into(),
            initials: initials(&pupil).into(),
            ..row.clone()
        };
        if named != row {
            rows.set_row_data(index, named);
        }
    }
    pupil_panel::keep_in_sync(window, connection)
}

fn show_round_sources(window: &AppWindow, columns: &[Column]) {
    let titles: Vec<SharedString> = round_sources(columns).map(|column| column.title.as_str().into()).collect();
    window.global::<Gradebook>().set_round_sources(model(titles));
}

/// The filter as this class can apply it: `All` when it has no final grade to go by, or doesn't
/// round it.
fn applied_filter(columns: &[Column], filter: SheetFilter) -> SheetFilter {
    let applies = match filter {
        SheetFilter::All => true,
        SheetFilter::Passing | SheetFilter::Failing => judges_standing(columns),
        SheetFilter::ByRounding => rounds_final_grade(columns),
    };
    if applies { filter } else { SheetFilter::All }
}

fn keeps(filter: SheetFilter, columns: &[Column], row: &SheetRow) -> bool {
    match filter {
        SheetFilter::All => true,
        SheetFilter::Passing => standing(columns, &row.values) == Some(Standing::Passing),
        SheetFilter::Failing => standing(columns, &row.values) == Some(Standing::Failing),
        SheetFilter::ByRounding => passes_by_rounding(columns, &row.values),
    }
}

/// Recalculates cells in place (the row at index `only` of the sheet, or all) without rebuilding the
/// sheet. Rows are matched by pupil, since a filter shows only some; a filtered row whose grade
/// changes stays until the sheet is drawn again, so it never vanishes while it is typed in.
fn refresh_rows(window: &AppWindow, connection: &Connection, only: Option<usize>) -> Result<()> {
    let loaded = sheet::load_sheet(connection, current_class_id(window))?;
    let gradebook = window.global::<Gradebook>();
    let rows = gradebook.get_rows();
    let all_shown = !gradebook.get_rows_filtered();
    let find = |pupil_id: i32| loaded.rows.iter().find(|row| row.pupil.id == i64::from(pupil_id));
    let stale = rows.iter().any(|item| find(item.pupil_id).is_none());
    if stale || (all_shown && rows.row_count() != loaded.rows.len()) {
        return show_sheet(window, connection, current_class_id(window));
    }
    for index in (0..rows.row_count()).filter(|index| only.is_none_or(|row| row == *index)) {
        let Some(item) = rows.row_data(index) else { continue };
        let Some(row) = find(item.pupil_id) else { continue };
        for (column, cell) in cell_items(row, &loaded.columns).into_iter().enumerate() {
            if item.cells.row_data(column).as_ref() != Some(&cell) {
                item.cells.set_row_data(column, cell);
            }
        }
    }
    show_weight_total(window, &loaded.columns);
    show_summary(window, &loaded);
    Ok(())
}

/// A stored width as the sheet takes it: 0 for the default.
pub fn ui_width(width: Option<u16>) -> i32 {
    width.map_or(0, i32::from)
}

/// Updates each header's title and tags in place, then recalculates the cells.
fn refresh_columns(window: &AppWindow, connection: &Connection) -> Result<()> {
    let Some(columns) = refresh_headers(window, connection)? else { return Ok(()) };
    show_round_sources(window, &columns);
    refresh_rows(window, connection, None)
}

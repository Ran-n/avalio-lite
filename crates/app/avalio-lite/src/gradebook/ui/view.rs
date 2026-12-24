/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.393948
+ Revised: 	2026/12/24 12:10:30.372344
*/

//! Draws the open class: the class list, the sheet's rows and what an action must redraw (`Refresh`). The
//! column headers are in `headers`, the weight total in `totals`; converting to the window's types is in
//! `items`.

mod headers;
mod totals;
mod year;

use std::collections::BTreeMap;

use rusqlite::Connection;
use slint::{ComponentHandle, Model, SharedString};

use super::avatars::{self, Size, class_avatar, class_avatars, class_initials, initials};
use super::items::{cell_items, column_items, evaluation_item, number, round_sources, row_item, short_class_name};
use super::{filter, panel, pupil_panel, saved};
use crate::ui::{AddablePupil, AppWindow, ClassItem, Gradebook, RowItem};
use crate::window::view::model;
use avalio_lite_config::SheetFilter;
use avalio_lite_error::{AppError, Result};
use avalio_lite_gradebook::compute::{
    DISPLAY_DECIMALS, GradeSummary, Standing, grade_summary, judges_standing, passes_by_rounding, round_to,
    rounds_final_grade, standing,
};
use avalio_lite_gradebook::model::{ClassSummary, Column, SheetRow};
use avalio_lite_gradebook::year::load_year;
use avalio_lite_gradebook::{classes, evaluations, pupils, sheet};
use headers::{refresh_headers, refresh_widths};
use totals::{show_summary, show_weight_total};

const NO_CLASS: i32 = -1;
const NO_EVALUATION: i32 = -1;

/// What stands for the Final tab among the evaluations' ids, which start at 1; `YearSheet.tab-id` in
/// the window.
pub const FINAL_TAB: i64 = 0;

/// The evaluation last open in each class (class id -> evaluation id), so a class opens where it was
/// left.
pub type OpenEvaluations = BTreeMap<i64, i64>;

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
    /// opens an evaluation of the open class, or its `FINAL_TAB`
    Evaluation(i64),
    /// a mark or a setting of the year changed: the Final tab, in place
    Year,
    /// an evaluation of the open class was renamed: the tabs
    EvaluationNames,
    /// the class list and the home page's figures, without touching the open sheet
    Classes,
    All {
        select: Option<i64>,
    },
}

pub fn apply(window: &AppWindow, connection: &Connection, refresh: Refresh, opened: &OpenEvaluations) -> Result<()> {
    match refresh {
        Refresh::Nothing => Ok(()),
        Refresh::ClassName => show_class_name(window, connection),
        Refresh::PupilName(pupil_id) => show_pupil_name(window, connection, pupil_id),
        Refresh::Row(row) => refresh_rows(window, connection, Some(row)),
        Refresh::Columns => refresh_columns(window, connection),
        Refresh::Widths => refresh_widths(window, connection),
        Refresh::Sheet => show_tab(window, connection, current_class_id(window), current_evaluation_id(window)),
        Refresh::Evaluation(evaluation_id) => {
            show_class_list(window, connection)?;
            show_tab(window, connection, current_class_id(window), evaluation_id)
        }
        Refresh::Year => {
            show_class_list(window, connection)?;
            year::refresh(window, connection)
        }
        Refresh::EvaluationNames => show_evaluations(window, connection, current_class_id(window)),
        Refresh::Classes => show_class_list(window, connection).map(|_| ()),
        Refresh::All { select } => show_all(window, connection, select, opened),
    }
}

/// Called when a database is opened: forgets the class selected in the previous one and opens
/// `remembered` (the class open when the app last showed this database), or the first when it is
/// gone or there is none.
pub fn show_new_database(
    window: &AppWindow,
    connection: &Connection,
    remembered: Option<i64>,
    opened: &OpenEvaluations,
) -> Result<()> {
    saved::forget_saved(window);
    avatars::forget_all();
    // the panels belong to a column or pupil of the previous database; the same row id there is another
    panel::close(window);
    pupil_panel::close(window);
    forget_open(window);
    show_all(window, connection, remembered, opened)
}

pub fn current_class_id(window: &AppWindow) -> i64 {
    i64::from(window.global::<Gradebook>().get_current_class_id())
}

/// The evaluation whose sheet is on screen.
pub fn current_evaluation_id(window: &AppWindow) -> i64 {
    i64::from(window.global::<Gradebook>().get_current_evaluation_id())
}

/// No class is open, nor an evaluation.
fn forget_open(window: &AppWindow) {
    let gradebook = window.global::<Gradebook>();
    gradebook.set_current_class_id(NO_CLASS);
    gradebook.set_current_evaluation_id(NO_EVALUATION);
}

pub fn ui_id(id: i64) -> i32 {
    i32::try_from(id).expect("row ids stay far below i32::MAX")
}

fn show_all(window: &AppWindow, connection: &Connection, select: Option<i64>, opened: &OpenEvaluations) -> Result<()> {
    let class_list = show_class_list(window, connection)?;
    let wanted = select.unwrap_or_else(|| current_class_id(window));
    let current =
        class_list.iter().find(|class| class.id == wanted).or_else(|| class_list.first()).map(|class| class.id);
    match current {
        Some(class_id) => {
            // the tab on screen stays only while its class does: every class has a Final tab
            let on_screen = (current_class_id(window) == class_id).then(|| current_evaluation_id(window));
            let evaluation_id = evaluation_to_open(connection, class_id, on_screen, opened)?;
            show_tab(window, connection, class_id, evaluation_id)
        }
        None => {
            panel::close(window);
            pupil_panel::close(window);
            forget_open(window);
            Ok(())
        }
    }
}

/// The tab a class opens on: the one on screen when it is the class's, else the one last open in it,
/// else its newest evaluation, which is the one being marked. The Final tab needs two evaluations.
fn evaluation_to_open(
    connection: &Connection,
    class_id: i64,
    on_screen: Option<i64>,
    opened: &OpenEvaluations,
) -> Result<i64> {
    let ids: Vec<i64> =
        evaluations::list_evaluations(connection, class_id)?.iter().map(|evaluation| evaluation.id).collect();
    let has_tab = |id: &i64| ids.contains(id) || (*id == FINAL_TAB && ids.len() > 1);
    let remembered = [on_screen, opened.get(&class_id).copied()].into_iter().flatten();
    remembered.into_iter().find(has_tab).or(ids.last().copied()).ok_or(AppError::NotEditable)
}

/// Opens an evaluation's sheet, or the class's year for `FINAL_TAB`.
fn show_tab(window: &AppWindow, connection: &Connection, class_id: i64, tab: i64) -> Result<()> {
    if tab == FINAL_TAB { year::show(window, connection, class_id) } else { show_sheet(window, connection, tab) }
}

/// The tabs of the class's evaluations.
fn show_evaluations(window: &AppWindow, connection: &Connection, class_id: i64) -> Result<()> {
    let items = evaluations::list_evaluations(connection, class_id)?.iter().map(evaluation_item).collect();
    window.global::<Gradebook>().set_evaluations(model(items));
    Ok(())
}

fn show_class_list(window: &AppWindow, connection: &Connection) -> Result<Vec<ClassSummary>> {
    let class_list = classes::list_classes(connection)?;
    let items = class_list.iter().map(|class| class_item(connection, class)).collect::<Result<Vec<ClassItem>>>()?;
    window.global::<Gradebook>().set_classes(model(items));
    Ok(class_list)
}

/// One class as the sidebar and the home page show it, with its average and pass / fail counts.
fn class_item(connection: &Connection, class: &ClassSummary) -> Result<ClassItem> {
    let summary = latest_summary(connection, class.id)?;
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

/// The figures of the class's year so far once it has several evaluations, else (or while none of them
/// counts yet) those of its newest one that has final grades.
fn latest_summary(connection: &Connection, class_id: i64) -> Result<Option<GradeSummary>> {
    let listed = evaluations::list_evaluations(connection, class_id)?;
    if listed.len() > 1
        && let Some(summary) = load_year(connection, class_id)?.summary()
    {
        return Ok(Some(summary));
    }
    for evaluation in listed.iter().rev() {
        let loaded = sheet::load_sheet(connection, evaluation.id)?;
        let values: Vec<Vec<String>> = loaded.rows.into_iter().map(|row| row.values).collect();
        if let Some(summary) = grade_summary(&loaded.columns, &values) {
            return Ok(Some(summary));
        }
    }
    Ok(None)
}

fn show_sheet(window: &AppWindow, connection: &Connection, evaluation_id: i64) -> Result<()> {
    let class_id = evaluations::class_of(connection, evaluation_id)?;
    let loaded = sheet::load_sheet(connection, evaluation_id)?;
    show_class(window, connection, class_id, evaluation_id)?;
    let gradebook = window.global::<Gradebook>();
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
    show_round_sources(window, &loaded.columns);
    show_weight_total(window, &loaded.columns);
    show_summary(window, &loaded);
    panel::keep_in_sync(window, &loaded.columns);
    pupil_panel::keep_in_sync(window, connection)
}

/// What every tab of a class shows around its sheet: its name, picture and tabs, with `tab` open, and
/// the pupils who could join it.
fn show_class(window: &AppWindow, connection: &Connection, class_id: i64, tab: i64) -> Result<()> {
    let no_class: Vec<i64> = pupils::pupils_in_no_class(connection)?.into_iter().map(|pupil| pupil.id).collect();
    let addable: Vec<AddablePupil> = pupils::pupils_not_in_class(connection, class_id)?
        .into_iter()
        .map(|pupil| AddablePupil { no_class: no_class.contains(&pupil.id), name: pupil.listed_name().into() })
        .collect();
    let gradebook = window.global::<Gradebook>();
    if (current_class_id(window), current_evaluation_id(window)) != (class_id, tab) {
        // the panel shows a column of the sheet that is leaving
        panel::close(window);
        gradebook.set_current_class_id(ui_id(class_id));
        gradebook.set_current_evaluation_id(ui_id(tab));
    }
    show_evaluations(window, connection, class_id)?;
    let name = classes::class_name(connection, class_id)?;
    gradebook.set_class_initials(class_initials(&name).into());
    gradebook.set_class_name(name.into());
    gradebook.set_class_picture(class_avatar(connection, class_id, Size::Card)?);
    gradebook.set_addable_pupils(model(addable));
    Ok(())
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
    let name = classes::class_name(connection, current_class_id(window))?;
    show_renamed_class(window, connection, &name)?;
    window.global::<Gradebook>().set_class_initials(class_initials(&name).into());
    window.global::<Gradebook>().set_class_name(name.into());
    Ok(())
}

/// The open class under its new `name` in the class list, which is in the order of the names. A name
/// changes no figures, so every item keeps its own: this runs on each key typed in the name.
fn show_renamed_class(window: &AppWindow, connection: &Connection, name: &str) -> Result<()> {
    let gradebook = window.global::<Gradebook>();
    let renamed = gradebook.get_current_class_id();
    let shown = gradebook.get_classes();
    let order: Vec<i32> = classes::list_classes(connection)?.iter().map(|class| ui_id(class.id)).collect();
    let named = |item: ClassItem| {
        if item.id != renamed {
            return item;
        }
        ClassItem {
            name: name.into(),
            short_name: short_class_name(name).into(),
            initials: class_initials(name).into(),
            ..item
        }
    };
    let items: Vec<ClassItem> =
        order.iter().filter_map(|id| shown.iter().find(|item| item.id == *id)).map(named).collect();
    if items.len() != order.len() {
        // a class the list doesn't show yet
        return show_class_list(window, connection).map(|_| ());
    }
    if shown.iter().map(|item| item.id).eq(order) {
        for (index, item) in items.into_iter().enumerate().filter(|(_, item)| item.id == renamed) {
            shown.set_row_data(index, item);
        }
    } else {
        gradebook.set_classes(model(items));
    }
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
    let loaded = sheet::load_sheet(connection, current_evaluation_id(window))?;
    let gradebook = window.global::<Gradebook>();
    let rows = gradebook.get_rows();
    let all_shown = !gradebook.get_rows_filtered();
    let find = |pupil_id: i32| loaded.rows.iter().find(|row| row.pupil.id == i64::from(pupil_id));
    let stale = rows.iter().any(|item| find(item.pupil_id).is_none());
    if stale || (all_shown && rows.row_count() != loaded.rows.len()) {
        return show_sheet(window, connection, current_evaluation_id(window));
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

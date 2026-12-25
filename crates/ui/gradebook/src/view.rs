/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:53.393948
+ Revised: 	2026/12/25 03:50:01.912842
*/

//! Draws the open class: the sheet's rows and what an action must redraw (`Refresh`). The list of classes is
//! in `class_list`, the column headers in `headers`, the weight total in `totals`, the Final tab in `year`;
//! converting to the window's types is in `items`.

mod class_list;
mod headers;
mod totals;
mod year;

use avalio_lite_ui_workspace::avatars::{self, Size, class_avatar, class_avatars, class_initials, initials};
use avalio_lite_ui_workspace::sheet::{FINAL_TAB, current_class_id, current_evaluation_id, ui_id};
use std::collections::{BTreeMap, HashMap, HashSet};

use rusqlite::Connection;
use slint::{ComponentHandle, Model, ModelRc, SharedString};

use super::items::{cell_items, column_items, evaluation_item, round_sources, row_item};
use super::{filter, panel, pupil_panel, saved};
use avalio_lite_config::SheetFilter;
use avalio_lite_error::{AppError, Result};
use avalio_lite_gradebook::compute::{Standing, judges_standing, passes_by_rounding, rounds_final_grade, standing};
use avalio_lite_gradebook::model::{Column, SheetRow};
use avalio_lite_gradebook::{classes, evaluations, pupils, sheet};
use avalio_lite_ui_shared::ui::{AddablePupil, AppWindow, Gradebook, Keyboard, KeyboardArea, MenuEntry, RowItem};
use avalio_lite_ui_workspace::view::model;
use class_list::{show_class_list, show_class_name};
use headers::{refresh_headers, refresh_widths};
use totals::{show_summary, show_weight_total};

const NO_CLASS: i32 = -1;
const NO_EVALUATION: i32 = -1;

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
        Refresh::Year => year::refresh(window, connection),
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

/// No class is open, nor an evaluation.
fn forget_open(window: &AppWindow) {
    let gradebook = window.global::<Gradebook>();
    gradebook.set_current_class_id(NO_CLASS);
    gradebook.set_current_evaluation_id(NO_EVALUATION);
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
            keep_the_keyboard(window, KeyboardArea::Sheet);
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
    let items: Vec<_> = evaluations::list_evaluations(connection, class_id)?.iter().map(evaluation_item).collect();
    let gradebook = window.global::<Gradebook>();
    if !update_same(&gradebook.get_evaluations(), &items, |evaluation| evaluation.id) {
        gradebook.set_evaluations(model(items));
        keep_the_keyboard(window, KeyboardArea::Tabs);
    }
    Ok(())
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
    keep_the_keyboard(window, KeyboardArea::Sheet);
    show_round_sources(window, &loaded.columns);
    show_weight_total(window, &loaded.columns);
    show_summary(window, &loaded);
    panel::keep_in_sync(window, &loaded.columns);
    pupil_panel::keep_in_sync(window, connection)
}

/// What every tab of a class shows around its sheet: its name, picture and tabs, with `tab` open, and
/// the pupils who could join it.
fn show_class(window: &AppWindow, connection: &Connection, class_id: i64, tab: i64) -> Result<()> {
    let no_class: HashSet<i64> = pupils::pupils_in_no_class(connection)?.into_iter().map(|pupil| pupil.id).collect();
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

/// Drawing `area` anew takes away the cell being typed in or the button just pressed there, and the focus
/// with it. Without a focus the window gets no keys at all, so the window takes it back and the shortcuts
/// go on working.
fn keep_the_keyboard(window: &AppWindow, area: KeyboardArea) {
    let (gradebook, keyboard) = (window.global::<Gradebook>(), window.global::<Keyboard>());
    let typing = area == KeyboardArea::Sheet && !gradebook.get_focused_cell().is_empty();
    if typing || keyboard.get_area() == area {
        gradebook.set_focused_cell(SharedString::new());
        keyboard.set_area(KeyboardArea::Other);
        window.invoke_take_keyboard();
    }
}

/// Puts `wanted` in a model that shows the same things in the same order (by `id`), touching only what
/// differs, so the control with the keyboard stays. False when they aren't the same: the caller then
/// shows a new model.
fn update_same<T: Clone + PartialEq + 'static>(shown: &ModelRc<T>, wanted: &[T], id: fn(&T) -> i32) -> bool {
    if !shown.iter().map(|item| id(&item)).eq(wanted.iter().map(id)) {
        return false;
    }
    update(shown, wanted.iter().cloned());
    true
}

/// Puts `wanted` in a model of the same length, touching only what differs.
fn update<T: PartialEq>(shown: &impl Model<Data = T>, wanted: impl Iterator<Item = T>) {
    for (index, item) in wanted.enumerate() {
        if shown.row_data(index).as_ref() != Some(&item) {
            shown.set_row_data(index, item);
        }
    }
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
    let option =
        |(id, column): (i32, &Column)| MenuEntry { id, title: column.title.as_str().into(), ..MenuEntry::default() };
    let options: Vec<MenuEntry> = (0..).zip(round_sources(columns)).map(option).collect();
    window.global::<Gradebook>().set_round_sources(model(options));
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
    let by_pupil: HashMap<i32, &SheetRow> = loaded.rows.iter().map(|row| (ui_id(row.pupil.id), row)).collect();
    let stale = rows.iter().any(|item| !by_pupil.contains_key(&item.pupil_id));
    if stale || (all_shown && rows.row_count() != loaded.rows.len()) {
        return show_sheet(window, connection, current_evaluation_id(window));
    }
    for index in (0..rows.row_count()).filter(|index| only.is_none_or(|row| row == *index)) {
        let Some(item) = rows.row_data(index) else { continue };
        let Some(row) = by_pupil.get(&item.pupil_id) else { continue };
        update(&item.cells, cell_items(row, &loaded.columns).into_iter());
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

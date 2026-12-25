/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:04:47.089674
+ Revised: 	2026/12/25 03:50:02.131129
*/

//! Draws the Final tab: every evaluation's final grade side by side with the resits and the year exam,
//! and the year's grade they make. The pupils' names and pictures go in the sheet's own rows, so
//! renaming one and their panel work as on any tab. The figures are worked out in `gradebook::year`.

use std::collections::HashMap;

use avalio_lite_config::SheetFilter;
use avalio_lite_error::Result;
use avalio_lite_ui_workspace::avatars::{Size, class_avatars};
use avalio_lite_ui_workspace::sheet::{FINAL_TAB, current_class_id, number, to_ui_tone, ui_id, weight_total_text};
use rusqlite::Connection;
use slint::{ComponentHandle, Model};

use super::super::items::row_item;
use super::super::{filter, pupil_panel};
use super::class_list::refresh_open_class;
use super::totals::show_figures;
use super::{keep_the_keyboard, show_class, update};
use avalio_lite_gradebook::columns::DEFAULT_ROUND_UP_FROM;
use avalio_lite_gradebook::compute::{DISPLAY_DECIMALS, Standing, Tone, WeightProblem, passes, round_to};
use avalio_lite_gradebook::model::SheetRow;
use avalio_lite_gradebook::year::{
    AFTER_FAIL, AFTER_PASS, ClassYear, YearEvaluation, YearRow, YearSettings, load_year, typed_share,
};
use avalio_lite_ui_shared::ui::{
    AppWindow, Gradebook, KeyboardArea, YearCell, YearColumn, YearRow as YearItem, YearSettingsItem, YearSheet,
    YearWeights,
};
use avalio_lite_ui_texts as i18n;
use avalio_lite_ui_workspace::view::model;

/// Opens the class's year, or draws it anew.
pub fn show(window: &AppWindow, connection: &Connection, class_id: i64) -> Result<()> {
    let year = load_year(connection, class_id)?;
    show_class(window, connection, class_id, FINAL_TAB)?;
    let gradebook = window.global::<Gradebook>();
    let filter = applied_filter(&year, filter::current(window));
    gradebook.set_rows_filtered(filter != SheetFilter::All);
    gradebook.set_pupil_count(i32::try_from(year.rows.len()).unwrap_or(i32::MAX));
    let shown: Vec<&YearRow> = year.rows.iter().filter(|row| keeps(filter, &year, row)).collect();
    // the marks first: the names' rows look theirs up by place
    window.global::<YearSheet>().set_rows(model(shown.iter().map(|row| year_item(&year, row)).collect()));
    let mut avatars = class_avatars(connection, class_id, Size::Row)?;
    let named = shown.iter().map(|row| {
        let avatar = avatars.remove(&row.pupil.id).unwrap_or_default();
        row_item(&SheetRow { pupil: row.pupil.clone(), values: Vec::new() }, &[], avatar)
    });
    gradebook.set_rows(model(named.collect()));
    gradebook.set_columns(model(Vec::new()));
    gradebook.set_header_blocks(model(Vec::new()));
    keep_the_keyboard(window, KeyboardArea::Sheet);
    show_settings(window, &year);
    pupil_panel::keep_in_sync(window, connection)
}

/// Works the year out again in place, so the cell or setting being typed in stays. A filtered row
/// whose standing changes stays too, until the tab is drawn again.
pub fn refresh(window: &AppWindow, connection: &Connection) -> Result<()> {
    let class_id = current_class_id(window);
    let year = load_year(connection, class_id)?;
    let named = window.global::<Gradebook>().get_rows();
    let rows = window.global::<YearSheet>().get_rows();
    let by_pupil: HashMap<i32, &YearRow> = year.rows.iter().map(|row| (ui_id(row.pupil.id), row)).collect();
    for (index, shown) in named.iter().enumerate() {
        let Some(row) = by_pupil.get(&shown.pupil_id) else {
            return show(window, connection, class_id);
        };
        let (Some(before), wanted) = (rows.row_data(index), year_item(&year, row)) else { continue };
        update(&before.cells, wanted.cells.iter());
        // the cells' own model stays, so only the rest of the row is compared and replaced
        let wanted = YearItem { cells: before.cells.clone(), ..wanted };
        if wanted != before {
            rows.set_row_data(index, wanted);
        }
    }
    show_settings(window, &year);
    refresh_open_class(window, connection, year.summary())
}

/// The filter as this year can apply it: `All` while no evaluation has a final grade to go by.
fn applied_filter(year: &ClassYear, filter: SheetFilter) -> SheetFilter {
    let is_judged = year.evaluations.iter().any(|evaluation| evaluation.max_score.is_some());
    if is_judged { filter } else { SheetFilter::All }
}

fn keeps(filter: SheetFilter, year: &ClassYear, row: &YearRow) -> bool {
    match filter {
        SheetFilter::All => true,
        SheetFilter::Passing => row.year.standing == Some(Standing::Passing),
        SheetFilter::Failing => row.year.standing == Some(Standing::Failing),
        SheetFilter::ByRounding => row.passes_by_rounding(year.settings.rules.max_score),
    }
}

/// The headers, the panel's settings and the figures under the class name.
fn show_settings(window: &AppWindow, year: &ClassYear) {
    let sheet = window.global::<YearSheet>();
    let (columns, wanted) = (sheet.get_columns(), year.evaluations.iter().map(year_column));
    if columns.row_count() == year.evaluations.len() {
        update(&columns, wanted);
    } else {
        sheet.set_columns(model(wanted.collect()));
    }
    sheet.set_settings(settings_item(&year.settings));
    let (weights, total) = match year.weight_problem {
        None => (YearWeights::Good, 0.0),
        Some(WeightProblem::NotTheHundred(total)) => (YearWeights::NotTheHundred, total),
        Some(WeightProblem::NothingLeft(total)) => (YearWeights::NothingLeft, total),
    };
    sheet.set_weights(weights);
    sheet.set_weight_total(weight_total_text(total).into());
    show_figures(window, year.summary());
    let gradebook = window.global::<Gradebook>();
    gradebook.set_rounds_final_grade(true);
    // the year has a warning of its own (`YearSheet.weights`)
    gradebook.set_weights_complete(true);
}

fn year_column(evaluation: &YearEvaluation) -> YearColumn {
    YearColumn {
        evaluation_id: ui_id(evaluation.evaluation.id),
        title: i18n::evaluation_name(i18n::current(), &evaluation.evaluation).into(),
        max_score: evaluation.max_score.map(number).unwrap_or_default().into(),
        typed_weight: evaluation.typed_weight.map(number).unwrap_or_default().into(),
        // one decimal says enough of a third, and fits its header
        weight: number(round_to(evaluation.weight, 1)).into(),
        must_pass: evaluation.must_pass,
    }
}

fn settings_item(settings: &YearSettings) -> YearSettingsItem {
    let rules = &settings.rules;
    YearSettingsItem {
        max_score: number(rules.max_score).into(),
        decimals: rules.decimals.to_string().into(),
        round_up_from: number(f64::from(rules.up_from) / 100.0).into(),
        rounds_half_up: rules.up_from == DEFAULT_ROUND_UP_FROM,
        after_fail: place(&AFTER_FAIL, rules.after_fail),
        after_pass: place(&AFTER_PASS, rules.after_pass),
        resits_shown: settings.resits_shown,
    }
}

/// Where a rule is in the panel's list, which follows the order of `rules`.
fn place<T: Copy + PartialEq>(rules: &[(T, &str)], rule: T) -> i32 {
    rules.iter().position(|(listed, _)| *listed == rule).and_then(|index| i32::try_from(index).ok()).unwrap_or(0)
}

fn year_item(year: &ClassYear, row: &YearRow) -> YearItem {
    let cells = year.evaluations.iter().enumerate().map(|(index, evaluation)| {
        let resit = row.resits[index].as_str();
        let max_score = evaluation.max_score.unwrap_or_default();
        YearCell {
            grade: grade_text(row.grades[index]).into(),
            tone: to_ui_tone(standing_tone(row.standings[index])),
            provisional: evaluation.provisional,
            resit: resit.into(),
            resit_invalid: is_invalid(resit, max_score),
        }
    });
    let max_score = year.settings.rules.max_score;
    let decimals = usize::from(year.settings.rules.decimals);
    let rounded = row.year.rounded.map(|rounded| format!("{rounded:.decimals$}")).unwrap_or_default();
    YearItem {
        cells: model(cells.collect()),
        exam: row.exam.as_str().into(),
        exam_invalid: is_invalid(&row.exam, max_score),
        grade: grade_text(row.year.grade).into(),
        grade_tone: to_ui_tone(grade_tone(row, max_score)),
        rounded: i18n::localize_number(i18n::current(), &rounded).into(),
        standing: to_ui_tone(standing_tone(row.year.standing)),
        fails_anyway: row.fails_despite_grade(max_score),
        provisional: row.year.provisional,
    }
}

fn grade_text(grade: Option<f64>) -> String {
    grade.map(|grade| number(round_to(grade, DISPLAY_DECIMALS))).unwrap_or_default()
}

/// Red for a pupil who fails the year for any reason, and for a grade only its rounding turns into a
/// pass, as on an evaluation's sheet.
fn grade_tone(row: &YearRow, max_score: f64) -> Tone {
    match row.year.standing {
        Some(Standing::Passing)
            if row.year.grade.is_some_and(|grade| passes(round_to(grade, DISPLAY_DECIMALS), max_score)) =>
        {
            Tone::Pass
        }
        Some(_) => Tone::Fail,
        None => Tone::Neutral,
    }
}

fn standing_tone(standing: Option<Standing>) -> Tone {
    match standing {
        Some(Standing::Passing) => Tone::Pass,
        Some(Standing::Failing) => Tone::Fail,
        None => Tone::Neutral,
    }
}

/// Typed, but not a mark out of `max_score`, so it counts nowhere.
fn is_invalid(text: &str, max_score: f64) -> bool {
    !text.trim().is_empty() && typed_share(text, max_score).is_none()
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 01:29:26.380283
+ Revised: 	2026/12/25 03:50:02.028564
*/

//! The totals the sheet shows under the class name: the class average with its pass and fail
//! counts, and the weight totals. They change with the grading display, not with the rows, so they
//! are kept apart from the rest of the sheet's redraw.

use avalio_lite_ui_workspace::sheet::{number, weight_total_text};
use slint::ComponentHandle;

use avalio_lite_gradebook::compute::{
    DISPLAY_DECIMALS, GradeSummary, bonus_weight_total, grade_summary, grades_are_provisional, round_to,
    rounds_final_grade, weight_total,
};
use avalio_lite_gradebook::model::{Column, Sheet};
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook};

/// The class average and pass / fail counts under the class name, by an evaluation's final grade.
pub fn show_summary(window: &AppWindow, loaded: &Sheet) {
    let values: Vec<Vec<String>> = loaded.rows.iter().map(|row| row.values.clone()).collect();
    show_figures(window, grade_summary(&loaded.columns, &values));
    window.global::<Gradebook>().set_rounds_final_grade(rounds_final_grade(&loaded.columns));
}

/// The same line with `summary`, wherever it was worked out from.
pub fn show_figures(window: &AppWindow, summary: Option<GradeSummary>) {
    let gradebook = window.global::<Gradebook>();
    gradebook.set_has_summary(summary.is_some());
    if let Some(summary) = summary {
        gradebook.set_class_average(number(round_to(summary.average, DISPLAY_DECIMALS)).into());
        gradebook.set_passing(i32::try_from(summary.passing).unwrap_or(i32::MAX));
        gradebook.set_failing(i32::try_from(summary.failing).unwrap_or(i32::MAX));
        gradebook.set_by_rounding(i32::try_from(summary.by_rounding).unwrap_or(i32::MAX));
    }
}

/// The weight totals of the columns, and whether the weights are complete enough to grade by.
pub fn show_weight_total(window: &AppWindow, columns: &[Column]) {
    let gradebook = window.global::<Gradebook>();
    gradebook.set_weight_total(weight_total_text(weight_total(columns)).into());
    gradebook.set_bonus_total(number(bonus_weight_total(columns)).into());
    gradebook.set_weights_complete(!grades_are_provisional(columns));
}

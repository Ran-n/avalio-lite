/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:04:47.173068
+ Revised: 	2026/12/24 23:02:31.782874
*/

//! What is typed on the Final tab: the resits and year exams, and in its panel how the year is graded.
//! The tab is drawn in `view::year`; storing and grading are in `gradebook::year`.

use avalio_lite_ui_workspace::sheet::current_class_id;
use rusqlite::Connection;
use slint::{ComponentHandle, Model, SharedString};

use super::view::Refresh;
use super::{SharedState, panel, pupil_panel, run, saved};
use avalio_lite_error::{AppError, Result};
use avalio_lite_gradebook::year::{self, AFTER_FAIL, AFTER_PASS};
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook, YearSheet};
use avalio_lite_ui_workspace::{view as window_view, with_window, with_window1, with_window2, with_window3};

pub fn wire(window: &AppWindow, state: &SharedState) {
    wire_panel(window);
    wire_evaluations(window, state);
    wire_typed_settings(window, state);
    wire_rules(window, state);
    wire_marks(window, state);
}

fn wire_panel(window: &AppWindow) {
    let sheet = window.global::<YearSheet>();
    sheet.on_open_panel(with_window(window, |window| {
        pupil_panel::close(window);
        window.global::<YearSheet>().set_panel_open(true);
    }));
    sheet.on_close_panel(with_window(window, |window| {
        // a value refused in one of its fields goes with the panel, and so do its error and "Not saved"
        window_view::clear_error(window);
        saved::clear_not_saved(window);
        panel::close(window);
    }));
}

/// Saves something of the open class's year and draws what it changes.
fn save(window: &AppWindow, state: &SharedState, what: &str, change: impl FnOnce(&Connection, i64) -> Result<()>) {
    let class_id = current_class_id(window);
    run(window, state, what, |connection| {
        change(connection, class_id)?;
        Ok(Refresh::Year)
    });
}

fn wire_evaluations(window: &AppWindow, state: &SharedState) {
    let sheet = window.global::<YearSheet>();
    let shared = state.clone();
    sheet.on_set_weight(with_window2(window, move |window, evaluation_id, text: SharedString| {
        save(window, &shared, "set evaluation weight", |connection, _| {
            year::set_evaluation_weight(connection, i64::from(evaluation_id), &text)
        });
    }));
    let shared = state.clone();
    sheet.on_set_must_pass(with_window2(window, move |window, evaluation_id, must_pass| {
        save(window, &shared, "set must be passed", |connection, _| {
            year::set_must_pass(connection, i64::from(evaluation_id), must_pass)
        });
    }));
}

fn wire_typed_settings(window: &AppWindow, state: &SharedState) {
    let typed = |what: &'static str, set: fn(&Connection, i64, &str) -> Result<()>| {
        let shared = state.clone();
        with_window1(window, move |window, text: SharedString| {
            save(window, &shared, what, |connection, class_id| set(connection, class_id, &text));
        })
    };
    let sheet = window.global::<YearSheet>();
    sheet.on_set_max_score(typed("set year maximum", year::set_year_max_score));
    sheet.on_set_decimals(typed("set year decimals", year::set_year_decimals));
    sheet.on_set_round_up_from(typed("set year rounding", year::set_year_round_up_from));
}

fn wire_rules(window: &AppWindow, state: &SharedState) {
    let sheet = window.global::<YearSheet>();
    let shared = state.clone();
    sheet.on_set_after_fail(with_window1(window, move |window, index| {
        save(window, &shared, "set rule after a fail", |connection, class_id| {
            year::set_after_fail(connection, class_id, rule_at(&AFTER_FAIL, index)?)
        });
    }));
    let shared = state.clone();
    sheet.on_set_after_pass(with_window1(window, move |window, index| {
        save(window, &shared, "set rule after a pass", |connection, class_id| {
            year::set_after_pass(connection, class_id, rule_at(&AFTER_PASS, index)?)
        });
    }));
    let shared = state.clone();
    sheet.on_set_resits_shown(with_window1(window, move |window, shown| {
        save(window, &shared, "show resits", |connection, class_id| {
            year::set_resits_shown(connection, class_id, shown)
        });
    }));
}

fn rule_at<T: Copy>(rules: &[(T, &str)], index: i32) -> Result<T> {
    usize::try_from(index).ok().and_then(|index| rules.get(index)).map(|(rule, _)| *rule).ok_or(AppError::NotEditable)
}

fn wire_marks(window: &AppWindow, state: &SharedState) {
    let sheet = window.global::<YearSheet>();
    let shared = state.clone();
    sheet.on_resit_edited(with_window3(window, move |window, row, column, text: SharedString| {
        let pupil = pupil_at(window, row);
        let columns = window.global::<YearSheet>().get_columns();
        let evaluation = usize::try_from(column).ok().and_then(|column| columns.row_data(column));
        save(window, &shared, "save resit", |connection, _| {
            let evaluation = evaluation.ok_or(AppError::NotEditable)?;
            year::set_resit(connection, i64::from(evaluation.evaluation_id), pupil?, &text)
        });
    }));
    let shared = state.clone();
    sheet.on_exam_edited(with_window2(window, move |window, row, text: SharedString| {
        let pupil = pupil_at(window, row);
        save(window, &shared, "save year exam", |connection, class_id| {
            year::set_year_exam(connection, class_id, pupil?, &text)
        });
    }));
}

/// The pupil of a row, `NotEditable` for one the tab doesn't have.
fn pupil_at(window: &AppWindow, row: i32) -> Result<i64> {
    let rows = window.global::<Gradebook>().get_rows();
    let pupil = usize::try_from(row).ok().and_then(|row| rows.row_data(row));
    pupil.map(|pupil| i64::from(pupil.pupil_id)).ok_or(AppError::NotEditable)
}

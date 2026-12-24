/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.147311
+ Revised: 	2026/12/24 23:02:30.262332
*/

//! The tabs over the sheet: opening, adding, naming and deleting an evaluation of the open class, the
//! last after asking. The rules are in `gradebook::evaluations`.

use avalio_lite_ui_workspace::sheet::current_class_id;
use slint::{ComponentHandle, Model, SharedString};

use super::view::Refresh;
use super::{SharedState, confirmed, run};
use avalio_lite_error::AppError;
use avalio_lite_gradebook::evaluations;
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook};
use avalio_lite_ui_texts::{self as i18n, Message, SheetMessage};
use avalio_lite_ui_workspace::{SharedDialogs, with_window, with_window1, with_window2};

/// Wires the evaluation callbacks of the sheet.
pub fn wire(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    wire_select_evaluation(window, state);
    wire_add_evaluation(window, state);
    wire_rename_evaluation(window, state);
    wire_delete_evaluation(window, state, dialogs);
}

/// Opens the evaluation whose tab was clicked.
fn wire_select_evaluation(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_select_evaluation(with_window1(window, move |window, evaluation_id| {
        run(window, &shared, "open evaluation", |_| Ok(Refresh::Evaluation(i64::from(evaluation_id))));
    }));
}

/// Adds an evaluation with the last one's columns and opens it, ready to be marked.
fn wire_add_evaluation(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_add_evaluation(with_window(window, move |window| {
        let class_id = current_class_id(window);
        run(window, &shared, "add evaluation", |connection| {
            Ok(Refresh::Evaluation(evaluations::add_evaluation(connection, class_id)?))
        });
    }));
}

/// Names an evaluation as typed.
fn wire_rename_evaluation(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_rename_evaluation(with_window2(
        window,
        move |window, evaluation_id, name: SharedString| {
            run(window, &shared, "rename evaluation", |connection| {
                evaluations::rename_evaluation(connection, i64::from(evaluation_id), &name)?;
                Ok(Refresh::EvaluationNames)
            });
        },
    ));
}

/// Deletes an evaluation, once confirmed; the class opens on another.
fn wire_delete_evaluation(window: &AppWindow, state: &SharedState, dialogs: &SharedDialogs) {
    let (shared, dialogs) = (state.clone(), dialogs.clone());
    window.global::<Gradebook>().on_delete_evaluation(with_window1(window, move |window, evaluation_id| {
        let shown = window.global::<Gradebook>().get_evaluations().iter().find(|shown| shown.id == evaluation_id);
        // an evaluation the tabs no longer show: said, rather than asking about a nameless one
        let Some(shown) = shown else {
            run(window, &shared, "delete evaluation", |_| Err(AppError::NotEditable));
            return;
        };
        let question = SheetMessage::ConfirmDeleteEvaluation { evaluation: &shown.name };
        if !confirmed(window, &dialogs, &i18n::text(i18n::current(), &Message::Sheet(question))) {
            return;
        }
        run(window, &shared, "delete evaluation", |connection| {
            evaluations::delete_evaluation(connection, i64::from(evaluation_id))?;
            Ok(Refresh::All { select: None })
        });
    }));
}

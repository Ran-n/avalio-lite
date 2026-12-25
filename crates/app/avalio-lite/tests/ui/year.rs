/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:08:39.938192
+ Revised: 	2026/12/25 16:05:21.157467
*/

//! The Final tab: the evaluations side by side with the year's grade, how it is graded, resits and the
//! year exam, and what the rest of the window does while it is open.

use avalio_lite_ui_shared::ui::{PupilView, RowFilter, Tone, YearRow, YearSheet, YearWeights};
use slint::{ComponentHandle, Model};

use crate::common::Ui;
use crate::driver::{click, count, elements, find, gradebook, key, shows, shows_text, type_into};
use crate::fixtures::{seeded, with_second_class};
use crate::screens::export_through_the_menu;
use slint::platform::Key;

fn sheet(ui: &Ui) -> YearSheet<'_> {
    ui.session.window.global::<YearSheet>()
}

fn row(ui: &Ui, index: usize) -> YearRow {
    sheet(ui).get_rows().row_data(index).unwrap()
}

/// What each evaluation counts, as its header says.
fn weights(ui: &Ui) -> Vec<String> {
    sheet(ui).get_columns().iter().map(|column| column.weight.to_string()).collect()
}

/// Ana with 4 and 5.2 and Bea with 9 and 8 in two evaluations of one test, on the Final tab.
fn two_evaluations() -> Ui {
    let ui = seeded();
    let mark = |marks: [&str; 2]| {
        for (row, mark) in (0..).zip(marks) {
            gradebook(&ui).invoke_cell_edited(row, 2, mark.into());
        }
    };
    mark(["4", "9"]);
    click(&ui, "+ Evaluation");
    mark(["5.2", "8"]);
    click(&ui, "Final");
    ui
}

#[test]
fn the_final_tab_comes_with_the_second_evaluation() {
    let ui = seeded();
    assert!(!shows(&ui, "Final"));
    click(&ui, "+ Evaluation");
    assert!(shows(&ui, "Final"));
}

#[test]
fn the_year_shows_exact_grades_their_mean_and_its_rounding() {
    let ui = two_evaluations();
    let ana = row(&ui, 0);
    assert_eq!(ana.cells.iter().map(|cell| cell.grade.to_string()).collect::<Vec<_>>(), ["4", "5.2"]);
    assert_eq!((ana.grade.as_str(), ana.rounded.as_str()), ("4.6", "5"));
    assert_eq!((ana.grade_tone, ana.standing), (Tone::Fail, Tone::Pass), "it passes thanks to the rounding");
    assert!(!ana.provisional);
    let summary = gradebook(&ui);
    assert_eq!((summary.get_passing(), summary.get_failing(), summary.get_by_rounding()), (2, 0, 1));
    assert_eq!(summary.get_class_average(), "6.55");
    assert_eq!(summary.get_classes().row_data(0).unwrap().average, "6.55", "and so says the home page");
    for hidden in ["+ Add pupil", "+ Add column"] {
        assert!(!shows(&ui, hidden), "{hidden} works on one evaluation");
    }
    click(&ui, "More actions");
    assert!(shows(&ui, "Export to Excel…") && !shows(&ui, "Import from Excel…"));
}

#[test]
fn weights_are_typed_in_the_panel_and_the_rest_is_shared() {
    let ui = two_evaluations();
    assert_eq!(weights(&ui), ["50", "50"]);
    click(&ui, "Final");
    type_into(&ui, "1st evaluation, Weight", "25");
    assert_eq!(weights(&ui), ["25", "75"], "also after the 2 on the way to 25");
    assert_eq!(row(&ui, 0).grade, "4.9");
    type_into(&ui, "2nd evaluation, Weight", "50");
    assert_eq!(sheet(&ui).get_weights(), YearWeights::NotTheHundred);
    assert!(row(&ui, 0).provisional);
    assert!(shows_text(&ui, "Evaluation weights add up to 75%, not 100%"));
    key(&ui, Key::Escape);
    assert!(!shows(&ui, "1st evaluation, Weight"), "Escape closes the panel");
}

#[test]
fn an_evaluation_that_must_be_passed_fails_the_year() {
    let ui = two_evaluations();
    click(&ui, "Final");
    click(&ui, "1st evaluation, Must be passed");
    let ana = row(&ui, 0);
    assert_eq!((ana.rounded.as_str(), ana.standing, ana.grade_tone), ("5", Tone::Fail, Tone::Fail));
    assert_eq!((gradebook(&ui).get_passing(), gradebook(&ui).get_failing()), (1, 1));
    key(&ui, Key::Escape);
    // a 5 that fails is said in words, not only in red
    assert!(shows_text(&ui, "Ana, Rounded: 5 (fails)"));
    assert!(shows_text(&ui, "Bea, Rounded: 9"));
    gradebook(&ui).invoke_filter_rows(RowFilter::Failing);
    assert_eq!((gradebook(&ui).get_rows().row_count(), sheet(&ui).get_rows().row_count()), (1, 1));
    assert_eq!(gradebook(&ui).get_rows().row_data(0).unwrap().first_name, "Ana");
    // the filtered row is Bea's place no more: what is typed there is still Ana's
    gradebook(&ui).invoke_filter_rows(RowFilter::Passing);
    sheet(&ui).invoke_exam_edited(0, "7".into());
    let bea = "SELECT COUNT(*) FROM year_exams e JOIN pupils p ON p.id = e.pupil_id WHERE p.first_name = 'Bea'";
    assert_eq!(count(&ui, bea), 1);
}

#[test]
fn a_resit_and_the_year_exam_are_typed_in_place() {
    let ui = two_evaluations();
    click(&ui, "Final");
    click(&ui, "Resits and year exam");
    key(&ui, Key::Escape);
    type_into(&ui, "Ana, 1st evaluation, Resit", "3");
    assert_eq!(row(&ui, 0).grade, "4.1", "after a fail the new mark counts, also a lower one");
    assert_eq!(row(&ui, 0).cells.row_data(0).unwrap().grade, "4", "the evaluation keeps its own grade");
    type_into(&ui, "Ana, Year exam", "6");
    assert_eq!((row(&ui, 0).grade.as_str(), row(&ui, 0).standing), ("6", Tone::Pass));
    type_into(&ui, "Bea, Year exam", "7");
    assert_eq!(row(&ui, 1).grade, "8.5", "after a pass the higher one counts");
    type_into(&ui, "Bea, Year exam", "11");
    assert!(row(&ui, 1).exam_invalid);
    sheet(&ui).invoke_set_after_fail(1);
    assert_eq!(row(&ui, 0).cells.row_data(0).unwrap().resit, "3");
    assert_eq!(row(&ui, 0).grade, "6");
}

#[test]
fn the_rule_after_a_pass_is_chosen_and_weights_that_leave_nothing_are_said() {
    let ui = two_evaluations();
    sheet(&ui).invoke_set_after_pass(1);
    assert_eq!(sheet(&ui).get_settings().after_pass, 1);
    let first = sheet(&ui).get_columns().row_data(0).unwrap();
    sheet(&ui).invoke_set_weight(first.evaluation_id, "100".into());
    assert_eq!(sheet(&ui).get_weights(), YearWeights::NothingLeft);
}

#[test]
fn a_refused_setting_is_said_and_changes_nothing() {
    let ui = two_evaluations();
    click(&ui, "Final");
    type_into(&ui, "Decimals", "9");
    assert!(!ui.session.window.get_error_message().is_empty());
    assert_eq!(row(&ui, 0).rounded, "5");
    click(&ui, "Close");
    assert!(ui.session.window.get_error_message().is_empty(), "it goes with the panel");
}

#[test]
fn renaming_and_removing_a_pupil_work_on_the_final_tab() {
    let ui = two_evaluations();
    let ana = gradebook(&ui).get_rows().row_data(0).unwrap().pupil_id;
    gradebook(&ui).invoke_set_surname(ana, "Pérez".into());
    assert_eq!(gradebook(&ui).get_rows().row_data(0).unwrap().full_name, "Ana Pérez");
    gradebook(&ui).invoke_open_pupil_panel(ana);
    assert_eq!(gradebook(&ui).get_panel_pupil().row_count(), 1);
    click(&ui, "Final");
    assert_eq!(gradebook(&ui).get_panel_pupil().row_count(), 0, "one panel at a time");
    ui.dialogs.answer_next(true);
    gradebook(&ui).invoke_remove_pupil(ana);
    assert_eq!(gradebook(&ui).get_current_evaluation_id(), 0, "still on the Final tab");
    assert_eq!((gradebook(&ui).get_rows().row_count(), row(&ui, 0).grade.as_str()), (1, "8.5"));
}

#[test]
fn the_final_tab_is_remembered_for_its_class_only() {
    let ui = with_second_class();
    click(&ui, "+ Evaluation");
    click(&ui, "Final");
    gradebook(&ui).invoke_select_adjacent_class(1);
    assert_eq!(gradebook(&ui).get_class_name(), "2B");
    assert_ne!(gradebook(&ui).get_current_evaluation_id(), 0, "2B opens on its own evaluation");
    gradebook(&ui).invoke_select_adjacent_class(1);
    assert_eq!(gradebook(&ui).get_current_evaluation_id(), 0);
    let ui = ui.restart();
    assert_eq!((gradebook(&ui).get_class_name().as_str(), gradebook(&ui).get_current_evaluation_id()), ("1A", 0));
}

#[test]
fn deleting_down_to_one_evaluation_leaves_no_final_tab() {
    let ui = two_evaluations();
    // the tab, which the sheet also has a header named like
    gradebook(&ui).invoke_select_evaluation(2);
    ui.dialogs.answer_next(true);
    click(&ui, "2nd evaluation");
    click(&ui, "Delete evaluation");
    assert!(!shows(&ui, "Final"));
    assert_eq!(elements(&ui, "1st evaluation").len(), 1);
    find(&ui, "+ Add column");
}

#[test]
fn excel_and_the_pupil_view_show_the_year() {
    let ui = two_evaluations();
    let path = ui.fixture.path("year.xlsx");
    export_through_the_menu(&ui, Some(&path));
    assert!(path.is_file() && ui.session.window.get_error_message().is_empty());
    assert_eq!(ui.dialogs.save_requests.borrow()[0].2, "1A - Final grade.xlsx");

    click(&ui, "More actions");
    click(&ui, "Show a pupil their grades…");
    let view = ui.session.window.global::<PupilView>();
    let bea = view.get_pupils().row_data(1).unwrap();
    view.invoke_show_pupil(bea.id);
    let grades: Vec<(String, String)> =
        view.get_grades().iter().map(|grade| (grade.title.to_string(), grade.text.to_string())).collect();
    let expected = [("1st evaluation", "9"), ("2nd evaluation", "8"), ("Final grade", "8.5"), ("Rounded", "9")];
    assert_eq!(grades, expected.map(|(title, text)| (title.to_owned(), text.to_owned())));
}

/// Typing on the Final tab worked every class's year out again on each key.
#[test]
fn regression_a_mark_of_the_year_leaves_the_other_classes_figures_alone() {
    let ui = with_second_class();
    click(&ui, "+ Evaluation");
    click(&ui, "Final");
    let classes = gradebook(&ui).get_classes();
    let other = classes.iter().position(|class| class.name == "2B").unwrap();
    // a figure 2B can't have: it stays only while nothing works 2B's out again
    let marked = avalio_lite_ui_shared::ui::ClassItem { passing: 99, ..classes.row_data(other).unwrap() };
    classes.set_row_data(other, marked);
    sheet(&ui).invoke_exam_edited(0, "7".into());
    let shown = gradebook(&ui).get_classes();
    let figures = |index| shown.row_data(index).map(|class| (class.passing, class.average.to_string())).unwrap();
    assert_eq!(figures(other).0, 99);
    assert_eq!(figures(1 - other), (1, "7".to_owned()), "the open class's follow the exam");
}

/// An evaluation whose tests' weights don't make 100 % says provisional on its own sheet, but the Final
/// tab and the pupil's page showed its grade as settled.
#[test]
fn regression_a_grade_from_incomplete_weights_is_provisional_on_the_year_too() {
    let ui = two_evaluations();
    let first = sheet(&ui).get_columns().row_data(0).unwrap().evaluation_id;
    gradebook(&ui).invoke_select_evaluation(first);
    let exam = gradebook(&ui).get_columns().row_data(2).unwrap().id;
    gradebook(&ui).invoke_set_weight(exam, "80".into());
    gradebook(&ui).invoke_select_evaluation(0);
    let provisional: Vec<bool> = row(&ui, 0).cells.iter().map(|cell| cell.provisional).collect();
    assert_eq!(provisional, [true, false]);
    let view = ui.session.window.global::<PupilView>();
    view.invoke_open();
    view.invoke_show_pupil(view.get_pupils().row_data(0).unwrap().id);
    let provisional: Vec<bool> = view.get_grades().iter().map(|grade| grade.provisional).collect();
    assert_eq!(provisional[..2], [true, false]);
}

/// The pupil's own page says it in words too.
#[test]
fn a_pupil_held_back_by_an_evaluation_is_told_so() {
    let ui = two_evaluations();
    click(&ui, "Final");
    click(&ui, "1st evaluation, Must be passed");
    let view = ui.session.window.global::<PupilView>();
    view.invoke_open();
    view.invoke_show_pupil(view.get_pupils().row_data(0).unwrap().id);
    assert!(shows_text(&ui, "Rounded: 5 / 10 (fails)"));
    let told: Vec<bool> = view.get_grades().iter().map(|grade| grade.fails_anyway).collect();
    assert_eq!(told, [false, false, true, true]);
}

/// Slint's own list changes its value under the wheel, so scrolling the panel changed how a year is graded.
#[test]
fn regression_the_wheel_over_a_rule_changes_nothing() {
    let ui = two_evaluations();
    ui.session.window.window().set_size(slint::LogicalSize::new(1280.0, 1400.0));
    click(&ui, "Final");
    click(&ui, "Resits and year exam");
    click(&ui, "After a fail");
    click(&ui, "The higher mark counts");
    assert_eq!(sheet(&ui).get_settings().after_fail, 1);
    let field = find(&ui, "After a fail");
    assert_eq!(field.accessible_value().as_deref(), Some("The higher mark counts"));
    let (place, size) = (field.absolute_position(), field.size());
    let position = slint::LogicalPosition::new(place.x + size.width / 2.0, place.y + size.height / 2.0);
    for delta_y in [-60.0, 60.0, 60.0] {
        let turned = slint::platform::WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y };
        ui.session.window.window().dispatch_event(turned);
    }
    assert_eq!(sheet(&ui).get_settings().after_fail, 1);
    // the list opens with the keyboard on the option in use
    click(&ui, "After a fail");
    key(&ui, Key::DownArrow);
    key(&ui, Key::Return);
    assert_eq!(sheet(&ui).get_settings().after_fail, 2);
}

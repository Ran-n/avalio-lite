/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:13:12.509164
+ Revised: 	2026/12/25 17:08:46.468990
*/

//! The sheet's filter: a click on the summary's "passing" or "failing" count shows only those
//! pupils, judged by the rounded final grade when the class has one; it is remembered.

use crate::common::Ui;
use crate::driver::{click, gradebook, shows, shows_text, type_into};
use crate::fixtures::{saved_preferences, seeded, with_second_class};
use crate::screens::{FIRST_MARK, error_on_screen};
use avalio_lite_config::SheetFilter;
use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_gradebook::{classes, columns, pupils};
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::ui::{RowFilter, Tone};
use avalio_lite_ui_texts::{Language, Wording};
use slint::Model;

fn shown_names(ui: &Ui) -> Vec<String> {
    gradebook(ui).get_rows().iter().map(|row| row.full_name.to_string()).collect()
}

/// `seeded` with Ana at 8 (passing) and Bea at 3 (failing).
fn marked() -> Ui {
    let ui = seeded();
    type_into(&ui, "Ana, Exam", "8");
    type_into(&ui, "Bea, Exam", "3");
    ui
}

#[test]
fn a_click_on_passing_shows_only_those_pupils_and_a_second_click_everyone() {
    let ui = marked();
    click(&ui, "1 passing");
    assert_eq!(shown_names(&ui), ["Ana"]);
    assert!(gradebook(&ui).get_rows_filtered());
    assert!(shows_text(&ui, "Showing 1 of 2"), "the sheet says it shows only some");
    assert!(shows_text(&ui, "2 pupils"), "the class's size stays the whole class");
    click(&ui, "1 passing");
    assert_eq!(shown_names(&ui), ["Ana", "Bea"]);
    assert!(!gradebook(&ui).get_rows_filtered());
    assert!(!shows_text(&ui, "Showing 1 of 2"));
}

#[test]
fn failing_pupils_are_shown_alone_until_show_all_pupils() {
    let ui = marked();
    click(&ui, "1 failing");
    assert_eq!(shown_names(&ui), ["Bea"]);
    click(&ui, "Show all pupils");
    assert_eq!(shown_names(&ui), ["Ana", "Bea"]);
    assert_eq!(saved_preferences(&ui.fixture).sheet_filter, SheetFilter::All);
}

#[test]
fn ungraded_pupils_are_neither_passing_nor_failing() {
    let ui = seeded();
    type_into(&ui, "Ana, Exam", "8");
    click(&ui, "1 passing");
    assert_eq!(shown_names(&ui), ["Ana"]);
    gradebook(&ui).invoke_filter_rows(RowFilter::Failing);
    assert!(shown_names(&ui).is_empty(), "Bea has no grade yet");
    assert!(shows_text(&ui, "Showing 0 of 2"));
}

#[test]
fn the_filter_is_remembered_after_a_restart() {
    let ui = marked();
    click(&ui, "1 failing");
    assert_eq!(saved_preferences(&ui.fixture).sheet_filter, SheetFilter::Failing);
    let ui = ui.restart();
    assert_eq!(gradebook(&ui).get_row_filter(), RowFilter::Failing);
    assert_eq!(shown_names(&ui), ["Bea"]);
    assert!(shows_text(&ui, "Showing 1 of 2"), "a remembered filter says so at once");
    click(&ui, "1 passing");
    let ui = ui.restart();
    assert_eq!(gradebook(&ui).get_row_filter(), RowFilter::Passing);
    assert_eq!(shown_names(&ui), ["Ana"]);
}

#[test]
fn a_filter_that_cannot_be_kept_says_so_and_still_applies() {
    let ui = marked();
    let held = avalio_lite_storage::test_support::hold_against_removal(ui.fixture.store().path());
    click(&ui, "1 failing");
    assert_ne!(ui.session.window.get_error_message(), "");
    assert_eq!(shown_names(&ui), ["Bea"]);
    drop(held);
}

#[test]
fn a_row_typed_into_stays_until_the_sheet_is_drawn_again() {
    let ui = marked();
    click(&ui, "1 passing");
    type_into(&ui, "Ana, Exam", "2");
    assert_eq!(shown_names(&ui), ["Ana"], "the row being typed in never vanishes");
    let final_grade = gradebook(&ui).get_rows().row_data(0).unwrap().cells.row_data(FIRST_MARK + 1).unwrap();
    assert_eq!(final_grade.tone, Tone::Fail, "it shows the new grade");
    assert_eq!((gradebook(&ui).get_passing(), gradebook(&ui).get_failing()), (0, 2));
    gradebook(&ui).invoke_filter_rows(RowFilter::Passing);
    assert!(shown_names(&ui).is_empty(), "drawn again, the filter applies");
}

#[test]
fn adding_a_pupil_shows_everyone_so_the_new_row_is_seen() {
    let ui = marked();
    click(&ui, "1 passing");
    assert!(gradebook(&ui).invoke_add_new_pupil("Carla".into(), "".into()));
    assert_eq!(shown_names(&ui), ["Ana", "Bea", "Carla"]);
    assert_eq!(gradebook(&ui).get_row_filter(), RowFilter::All);
    assert_eq!(saved_preferences(&ui.fixture).sheet_filter, SheetFilter::All);
}

#[test]
fn a_class_without_a_final_grade_shows_everyone_whatever_the_filter() {
    let ui = with_second_class();
    gradebook(&ui).invoke_filter_rows(RowFilter::Passing);
    assert_eq!(shown_names(&ui), ["Ana"]);
    assert!(!gradebook(&ui).get_rows_filtered(), "nothing to filter by, so nothing is said");
    assert!(!shows(&ui, "Show all pupils"));
}

#[test]
fn regression_the_final_tab_of_a_class_without_a_final_grade_shows_everyone_too() {
    let ui = with_second_class();
    click(&ui, "+ Evaluation");
    gradebook(&ui).invoke_filter_rows(RowFilter::Failing);
    click(&ui, "Final");
    assert_eq!(shown_names(&ui), ["Ana"]);
    assert!(!gradebook(&ui).get_rows_filtered());
}

#[test]
fn the_filter_follows_into_another_class() {
    let ui = marked();
    click(&ui, "1 failing");
    {
        let state = ui.session.state.borrow();
        let connection = state.connection().unwrap();
        let class = classes::create_class(connection, "2B").unwrap();
        pupils::add_new_pupil(connection, class, "Dora", "").unwrap();
    }
    gradebook(&ui).invoke_refresh_classes();
    let second = gradebook(&ui).get_classes().iter().find(|class| class.name == "2B").unwrap().id;
    gradebook(&ui).invoke_select_class(second);
    assert_eq!(shown_names(&ui), ["Dora"], "2B has no final grade, so everyone shows");
    let first = gradebook(&ui).get_classes().iter().find(|class| class.name == "1A").unwrap().id;
    gradebook(&ui).invoke_select_class(first);
    assert_eq!(shown_names(&ui), ["Bea"]);
}

/// Class "1A" with Ana and Bea, a test "Exam" worth 100 % out of 10, a final grade and a rounding
/// of it to whole marks.
fn with_rounded_final_grade() -> Ui {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        let class = classes::create_class(connection, "1A").unwrap();
        pupils::add_new_pupil(connection, class, "Ana", "").unwrap();
        pupils::add_new_pupil(connection, class, "Bea", "").unwrap();
        let exam = columns::add_column(connection, class, ColumnType::Test, Wording(Language::English)).unwrap();
        columns::rename_column(connection, exam, "Exam").unwrap();
        columns::add_column(connection, class, ColumnType::Weighted, Wording(Language::English)).unwrap();
        // rounds the final grade, the last column that can be rounded
        columns::add_column(connection, class, ColumnType::Round, Wording(Language::English)).unwrap();
    }
    state.shutdown();
    Ui::open(fixture)
}

#[test]
fn the_rounded_final_grade_decides_who_passes() {
    let ui = with_rounded_final_grade();
    type_into(&ui, "Ana, Exam", "4.6");
    type_into(&ui, "Bea, Exam", "4.4");
    assert_eq!((gradebook(&ui).get_passing(), gradebook(&ui).get_failing()), (1, 1), "4.6 rounds to a 5");
    click(&ui, "1 passing");
    assert_eq!(shown_names(&ui), ["Ana"]);
}

#[test]
fn the_pupils_the_rounding_lifts_are_counted_and_listed() {
    let ui = with_rounded_final_grade();
    type_into(&ui, "Ana, Exam", "4.6");
    type_into(&ui, "Bea, Exam", "8");
    assert_eq!((gradebook(&ui).get_passing(), gradebook(&ui).get_by_rounding()), (2, 1));
    click(&ui, "1 passes thanks to rounding");
    assert_eq!(shown_names(&ui), ["Ana"]);
    assert_eq!(saved_preferences(&ui.fixture).sheet_filter, SheetFilter::ByRounding);
    // Ana passes by herself now: the count stays, to be clicked off
    type_into(&ui, "Ana, Exam", "6");
    click(&ui, "0 pass thanks to rounding");
    assert_eq!(shown_names(&ui), ["Ana", "Bea"]);
    assert!(shows_text(&ui, "0 pass thanks to rounding"), "still said, with nobody to list");
}

#[test]
fn a_class_that_doesn_t_round_its_final_grade_shows_everyone_under_that_filter() {
    let ui = marked();
    gradebook(&ui).invoke_filter_rows(RowFilter::ByRounding);
    assert_eq!(shown_names(&ui), ["Ana", "Bea"]);
    assert!(!gradebook(&ui).get_rows_filtered());
}

/// The filter used to go off, and be saved so, before the adding was known to work.
#[test]
fn regression_a_pupil_that_isn_t_added_leaves_the_filter_on() {
    let ui = marked();
    click(&ui, "1 passing");
    assert!(!gradebook(&ui).invoke_add_new_pupil("".into(), "Pérez".into()), "no first name");
    assert_eq!(shown_names(&ui), ["Ana"]);
    assert_eq!(gradebook(&ui).get_row_filter(), RowFilter::Passing);
    assert_eq!(saved_preferences(&ui.fixture).sheet_filter, SheetFilter::Passing);
}

#[test]
fn a_filter_the_sheet_cannot_be_drawn_with_is_said_and_not_remembered() {
    let ui = marked();
    ui.session.state.borrow().connection().unwrap().execute_batch("DROP TABLE cells").unwrap();
    click(&ui, "1 passing");
    error_on_screen(&ui);
    assert_eq!(saved_preferences(&ui.fixture).sheet_filter, SheetFilter::All);
}

#[test]
fn classes_whose_figures_cannot_be_worked_out_are_reported() {
    let ui = marked();
    ui.session.state.borrow().connection().unwrap().execute_batch("DROP TABLE cells").unwrap();
    gradebook(&ui).invoke_refresh_classes();
    error_on_screen(&ui);
}

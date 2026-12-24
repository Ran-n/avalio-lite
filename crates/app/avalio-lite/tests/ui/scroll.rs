/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:32.920452
+ Revised: 	2026/12/24 13:14:55.105449
*/

//! Focus scrolling: the focused cell is scrolled whole into view, and a cell already in view
//! leaves the sheet where it is. Long text sliding inside a field is in `field_text`.

use crate::common::Ui;
use crate::driver::{click, elements, key, press_enter, type_text};
use crate::fixtures::text_and_box;
use crate::screens::with_modifier;
use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_gradebook::{classes, columns, pupils};
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::testing::ElementHandle;
use avalio_lite_ui_texts::{Language, Wording};
use slint::ComponentHandle;
use slint::platform::Key;

// ---------------------------------------------------------------------------------------------
// Focus scrolls whole cells into view

/// Class "1A" with Ana and Bea, the test "Exam" and a 220px "Notes" column, in a 1000px window: the
/// sheet is wider than its card, so it scrolls sideways.
fn with_a_scrolling_sheet() -> Ui {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        let class = classes::create_class(connection, "1A").unwrap();
        for name in ["Ana", "Bea"] {
            pupils::add_new_pupil(connection, class, name, "").unwrap();
        }
        let exam = columns::add_column(connection, class, ColumnType::Test, Wording(Language::English)).unwrap();
        columns::rename_column(connection, exam, "Exam").unwrap();
        let notes = columns::add_column(connection, class, ColumnType::Info, Wording(Language::English)).unwrap();
        columns::rename_column(connection, notes, "Notes").unwrap();
        // wide enough to start out partly hidden, with its middle still in view to click
        columns::set_column_width(connection, notes, Some(220)).unwrap();
    }
    state.shutdown();
    let ui = Ui::open(fixture);
    ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
    ui
}

/// The sheet's visible area, as (left, right) in window coordinates.
fn sheet_view(ui: &Ui) -> (f32, f32) {
    let view = ElementHandle::find_by_element_id(&ui.session.window, "SheetGrid::sheet-view").next().unwrap();
    (view.absolute_position().x, view.absolute_position().x + view.size().width)
}

/// The cell around the field labelled `label` (the `nth`), as (left, right): a cell's text box
/// sits `padding` inside it on each side.
fn cell_span(ui: &Ui, label: &str, nth: usize, padding: f32) -> (f32, f32) {
    let (_, field) = text_and_box(ui, label, nth);
    (field.0 - padding, field.1 + padding)
}

#[test]
fn a_cell_in_the_last_column_scrolls_whole_into_view_with_its_focus_border() {
    let ui = with_a_scrolling_sheet();
    let (left, right) = sheet_view(&ui);
    let before = cell_span(&ui, "Ana, Notes", 0, 12.0);
    assert!(before.1 > right + 1.0, "the cell starts out partly hidden: {before:?}, view to {right}");
    click(&ui, "Ana, Notes");
    let cell = cell_span(&ui, "Ana, Notes", 0, 12.0);
    assert!(cell.1 <= right + 0.5, "its right edge shows: {cell:?}, view to {right}");
    assert!(cell.0 >= left - 0.5, "and its left edge: {cell:?}, view from {left}");
}

/// Was: the sheet counted the column panel's width as covered even with no panel open, so a click
/// on a mark cell already whole in view scrolled the sheet sideways and hid the pupils' names
/// (the desktop test `sheet_editing::a_mark_being_typed_shows_its_tick` caught it).
#[test]
fn regression_a_click_in_a_cell_already_in_view_leaves_the_sheet_where_it_is() {
    let ui = with_a_scrolling_sheet();
    let (left, right) = sheet_view(&ui);
    let cell = cell_span(&ui, "Ana, Exam", 0, 12.0);
    assert!(cell.0 >= left && cell.1 <= right, "the exam cell starts out whole in view: {cell:?}");
    let before = grid_left(&ui);
    click(&ui, "Ana, Exam");
    assert_eq!(grid_left(&ui), before, "the sheet didn't scroll");
    assert!(!elements(&ui, "Ana: Remove from this class").is_empty(), "the rows' start is still in view");
}

/// Where the sheet's grid starts, in window coordinates: it moves left as the sheet scrolls right.
fn grid_left(ui: &Ui) -> f32 {
    ElementHandle::find_by_element_id(&ui.session.window, "SheetGrid::grid-lines").next().unwrap().absolute_position().x
}

#[test]
fn enter_into_a_hidden_row_cell_scrolls_the_whole_cell_into_view() {
    let ui = with_a_scrolling_sheet();
    click(&ui, "Ana, Notes");
    type_text(&ui, "a");
    press_enter(&ui);
    let (_, right) = sheet_view(&ui);
    let cell = cell_span(&ui, "Bea, Notes", 0, 12.0);
    assert!(cell.1 <= right + 0.5, "Bea's note shows whole: {cell:?}, view to {right}");
}

#[test]
fn going_back_to_a_pupil_name_scrolls_the_whole_name_cell_into_view() {
    let ui = with_a_scrolling_sheet();
    let (left, _) = sheet_view(&ui);
    // the remove button at the start of the cell is the leftmost thing in it; one scrolled out of
    // the sheet's view isn't found
    let remove = || elements(&ui, "Ana: Remove from this class").first().map(|button| button.absolute_position().x);
    click(&ui, "Ana, Notes");
    assert_eq!(remove(), None, "the sheet scrolled the name cells' start away");
    // from Ana's note back past her exam and surname to her first name
    for _ in 0..3 {
        with_modifier(&ui, Key::Shift, Key::Tab);
    }
    let shown = remove().expect("the remove button shows again");
    assert!(shown >= left - 0.5, "{shown}, view from {left}");
}

#[test]
fn tabbing_to_add_pupil_scrolls_its_whole_row_start_into_view() {
    let ui = with_a_scrolling_sheet();
    let (left, _) = sheet_view(&ui);
    click(&ui, "Bea, Notes");
    // the last cell of the last row is followed by the new pupil's field
    key(&ui, Key::Tab);
    let (_, field) = text_and_box(&ui, "First name…", 0);
    // past the "+" strip and its grid line (69px), the field sits 10px into its cell and its text
    // 10px into the focused field: the row's start is back in view
    assert!((field.0 - (left + 89.0)).abs() < 1.0, "the text starts at {}, view from {left}", field.0);
}

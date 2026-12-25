/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 15:46:34.178549
+ Revised: 	2026/12/25 16:05:21.095865
*/

//! A pupil's own rounding on the sheet: a click on their rounded mark opens a small box where it is
//! typed, the mark and the counts follow at once, and the cell says it is special.

use crate::common::Ui;
use crate::driver::{
    click, click_menu_option, error_text, find, gradebook, key, shows, shows_text, type_into, with_control,
};
use crate::fixtures::{cell_text, seeded};
use crate::screens::FIRST_MARK;
use avalio_lite_error::{AppError, NumberField};
use slint::platform::Key;
use slint::{ComponentHandle, Model};

const FIELD: &str = "Ana, Round up from";

/// Ana and Bea at 4.4, the final grade rounded half up, so both get a 4. The rounded column is the
/// third mark column.
fn both_at_four_point_four() -> Ui {
    let ui = seeded();
    click(&ui, "+ Add column");
    click_menu_option(&ui, "Rounded");
    type_into(&ui, "Ana, Exam", "4.4");
    type_into(&ui, "Bea, Exam", "4.4");
    ui
}

fn own_rounding(ui: &Ui, row: usize) -> String {
    let row = gradebook(ui).get_rows().row_data(row).unwrap();
    row.cells.row_data(FIRST_MARK + 2).unwrap().own_rounding.to_string()
}

#[test]
fn typing_one_in_the_box_lifts_that_pupil_alone() {
    let ui = both_at_four_point_four();
    click(&ui, "Ana, Rounded: 4");
    assert!(shows_text(&ui, "Only for this pupil. Empty: as the column, from 0.5."));
    type_into(&ui, FIELD, "0.4");
    assert_eq!((cell_text(&ui, 0, 2), cell_text(&ui, 1, 2)), ("5".into(), "4".into()));
    assert_eq!((gradebook(&ui).get_passing(), gradebook(&ui).get_by_rounding()), (1, 1));
    key(&ui, Key::Return);
    assert!(!shows(&ui, FIELD), "Enter closes the box");
    assert!(shows(&ui, "Ana, Rounded: 5 (Up from 0.4)"), "the cell says so to the ear too");
    let ui = ui.restart();
    assert_eq!((own_rounding(&ui, 0), own_rounding(&ui, 1)), ("0.4".into(), String::new()), "kept");
}

#[test]
fn emptying_it_goes_back_to_the_column_s() {
    let ui = both_at_four_point_four();
    click(&ui, "Ana, Rounded: 4");
    type_into(&ui, FIELD, "0.4");
    type_into(&ui, FIELD, "");
    assert_eq!((cell_text(&ui, 0, 2), own_rounding(&ui, 0)), ("4".into(), String::new()));
    key(&ui, Key::Escape);
    assert!(!shows(&ui, FIELD), "Escape closes the box");
}

#[test]
fn on_the_way_to_a_number_nothing_is_refused_but_a_wrong_one_is() {
    let ui = both_at_four_point_four();
    click(&ui, "Ana, Rounded: 4");
    for typed in ["0", "0.", "0.0", ",0"] {
        type_into(&ui, FIELD, typed);
        assert_eq!(gradebook(&ui).get_own_rounding_error(), "", "{typed:?}");
    }
    // back on the way after a refused one: nothing is wrong any more
    type_into(&ui, FIELD, "0.00");
    assert_ne!(gradebook(&ui).get_own_rounding_error(), "");
    key(&ui, Key::Backspace);
    assert_eq!(gradebook(&ui).get_own_rounding_error(), "");
    type_into(&ui, FIELD, "4");
    let refused = AppError::InvalidNumber { field: NumberField::RoundUpFrom, value: "4".into() };
    assert!(shows_text(&ui, &error_text(&refused)), "said in the box");
    assert_eq!(ui.session.window.get_error_message(), "", "and not behind it");
    assert_eq!(own_rounding(&ui, 0), "", "nothing was saved");
    key(&ui, Key::Escape);
    assert!(!gradebook(&ui).get_save_failed(), "what the sheet shows is saved");
    click(&ui, "Ana, Rounded: 4");
    assert!(!shows_text(&ui, &error_text(&refused)), "the box opens clean again");
}

/// The box goes over the mark when there is no room below it, and is never cut off.
#[test]
fn the_box_stays_inside_the_smallest_window() {
    let ui = both_at_four_point_four();
    // leaves room for the rounded column at the minimum width too
    gradebook(&ui).set_sidebar_collapsed(true);
    for (width, height) in [(1280.0, 800.0), (1000.0, 600.0)] {
        ui.session.window.window().set_size(slint::LogicalSize::new(width, height));
        click(&ui, "Bea, Rounded: 4");
        let field = find(&ui, "Bea, Round up from");
        let (place, size) = (field.absolute_position(), field.size());
        assert!(place.x >= 0.0 && place.x + size.width <= width, "{place:?} in {width}");
        assert!(place.y >= 0.0 && place.y + size.height <= height, "{place:?} in {height}");
        key(&ui, Key::Escape);
    }
}

/// The row on screen isn't the row in the class while a filter hides some.
#[test]
fn with_a_filter_on_it_goes_to_the_pupil_shown() {
    let ui = both_at_four_point_four();
    type_into(&ui, "Ana, Exam", "8");
    click(&ui, "1 failing");
    click(&ui, "Bea, Rounded: 4");
    type_into(&ui, "Bea, Round up from", "0.4");
    key(&ui, Key::Return);
    click(&ui, "Show all pupils");
    assert_eq!((own_rounding(&ui, 0), own_rounding(&ui, 1)), (String::new(), "0.4".into()));
}

/// The box has the keyboard to itself, so the window's shortcuts did nothing while it was open.
#[test]
fn regression_shortcuts_work_from_the_box() {
    let ui = both_at_four_point_four();
    click(&ui, "Ana, Rounded: 4");
    with_control(&ui, "s");
    assert!(gradebook(&ui).get_saved(), "Ctrl+S says it is saved");
    assert!(shows(&ui, FIELD), "and leaves the box open");
    with_control(&ui, "h");
    assert!(!gradebook(&ui).get_show_column_settings(), "Ctrl+H runs");
    assert!(!shows(&ui, FIELD), "and the box makes way");
}

/// The line of the count came with the first pupil it counted, and pushed the marks down under the box.
#[test]
fn regression_the_first_pupil_lifted_does_not_move_the_sheet() {
    let ui = both_at_four_point_four();
    assert!(shows_text(&ui, "0 pass thanks to rounding"));
    let before = find(&ui, "Bea, Exam").absolute_position().y;
    click(&ui, "Ana, Rounded: 4");
    type_into(&ui, FIELD, "0.4");
    key(&ui, Key::Escape);
    assert!(shows(&ui, "1 passes thanks to rounding"));
    assert_eq!(find(&ui, "Bea, Exam").absolute_position().y, before);
}

/// Leaving the window puts the saved value back in the field; the reason the other was refused stayed.
#[test]
fn regression_the_box_forgets_a_refused_value_with_it() {
    let ui = both_at_four_point_four();
    click(&ui, "Ana, Rounded: 4");
    type_into(&ui, FIELD, "5");
    assert_ne!(gradebook(&ui).get_own_rounding_error(), "");
    gradebook(&ui).invoke_field_restored();
    assert_eq!(gradebook(&ui).get_own_rounding_error(), "");
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:09:30.416579
+ Revised: 	2026/12/24 13:14:54.917538
*/

//! Where a rounded column rounds up from, in its settings panel: the field beside Decimals, the
//! sheet's numbers following it at once, the header saying so when it isn't half up, and a value
//! that isn't one refused with the field put back.

use crate::common::Ui;
use crate::driver::{click, click_menu_option, error_text, gradebook, shows_text, type_into};
use crate::fixtures::{cell_text, seeded};
use crate::screens::FIRST_MARK;
use avalio_lite_error::{AppError, NumberField};
use slint::Model;

/// The seeded class with Ana's exam at 4.5 and a rounded column rounding the final grade (4.5) to
/// whole marks, its panel open. The rounded column is the third mark column.
fn rounding_four_and_a_half() -> Ui {
    let ui = seeded();
    type_into(&ui, "Ana, Exam", "4.5");
    click(&ui, "+ Add column");
    click_menu_option(&ui, "Rounded");
    click(&ui, "Rounded");
    ui
}

fn rounded_item(ui: &Ui) -> avalio_lite_ui_shared::ui::ColumnItem {
    gradebook(ui).get_columns().row_data(FIRST_MARK + 2).unwrap()
}

#[test]
fn a_new_rounded_column_rounds_half_up_and_says_nothing_about_it() {
    let ui = rounding_four_and_a_half();
    assert_eq!(cell_text(&ui, 0, 2), "5");
    assert_eq!(rounded_item(&ui).round_up_from, "0.5");
    assert!(rounded_item(&ui).rounds_half_up);
    assert!(!shows_text(&ui, "Up from 0.5"), "the usual way needs no tag");
}

#[test]
fn rounding_up_from_six_tenths_makes_four_and_a_half_four() {
    let ui = rounding_four_and_a_half();
    type_into(&ui, "Round up from", "0.6");
    assert_eq!(cell_text(&ui, 0, 2), "4");
    assert_eq!(rounded_item(&ui).round_up_from, "0.6");
    assert!(shows_text(&ui, "Up from 0.6"), "the header says it rounds another way");
    type_into(&ui, "Ana, Exam", "4.6");
    assert_eq!(cell_text(&ui, 0, 2), "5");
}

#[test]
fn a_threshold_that_isnt_one_is_refused_and_the_rounding_stays() {
    let ui = rounding_four_and_a_half();
    type_into(&ui, "Round up from", "6");
    let refused = AppError::InvalidNumber { field: NumberField::RoundUpFrom, value: "6".into() };
    assert_eq!(ui.session.window.get_error_message(), error_text(&refused));
    assert_eq!(rounded_item(&ui).round_up_from, "0.5", "nothing was saved");
    assert_eq!(cell_text(&ui, 0, 2), "5");
}

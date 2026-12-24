/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/20 15:46:34.146349
+ Revised: 	2026/12/24 13:14:58.272757
*/

//! A pupil's own place to round up from: typed as the column's is, used instead of it for that pupil
//! alone, given back by emptying it, refused where it makes no sense, and gone with what it belongs to.

use avalio_lite_error::{AppError, NumberField};
use avalio_lite_gradebook::compute::evaluate_row;
use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_gradebook::test_support::open;
use avalio_lite_gradebook::{cells, classes, columns, pupils, sheet};
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

struct Class {
    id: i64,
    ana: i64,
    bea: i64,
    test: i64,
    rounded: i64,
}

/// Ana and Bea, both at 4.4 in the one test, and a column rounding it up from 0.7.
fn class_rounding_up_from_seven_tenths(connection: &Connection) -> Class {
    let id = classes::create_class(connection, "1A").unwrap();
    let test = columns::add_column(connection, id, ColumnType::Test, Wording(Language::English)).unwrap();
    let rounded = columns::add_column(connection, id, ColumnType::Round, Wording(Language::English)).unwrap();
    columns::set_round_source(connection, rounded, Some(test)).unwrap();
    columns::set_round_up_from(connection, rounded, "0.7").unwrap();
    let ana = pupils::add_new_pupil(connection, id, "Ana", "").unwrap();
    let bea = pupils::add_new_pupil(connection, id, "Bea", "").unwrap();
    for pupil in [ana, bea] {
        cells::set_cell(connection, test, pupil, "4.4").unwrap();
    }
    Class { id, ana, bea, test, rounded }
}

/// What the rounded column shows, Ana's then Bea's.
fn rounded_marks(connection: &Connection, class: &Class) -> Vec<String> {
    let loaded = sheet::load_sheet(connection, class.id).unwrap();
    let index = loaded.columns.iter().position(|column| column.id == class.rounded).unwrap();
    loaded.rows.iter().map(|row| evaluate_row(&loaded.columns, &row.values)[index].text.clone()).collect()
}

fn cell_count(connection: &Connection, column: i64) -> i64 {
    connection.query_row("SELECT COUNT(*) FROM cells WHERE column_id = ?1", [column], |row| row.get(0)).unwrap()
}

#[test]
fn one_pupil_s_own_rounding_lifts_only_them_until_it_is_emptied() {
    let (_dir, connection) = open();
    let class = class_rounding_up_from_seven_tenths(&connection);
    assert_eq!(rounded_marks(&connection, &class), ["4", "4"]);
    cells::set_own_round_up_from(&connection, class.rounded, class.ana, "0,4").unwrap();
    assert_eq!(rounded_marks(&connection, &class), ["5", "4"]);
    columns::set_round_up_from(&connection, class.rounded, "0.9").unwrap();
    assert_eq!(rounded_marks(&connection, &class), ["5", "4"], "the column's change leaves it");
    cells::set_cell(&connection, class.test, class.ana, "4.3").unwrap();
    assert_eq!(rounded_marks(&connection, &class), ["4", "4"], "it follows the mark");
    cells::set_own_round_up_from(&connection, class.rounded, class.ana, " ").unwrap();
    assert_eq!(cell_count(&connection, class.rounded), 0, "back to the column's");
}

#[test]
fn it_can_round_one_pupil_down_too() {
    let (_dir, connection) = open();
    let class = class_rounding_up_from_seven_tenths(&connection);
    columns::set_round_up_from(&connection, class.rounded, "0.4").unwrap();
    cells::set_own_round_up_from(&connection, class.rounded, class.bea, "0.5").unwrap();
    assert_eq!(rounded_marks(&connection, &class), ["5", "4"]);
}

#[test]
fn what_isnt_a_part_of_a_place_is_refused_and_the_old_one_stays() {
    let (_dir, connection) = open();
    let class = class_rounding_up_from_seven_tenths(&connection);
    cells::set_own_round_up_from(&connection, class.rounded, class.ana, "0.4").unwrap();
    for refused in ["0", "1", "40", "-0.4", "0.405", "abc"] {
        let result = cells::set_own_round_up_from(&connection, class.rounded, class.ana, refused);
        assert!(
            matches!(result, Err(AppError::InvalidNumber { field: NumberField::RoundUpFrom, ref value }) if value == refused),
            "{refused:?}: {result:?}"
        );
        assert_eq!(rounded_marks(&connection, &class), ["5", "4"], "{refused:?} changed nothing");
    }
}

#[test]
fn only_a_rounded_column_and_a_pupil_of_its_class_take_one() {
    let (_dir, connection) = open();
    let class = class_rounding_up_from_seven_tenths(&connection);
    for column in [class.test, 9999] {
        let result = cells::set_own_round_up_from(&connection, column, class.ana, "0.4");
        assert!(matches!(result, Err(AppError::NotEditable)), "column {column}: {result:?}");
    }
    assert!(cells::set_own_round_up_from(&connection, class.rounded, 9999, "0.4").is_err());
    let typed = cells::set_cell(&connection, class.rounded, class.ana, "5");
    assert!(matches!(typed, Err(AppError::NotEditable)), "a rounded mark itself is never typed");
}

#[test]
fn it_goes_when_the_pupil_leaves_the_class() {
    let (_dir, connection) = open();
    let class = class_rounding_up_from_seven_tenths(&connection);
    cells::set_own_round_up_from(&connection, class.rounded, class.ana, "0.4").unwrap();
    pupils::remove_from_class(&connection, class.id, class.ana).unwrap();
    assert_eq!(cell_count(&connection, class.rounded), 0);
}

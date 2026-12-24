/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:59:28.747890
+ Revised: 	2026/12/23 17:19:46.338878
*/

//! Where a rounded column rounds up from: a new one rounds half up, a teacher's threshold is kept and
//! loaded again, what isn't a part of a place between 0.01 and 0.99 is refused, and the file itself
//! refuses a rounded column without one or another kind with one.

use avalio_lite_error::{AppError, NumberField};
use avalio_lite_gradebook::classes;
use avalio_lite_gradebook::columns::{self, DEFAULT_ROUND_UP_FROM};
use avalio_lite_gradebook::model::{ColumnKind, ColumnType};
use avalio_lite_gradebook::test_support::open;
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

/// Class "1A" with a test and a rounded column: (connection's class, test, rounded).
fn class_with_a_rounded_column(connection: &Connection) -> (i64, i64, i64) {
    let class_id = classes::create_class(connection, "1A").unwrap();
    let test = columns::add_column(connection, class_id, ColumnType::Test, Wording(Language::English)).unwrap();
    let rounded = columns::add_column(connection, class_id, ColumnType::Round, Wording(Language::English)).unwrap();
    (class_id, test, rounded)
}

fn up_from(connection: &Connection, class_id: i64, column_id: i64) -> u8 {
    let listed = columns::list_columns(connection, class_id).unwrap();
    match listed.into_iter().find(|column| column.id == column_id).unwrap().kind {
        ColumnKind::Round { up_from, .. } => up_from,
        other => panic!("not a rounded column: {other:?}"),
    }
}

#[test]
fn a_new_rounded_column_rounds_half_up() {
    let (_dir, connection) = open();
    let (class_id, _, rounded) = class_with_a_rounded_column(&connection);
    assert_eq!(DEFAULT_ROUND_UP_FROM, 50);
    assert_eq!(up_from(&connection, class_id, rounded), 50);
}

#[test]
fn a_threshold_typed_either_way_is_kept_and_loaded_again() {
    let (_dir, connection) = open();
    let (class_id, _, rounded) = class_with_a_rounded_column(&connection);
    for (typed, hundredths) in [("0.6", 60), ("0,75", 75), (".3", 30), (" 0,01 ", 1), ("0.99", 99), ("0,5", 50)] {
        columns::set_round_up_from(&connection, rounded, typed).unwrap();
        assert_eq!(up_from(&connection, class_id, rounded), hundredths, "{typed:?}");
    }
}

#[test]
fn a_threshold_outside_a_place_or_too_fine_is_refused_and_nothing_changes() {
    let (_dir, connection) = open();
    let (class_id, _, rounded) = class_with_a_rounded_column(&connection);
    columns::set_round_up_from(&connection, rounded, "0,6").unwrap();
    for refused in ["0", "1", "60", "-0.5", "0.605", "0.001", "abc", "", "1e-1"] {
        let result = columns::set_round_up_from(&connection, rounded, refused);
        assert!(
            matches!(result, Err(AppError::InvalidNumber { field: NumberField::RoundUpFrom, ref value }) if value == refused),
            "{refused:?}: {result:?}"
        );
        assert_eq!(up_from(&connection, class_id, rounded), 60, "{refused:?} changed nothing");
    }
}

#[test]
fn only_a_rounded_column_takes_a_threshold() {
    let (_dir, connection) = open();
    let (_, test, _) = class_with_a_rounded_column(&connection);
    assert!(matches!(columns::set_round_up_from(&connection, test, "0,6"), Err(AppError::NotEditable)));
    assert!(matches!(columns::set_round_up_from(&connection, 9999, "0,6"), Err(AppError::NotEditable)));
}

#[test]
fn the_file_refuses_a_rounded_column_without_a_threshold_and_any_other_with_one() {
    let (_dir, connection) = open();
    let (class_id, test, rounded) = class_with_a_rounded_column(&connection);
    let insert = |kind: &str, decimals: Option<u8>, up_from: Option<u8>| {
        connection.execute(
            "INSERT INTO sheet_columns (evaluation_id, position, title, kind, max_score, decimals, round_up_from)
             VALUES (?1, 99, 'x', ?2, CASE WHEN ?2 = 'round' THEN NULL ELSE 10 END, ?3, ?4)",
            rusqlite::params![class_id, kind, decimals, up_from],
        )
    };
    assert!(insert("round", Some(0), None).is_err(), "a rounded column without one");
    assert!(insert("weighted", None, Some(50)).is_err(), "a final grade with one");
    assert!(insert("round", Some(0), Some(100)).is_err(), "past the range");
    assert!(insert("round", Some(0), Some(0)).is_err(), "before the range");
    insert("round", Some(0), Some(99)).unwrap();
    let update = |id: i64, up_from: Option<u8>| {
        connection.execute("UPDATE sheet_columns SET round_up_from = ?2 WHERE id = ?1", rusqlite::params![id, up_from])
    };
    assert!(update(rounded, None).is_err(), "taken away from a rounded column");
    assert!(update(test, Some(50)).is_err(), "given to a test");
}

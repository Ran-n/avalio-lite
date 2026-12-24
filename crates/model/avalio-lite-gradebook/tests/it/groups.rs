/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:58.895384
+ Revised: 	2026/12/10 11:31:54.852653
*/

//! Grouped tests in the database: a group comes with its first part, more parts are added right
//! before it, the parts can be hidden, a deleted group leaves its parts as tests, and the file
//! refuses links that don't fit.

use crate::support::titles;
use avalio_lite_error::AppError;
use avalio_lite_gradebook::compute::{evaluate_row, weight_total};
use avalio_lite_gradebook::model::{ColumnKind, ColumnType};
use avalio_lite_gradebook::test_support::open;
use avalio_lite_gradebook::{cells, classes, columns, pupils, sheet};
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

fn kind_of(connection: &Connection, class_id: i64, column_id: i64) -> ColumnKind {
    columns::list_columns(connection, class_id).unwrap().into_iter().find(|column| column.id == column_id).unwrap().kind
}

fn part_ids(connection: &Connection, class_id: i64, group_id: i64) -> Vec<i64> {
    let listed = columns::list_columns(connection, class_id).unwrap();
    columns::parts_of(&listed, group_id).map(|column| column.id).collect()
}

#[test]
fn a_new_group_comes_with_its_first_part_before_it() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    columns::add_column(&connection, class_id, ColumnType::Test, Wording(Language::English)).unwrap();
    columns::rename_column(&connection, columns::list_columns(&connection, class_id).unwrap()[2].id, "Exam").unwrap();
    let exam = columns::list_columns(&connection, class_id).unwrap()[2].id;
    columns::set_weight(&connection, exam, "60").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    assert_eq!(titles(&connection, class_id), ["Exam", "Group 1", "Group"]);
    assert_eq!(
        kind_of(&connection, class_id, group),
        ColumnKind::Group { weight: 40.0, max_score: 10.0, bonus: false, parts_hidden: false },
        "it takes the weight still missing, as a new test does"
    );
    let parts = part_ids(&connection, class_id, group);
    assert_eq!(kind_of(&connection, class_id, parts[0]), ColumnKind::Part { max_score: 10.0, group: Some(group) });
    let listed = columns::list_columns(&connection, class_id).unwrap();
    assert_eq!(weight_total(&listed), 100.0);
}

#[test]
fn parts_are_added_right_before_their_group_with_the_last_ones_maximum() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    columns::rename_column(&connection, group, "Projects").unwrap();
    columns::add_column(&connection, class_id, ColumnType::Weighted, Wording(Language::English)).unwrap();
    let first = part_ids(&connection, class_id, group)[0];
    columns::set_max_score(&connection, first, "100").unwrap();
    let second = columns::add_part(&connection, group).unwrap();
    let third = columns::add_part(&connection, group).unwrap();
    assert_eq!(titles(&connection, class_id), ["Group 1", "Projects 2", "Projects 3", "Projects", "Final grade"]);
    assert_eq!(part_ids(&connection, class_id, group), [first, second, third]);
    assert_eq!(kind_of(&connection, class_id, third), ColumnKind::Part { max_score: 100.0, group: Some(group) });
}

#[test]
fn a_new_part_skips_a_title_in_use() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    let test = columns::add_column(&connection, class_id, ColumnType::Test, Wording(Language::English)).unwrap();
    columns::rename_column(&connection, test, "Group 2").unwrap();
    columns::add_part(&connection, group).unwrap();
    assert!(titles(&connection, class_id).contains(&"Group 3".to_owned()));
}

#[test]
fn only_a_group_takes_parts_and_a_part_isnt_added_alone() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let test = columns::add_column(&connection, class_id, ColumnType::Test, Wording(Language::English)).unwrap();
    assert!(matches!(columns::add_part(&connection, test), Err(AppError::NotEditable)));
    assert!(matches!(columns::add_part(&connection, 9999), Err(AppError::NotEditable)));
    assert!(matches!(
        columns::add_column(&connection, class_id, ColumnType::Part, Wording(Language::English)),
        Err(AppError::NotEditable)
    ));
    assert_eq!(titles(&connection, class_id), ["Test 1"], "nothing was added");
}

#[test]
fn a_group_hides_and_shows_its_parts() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    columns::set_parts_hidden(&connection, group, true).unwrap();
    assert!(matches!(kind_of(&connection, class_id, group), ColumnKind::Group { parts_hidden: true, .. }));
    columns::set_parts_hidden(&connection, group, false).unwrap();
    assert!(matches!(kind_of(&connection, class_id, group), ColumnKind::Group { parts_hidden: false, .. }));
    let part = part_ids(&connection, class_id, group)[0];
    assert!(matches!(columns::set_parts_hidden(&connection, part, true), Err(AppError::NotEditable)));
}

#[test]
fn a_group_takes_a_weight_a_maximum_and_a_bonus_and_a_part_a_maximum_only() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    let part = part_ids(&connection, class_id, group)[0];
    columns::set_weight(&connection, group, "25").unwrap();
    columns::set_max_score(&connection, group, "20").unwrap();
    columns::set_bonus(&connection, group, true).unwrap();
    columns::set_max_score(&connection, part, "5").unwrap();
    assert_eq!(
        kind_of(&connection, class_id, group),
        ColumnKind::Group { weight: 25.0, max_score: 20.0, bonus: true, parts_hidden: false }
    );
    assert_eq!(kind_of(&connection, class_id, part), ColumnKind::Part { max_score: 5.0, group: Some(group) });
    assert!(matches!(columns::set_weight(&connection, part, "10"), Err(AppError::NotEditable)));
    assert!(matches!(columns::set_bonus(&connection, part, true), Err(AppError::NotEditable)));
}

#[test]
fn parts_hold_typed_marks_and_the_group_none() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let ana = pupils::add_new_pupil(&connection, class_id, "Ana", "").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    let first = part_ids(&connection, class_id, group)[0];
    let second = columns::add_part(&connection, group).unwrap();
    columns::set_max_score(&connection, second, "100").unwrap();
    cells::set_cell(&connection, first, ana, "8").unwrap();
    cells::set_cell(&connection, second, ana, "50").unwrap();
    assert!(matches!(cells::set_cell(&connection, group, ana, "9"), Err(AppError::NotEditable)));
    let loaded = sheet::load_sheet(&connection, class_id).unwrap();
    let shown: Vec<String> =
        evaluate_row(&loaded.columns, &loaded.rows[0].values).into_iter().map(|cell| cell.text).collect();
    assert_eq!(shown[2..], ["8", "50", "6.5"]);
}

#[test]
fn deleting_a_group_keeps_its_parts_as_tests_weighing_nothing() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let ana = pupils::add_new_pupil(&connection, class_id, "Ana", "").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    let part = part_ids(&connection, class_id, group)[0];
    columns::set_max_score(&connection, part, "20").unwrap();
    cells::set_cell(&connection, part, ana, "15").unwrap();
    columns::delete_column(&connection, group).unwrap();
    assert_eq!(kind_of(&connection, class_id, part), ColumnKind::Test { weight: 0.0, max_score: 20.0, bonus: false });
    assert_eq!(sheet::load_sheet(&connection, class_id).unwrap().rows[0].values[2], "15", "the mark stays");
    let links: i64 = connection.query_row("SELECT COUNT(*) FROM group_parts", [], |row| row.get(0)).unwrap();
    assert_eq!(links, 0);
}

#[test]
fn deleting_a_part_leaves_the_group_with_the_others() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    let first = part_ids(&connection, class_id, group)[0];
    let second = columns::add_part(&connection, group).unwrap();
    columns::delete_column(&connection, first).unwrap();
    assert_eq!(part_ids(&connection, class_id, group), [second]);
}

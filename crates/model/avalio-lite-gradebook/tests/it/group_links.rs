/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:58.974895
+ Revised: 	2026/12/24 13:14:57.761109
*/

//! The links between a group and its parts: what the file refuses however it is written, what a
//! rounded column may round, and copies of a class's columns, which keep the links.

use avalio_lite_error::AppError;
use avalio_lite_gradebook::model::{Column, ColumnKind, ColumnType};
use avalio_lite_gradebook::test_support::open;
use avalio_lite_gradebook::{classes, columns, pupils};
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

fn kind_of(connection: &Connection, class_id: i64, column_id: i64) -> ColumnKind {
    columns::list_columns(connection, class_id).unwrap().into_iter().find(|column| column.id == column_id).unwrap().kind
}

fn first_part(connection: &Connection, class_id: i64, group_id: i64) -> i64 {
    let listed = columns::list_columns(connection, class_id).unwrap();
    columns::parts_of(&listed, group_id).next().unwrap().id
}

#[test]
fn the_file_refuses_links_that_dont_fit() {
    let (_dir, connection) = open();
    let (a, b) = (classes::create_class(&connection, "1A").unwrap(), classes::create_class(&connection, "2B").unwrap());
    let pupil = pupils::add_new_pupil(&connection, a, "Ana", "").unwrap();
    let group = columns::add_column(&connection, a, ColumnType::Group, Wording(Language::English)).unwrap();
    let part = first_part(&connection, a, group);
    let test = columns::add_column(&connection, a, ColumnType::Test, Wording(Language::English)).unwrap();
    let foreign = columns::add_column(&connection, b, ColumnType::Group, Wording(Language::English)).unwrap();
    let link = |part: i64, group: i64| {
        connection.execute("UPDATE group_parts SET group_column_id = ?2 WHERE column_id = ?1", [part, group])
    };
    assert!(link(part, test).is_err(), "a test isn't a group");
    assert!(link(part, foreign).is_err(), "a group of another class");
    let insert =
        connection.execute("INSERT INTO group_parts (column_id, group_column_id) VALUES (?1, ?2)", [test, group]);
    assert!(insert.is_err(), "a test isn't a part");
    let retype = connection.execute("UPDATE sheet_columns SET kind = 'test', weight = 0 WHERE id = ?1", [part]);
    assert!(retype.is_err(), "a linked part keeps its kind");
    let typed =
        connection.execute("INSERT INTO cells (column_id, pupil_id, value) VALUES (?1, ?2, '5')", [group, pupil]);
    assert!(typed.is_err(), "a group holds no cells");
    let flag = connection.execute("UPDATE sheet_columns SET parts_hidden = 1 WHERE id = ?1", [test]);
    assert!(flag.is_err(), "only a group hides parts");
}

/// A part added with a group that isn't a group of its class adds nothing.
#[test]
fn a_part_needs_a_group_of_its_own_class() {
    let (_dir, connection) = open();
    let (a, b) = (classes::create_class(&connection, "1A").unwrap(), classes::create_class(&connection, "2B").unwrap());
    let test = columns::add_column(&connection, a, ColumnType::Test, Wording(Language::English)).unwrap();
    let foreign = columns::add_column(&connection, b, ColumnType::Group, Wording(Language::English)).unwrap();
    let before = columns::list_columns(&connection, a).unwrap().len();
    for group in [test, foreign, 999] {
        let part = ColumnKind::Part { max_score: 10.0, group: Some(group) };
        let refused = columns::insert_column(&connection, a, "Part", part);
        assert!(matches!(refused, Err(AppError::NotEditable)), "group {group}: {refused:?}");
    }
    assert_eq!(columns::list_columns(&connection, a).unwrap().len(), before);
}

#[test]
fn a_rounded_column_may_round_a_group_but_not_a_part() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    let part = first_part(&connection, class_id, group);
    let round = columns::add_column(&connection, class_id, ColumnType::Round, Wording(Language::English)).unwrap();
    assert_eq!(
        kind_of(&connection, class_id, round),
        ColumnKind::Round { source: Some(group), decimals: 0, up_from: 50 },
        "the last numeric column"
    );
    assert!(matches!(columns::set_round_source(&connection, round, Some(part)), Err(AppError::InvalidRoundSource)));
}

/// Copies keep the groups, their parts' links (also when a part comes after its group) and the
/// hidden flag.
#[test]
fn copied_columns_keep_their_groups() {
    let (_dir, connection) = open();
    let class_id = classes::create_class(&connection, "1A").unwrap();
    let group = columns::add_column(&connection, class_id, ColumnType::Group, Wording(Language::English)).unwrap();
    columns::set_parts_hidden(&connection, group, true).unwrap();
    let second = columns::add_part(&connection, group).unwrap();
    let last = columns::list_columns(&connection, class_id).unwrap().len();
    columns::move_column_to(&connection, second, last).unwrap();
    let original: Vec<Column> = columns::list_columns(&connection, class_id).unwrap();
    let copy = classes::create_class(&connection, "1B").unwrap();
    let transaction = connection.unchecked_transaction().unwrap();
    let ids = columns::copy_columns(&transaction, copy, &original).unwrap();
    transaction.commit().unwrap();
    let copied = columns::list_columns(&connection, copy).unwrap();
    let copied_group = ids[&group];
    assert!(matches!(kind_of(&connection, copy, copied_group), ColumnKind::Group { parts_hidden: true, .. }));
    assert_eq!(columns::parts_of(&copied, copied_group).count(), 2);
    assert_eq!(
        copied.iter().map(|column| column.title.as_str()).collect::<Vec<_>>(),
        original.iter().map(|column| column.title.as_str()).collect::<Vec<_>>()
    );
}

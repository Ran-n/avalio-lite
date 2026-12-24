/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 23:25:13.026915
+ Revised: 	2026/12/02 18:46:25.117619
*/

//! A group and its parts are one block on the sheet: the parts right before the group's mark, with
//! nothing between them. Moving a group takes its parts along, a part moves only among its group's
//! parts, and any other column goes past the whole block, in the file itself.

use crate::support::titles;
use avalio_lite_gradebook::classes;
use avalio_lite_gradebook::columns::{self, Direction};
use avalio_lite_gradebook::model::{ColumnType, DuplicateContents};
use avalio_lite_gradebook::test_support::open;
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

/// A class with test "A", group "Drawings" with parts "D1" and "D2", and test "B".
struct Sheet {
    class_id: i64,
    a: i64,
    first: i64,
    second: i64,
    group: i64,
    b: i64,
}

fn sheet(connection: &Connection) -> Sheet {
    let class_id = classes::create_class(connection, "1A").unwrap();
    let add = |column_type, title| {
        let id = columns::add_column(connection, class_id, column_type, Wording(Language::English)).unwrap();
        columns::rename_column(connection, id, title).unwrap();
        id
    };
    let a = add(ColumnType::Test, "A");
    let group = add(ColumnType::Group, "Drawings");
    let listed = columns::list_columns(connection, class_id).unwrap();
    let first = columns::parts_of(&listed, group).next().unwrap().id;
    columns::rename_column(connection, first, "D1").unwrap();
    let second = columns::add_part(connection, group).unwrap();
    columns::rename_column(connection, second, "D2").unwrap();
    let b = add(ColumnType::Test, "B");
    assert_eq!(titles(connection, class_id), ["A", "D1", "D2", "Drawings", "B"]);
    Sheet { class_id, a, first, second, group, b }
}

/// Where a mark column is among all the columns, the two name columns first.
const FIRST_MARK: usize = 2;

#[test]
fn a_column_steps_past_the_whole_block() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    columns::move_column(&connection, sheet.b, Direction::Left).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "B", "D1", "D2", "Drawings"]);
    columns::move_column(&connection, sheet.a, Direction::Right).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["B", "A", "D1", "D2", "Drawings"]);
    columns::move_column(&connection, sheet.a, Direction::Right).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["B", "D1", "D2", "Drawings", "A"]);
}

#[test]
fn a_group_steps_with_its_parts() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    columns::move_column(&connection, sheet.group, Direction::Right).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "B", "D1", "D2", "Drawings"]);
    columns::move_column(&connection, sheet.group, Direction::Right).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "B", "D1", "D2", "Drawings"], "at the end it stays");
    columns::move_column(&connection, sheet.group, Direction::Left).unwrap();
    columns::move_column(&connection, sheet.group, Direction::Left).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["D1", "D2", "Drawings", "A", "B"], "past the name columns too");
}

#[test]
fn a_part_steps_only_among_its_group_s_parts() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    columns::move_column(&connection, sheet.second, Direction::Left).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "D2", "D1", "Drawings", "B"]);
    columns::move_column(&connection, sheet.second, Direction::Left).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "D2", "D1", "Drawings", "B"], "the first part stays first");
    columns::move_column(&connection, sheet.first, Direction::Right).unwrap();
    assert_eq!(
        titles(&connection, sheet.class_id),
        ["A", "D2", "D1", "Drawings", "B"],
        "the last stays before its group"
    );
}

#[test]
fn a_column_dropped_inside_the_block_goes_to_its_nearer_edge() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    // with B taken out: F S A D1 D2 Drawings
    columns::move_column_to(&connection, sheet.b, FIRST_MARK + 2).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "B", "D1", "D2", "Drawings"], "between the parts: before");
    // with A taken out: F S B D1 D2 Drawings
    columns::move_column_to(&connection, sheet.a, FIRST_MARK + 3).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["B", "D1", "D2", "Drawings", "A"], "before the group: after");
}

#[test]
fn a_group_dropped_anywhere_takes_its_parts() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    // with the group taken out: F S A D1 D2 B
    columns::move_column_to(&connection, sheet.group, FIRST_MARK + 4).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "B", "D1", "D2", "Drawings"]);
    columns::move_column_to(&connection, sheet.group, 0).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["D1", "D2", "Drawings", "A", "B"]);
}

#[test]
fn a_group_dropped_on_its_own_parts_stays_where_it_is() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    // with the group taken out: F S A D1 D2 B; before D1 or before D2 is inside its own block
    for place in [FIRST_MARK + 1, FIRST_MARK + 2] {
        columns::move_column_to(&connection, sheet.group, place).unwrap();
        assert_eq!(titles(&connection, sheet.class_id), ["A", "D1", "D2", "Drawings", "B"], "dropped at {place}");
    }
}

#[test]
fn a_part_dropped_outside_its_block_lands_at_the_block_s_nearer_end() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    // with D1 taken out: F S A D2 Drawings B
    columns::move_column_to(&connection, sheet.first, FIRST_MARK + 3).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "D2", "D1", "Drawings", "B"], "before the group: last part");
    columns::move_column_to(&connection, sheet.first, 0).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "D1", "D2", "Drawings", "B"], "far left: first part");
    columns::move_column_to(&connection, sheet.first, 99).unwrap();
    assert_eq!(titles(&connection, sheet.class_id), ["A", "D2", "D1", "Drawings", "B"], "far right: last part");
}

#[test]
fn a_copy_of_a_sheet_with_its_parts_apart_gathers_them_before_their_group() {
    let (_dir, connection) = open();
    let sheet = sheet(&connection);
    // as a 0.13 file could have them: D2 at the far left, D1 after the group
    for (id, position) in [(sheet.second, 0), (sheet.first, 100)] {
        connection.execute("UPDATE sheet_columns SET position = ?2 WHERE id = ?1", [id, position]).unwrap();
    }
    assert_eq!(titles(&connection, sheet.class_id), ["D2", "A", "Drawings", "B", "D1"]);
    let copy = classes::duplicate_class(&connection, sheet.class_id, DuplicateContents::Columns).unwrap();
    assert_eq!(titles(&connection, copy), ["A", "D2", "D1", "Drawings", "B"]);
}

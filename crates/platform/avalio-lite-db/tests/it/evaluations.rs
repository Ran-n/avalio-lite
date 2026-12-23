/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:51.969426
+ Revised: 	2026/12/23 17:19:56.656263
*/

//! A class's evaluations as the file keeps them (migration 18): what an older file becomes, and the
//! rules that hold a class, its evaluations, their columns and the marks together.

use avalio_lite_db::test_support::count;
use avalio_lite_db::{self as db, migrations};
use rusqlite::Connection;

/// A version 17 file: "1A" (id 3) with a test, a group of one part, a final grade and its rounding,
/// Ana's marks and her own rounding; "2B" (id 7) with nothing but its names.
fn version_17() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = Connection::open(dir.path().join("x.db")).unwrap();
    migrations::migrate_to(&mut connection, 17).unwrap();
    connection
        .execute_batch(
            "INSERT INTO classes (id, name) VALUES (3, '1A'), (7, '2B');
             INSERT INTO pupils (id, first_name) VALUES (1, 'Ana');
             INSERT INTO class_pupils VALUES (3, 1, 1);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, weight, max_score, bonus, width)
                 VALUES (101, 3, 3, 'Exam', 'test', 60, 10, 1, 200);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, max_score)
                 VALUES (102, 3, 4, 'Work 1', 'part', 100), (104, 3, 6, 'Final grade', 'weighted', 10);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, weight, max_score, parts_hidden)
                 VALUES (103, 3, 5, 'Work', 'group', 40, 10, 1);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, decimals, round_up_from)
                 VALUES (105, 3, 7, 'Rounded', 'round', 0, 60);
             INSERT INTO group_parts VALUES (102, 103);
             INSERT INTO round_sources VALUES (105, 104);
             INSERT INTO cells VALUES (101, 1, '7,5'), (102, 1, '80'), (105, 1, '40');",
        )
        .unwrap();
    (dir, connection)
}

/// Every column of the file as one text a line, whichever id holds it together.
fn columns(connection: &Connection, owner: &str) -> Vec<String> {
    let sql = format!(
        "SELECT concat_ws('|', id, {owner}, position, title, kind, weight, max_score, decimals, bonus, width,
                          parts_hidden, round_up_from)
         FROM sheet_columns ORDER BY id"
    );
    let mut statement = connection.prepare(&sql).unwrap();
    statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect()
}

#[test]
fn migration_18_gives_each_class_one_evaluation_with_all_its_columns() {
    let (_dir, mut connection) = version_17();
    let before = columns(&connection, "class_id");
    migrations::migrate_to(&mut connection, 18).unwrap();
    let evaluations: Vec<(i64, i64, String)> = connection
        .prepare("SELECT class_id, position, title FROM evaluations ORDER BY class_id")
        .unwrap()
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(evaluations, [(3, 1, String::new()), (7, 1, String::new())]);
    let class_of = "(SELECT class_id FROM evaluations e WHERE e.id = evaluation_id)";
    assert_eq!(columns(&connection, class_of), before, "no column or setting changes");
    let marks = "SELECT COUNT(*) FROM cells
        WHERE (column_id, value) IN (VALUES (101, '7,5'), (102, '80'), (105, '40'))";
    assert_eq!(count(&connection, marks), 3, "nor a mark");
    let links = "SELECT (SELECT COUNT(*) FROM group_parts WHERE column_id = 102 AND group_column_id = 103)
        + (SELECT COUNT(*) FROM round_sources WHERE column_id = 105 AND source_column_id = 104)";
    assert_eq!(count(&connection, links), 2, "nor a link");
}

/// "1A" (id 1) with two evaluations (1 and 11), a test in each (101 and 111), and Ana's mark in both.
fn two_evaluations() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let connection = db::open(&dir.path().join("x.db"), None).unwrap();
    connection
        .execute_batch(
            "INSERT INTO classes (id, name) VALUES (1, '1A');
             INSERT INTO evaluations (id, class_id, position) VALUES (11, 1, 2);
             INSERT INTO pupils (id, first_name) VALUES (1, 'Ana'), (2, 'Bea');
             INSERT INTO class_pupils VALUES (1, 1, 1);
             INSERT INTO sheet_columns (id, evaluation_id, position, title, kind, weight, max_score)
                 VALUES (101, (SELECT id FROM evaluations WHERE position = 1), 3, 'Exam', 'test', 100, 10),
                        (111, 11, 3, 'Exam', 'test', 100, 10);
             INSERT INTO cells VALUES (101, 1, '7'), (111, 1, '8');",
        )
        .unwrap();
    (dir, connection)
}

fn refusal(connection: &Connection, sql: &str) -> String {
    connection.execute_batch(sql).expect_err(sql).to_string()
}

#[test]
fn every_evaluation_has_its_own_name_columns() {
    let (_dir, connection) = two_evaluations();
    let names = "SELECT COUNT(*) FROM sheet_columns WHERE kind IN ('first_name', 'surname') AND evaluation_id = 11";
    assert_eq!(count(&connection, names), 2);
}

#[test]
fn deleting_an_evaluation_takes_its_columns_and_marks_only() {
    let (_dir, connection) = two_evaluations();
    connection.execute("DELETE FROM evaluations WHERE id = 11", []).unwrap();
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM sheet_columns WHERE evaluation_id = 11"), 0);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM cells"), 1, "the first evaluation's mark stays");
    assert!(refusal(&connection, "DELETE FROM evaluations").contains("at least one evaluation"));
}

#[test]
fn deleting_a_class_takes_all_its_evaluations() {
    let (_dir, connection) = two_evaluations();
    connection.execute("DELETE FROM classes", []).unwrap();
    for table in ["evaluations", "sheet_columns", "cells", "class_pupils"] {
        assert_eq!(count(&connection, &format!("SELECT COUNT(*) FROM {table}")), 0, "{table}");
    }
}

#[test]
fn leaving_a_class_takes_the_marks_of_every_evaluation() {
    let (_dir, connection) = two_evaluations();
    connection.execute("DELETE FROM class_pupils WHERE pupil_id = 1", []).unwrap();
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM cells"), 0);
}

#[test]
fn an_evaluation_only_takes_marks_of_its_class_and_never_changes_class() {
    let (_dir, connection) = two_evaluations();
    let outsider = refusal(&connection, "INSERT INTO cells VALUES (111, 2, '9')");
    assert!(outsider.contains("a pupil of its column's class"), "{outsider}");
    connection.execute("INSERT INTO classes (id, name) VALUES (2, '2B')", []).unwrap();
    let moved = refusal(&connection, "UPDATE evaluations SET class_id = 2 WHERE id = 11");
    assert!(moved.contains("stays in its class"), "{moved}");
}

#[test]
fn a_rounding_cannot_reach_into_another_evaluation() {
    let (_dir, connection) = two_evaluations();
    connection
        .execute_batch(
            "INSERT INTO sheet_columns (id, evaluation_id, position, title, kind, decimals, round_up_from)
                 VALUES (112, 11, 4, 'Rounded', 'round', 0, 50);",
        )
        .unwrap();
    let refused = refusal(&connection, "INSERT INTO round_sources VALUES (112, 101)");
    assert!(refused.contains("of its own evaluation"), "{refused}");
    connection.execute("INSERT INTO round_sources VALUES (112, 111)", []).unwrap();
}

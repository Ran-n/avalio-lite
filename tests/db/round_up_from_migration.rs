/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:59:49.600969
+ Revised: 	2026/12/07 15:50:59.503471
*/

//! Migration 16, where a rounded column rounds up from: a version 15 file's rounded columns keep
//! rounding half up (50) with their decimals and links, every other column gets nothing, and the
//! new rules hold from then on.

use avalio_lite::gradebook::columns;
use avalio_lite::gradebook::model::ColumnKind;
use avalio_lite::platform::db::migrations;
use rusqlite::Connection;

/// A version 15 file: class "1A" with a test (101), a final grade (102), a rounded column (103)
/// rounding the final grade to 1 decimal, and an unlinked rounded column (104).
fn version_fifteen_file(dir: &tempfile::TempDir) -> Connection {
    let mut connection = Connection::open(dir.path().join("x.db")).unwrap();
    migrations::migrate_to(&mut connection, 15).unwrap();
    connection
        .execute_batch(
            "INSERT INTO classes (id, name) VALUES (1, '1A');
             INSERT INTO sheet_columns (id, class_id, position, title, kind, weight, max_score)
                 VALUES (101, 1, 3, 'Exam', 'test', 100, 10);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, max_score)
                 VALUES (102, 1, 4, 'Final grade', 'weighted', 10);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, decimals)
                 VALUES (103, 1, 5, 'Rounded', 'round', 1), (104, 1, 6, 'Plain', 'round', 0);
             INSERT INTO round_sources VALUES (103, 102);",
        )
        .unwrap();
    connection
}

#[test]
fn rounded_columns_from_before_keep_rounding_half_up() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = version_fifteen_file(&dir);
    migrations::migrate(&mut connection).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    let kinds: Vec<(i64, ColumnKind)> =
        columns::list_columns(&connection, 1).unwrap().into_iter().map(|column| (column.id, column.kind)).collect();
    assert!(kinds.contains(&(103, ColumnKind::Round { source: Some(102), decimals: 1, up_from: 50 })));
    assert!(kinds.contains(&(104, ColumnKind::Round { source: None, decimals: 0, up_from: 50 })));
    let others: i64 = connection
        .query_row(
            "SELECT COUNT(*) FROM sheet_columns WHERE kind <> 'round' AND round_up_from IS NOT NULL",
            [],
            |row| row.get(0),
        )
        .unwrap();
    assert_eq!(others, 0, "no other kind gets one");
}

#[test]
fn after_the_upgrade_the_file_keeps_the_new_rules() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = version_fifteen_file(&dir);
    migrations::migrate(&mut connection).unwrap();
    let refused = connection.execute("UPDATE sheet_columns SET round_up_from = NULL WHERE id = 103", []);
    assert!(refused.is_err(), "a rounded column keeps one");
    let refused = connection.execute("UPDATE sheet_columns SET round_up_from = 50 WHERE id = 101", []);
    assert!(refused.is_err(), "a test gets none");
    columns::set_round_up_from(&connection, 104, "0,6").unwrap();
}

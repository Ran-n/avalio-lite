/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 11:17:45.839204
+ Revised: 	2026/11/30 11:17:45.839204
*/

//! Migration 14 (grouped tests): it rebuilds `sheet_columns` with the new kinds and the
//! `parts_hidden` flag, keeps every row, setting and link, and adds the group links with their
//! triggers and index, leaving every other trigger and index as it was.

use std::collections::BTreeSet;

use crate::round_migration::schema_objects;
use avalio_lite::gradebook::model::ColumnKind;
use avalio_lite::gradebook::{columns, sheet};
use avalio_lite::platform::db::migrations;
use rusqlite::Connection;

/// A version 13 file: class 1A with Ana, a bonus test with her mark, a final grade rounded to one
/// decimal and a note, the note widened.
fn version_thirteen_file(dir: &tempfile::TempDir) -> Connection {
    let mut connection = Connection::open(dir.path().join("x.db")).unwrap();
    migrations::migrate_to(&mut connection, 13).unwrap();
    connection
        .execute_batch(
            "INSERT INTO classes (id, name) VALUES (1, '1A');
             INSERT INTO pupils (id, first_name) VALUES (1, 'Ana');
             INSERT INTO class_pupils VALUES (1, 1, 1);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, weight, max_score, bonus)
                 VALUES (101, 1, 3, 'Exam', 'test', 20, 5, 1);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, max_score)
                 VALUES (102, 1, 4, 'Final grade', 'weighted', 10);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, decimals)
                 VALUES (103, 1, 5, 'Report', 'round', 1);
             INSERT INTO round_sources VALUES (103, 102);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, width)
                 VALUES (104, 1, 6, 'Notes', 'info', 300);
             INSERT INTO cells VALUES (101, 1, '4,5'), (104, 1, 'ok');",
        )
        .unwrap();
    connection
}

#[test]
fn migration_14_keeps_every_column_setting_link_and_mark() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = version_thirteen_file(&dir);
    migrations::migrate(&mut connection).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    let loaded = sheet::load_sheet(&connection, 1).unwrap();
    let kinds: Vec<ColumnKind> = loaded.columns.iter().map(|column| column.kind).collect();
    assert_eq!(
        kinds[2..],
        [
            ColumnKind::Test { weight: 20.0, max_score: 5.0, bonus: true },
            ColumnKind::Weighted { max_score: 10.0 },
            ColumnKind::Round { source: Some(102), decimals: 1 },
            ColumnKind::Info,
        ]
    );
    assert_eq!(loaded.columns[5].width, Some(300));
    assert_eq!(loaded.rows[0].values[2..], ["4,5", "", "", "ok"]);
    let hidden: i64 = connection
        .query_row("SELECT COUNT(*) FROM sheet_columns WHERE parts_hidden <> 0", [], |row| row.get(0))
        .unwrap();
    assert_eq!(hidden, 0, "nothing is hidden by the migration");
    assert!(columns::add_part(&connection, 101).is_err(), "a test stays a test");
}

#[test]
fn migration_14_keeps_every_other_trigger_and_index() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = version_thirteen_file(&dir);
    let before = schema_objects(&connection);
    migrations::migrate_to(&mut connection, 14).unwrap();
    let added = [
        "index idx_group_parts_group",
        "trigger group_parts_keep_their_columns",
        "trigger group_parts_on_insert",
        "trigger group_parts_on_update",
    ];
    let expected: BTreeSet<String> =
        before.iter().cloned().chain(added.iter().map(|object| (*object).to_owned())).collect();
    assert_eq!(schema_objects(&connection), expected);
}

#[test]
fn migration_14_leaves_foreign_keys_on_and_no_dangling_reference() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = version_thirteen_file(&dir);
    connection.pragma_update(None, "foreign_keys", true).unwrap();
    migrations::migrate(&mut connection).unwrap();
    let enforced: bool = connection.pragma_query_value(None, "foreign_keys", |row| row.get(0)).unwrap();
    assert!(enforced);
    let dangling: i64 =
        connection.query_row("SELECT COUNT(*) FROM pragma_foreign_key_check", [], |row| row.get(0)).unwrap();
    assert_eq!(dangling, 0);
    let links: i64 = connection.query_row("SELECT COUNT(*) FROM round_sources", [], |row| row.get(0)).unwrap();
    assert_eq!(links, 1, "the rounding link survives the rebuild");
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:37.444622
+ Revised: 	2026/12/10 11:31:37.444622
*/

//! Migration 8 splits names in place: checked through the gradebook's sheet, which only the app crate
//! can use (the rest of the name migrations' tests are the database crate's).

use avalio_lite_db::migrations;
use avalio_lite_db::test_support::count;
use rusqlite::Connection;

/// Migration 8 changes the names only: the pupil, their classes and their marks stay.
#[test]
fn migration_8_leaves_marks_and_classes_alone() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = Connection::open(dir.path().join("x.db")).unwrap();
    connection.pragma_update(None, "foreign_keys", true).unwrap();
    migrations::migrate_to(&mut connection, 7).unwrap();
    connection
        .execute_batch(
            "INSERT INTO classes (id, name) VALUES (1, '1A'), (2, '2B');
             INSERT INTO pupils (id, first_name, surname) VALUES (7, 'Pérez, Ana', '');
             INSERT INTO class_pupils VALUES (1, 7, 1), (2, 7, 1);
             INSERT INTO sheet_columns (id, class_id, position, title, kind, weight, max_score)
                 VALUES (10, 1, 3, 'Exam', 'test', 100, 10), (20, 2, 3, 'Quiz', 'test', 100, 10);
             INSERT INTO cells VALUES (10, 7, '7,5'), (20, 7, '9');",
        )
        .unwrap();
    migrations::migrate_to(&mut connection, 8).unwrap();
    // the sheet reads the rounding links of migration 11, so the marks are checked at the latest version
    migrations::migrate(&mut connection).unwrap();
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM class_pupils WHERE pupil_id = 7"), 2);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM cells WHERE pupil_id = 7"), 2);
    for (class, mark) in [(1, "7,5"), (2, "9")] {
        let loaded = avalio_lite::gradebook::sheet::load_sheet(&connection, class).unwrap();
        assert_eq!(loaded.rows.len(), 1);
        assert_eq!(loaded.rows[0].pupil.id, 7, "the same pupil in class {class}");
        assert_eq!(loaded.rows[0].values, ["Ana", "Pérez", mark], "class {class}");
    }
}

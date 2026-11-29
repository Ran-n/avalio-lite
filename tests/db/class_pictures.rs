// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 01:41:18.817272
//+ Revised: 	2026/11/29 01:41:18.817272
// -----------------------------------------------------------------------------

//! Migration 13: the classes' pictures table, what the file itself refuses, and the data from before.

use crate::support::count;
use avalio_lite::platform::db::{self, migrations};
use rusqlite::Connection;

#[test]
fn the_class_pictures_table_is_added_empty_and_keeps_the_classes() {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = Connection::open(dir.path().join("old.db")).unwrap();
    migrations::migrate_to(&mut connection, 12).unwrap();
    connection.execute_batch("INSERT INTO classes (id, name) VALUES (1, '1A')").unwrap();
    migrations::migrate_to(&mut connection, 13).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), 13);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM classes"), 1);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM class_pictures"), 0);
}

#[test]
fn the_file_refuses_what_is_not_a_small_picture_of_a_class() {
    let dir = tempfile::tempdir().unwrap();
    let connection = db::open(&dir.path().join("x.db"), None).unwrap();
    connection.execute_batch("INSERT INTO classes (id, name) VALUES (1, '1A')").unwrap();
    for refused in [
        "INSERT INTO class_pictures VALUES (1, 'text')",
        "INSERT INTO class_pictures VALUES (1, x'')",
        "INSERT INTO class_pictures VALUES (1, zeroblob(262145))",
        "INSERT INTO class_pictures VALUES (1, NULL)",
        "INSERT INTO class_pictures VALUES (99, x'00')",
    ] {
        assert!(connection.execute_batch(refused).is_err(), "{refused}");
    }
    connection.execute_batch("INSERT INTO class_pictures VALUES (1, zeroblob(262144))").unwrap();
    assert!(connection.execute_batch("INSERT INTO class_pictures VALUES (1, x'00')").is_err(), "one each");
    connection.execute_batch("DELETE FROM classes WHERE id = 1").unwrap();
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM class_pictures"), 0, "gone with the class");
}

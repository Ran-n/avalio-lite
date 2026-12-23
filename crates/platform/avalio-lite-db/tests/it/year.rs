/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:30:06.271274
+ Revised: 	2026/12/23 19:52:32.196077
*/

//! What the file keeps for a class's year (migration 19): the settings an older class gets, and the
//! rules that tie resits and year exams to a pupil of the class.

use avalio_lite_db::migrations;
use avalio_lite_db::test_support::count;
use rusqlite::Connection;

/// "1A" (id 1) with evaluation 1, Ana (1) in it and Bea (2) in no class.
fn migrated() -> (tempfile::TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let mut connection = Connection::open(dir.path().join("x.db")).unwrap();
    migrations::migrate_to(&mut connection, 18).unwrap();
    connection
        .execute_batch(
            "INSERT INTO classes (id, name) VALUES (1, '1A');
             INSERT INTO pupils (id, first_name) VALUES (1, 'Ana'), (2, 'Bea');
             INSERT INTO class_pupils VALUES (1, 1, 1);",
        )
        .unwrap();
    migrations::migrate_to(&mut connection, 19).unwrap();
    connection.execute_batch("PRAGMA foreign_keys = ON;").unwrap();
    (dir, connection)
}

#[test]
fn an_older_class_gets_the_usual_year() {
    let (_dir, connection) = migrated();
    let usual = "SELECT COUNT(*) FROM classes WHERE year_max_score = 10 AND year_decimals = 0
        AND year_round_up_from = 50 AND after_fail = 'new_mark' AND after_pass = 'higher' AND resits_shown = 0";
    assert_eq!(count(&connection, usual), 1);
    assert_eq!(count(&connection, "SELECT COUNT(*) FROM evaluations WHERE weight IS NULL AND must_pass = 0"), 1);
}

#[test]
fn settings_out_of_range_are_refused() {
    let (_dir, connection) = migrated();
    for change in [
        "classes SET year_max_score = 0",
        "classes SET year_decimals = 4",
        "classes SET year_round_up_from = 100",
        "classes SET after_fail = 'x'",
        "classes SET after_pass = 'higher_up_to_pass'",
        "evaluations SET weight = -1",
        "evaluations SET must_pass = 2",
    ] {
        assert!(connection.execute(&format!("UPDATE {change}"), []).is_err(), "{change}");
    }
}

#[test]
fn typed_marks_belong_to_a_pupil_of_the_class_and_go_with_them() {
    let (_dir, connection) = migrated();
    let evaluation = "(SELECT id FROM evaluations)";
    for refused in [
        format!("INSERT INTO resits VALUES ({evaluation}, 2, '5')"),
        format!("INSERT INTO resits VALUES ({evaluation}, 1, ' ')"),
        "INSERT INTO year_exams VALUES (1, 2, '5')".to_owned(),
        "INSERT INTO year_exams VALUES (1, 1, '')".to_owned(),
    ] {
        assert!(connection.execute(&refused, []).is_err(), "{refused}");
    }
    connection.execute(&format!("INSERT INTO resits VALUES ({evaluation}, 1, '5')"), []).unwrap();
    connection.execute("INSERT INTO year_exams VALUES (1, 1, '6')", []).unwrap();
    assert!(connection.execute("UPDATE resits SET pupil_id = 2", []).is_err());
    connection.execute("DELETE FROM class_pupils", []).unwrap();
    let left = "SELECT (SELECT COUNT(*) FROM resits) + (SELECT COUNT(*) FROM year_exams)";
    assert_eq!(count(&connection, left), 0);
}

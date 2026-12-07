/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:08:10.207412
+ Revised: 	2026/12/07 15:50:59.744152
*/

//! Database samples of versions 1 to 7, the oldest files a user may still have: each upgrades
//! to the current schema with all its data.

use avalio_lite::gradebook::{classes, pupils, sheet};
use avalio_lite::platform::db::{self, migrations};
use rusqlite::Connection;

use crate::database::{assert_current_sheet, column_order, sheet_widths};
use crate::scratch_copy;

#[test]
fn a_version_1_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v1.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 1, "the sample really is version 1");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    let class = classes::list_classes(&connection).unwrap()[0].id;
    let loaded = sheet::load_sheet(&connection, class).unwrap();
    let titles: Vec<&str> =
        loaded.columns.iter().filter(|column| !column.kind.is_name()).map(|column| column.title.as_str()).collect();
    assert_eq!(titles, ["Exam", "Final grade"]);
    assert_eq!(loaded.rows[0].pupil.first_name, "Ana");
    assert_eq!(loaded.rows[0].values, ["Ana", "", "7,5", ""], "the names first, then the marks");
    assert!(
        loaded
            .columns
            .iter()
            .all(|column| !matches!(column.kind, avalio_lite::gradebook::model::ColumnKind::Test { bonus: true, .. })),
        "tests from before bonus tests existed are normal tests"
    );
}

#[test]
fn a_version_2_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v2.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 2, "the sample really is version 2");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
}

#[test]
fn a_version_3_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v3.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 3, "the sample really is version 3");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
}

#[test]
fn a_version_4_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v4.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 4, "the sample really is version 4");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(sheet_widths(&connection), vec![None; 6], "every column keeps its default width");
}

#[test]
fn a_version_5_database_upgrades_and_keeps_its_pupils() {
    let (_dir, path) = scratch_copy("db-v5.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 5, "the sample really is version 5");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    let class = classes::list_classes(&connection).unwrap()[0].id;
    let names: Vec<(String, String)> = pupils::list_class_pupils(&connection, class)
        .unwrap()
        .into_iter()
        .map(|pupil| (pupil.first_name, pupil.surname))
        .collect();
    assert_eq!(
        names,
        [("Ana".to_owned(), String::new()), ("Bea".to_owned(), String::new())],
        "whole names, no surnames"
    );
    assert_eq!(column_order(&connection), "FSmmmm");
    assert_eq!(sheet_widths(&connection), [Some(260), None, None, None, None, Some(300)]);
}

#[test]
fn a_version_6_database_upgrades_with_its_names_first() {
    let (_dir, path) = scratch_copy("db-v6.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 6, "the sample really is version 6");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FSmmmm", "the names come first, where the sheet showed them");
    assert_eq!(sheet_widths(&connection), [Some(260), Some(180), None, None, None, Some(300)], "with their widths");
    let class = classes::list_classes(&connection).unwrap()[0].id;
    let loaded = sheet::load_sheet(&connection, class).unwrap();
    assert_eq!(loaded.rows[0].values[..2], ["Ana", "Pérez"], "the name columns show the pupil's names");
}

/// The v7 sample is the current one of its day plus a class "2B" whose one pupil was typed surname
/// first, "Pérez López, Ana", as many teachers did before surnames had a column of their own.
#[test]
fn a_version_7_database_upgrades_and_splits_comma_names() {
    let (_dir, path) = scratch_copy("db-v7.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 7, "the sample really is version 7");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm", "the column order is kept");
    let listed = classes::list_classes(&connection).unwrap();
    let class = listed.iter().find(|class| class.name == "2B").expect("the sample's second class").id;
    let names: Vec<(String, String)> = pupils::list_class_pupils(&connection, class)
        .unwrap()
        .into_iter()
        .map(|pupil| (pupil.first_name, pupil.surname))
        .collect();
    assert_eq!(names, [("Ana".to_owned(), "Pérez López".to_owned())], "split at its comma");
    let first_class = pupils::list_class_pupils(&connection, listed[0].id).unwrap();
    assert_eq!((first_class[0].surname.as_str(), first_class[1].surname.as_str()), ("Pérez", ""), "the rest is kept");
}

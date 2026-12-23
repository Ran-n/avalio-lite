/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:08:10.240369
+ Revised: 	2026/12/23 17:19:44.412607
*/

//! Database samples of versions 8 to 17: each upgrades to the current schema with all its
//! data.

use avalio_lite::gradebook::model::ColumnKind;
use avalio_lite::gradebook::{classes, evaluations, pictures, pupils, sheet};
use avalio_lite_db::{self as db, migrations};
use rusqlite::Connection;

use crate::database::{assert_current_sheet, assert_group_class, column_order, sheet_widths};
use crate::scratch_copy;

#[test]
fn a_version_8_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v8.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 8, "the sample really is version 8");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)]);
}

#[test]
fn a_version_9_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v9.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 9, "the sample really is version 9");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)]);
    let class = classes::list_classes(&connection).unwrap()[0].id;
    assert_eq!(pupils::list_class_pupils(&connection, class).unwrap()[0].surname, "Pérez");
}

/// The v10 sample is the current one of the day migration 11 (rounding links in their own table)
/// was written; it has no rounded column, so the link itself is covered by the migration tests.
#[test]
fn a_version_10_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v10.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 10, "the sample really is version 10");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm", "the surname was moved after the exam");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)]);
}

/// The v11 sample is the current one of the day migration 12 (pupils' pictures) was written.
#[test]
fn a_version_11_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v11.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 11, "the sample really is version 11");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    let class = classes::list_classes(&connection).unwrap()[0].id;
    assert!(pictures::class_pictures(&connection, class).unwrap().is_empty(), "no pictures from before they existed");
}

/// The v12 sample is the current one of the day migration 13 (classes' pictures) was written.
#[test]
fn a_version_12_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v12.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 12, "the sample really is version 12");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    let class = classes::list_classes(&connection).unwrap()[0].id;
    assert_eq!(pictures::class_picture(&connection, class).unwrap(), None, "no picture from before they existed");
}

/// The v13 sample is the current one of the day migration 14 (grouped tests) was written.
#[test]
fn a_version_14_database_upgrades_with_its_groups_kept_together() {
    let (_dir, path) = scratch_copy("db-v14.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 14, "the sample really is version 14");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm", "an order without groups is kept");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)], "and the widths");
    assert_group_class(&connection);
}

/// The v15 sample is the current one of the day migration 16 (where rounding goes up from) was
/// written: it has no rounded column, so all it asks is that nothing else changes.
#[test]
fn a_version_15_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v15.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 15, "the sample really is version 15");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)], "the widths");
    assert_group_class(&connection);
}

/// The v16 sample is the current one of the day migration 17 (a pupil's own rounding) was written: it
/// has none yet, so all it asks is that nothing else changes.
#[test]
fn a_version_16_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v16.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 16, "the sample really is version 16");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)], "the widths");
    assert_group_class(&connection);
}

/// The v17 sample is the current one of the day migration 18 (evaluations) was written: each class
/// becomes one evaluation, and its sheet looks the same.
#[test]
fn a_version_17_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v17.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 17, "the sample really is version 17");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    for class in classes::list_classes(&connection).unwrap() {
        assert_eq!(evaluations::list_evaluations(&connection, class.id).unwrap().len(), 1, "{}", class.name);
    }
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)], "the widths");
    assert_group_class(&connection);
}

#[test]
fn a_version_13_database_upgrades_with_all_its_data() {
    let (_dir, path) = scratch_copy("db-v13.db");
    let old = Connection::open(&path).unwrap();
    assert_eq!(migrations::schema_version(&old).unwrap(), 13, "the sample really is version 13");
    drop(old);
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm", "the order is kept through the rebuilt table");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)], "and the widths");
    let class = classes::list_classes(&connection).unwrap()[0].id;
    let loaded = sheet::load_sheet(&connection, class).unwrap();
    let project = loaded.columns.iter().find(|column| column.title == "Project").unwrap();
    assert_eq!(
        project.kind,
        ColumnKind::Test { weight: 10.0, max_score: 10.0, bonus: true },
        "the bonus test stays one"
    );
    let groups: i64 = connection.query_row("SELECT COUNT(*) FROM group_parts", [], |row| row.get(0)).unwrap();
    assert_eq!(groups, 0, "no groups from before they existed");
}

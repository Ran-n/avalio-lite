/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:08:10.176356
+ Revised: 	2026/12/24 13:14:52.094112
*/

//! The current database, plain and encrypted, built from fixed data; the helpers that fill it and
//! check it, which the upgrade tests use too.

use avalio_lite_db::{self as db, migrations};
use avalio_lite_error::AppError;
use avalio_lite_gradebook::compute::evaluate_row;
use avalio_lite_gradebook::model::{ColumnKind, ColumnType};
use avalio_lite_gradebook::{cells, classes, columns, pictures, pupils, sheet};
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

use crate::{PIN, golden, scratch_copy, updating};

/// Class "1A": Ana Pérez (7.5) and Bea (4) in "Exam" (100 %, out of 10), a final grade, and a note;
/// the notes, first-name and surname columns resized.
pub(crate) fn fill_current(connection: &Connection) {
    let class = classes::create_class(connection, "1A").unwrap();
    let ana = pupils::add_new_pupil(connection, class, "Ana", "Pérez").unwrap();
    let bea = pupils::add_new_pupil(connection, class, "Bea", "").unwrap();
    let exam = columns::add_column(connection, class, ColumnType::Test, Wording(Language::English)).unwrap();
    columns::rename_column(connection, exam, "Exam").unwrap();
    let bonus = columns::add_column(connection, class, ColumnType::Test, Wording(Language::English)).unwrap();
    columns::rename_column(connection, bonus, "Project").unwrap();
    columns::set_weight(connection, bonus, "10").unwrap();
    columns::set_bonus(connection, bonus, true).unwrap();
    columns::add_column(connection, class, ColumnType::Weighted, Wording(Language::English)).unwrap();
    let notes = columns::add_column(connection, class, ColumnType::Info, Wording(Language::English)).unwrap();
    cells::set_cell(connection, exam, ana, "7,5").unwrap();
    cells::set_cell(connection, exam, bea, "4").unwrap();
    cells::set_cell(connection, bonus, ana, "10").unwrap();
    cells::set_cell(connection, notes, bea, "Needs glasses").unwrap();
    pictures::set_picture(connection, ana, PICTURE).unwrap();
    columns::set_column_width(connection, notes, Some(300)).unwrap();
    let names = columns::list_columns(connection, class).unwrap();
    columns::set_column_width(connection, names[0].id, Some(260)).unwrap();
    columns::set_column_width(connection, names[1].id, Some(180)).unwrap();
    // the surname after the exam, as a teacher may move it
    columns::move_column_to(connection, names[1].id, 2).unwrap();
    fill_group_class(connection);
}

/// Class "3C": Ana in a group "Projects" (100 %) with parts out of 10 and out of 100, hidden.
fn fill_group_class(connection: &Connection) {
    let class = classes::create_class(connection, "3C").unwrap();
    let ana = pupils::list_class_pupils(connection, classes::list_classes(connection).unwrap()[0].id).unwrap()[0].id;
    pupils::add_existing_pupil(connection, class, ana).unwrap();
    let group = columns::add_column(connection, class, ColumnType::Group, Wording(Language::English)).unwrap();
    columns::rename_column(connection, group, "Projects").unwrap();
    let second = columns::add_part(connection, group).unwrap();
    columns::set_max_score(connection, second, "100").unwrap();
    let first = columns::parts_of(&columns::list_columns(connection, class).unwrap(), group).next().unwrap().id;
    cells::set_cell(connection, first, ana, "8").unwrap();
    cells::set_cell(connection, second, ana, "50").unwrap();
    columns::set_parts_hidden(connection, group, true).unwrap();
}

/// What the current samples show for class "3C": the group of two parts, hidden, and Ana's marks.
pub(crate) fn assert_group_class(connection: &Connection) {
    let class = classes::list_classes(connection).unwrap().into_iter().find(|class| class.name == "3C").unwrap().id;
    let loaded = sheet::load_sheet(connection, class).unwrap();
    let group = loaded.columns.iter().find(|column| column.title == "Projects").unwrap();
    assert_eq!(group.kind, ColumnKind::Group { weight: 100.0, max_score: 10.0, bonus: false, parts_hidden: true });
    let parts: Vec<f64> = columns::parts_of(&loaded.columns, group.id)
        .map(|part| match part.kind {
            ColumnKind::Part { max_score, .. } => max_score,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(parts, [10.0, 100.0]);
    let shown = evaluate_row(&loaded.columns, &loaded.rows[0].values);
    assert_eq!(shown.iter().map(|cell| cell.text.as_str()).collect::<Vec<_>>()[2..], ["8", "50", "6.5"]);
}

/// Ana's picture in the samples; the database doesn't look inside a picture.
pub(crate) const PICTURE: &[u8] = b"a picture";

/// The column widths of the golden class, in sheet order (the first-name and surname columns
/// first, from samples before they could move): `None` follows the kind's default.
pub(crate) fn sheet_widths(connection: &Connection) -> Vec<Option<u16>> {
    let class = classes::list_classes(connection).unwrap()[0].id;
    sheet::load_sheet(connection, class).unwrap().columns.iter().map(|column| column.width).collect()
}

/// The kinds of the golden class's columns in sheet order, the names as F (first name) and S.
pub(crate) fn column_order(connection: &Connection) -> String {
    let class = classes::list_classes(connection).unwrap()[0].id;
    let loaded = sheet::load_sheet(connection, class).unwrap();
    loaded
        .columns
        .iter()
        .map(|column| match column.kind {
            ColumnKind::FirstName => 'F',
            ColumnKind::Surname => 'S',
            _ => 'm',
        })
        .collect()
}

/// What the golden databases show for class "1A", whatever their version: the mark columns, the
/// pupils and their marks.
pub(crate) fn assert_current_sheet(connection: &Connection) {
    let class = classes::list_classes(connection).unwrap()[0].id;
    let loaded = sheet::load_sheet(connection, class).unwrap();
    let marks: Vec<usize> = (0..loaded.columns.len()).filter(|index| !loaded.columns[*index].kind.is_name()).collect();
    let titles: Vec<&str> = marks.iter().map(|index| loaded.columns[*index].title.as_str()).collect();
    assert_eq!(titles, ["Exam", "Project", "Final grade", "Notes"]);
    let names: Vec<&str> = loaded.rows.iter().map(|row| row.pupil.first_name.as_str()).collect();
    assert_eq!(names, ["Ana", "Bea"]);
    let values =
        |row: usize| -> Vec<&str> { marks.iter().map(|index| loaded.rows[row].values[*index].as_str()).collect() };
    assert_eq!(values(0), ["7,5", "10", "", ""]);
    assert_eq!(values(1), ["4", "", "", "Needs glasses"]);
}

/// Rebuilds a current-format database sample from scratch.
pub(crate) fn write_current_database(name: &str, key: Option<&str>) {
    let path = golden(name);
    db::remove_files(&path).unwrap();
    let dir = tempfile::tempdir().unwrap();
    let source = db::open(&dir.path().join("source.db"), None).unwrap();
    fill_current(&source);
    // a single self-contained file: what an export (move, re-key) writes
    db::export(&source, &path, key).unwrap();
}

#[test]
fn the_current_database_sample_opens_with_its_data() {
    if updating() {
        write_current_database("db-current.db", None);
    }
    let (_dir, path) = scratch_copy("db-current.db");
    assert!(!db::is_encrypted(&path).unwrap());
    let connection = db::open(&path, None).unwrap();
    assert_eq!(migrations::schema_version(&connection).unwrap(), migrations::latest_version());
    assert_current_sheet(&connection);
    assert_eq!(column_order(&connection), "FmSmmm", "the surname was moved after the exam");
    assert_eq!(sheet_widths(&connection), [Some(260), None, Some(180), None, None, Some(300)]);
    let class = classes::list_classes(&connection).unwrap()[0].id;
    let ana = &pupils::list_class_pupils(&connection, class).unwrap()[0];
    assert_eq!(ana.surname, "Pérez");
    assert_eq!(pictures::picture(&connection, ana.id).unwrap().as_deref(), Some(PICTURE));
    assert_group_class(&connection);
}

#[test]
fn the_encrypted_database_sample_opens_with_its_pin_only() {
    if updating() {
        write_current_database("db-current-encrypted.db", Some(PIN));
    }
    let (_dir, path) = scratch_copy("db-current-encrypted.db");
    assert!(db::is_encrypted(&path).unwrap());
    assert!(matches!(db::open_existing(&path, None), Err(AppError::WrongPin)));
    assert!(matches!(db::open_existing(&path, Some("1357")), Err(AppError::WrongPin)));
    let connection = db::open_existing(&path, Some(PIN)).unwrap();
    assert_current_sheet(&connection);
    assert_group_class(&connection);
}

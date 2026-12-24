/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:33.890663
+ Revised: 	2026/12/24 23:02:19.894187
*/

//! Helpers the tests of every crate share (the `test-support` feature): a scratch database, a sample
//! class, and the name columns' ids and widths.

use avalio_lite_db as db;
use rusqlite::Connection;
use tempfile::TempDir;

use crate::model::{Column, ColumnKind, ColumnTitles, ColumnType, Evaluation};
use crate::{cells, classes, columns, evaluations, pupils};

/// Titles that say only the kind and the number, for tests to which the wording is all the same.
#[derive(Debug, Clone, Copy)]
pub struct PlainTitles;

impl ColumnTitles for PlainTitles {
    fn default_title(&self, column_type: ColumnType, number: usize) -> String {
        format!("{column_type:?} {number}")
    }

    fn evaluation_name(&self, evaluation: &Evaluation) -> String {
        if evaluation.title.is_empty() { format!("Evaluation {}", evaluation.number) } else { evaluation.title.clone() }
    }
}

/// A new, empty database in a scratch folder.
pub fn open() -> (TempDir, Connection) {
    let dir = tempfile::tempdir().unwrap();
    let connection = db::open(&dir.path().join("test.db"), None).unwrap();
    (dir, connection)
}

/// Class "2º ESO A": five pupils with passing, failing and missing marks in two tests (60 % out
/// of 10, 40 % out of 5), a bonus project, a final grade, its rounding, and notes.
pub fn sample_class(connection: &Connection) -> i64 {
    let class = classes::create_class(connection, "2º ESO A").unwrap();
    let evaluation = evaluations::first_evaluation(connection, class).unwrap();
    let names =
        [("Ana", "Pérez"), ("Brais", "Otero"), ("Carla", "Iglesias"), ("Daniel", "Souto"), ("Uxía", "Fernández")];
    let marks = [["8", "4,5", "1"], ["6,5", "1", ""], ["9,5", "5", "1"], ["4", "2,5", ""], ["3", "", "0,5"]];
    let add = |kind, title: &str| {
        let id = columns::add_column(connection, evaluation, kind, PlainTitles).unwrap();
        columns::rename_column(connection, id, title).unwrap();
        id
    };
    let exam = add(ColumnType::Test, "Exam 1");
    columns::set_weight(connection, exam, "60").unwrap();
    let lab = add(ColumnType::Test, "Lab report");
    columns::set_weight(connection, lab, "40").unwrap();
    columns::set_max_score(connection, lab, "5").unwrap();
    let project = add(ColumnType::Test, "Project");
    columns::set_weight(connection, project, "10").unwrap();
    columns::set_max_score(connection, project, "1").unwrap();
    columns::set_bonus(connection, project, true).unwrap();
    add(ColumnType::Weighted, "Final grade");
    add(ColumnType::Round, "Report card");
    let notes = add(ColumnType::Info, "Notes");
    for ((first_name, surname), row) in names.into_iter().zip(marks) {
        let pupil = pupils::add_new_pupil(connection, class, first_name, surname).unwrap();
        for (column, mark) in [exam, lab, project].into_iter().zip(row) {
            cells::set_cell(connection, column, pupil, mark).unwrap();
        }
    }
    let daniel = pupils::list_class_pupils(connection, class).unwrap()[3].id;
    cells::set_cell(connection, notes, daniel, "Resit in June").unwrap();
    class
}

/// The ids of the first-name and surname columns of class `class`'s first evaluation.
pub fn name_columns(connection: &Connection, class: i64) -> (i64, i64) {
    let listed = first_columns(connection, class);
    let id = |kind: ColumnKind| listed.iter().find(|column| column.kind == kind).unwrap().id;
    (id(ColumnKind::FirstName), id(ColumnKind::Surname))
}

fn first_columns(connection: &Connection, class: i64) -> Vec<Column> {
    let evaluation = evaluations::first_evaluation(connection, class).unwrap();
    columns::list_columns(connection, evaluation).unwrap()
}

/// The widths of class `class`'s first-name and surname columns (`None` for the default).
pub fn name_widths(connection: &Connection, class: i64) -> (Option<u16>, Option<u16>) {
    let (first_name, surname) = name_columns(connection, class);
    let listed = first_columns(connection, class);
    let width = |id: i64| listed.iter().find(|column| column.id == id).unwrap().width;
    (width(first_name), width(surname))
}

/// Resizes class `class`'s first-name and surname columns.
pub fn set_name_widths(connection: &Connection, class: i64, first_name: u16, surname: u16) {
    let (first_name_column, surname_column) = name_columns(connection, class);
    columns::set_column_width(connection, first_name_column, Some(first_name)).unwrap();
    columns::set_column_width(connection, surname_column, Some(surname)).unwrap();
}

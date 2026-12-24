/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.910416
+ Revised: 	2026/12/24 13:14:57.676179
*/

//! A class's evaluations: a new one starts with the last one's columns and no marks, each is then its
//! own, and whole classes are copied with all of them.

use avalio_lite_backup as backup;
use avalio_lite_error::AppError;
use avalio_lite_gradebook::columns::{add_column, list_columns, rename_column, set_max_score, set_weight};
use avalio_lite_gradebook::evaluations::{
    add_evaluation, class_of, delete_evaluation, first_evaluation, list_evaluations, rename_evaluation,
};
use avalio_lite_gradebook::model::{ColumnKind, ColumnType, DuplicateContents};
use avalio_lite_gradebook::{cells, classes, pupils, sheet};
use avalio_lite_ui_texts::{self as i18n, LANGUAGES, Language, Wording};
use rusqlite::Connection;

use crate::support::titles;
use avalio_lite_gradebook::test_support::open;

/// A class with Ana marked 7 in "Exam" (60 %, out of 20), a final grade and its rounding, made after
/// another class so that no evaluation has its class's id by chance. Returns (class, evaluation, Ana).
fn marked_class(connection: &Connection) -> (i64, i64, i64) {
    let other = classes::create_class(connection, "0Z").unwrap();
    add_evaluation(connection, other).unwrap();
    let class = classes::create_class(connection, "1A").unwrap();
    let evaluation = first_evaluation(connection, class).unwrap();
    assert_ne!(class, evaluation);
    let ana = pupils::add_new_pupil(connection, class, "Ana", "").unwrap();
    let add = |kind| add_column(connection, evaluation, kind, Wording(Language::English)).unwrap();
    let exam = add(ColumnType::Test);
    rename_column(connection, exam, "Exam").unwrap();
    set_weight(connection, exam, "60").unwrap();
    set_max_score(connection, exam, "20").unwrap();
    add(ColumnType::Weighted);
    add(ColumnType::Round);
    cells::set_cell(connection, exam, ana, "7").unwrap();
    (class, evaluation, ana)
}

/// The values of the class's first pupil in an evaluation, without the names.
fn marks(connection: &Connection, evaluation: i64) -> Vec<String> {
    sheet::load_sheet(connection, evaluation).unwrap().rows[0].values[2..].to_vec()
}

fn names(connection: &Connection, class: i64) -> Vec<String> {
    let listed = list_evaluations(connection, class).unwrap();
    listed.iter().map(|evaluation| i18n::evaluation_name(Language::English, evaluation)).collect()
}

#[test]
fn a_new_evaluation_has_the_last_one_s_columns_and_no_marks() {
    let (_dir, connection) = open();
    let (class, first, _) = marked_class(&connection);
    let second = add_evaluation(&connection, class).unwrap();
    assert_eq!(class_of(&connection, second).unwrap(), class);
    assert_eq!(titles(&connection, second), titles(&connection, first));
    let columns = list_columns(&connection, second).unwrap();
    assert_eq!(columns[2].kind, ColumnKind::Test { weight: 60.0, max_score: 20.0, bonus: false });
    assert!(
        matches!(columns[4].kind, ColumnKind::Round { source: Some(source), .. } if source == columns[3].id),
        "its rounding rounds its own final grade"
    );
    assert_eq!(marks(&connection, second), ["", "", ""], "the same pupils, nothing marked");
    assert_eq!(marks(&connection, first), ["7", "", ""]);
}

#[test]
fn an_evaluation_changes_on_its_own_and_the_next_one_follows_the_last() {
    let (_dir, connection) = open();
    let (class, first, ana) = marked_class(&connection);
    let second = add_evaluation(&connection, class).unwrap();
    let project = add_column(&connection, second, ColumnType::Test, Wording(Language::English)).unwrap();
    cells::set_cell(&connection, project, ana, "9").unwrap();
    assert_eq!(titles(&connection, first), ["Exam", "Final grade", "Rounded"], "the first one keeps its own");
    let third = add_evaluation(&connection, class).unwrap();
    assert_eq!(titles(&connection, third), titles(&connection, second));
    assert_eq!(names(&connection, class), ["1st evaluation", "2nd evaluation", "3rd evaluation"]);
}

#[test]
fn a_pupil_added_or_removed_is_so_in_every_evaluation() {
    let (_dir, connection) = open();
    let (class, first, ana) = marked_class(&connection);
    let second = add_evaluation(&connection, class).unwrap();
    pupils::add_new_pupil(&connection, class, "Bea", "").unwrap();
    pupils::remove_from_class(&connection, class, ana).unwrap();
    for evaluation in [first, second] {
        let rows = sheet::load_sheet(&connection, evaluation).unwrap().rows;
        assert_eq!(rows.iter().map(|row| row.pupil.first_name.as_str()).collect::<Vec<_>>(), ["Bea"]);
    }
}

#[test]
fn an_evaluation_goes_by_its_name_or_its_place() {
    let (_dir, connection) = open();
    let (class, first, _) = marked_class(&connection);
    add_evaluation(&connection, class).unwrap();
    rename_evaluation(&connection, first, "  Autumn   term ").unwrap();
    assert_eq!(names(&connection, class), ["Autumn term", "2nd evaluation"]);
    rename_evaluation(&connection, first, "  ").unwrap();
    assert_eq!(names(&connection, class), ["1st evaluation", "2nd evaluation"]);
    assert!(matches!(rename_evaluation(&connection, 999, "x"), Err(AppError::NotEditable)));
}

#[test]
fn deleting_renumbers_the_rest_and_never_takes_the_only_one() {
    let (_dir, connection) = open();
    let (class, first, _) = marked_class(&connection);
    let second = add_evaluation(&connection, class).unwrap();
    delete_evaluation(&connection, first).unwrap();
    assert_eq!(names(&connection, class), ["1st evaluation"]);
    assert_eq!(first_evaluation(&connection, class).unwrap(), second);
    assert!(matches!(delete_evaluation(&connection, second), Err(AppError::NotEditable)));
    assert!(matches!(delete_evaluation(&connection, first), Err(AppError::NotEditable)), "gone already");
    assert_eq!(pupils::list_class_pupils(&connection, class).unwrap().len(), 1, "the pupils stay");
}

#[test]
fn a_missing_class_or_evaluation_is_refused() {
    let (_dir, connection) = open();
    assert!(matches!(add_evaluation(&connection, 999), Err(AppError::NotEditable)));
    assert!(matches!(first_evaluation(&connection, 999), Err(AppError::NotEditable)));
    assert!(matches!(sheet::load_sheet(&connection, 999), Err(AppError::NotEditable)));
}

/// Two evaluations, the second named and marked: what a copy must bring.
fn two_marked_evaluations(connection: &Connection) -> i64 {
    let (class, _, ana) = marked_class(connection);
    let second = add_evaluation(connection, class).unwrap();
    rename_evaluation(connection, second, "Spring").unwrap();
    let exam = list_columns(connection, second).unwrap()[2].id;
    cells::set_cell(connection, exam, ana, "18").unwrap();
    class
}

/// Each evaluation's name and Ana's marks in it.
fn contents(connection: &Connection, class: i64) -> Vec<(String, Vec<String>)> {
    let listed = list_evaluations(connection, class).unwrap();
    names(connection, class).into_iter().zip(listed.iter().map(|listed| marks(connection, listed.id))).collect()
}

#[test]
fn duplicating_a_class_copies_every_evaluation() {
    let (_dir, connection) = open();
    let class = two_marked_evaluations(&connection);
    let copy = classes::duplicate_class(&connection, class, DuplicateContents::Everything).unwrap();
    assert_eq!(contents(&connection, copy), contents(&connection, class));
    let empty = classes::duplicate_class(&connection, class, DuplicateContents::ColumnsAndPupils).unwrap();
    assert_eq!(names(&connection, empty), ["1st evaluation", "Spring"]);
    assert!(contents(&connection, empty).iter().all(|(_, marks)| marks.iter().all(String::is_empty)));
}

#[test]
fn adding_a_backup_s_classes_brings_every_evaluation() {
    let ((_source_dir, source), (_dir, target)) = (open(), open());
    let class = two_marked_evaluations(&source);
    classes::create_class(&target, "Mine").unwrap();
    let summary = backup::add_classes(&target, &source).unwrap();
    assert_eq!((summary.class_ids.len(), summary.pupils), (2, 1), "Ana is counted once");
    let added = *summary.class_ids.last().unwrap();
    assert_eq!(contents(&target, added), contents(&source, class));
}

#[test]
fn every_language_names_evaluations_apart() {
    for language in LANGUAGES {
        let names: Vec<String> = (1..=23).map(|number| i18n::default_evaluation_name(language, number)).collect();
        assert!((1..).zip(&names).all(|(number, name)| name.contains(&number.to_string())), "{names:?}");
    }
    let english = |number| i18n::default_evaluation_name(Language::English, number);
    assert_eq!([english(11), english(12), english(13)], ["11th evaluation", "12th evaluation", "13th evaluation"]);
    assert_eq!([english(21), english(22), english(4)], ["21st evaluation", "22nd evaluation", "4th evaluation"]);
}

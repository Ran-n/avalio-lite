/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 17:30:06.096906
+ Revised: 	2026/12/24 13:14:58.581643
*/

//! A class's year from its evaluations' sheets: what counts and when, its settings, resits and year
//! exams as typed, and copies of all of it.

use avalio_lite_backup as backup;
use avalio_lite_error::AppError;
use avalio_lite_gradebook::columns::{add_column, list_columns, set_weight};
use avalio_lite_gradebook::compute::{AfterFail, AfterPass, Standing, WeightProblem};
use avalio_lite_gradebook::evaluations::{add_evaluation, first_evaluation, list_evaluations};
use avalio_lite_gradebook::model::{ColumnType, DuplicateContents};
use avalio_lite_gradebook::year::{self, ClassYear, load_year};
use avalio_lite_gradebook::{cells, classes, pupils};
use avalio_lite_ui_texts::{Language, Wording};
use rusqlite::Connection;

use avalio_lite_gradebook::test_support::open;

/// A class of Ana and Bea with three evaluations of one test (100 %, out of 10) and a final grade.
struct School {
    class: i64,
    evaluations: Vec<i64>,
    ana: i64,
    bea: i64,
}

fn school(connection: &Connection) -> School {
    // another class first, so that no evaluation has its class's id by chance
    let other = classes::create_class(connection, "0Z").unwrap();
    add_evaluation(connection, other).unwrap();
    let class = classes::create_class(connection, "1A").unwrap();
    let first = first_evaluation(connection, class).unwrap();
    let exam = add_column(connection, first, ColumnType::Test, Wording(Language::English)).unwrap();
    set_weight(connection, exam, "100").unwrap();
    add_column(connection, first, ColumnType::Weighted, Wording(Language::English)).unwrap();
    let ana = pupils::add_new_pupil(connection, class, "Ana", "").unwrap();
    let bea = pupils::add_new_pupil(connection, class, "Bea", "").unwrap();
    let evaluations =
        vec![first, add_evaluation(connection, class).unwrap(), add_evaluation(connection, class).unwrap()];
    School { class, evaluations, ana, bea }
}

fn mark(connection: &Connection, evaluation: i64, pupil: i64, text: &str) {
    let exam = list_columns(connection, evaluation).unwrap()[2].id;
    cells::set_cell(connection, exam, pupil, text).unwrap();
}

/// Marks Ana's evaluations in order.
fn mark_ana(connection: &Connection, school: &School, marks: &[&str]) {
    for (evaluation, text) in school.evaluations.iter().zip(marks) {
        mark(connection, *evaluation, school.ana, text);
    }
}

fn weights(year: &ClassYear) -> Vec<f64> {
    year.evaluations.iter().map(|evaluation| evaluation.weight).collect()
}

#[track_caller]
fn assert_grade(year: &ClassYear, row: usize, expected: f64) {
    let grade = year.rows[row].year.grade.expect("a grade");
    assert!((grade - expected).abs() < 1e-9, "{grade}, not {expected}");
}

#[test]
fn the_year_is_the_mean_of_the_evaluations_so_far() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["6.4", "7.3"]);
    let year = load_year(&connection, school.class).unwrap();
    assert_eq!(year.rows[0].grades[..2], [Some(6.4), Some(7.3)], "the grades as they are, not rounded");
    assert_grade(&year, 0, 6.85);
    assert_eq!(year.rows[0].year.rounded, Some(7.0));
    assert!(year.rows[0].year.provisional, "the third is missing");
    assert_eq!(year.rows[1].year.grade, None, "Bea has no marks");
    mark(&connection, school.evaluations[2], school.ana, "1.3");
    let year = load_year(&connection, school.class).unwrap();
    assert_grade(&year, 0, 5.0);
    assert!(!year.rows[0].year.provisional);
}

#[test]
fn an_evaluation_counts_once_every_test_is_marked_for_someone() {
    let (_dir, connection) = open();
    let school = school(&connection);
    let second = school.evaluations[1];
    let exam = list_columns(&connection, second).unwrap()[2].id;
    set_weight(&connection, exam, "50").unwrap();
    let project = add_column(&connection, second, ColumnType::Test, Wording(Language::English)).unwrap();
    set_weight(&connection, project, "50").unwrap();
    mark_ana(&connection, &school, &["8", "8"]);
    let year = load_year(&connection, school.class).unwrap();
    assert_eq!(year.evaluations.iter().map(|e| e.finished).collect::<Vec<_>>(), [true, false, false]);
    assert_grade(&year, 0, 8.0);
    // Bea's mark makes it an unhanded project for Ana, which counts as 0
    cells::set_cell(&connection, project, school.bea, "5").unwrap();
    assert_grade(&load_year(&connection, school.class).unwrap(), 0, 6.0);
}

#[test]
fn a_year_with_weights_that_don_t_add_up_is_provisional() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["8", "8", "8"]);
    let exam = list_columns(&connection, school.evaluations[0]).unwrap()[2].id;
    set_weight(&connection, exam, "90").unwrap();
    assert!(load_year(&connection, school.class).unwrap().rows[0].year.provisional);
}

#[test]
fn an_evaluation_without_a_weight_shares_what_the_others_leave() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["10", "5", "5"]);
    let [first, second, third] = school.evaluations[..] else { unreachable!() };
    // saved as it is typed: the 4 on the way to 40 leaves no trace in the others
    for typed in ["4", "40"] {
        year::set_evaluation_weight(&connection, first, typed).unwrap();
    }
    let year = load_year(&connection, school.class).unwrap();
    assert_eq!(weights(&year), [40.0, 30.0, 30.0]);
    assert_grade(&year, 0, 7.0);
    add_evaluation(&connection, school.class).unwrap();
    assert_eq!(weights(&load_year(&connection, school.class).unwrap()), [40.0, 20.0, 20.0, 20.0]);
    year::set_evaluation_weight(&connection, second, "30").unwrap();
    year::set_evaluation_weight(&connection, third, "30").unwrap();
    let year = load_year(&connection, school.class).unwrap();
    assert_eq!(year.weight_problem, Some(WeightProblem::NothingLeft(100.0)), "the fourth counts nothing");
    assert!(year.rows[0].year.provisional);
    for evaluation in [first, second, third] {
        year::set_evaluation_weight(&connection, evaluation, " ").unwrap();
    }
    assert_eq!(weights(&load_year(&connection, school.class).unwrap()), [25.0; 4], "all the same again");
    for refused in ["-1", "x", "1001"] {
        let result = year::set_evaluation_weight(&connection, first, refused);
        assert!(matches!(result, Err(AppError::InvalidNumber { .. })), "{refused}");
    }
}

#[test]
fn resits_and_the_year_exam_count_as_the_class_says() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["2", "5", "5"]);
    let first = school.evaluations[0];
    assert_eq!(load_year(&connection, school.class).unwrap().rows[0].year.standing, Some(Standing::Failing));
    year::set_resit(&connection, first, school.ana, "8").unwrap();
    assert_grade(&load_year(&connection, school.class).unwrap(), 0, 6.0);
    year::set_after_fail(&connection, school.class, AfterFail::HigherUpToPass).unwrap();
    assert_grade(&load_year(&connection, school.class).unwrap(), 0, 5.0);
    year::set_year_exam(&connection, school.class, school.ana, "3").unwrap();
    assert_grade(&load_year(&connection, school.class).unwrap(), 0, 5.0);
    year::set_after_pass(&connection, school.class, AfterPass::NewMark).unwrap();
    assert_grade(&load_year(&connection, school.class).unwrap(), 0, 3.0);
    year::set_resit(&connection, first, school.ana, " ").unwrap();
    year::set_year_exam(&connection, school.class, school.ana, "").unwrap();
    let row = &load_year(&connection, school.class).unwrap().rows[0];
    assert_eq!((row.resits[0].as_str(), row.exam.as_str()), ("", ""));
}

#[test]
fn a_mark_out_of_range_is_kept_as_typed_and_counts_nowhere() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["6", "6", "6"]);
    year::set_resit(&connection, school.evaluations[0], school.ana, "11").unwrap();
    year::set_year_exam(&connection, school.class, school.ana, "abc").unwrap();
    let year = load_year(&connection, school.class).unwrap();
    assert_eq!((year.rows[0].resits[0].as_str(), year.rows[0].exam.as_str()), ("11", "abc"));
    assert_grade(&year, 0, 6.0);
}

#[test]
fn failing_an_evaluation_that_must_be_passed_fails_the_year() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["9", "9", "4"]);
    let standing = || load_year(&connection, school.class).unwrap().rows[0].year.standing;
    assert_eq!(standing(), Some(Standing::Passing));
    year::set_must_pass(&connection, school.evaluations[2], true).unwrap();
    assert_eq!(standing(), Some(Standing::Failing));
}

#[test]
fn the_year_s_own_maximum_and_rounding() {
    let (_dir, connection) = open();
    let school = school(&connection);
    mark_ana(&connection, &school, &["6.5", "6.5", "6.5"]);
    year::set_year_max_score(&connection, school.class, "100").unwrap();
    assert_grade(&load_year(&connection, school.class).unwrap(), 0, 65.0);
    year::set_year_max_score(&connection, school.class, "10").unwrap();
    year::set_year_round_up_from(&connection, school.class, "0.6").unwrap();
    assert_eq!(load_year(&connection, school.class).unwrap().rows[0].year.rounded, Some(6.0));
    year::set_year_decimals(&connection, school.class, "1").unwrap();
    assert_eq!(load_year(&connection, school.class).unwrap().rows[0].year.rounded, Some(6.5));
    for refused in ["", "4", "-1", "1.5"] {
        assert!(year::set_year_decimals(&connection, school.class, refused).is_err(), "{refused}");
    }
    assert!(year::set_year_max_score(&connection, school.class, "0").is_err());
    assert!(matches!(load_year(&connection, 999), Err(AppError::NotEditable)));
}

/// A year with every setting changed and a resit and an exam typed.
fn full_year(connection: &Connection) -> School {
    let school = school(connection);
    mark_ana(connection, &school, &["2", "5", "7"]);
    year::set_year_max_score(connection, school.class, "20").unwrap();
    year::set_year_decimals(connection, school.class, "2").unwrap();
    year::set_year_round_up_from(connection, school.class, "0.7").unwrap();
    year::set_after_fail(connection, school.class, AfterFail::Average).unwrap();
    year::set_after_pass(connection, school.class, AfterPass::Average).unwrap();
    year::set_resits_shown(connection, school.class, true).unwrap();
    year::set_evaluation_weight(connection, school.evaluations[0], "50").unwrap();
    year::set_must_pass(connection, school.evaluations[1], true).unwrap();
    year::set_resit(connection, school.evaluations[0], school.ana, "6").unwrap();
    year::set_year_exam(connection, school.class, school.bea, "15").unwrap();
    school
}

/// Everything of a year but the ids.
fn comparable(connection: &Connection, class: i64) -> String {
    let year = load_year(connection, class).unwrap();
    let evaluations: Vec<_> = year
        .evaluations
        .iter()
        .map(|e| (e.evaluation.number, e.max_score, e.weight, e.must_pass, e.finished))
        .collect();
    let rows: Vec<_> =
        year.rows.iter().map(|row| (&row.pupil.first_name, &row.grades, &row.resits, &row.exam, &row.year)).collect();
    format!("{evaluations:?} {:?} {rows:?}", year.settings)
}

#[test]
fn copies_of_a_class_bring_its_year() {
    let (_dir, connection) = open();
    let school = full_year(&connection);
    let copy = classes::duplicate_class(&connection, school.class, DuplicateContents::Everything).unwrap();
    assert_eq!(comparable(&connection, copy), comparable(&connection, school.class));
    let empty = classes::duplicate_class(&connection, school.class, DuplicateContents::ColumnsAndPupils).unwrap();
    let year = load_year(&connection, empty).unwrap();
    assert_eq!(year.settings, load_year(&connection, school.class).unwrap().settings);
    assert!(year.rows.iter().all(|row| row.exam.is_empty() && row.resits.iter().all(String::is_empty)));

    let (_target_dir, target) = open();
    pupils::add_new_pupil(&target, classes::create_class(&target, "Mine").unwrap(), "Zoe", "").unwrap();
    let added = *backup::add_classes(&target, &connection)
        .unwrap()
        .class_ids
        .iter()
        .find(|id| classes::class_name(&target, **id).unwrap() == "1A")
        .unwrap();
    assert_eq!(comparable(&target, added), comparable(&connection, school.class));
}

#[test]
fn a_pupil_who_leaves_takes_their_resits_and_exam() {
    let (_dir, connection) = open();
    let school = full_year(&connection);
    pupils::remove_from_class(&connection, school.class, school.ana).unwrap();
    let year = load_year(&connection, school.class).unwrap();
    assert_eq!(year.rows.len(), 1);
    assert_eq!(year.rows[0].exam, "15", "Bea keeps hers");
    let resit = year::set_resit(&connection, school.evaluations[0], school.ana, "6");
    assert!(matches!(resit, Err(AppError::NotEditable)), "a pupil outside the class has none");
    let exam = year::set_year_exam(&connection, school.class, school.ana, "6");
    assert!(matches!(exam, Err(AppError::NotEditable)));
    assert_eq!(list_evaluations(&connection, school.class).unwrap().len(), 3);
}

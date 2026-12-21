/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:13:12.453670
+ Revised: 	2026/12/21 02:59:04.736721
*/

//! Who passes the class: by the rounded final grade when the class rounds its final grade, by the
//! final grade as it shows otherwise; the summary's counts and the sheet's filter both go by it.

use avalio_lite::gradebook::compute::{
    Standing, evaluate_row, grade_summary, judges_standing, passes_by_rounding, round_from, rounds_final_grade,
    standing,
};
use avalio_lite::gradebook::model::{Column, ColumnKind};
use proptest::prelude::*;

fn column(id: i64, kind: ColumnKind) -> Column {
    Column { id, title: format!("c{id}"), kind, width: None }
}

const EXAM: i64 = 1;
const FINAL: i64 = 2;

/// One exam out of 10 worth 100 % and a final grade out of 10, then `more`.
fn sheet(more: &[Column]) -> Vec<Column> {
    let mut columns = vec![
        column(EXAM, ColumnKind::Test { weight: 100.0, max_score: 10.0, bonus: false }),
        column(FINAL, ColumnKind::Weighted { max_score: 10.0 }),
    ];
    columns.extend_from_slice(more);
    columns
}

fn rounding(id: i64, source: i64, up_from: u8) -> Column {
    column(id, ColumnKind::Round { source: Some(source), decimals: 0, up_from })
}

fn row(columns: &[Column], exam: &str) -> Vec<String> {
    let mut values = vec![String::new(); columns.len()];
    values[0] = exam.to_owned();
    values
}

#[test]
fn without_a_rounding_the_final_grade_decides() {
    let columns = sheet(&[]);
    assert_eq!(standing(&columns, &row(&columns, "5")), Some(Standing::Passing));
    assert_eq!(standing(&columns, &row(&columns, "4.6")), Some(Standing::Failing));
}

#[test]
fn a_rounding_of_the_final_grade_decides_when_there_is_one() {
    let columns = sheet(&[rounding(3, FINAL, 50)]);
    assert_eq!(standing(&columns, &row(&columns, "4.6")), Some(Standing::Passing), "4.6 rounds to 5");
    assert_eq!(standing(&columns, &row(&columns, "4.4")), Some(Standing::Failing), "4.4 rounds to 4");
}

#[test]
fn the_rounding_threshold_counts() {
    let columns = sheet(&[rounding(3, FINAL, 60)]);
    assert_eq!(standing(&columns, &row(&columns, "4.5")), Some(Standing::Failing), "4.5 rounds to 4 from 0.6 up");
    assert_eq!(standing(&columns, &row(&columns, "4.6")), Some(Standing::Passing));
}

#[test]
fn only_a_rounding_of_the_final_grade_counts() {
    let columns =
        sheet(&[column(3, ColumnKind::Average { max_score: 10.0 }), rounding(4, 3, 50), rounding(5, EXAM, 50)]);
    assert_eq!(standing(&columns, &row(&columns, "4.6")), Some(Standing::Failing), "the final grade, 4.6, decides");
}

#[test]
fn the_first_rounding_of_the_final_grade_counts() {
    let columns = sheet(&[rounding(3, FINAL, 50), rounding(4, FINAL, 70)]);
    assert_eq!(standing(&columns, &row(&columns, "4.6")), Some(Standing::Passing));
}

#[test]
fn no_grade_or_no_final_grade_column_means_no_standing() {
    let columns = sheet(&[rounding(3, FINAL, 50)]);
    assert_eq!(standing(&columns, &row(&columns, "")), None);
    let exam_only = [column(EXAM, ColumnKind::Test { weight: 100.0, max_score: 10.0, bonus: false })];
    assert_eq!(standing(&exam_only, &["8".to_owned()]), None);
    assert!(!judges_standing(&exam_only));
    assert!(judges_standing(&columns));
}

#[test]
fn the_summary_counts_by_the_rounded_grade_and_averages_the_final_grade() {
    let columns = sheet(&[rounding(3, FINAL, 50)]);
    let rows = [row(&columns, "4.6"), row(&columns, "4.4"), row(&columns, "")];
    let summary = grade_summary(&columns, &rows).unwrap();
    assert_eq!((summary.passing, summary.failing), (1, 1));
    assert!((summary.average - 4.5).abs() < 1e-9, "the average is of the final grades, not their roundings");
}

proptest! {
    #[test]
    fn the_summary_and_the_standings_agree(scores in prop::collection::vec(prop::option::of(0.0f64..=10.0), 0..12), up_from in 1u8..=99) {
        let columns = sheet(&[rounding(3, FINAL, up_from)]);
        let rows: Vec<Vec<String>> =
            scores.iter().map(|score| row(&columns, &score.map(|score| score.to_string()).unwrap_or_default())).collect();
        let passing = rows.iter().filter(|values| standing(&columns, values) == Some(Standing::Passing)).count();
        let failing = rows.iter().filter(|values| standing(&columns, values) == Some(Standing::Failing)).count();
        match grade_summary(&columns, &rows) {
            None => prop_assert_eq!(passing + failing, 0),
            Some(summary) => prop_assert_eq!((summary.passing, summary.failing), (passing, failing)),
        }
    }
}

#[test]
fn only_a_fail_that_the_rounding_turns_into_a_pass_counts_as_lifted() {
    let columns = sheet(&[rounding(3, FINAL, 70)]);
    let lifted = |exam: &str| passes_by_rounding(&columns, &row(&columns, exam));
    assert!(lifted("4.7"), "4.7 rounds to 5");
    assert!(!lifted("4.6"), "rounds to 4");
    assert!(!lifted("5.2"), "passed already");
    assert!(!lifted("4.996"), "shows as 5, so it passed already");
    assert!(!lifted(""), "no grade yet");
}

#[test]
fn nobody_is_lifted_without_a_rounding_of_the_final_grade() {
    let none = sheet(&[]);
    let of_the_exam = sheet(&[rounding(3, EXAM, 50)]);
    for columns in [none, of_the_exam] {
        assert!(!passes_by_rounding(&columns, &row(&columns, "4.7")));
        assert!(!rounds_final_grade(&columns));
    }
    assert!(rounds_final_grade(&sheet(&[rounding(3, FINAL, 50)])));
    let exam_only = [column(EXAM, ColumnKind::Test { weight: 100.0, max_score: 10.0, bonus: false })];
    assert!(!passes_by_rounding(&exam_only, &["4.7".to_owned()]), "no final grade at all");
}

#[test]
fn a_pupil_s_own_rounding_decides_for_them_alone() {
    let columns = sheet(&[rounding(3, FINAL, 70)]);
    let mut helped = row(&columns, "4.4");
    helped[2] = "40".to_owned();
    assert_eq!(standing(&columns, &helped), Some(Standing::Passing), "4.4 rounds to 5 from 0.4 up");
    assert!(passes_by_rounding(&columns, &helped));
    let summary = grade_summary(&columns, &[helped, row(&columns, "4.4"), row(&columns, "8")]).unwrap();
    assert_eq!((summary.passing, summary.failing, summary.by_rounding), (2, 1, 1));
}

proptest! {
    #[test]
    fn the_lifted_are_passing_and_counted_as_the_rows_say(scores in prop::collection::vec(0.0f64..=10.0, 1..12), up_from in 1u8..=99) {
        let columns = sheet(&[rounding(3, FINAL, up_from)]);
        let rows: Vec<Vec<String>> = scores.iter().map(|score| row(&columns, &score.to_string())).collect();
        let summary = grade_summary(&columns, &rows).unwrap();
        let lifted = rows.iter().filter(|values| passes_by_rounding(&columns, values));
        prop_assert!(lifted.clone().all(|values| standing(&columns, values) == Some(Standing::Passing)));
        prop_assert_eq!(summary.by_rounding, lifted.count());
    }
}

/// 4.495 shows as 4.5: what the sheet shows is what rounds.
#[test]
fn a_rounding_goes_by_the_grade_as_the_sheet_shows_it() {
    let shown = |exam: &str, decimals: u8, up_from: u8| {
        let round = column(3, ColumnKind::Round { source: Some(FINAL), decimals, up_from });
        let columns = sheet(&[round]);
        evaluate_row(&columns, &row(&columns, exam))[2].text.clone()
    };
    assert_eq!(shown("4.495", 0, 50), "5");
    assert_eq!(shown("4.395", 0, 40), "5");
    assert_eq!(shown("4.494", 0, 50), "4", "shows as 4.49");
    assert_eq!(shown("7.444", 1, 42), "7.5", "the exact mark already went up, and still does");
    assert_eq!(shown("4.3954", 3, 50), "4.395", "a column that keeps more decimals rounds the exact grade");
}

proptest! {
    #[test]
    fn no_mark_goes_down_for_rounding_what_is_shown(exam in 0.0f64..=10.0, decimals in 0u8..=3, up_from in 1u8..=99) {
        let columns = sheet(&[column(3, ColumnKind::Round { source: Some(FINAL), decimals, up_from })]);
        let rounded: f64 = evaluate_row(&columns, &row(&columns, &exam.to_string()))[2].text.parse().unwrap();
        prop_assert!(rounded >= round_from(exam, decimals, up_from) - 1e-9);
    }
}

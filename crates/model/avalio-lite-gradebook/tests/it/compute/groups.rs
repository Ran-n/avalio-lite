/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:58.819254
+ Revised: 	2026/12/25 16:05:21.192742
*/

//! Grouped tests: a group's mark is the mean of its marked parts, each measured against its own
//! maximum; the group then counts towards the final grade, the average and roundings like a test,
//! and its parts count only through it.

use avalio_lite_gradebook::compute::{
    Tone, bonus_weight_total, evaluate_row, grade_summary, scale, weight_total, weights_add_up,
};
use avalio_lite_gradebook::model::{Column, ColumnKind};
use proptest::prelude::*;

fn column(id: i64, kind: ColumnKind) -> Column {
    Column { id, title: format!("c{id}"), kind, width: None }
}

fn test(id: i64, weight: f64, max_score: f64) -> Column {
    column(id, ColumnKind::Test { weight, max_score, bonus: false })
}

fn group(id: i64, weight: f64, max_score: f64) -> Column {
    column(id, ColumnKind::Group { weight, max_score, bonus: false, parts_hidden: false })
}

fn part(id: i64, max_score: f64, group: i64) -> Column {
    column(id, ColumnKind::Part { max_score, group: Some(group) })
}

fn texts(columns: &[Column], values: &[&str]) -> Vec<String> {
    let values: Vec<String> = values.iter().map(|value| (*value).to_owned()).collect();
    evaluate_row(columns, &values).into_iter().map(|cell| cell.text).collect()
}

fn weighted(id: i64) -> Column {
    column(id, ColumnKind::Weighted { max_score: 10.0 })
}

/// The user's case: projects marked out of 10, out of 100 and out of 5, averaged into one mark out
/// of 10 that weighs 40 %, next to an exam weighing 60 %.
#[test]
fn a_group_is_the_mean_of_its_parts_each_on_its_own_scale() {
    let columns =
        [part(1, 10.0, 4), part(2, 100.0, 4), part(3, 5.0, 4), group(4, 40.0, 10.0), test(5, 60.0, 10.0), weighted(6)];
    // 8/10 = 0.8, 50/100 = 0.5, 4.5/5 = 0.9: mean 0.7333 → 7.33 out of 10
    // final: 40 % × 0.7333 + 60 % × 0.6 = 0.6533 → 6.53
    assert_eq!(texts(&columns, &["8", "50", "4,5", "", "6", ""]), ["8", "50", "4,5", "7.33", "6", "6.53"]);
}

/// A test or group that weighs nothing, and a bonus group, aren't waited for: the final grade stands without them.
#[test]
fn what_is_outside_the_hundred_is_not_missing_from_the_final_grade() {
    let bonus = ColumnKind::Group { weight: 10.0, max_score: 10.0, bonus: true, parts_hidden: false };
    let columns = [test(1, 100.0, 10.0), test(2, 0.0, 10.0), group(3, 0.0, 10.0), column(4, bonus), weighted(5)];
    assert_eq!(texts(&columns, &["6", "", "", "", ""])[4], "6");
}

/// The teacher's question: three drawings marked 10 out of 10, in a group out of 5, make full
/// marks, 5 out of 5.
#[test]
fn full_marks_in_every_part_are_full_marks_in_a_group_out_of_another_maximum() {
    let columns = [part(1, 10.0, 4), part(2, 10.0, 4), part(3, 10.0, 4), group(4, 100.0, 5.0), weighted(5)];
    assert_eq!(texts(&columns, &["10", "10", "10", "", ""]), ["10", "10", "10", "5", "10"]);
}

/// The teacher's harder case: 1 out of 2, 30 out of 100 and 7 out of 10, in a group out of 11.
/// Each part counts the same, whatever its maximum (the teacher's choice): 0.5, 0.3 and 0.7 make
/// 0.5, so 5.5 out of 11.
#[test]
fn parts_on_different_scales_count_the_same_in_a_group_out_of_eleven() {
    let columns = [part(1, 2.0, 4), part(2, 100.0, 4), part(3, 10.0, 4), group(4, 100.0, 11.0), weighted(5)];
    assert_eq!(texts(&columns, &["1", "30", "7", "", ""]), ["1", "30", "7", "5.5", "5"]);
}

#[test]
fn a_group_out_of_another_maximum_scales_the_mean_to_it() {
    let columns = [part(1, 10.0, 3), part(2, 20.0, 3), group(3, 100.0, 100.0)];
    // 0.6 and 0.9: mean 0.75 → 75 out of 100
    assert_eq!(texts(&columns, &["6", "18", ""])[2], "75");
}

#[test]
fn unmarked_parts_are_left_out_of_the_mean() {
    let columns = [part(1, 10.0, 3), part(2, 10.0, 3), group(3, 100.0, 10.0), weighted(4)];
    assert_eq!(texts(&columns, &["9", "", "", ""]), ["9", "", "9", "9"], "only the marked part counts so far");
    assert_eq!(texts(&columns, &["", "", "", ""]), ["", "", "", ""], "blank until a part is marked");
}

#[test]
fn an_invalid_part_score_is_marked_and_left_out() {
    let columns = [part(1, 10.0, 3), part(2, 10.0, 3), group(3, 100.0, 10.0)];
    let values: Vec<String> = ["11", "7", ""].iter().map(|value| (*value).to_owned()).collect();
    let cells = evaluate_row(&columns, &values);
    assert!(cells[0].is_invalid, "over the part's maximum");
    assert!(!cells[1].is_invalid);
    assert_eq!(cells[2].text, "7");
}

#[test]
fn parts_count_only_through_their_group() {
    // the part alone would make the final grade 10; through its 50 % group it adds 5
    let columns = [part(1, 10.0, 2), group(2, 50.0, 10.0), test(3, 50.0, 10.0), weighted(4)];
    assert_eq!(texts(&columns, &["10", "", "0", ""])[3], "5");
    assert_eq!(weight_total(&columns), 100.0, "a part has no weight of its own");
    assert!(weights_add_up(&columns));
}

#[test]
fn a_part_of_no_group_counts_nowhere() {
    let columns = [column(1, ColumnKind::Part { max_score: 10.0, group: None }), test(2, 100.0, 10.0), weighted(3)];
    assert_eq!(texts(&columns, &["10", "4", ""]), ["10", "4", "4"]);
}

#[test]
fn each_group_takes_only_its_own_parts() {
    let columns = [part(1, 10.0, 3), part(2, 10.0, 4), group(3, 50.0, 10.0), group(4, 50.0, 10.0)];
    assert_eq!(texts(&columns, &["2", "8", "", ""])[2..], ["2", "8"]);
}

#[test]
fn a_group_counts_as_a_test_in_the_average() {
    let average = column(4, ColumnKind::Average { max_score: 10.0 });
    let columns = [part(1, 10.0, 2), group(2, 0.0, 10.0), test(3, 0.0, 10.0), average];
    // the parts are not tests of their own: (group 6 + test 8) / 2 = 7
    assert_eq!(texts(&columns, &["6", "", "8", ""])[3], "7");
}

#[test]
fn a_bonus_group_counts_on_top_of_the_hundred() {
    let bonus = column(2, ColumnKind::Group { weight: 10.0, max_score: 10.0, bonus: true, parts_hidden: true });
    let columns = [part(1, 10.0, 2), bonus, test(3, 100.0, 10.0), weighted(4)];
    assert_eq!(texts(&columns, &["10", "", "5", ""])[3], "6", "5 plus a 10 % bonus");
    assert_eq!((weight_total(&columns), bonus_weight_total(&columns)), (100.0, 10.0));
    assert_eq!(texts(&columns, &["", "", "", ""])[1], "", "hiding the parts changes nothing in the marks");
}

#[test]
fn a_rounded_group_rounds_its_mean() {
    let round = column(4, ColumnKind::Round { source: Some(3), decimals: 0, up_from: 50 });
    let columns = [part(1, 10.0, 3), part(2, 10.0, 3), group(3, 100.0, 10.0), round];
    assert_eq!(texts(&columns, &["7", "8", "", ""])[2..], ["7.5", "8"]);
    assert_eq!(scale(&columns, &columns[3]), Some(10.0), "out of the group's maximum");
}

#[test]
fn a_group_passes_on_the_mark_it_shows() {
    let columns = [part(1, 3.0, 4), part(2, 3.0, 4), part(3, 3.0, 4), group(4, 100.0, 10.0)];
    // 1/3, 2/3, 1.5/3 → 0.5 exactly
    let values: Vec<String> = ["1", "2", "1,5", ""].iter().map(|value| (*value).to_owned()).collect();
    let cells = evaluate_row(&columns, &values);
    assert_eq!((cells[3].text.as_str(), cells[3].tone), ("5", Tone::Pass));
    assert_eq!(cells[0].tone, Tone::Fail, "1 out of 3 fails on the part's own scale");
}

#[test]
fn the_class_summary_counts_groups_through_the_final_grade() {
    let columns = [part(1, 10.0, 2), group(2, 100.0, 10.0), weighted(3)];
    let rows =
        vec![vec!["8".to_owned(), String::new(), String::new()], vec!["3".to_owned(), String::new(), String::new()]];
    let summary = grade_summary(&columns, &rows).unwrap();
    assert_eq!((summary.average, summary.passing, summary.failing), (5.5, 1, 1));
}

proptest! {
    /// Whatever the scales, a group's mark stays within its maximum and equals the mean of the
    /// parts' shares of theirs.
    #[test]
    fn a_group_is_always_the_mean_of_its_shares(
        parts in prop::collection::vec((1.0_f64..1000.0, 0.0_f64..=1.0), 1..6),
        group_max in 1.0_f64..1000.0,
    ) {
        let group_id = 100;
        let mut columns: Vec<Column> = (1..).zip(&parts).map(|(id, (max, _))| part(id, *max, group_id)).collect();
        columns.push(group(group_id, 100.0, group_max));
        let mut values: Vec<String> = parts.iter().map(|(max, share)| (max * share).to_string()).collect();
        values.push(String::new());
        let cells = evaluate_row(&columns, &values);
        let mean = parts.iter().map(|(_, share)| share).sum::<f64>() / parts.len() as f64 * group_max;
        let shown: f64 = cells.last().unwrap().text.parse().unwrap();
        prop_assert!((shown - mean).abs() <= 0.005 + 1e-9, "{shown} vs {mean}");
        prop_assert!(shown <= group_max + 0.005);
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:58.592331
+ Revised: 	2026/12/21 00:42:18.805930
*/

//! The number behind every cell of a row: the typed scores, the groups made of their parts, the
//! final grades and averages made of the tests and groups, and the roundings of any of those.

use super::numbers::{DISPLAY_DECIMALS, parse_number, round_from};
use super::shown_number;
use super::weights::FULL_WEIGHT;
use crate::gradebook::columns::ROUND_UP_FROM_RANGE;
use crate::gradebook::model::{Column, ColumnKind};

/// The number of every cell of a row, in four steps, each using the ones before: the typed scores
/// (tests and parts), the groups (from their parts), the final grades and averages (from the tests
/// and groups), and the roundings (of any of those).
pub(super) fn row_numbers(columns: &[Column], values: &[String]) -> Vec<Option<f64>> {
    let scores: Vec<Option<f64>> =
        columns.iter().zip(values).map(|(column, raw)| typed_score(column.kind, raw)).collect();
    let marked: Vec<Option<f64>> = columns
        .iter()
        .zip(&scores)
        .map(|(column, score)| match column.kind {
            ColumnKind::Group { max_score, .. } => group_mark(columns, &scores, column.id, max_score),
            _ => *score,
        })
        .collect();
    let marks: Vec<TestMark> = columns
        .iter()
        .zip(&marked)
        .filter_map(|(column, mark)| match column.kind {
            ColumnKind::Test { weight, max_score, bonus } | ColumnKind::Group { weight, max_score, bonus, .. } => {
                Some(TestMark { weight, fraction: mark.map(|mark| mark / max_score), bonus })
            }
            _ => None,
        })
        .collect();
    let first_pass: Vec<Option<f64>> = columns
        .iter()
        .zip(&marked)
        .map(|(column, mark)| match column.kind {
            ColumnKind::Weighted { max_score } => weighted(&marks, max_score),
            ColumnKind::Average { max_score } => average(&marks, max_score),
            _ => *mark,
        })
        .collect();
    rounded(columns, values, &first_pass)
}

/// `numbers` with the rounded columns filled in, each from its source's number and the pupil's own
/// place to round up from (in `values`) when they have one.
fn rounded(columns: &[Column], values: &[String], numbers: &[Option<f64>]) -> Vec<Option<f64>> {
    columns
        .iter()
        .zip(numbers)
        .zip(values)
        .map(|((column, number), raw)| match column.kind {
            ColumnKind::Round { source, decimals, up_from } => {
                let up_from = own_round_up_from(raw).unwrap_or(up_from);
                rounding_source(columns, numbers, source, decimals).map(|value| round_from(value, decimals, up_from))
            }
            _ => *number,
        })
        .collect()
}

/// The pupil's own place to round up from, in hundredths, from their row's value in a rounded
/// column; `None` when they follow the column's.
pub fn own_round_up_from(value: &str) -> Option<u8> {
    value.parse().ok().filter(|hundredths| ROUND_UP_FROM_RANGE.contains(hundredths))
}

/// A test's or part's typed score when it is a number within its maximum.
fn typed_score(kind: ColumnKind, raw: &str) -> Option<f64> {
    let (ColumnKind::Test { max_score, .. } | ColumnKind::Part { max_score, .. }) = kind else { return None };
    parse_number(raw).filter(|score| (0.0..=max_score).contains(score))
}

/// The mean of a group's marked parts, each as a share of its own maximum, out of the group's
/// `max_score`: 8/10 and 50/100 make 6.5 out of 10. Unmarked parts are left out, as the average
/// column leaves out unmarked tests, so the mark follows what has been marked so far. Blank until a
/// part is marked.
fn group_mark(columns: &[Column], scores: &[Option<f64>], group_id: i64, max_score: f64) -> Option<f64> {
    let fractions: Vec<f64> = columns
        .iter()
        .zip(scores)
        .filter_map(|(column, score)| match column.kind {
            ColumnKind::Part { max_score: part_max, group: Some(group) } if group == group_id => {
                score.map(|score| score / part_max)
            }
            _ => None,
        })
        .collect();
    if fractions.is_empty() {
        return None;
    }
    Some(fractions.iter().sum::<f64>() / fractions.len() as f64 * max_score)
}

/// One test's or group's contribution to a row: its weight, the mark as a share of its maximum (if
/// marked) and whether it is a bonus.
struct TestMark {
    weight: f64,
    fraction: Option<f64>,
    bonus: bool,
}

/// Ungraded tests count as 0, so the grade builds up as tests are marked. Bonus tests add on top,
/// but the grade never goes past its maximum. Blank until at least one test has a score.
fn weighted(marks: &[TestMark], max_score: f64) -> Option<f64> {
    if marks.iter().all(|mark| mark.fraction.is_none()) {
        return None;
    }
    let earned: f64 = marks.iter().map(|mark| mark.weight * mark.fraction.unwrap_or(0.0)).sum();
    Some((earned / FULL_WEIGHT * max_score).min(max_score))
}

/// Mean of the graded normal tests; ungraded and bonus tests are left out,
/// so extra credit can't pull the mean up or down.
fn average(marks: &[TestMark], max_score: f64) -> Option<f64> {
    let graded: Vec<f64> = marks.iter().filter(|mark| !mark.bonus).filter_map(|mark| mark.fraction).collect();
    if graded.is_empty() {
        return None;
    }
    Some(graded.iter().sum::<f64>() / graded.len() as f64 * max_score)
}

/// The number a rounded column rounds: its source's as the sheet shows it, so a 4.495 that shows as
/// 4.5 rounds as a 4.5, unless the exact one is higher (a mark never goes down for it). A column
/// that keeps as many decimals as the sheet shows, or more, rounds the exact number.
fn rounding_source(columns: &[Column], numbers: &[Option<f64>], source: Option<i64>, decimals: u8) -> Option<f64> {
    let index = columns.iter().position(|column| Some(column.id) == source)?;
    let exact = numbers[index]?;
    if decimals >= DISPLAY_DECIMALS {
        return Some(exact);
    }
    shown_number(columns[index].kind, Some(exact)).map(|shown| shown.max(exact))
}

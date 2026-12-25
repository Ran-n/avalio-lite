/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:54.047841
+ Revised: 	2026/12/25 03:49:54.024281
*/

//! Grade calculation: the number, the text and the tone of every cell in a row, and a class's summary. Pure
//! functions over the model, with no database. Reading and rounding numbers is in `numbers`, how the
//! weights add up in `weights`, the number behind each cell in `marks`.

mod marks;
mod measure;
mod numbers;
mod weights;
mod year;

use super::model::{Column, ColumnKind};
use marks::row_numbers;

pub use marks::own_round_up_from;
pub use measure::{Measure, Rounding};
pub use numbers::{DISPLAY_DECIMALS, format_number, parse_number, round_from, round_to};
use weights::counts_in_the_hundred;
pub use weights::{
    FULL_WEIGHT, bonus_weight_total, depends_on_weights, format_weight_total, grades_are_provisional, weight_total,
    weights_add_up,
};
pub use year::{
    AfterFail, AfterPass, EvaluationResult, EvaluationWeights, WeightProblem, Year, YearRules, evaluation_weights,
    year_of,
};

/// A mark passes at half of its scale (5 out of 10).
const PASS_FRACTION: f64 = 0.5;

/// Whether a numeric cell is a pass or a fail; `Neutral` for text and empty cells.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Neutral,
    Pass,
    Fail,
}

/// What a cell shows. `is_invalid` marks a typed test score that isn't a number in range.
#[derive(Debug, Clone, PartialEq)]
pub struct Evaluated {
    pub text: String,
    pub is_invalid: bool,
    pub tone: Tone,
}

/// The class at a glance, from its first final grade column. The average is the final grade's; who
/// passes is judged by `standing`.
#[derive(Debug, Clone, PartialEq)]
pub struct GradeSummary {
    pub average: f64,
    pub passing: usize,
    pub failing: usize,
    /// of those passing, the ones who pass only thanks to the rounding (`passes_by_rounding`)
    pub by_rounding: usize,
}

/// Whether a pupil passes the class, by the grade `standing` judges.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Standing {
    Passing,
    Failing,
}

/// How one row's final grade tells a pass from a fail: by the first rounding of the class's first final
/// grade when there is one (a 4.5 rounded up from 0.6 is a 4, so it fails), from the pupil's own place
/// when they have one, otherwise by that final grade as it shows. `None` without a final grade column.
pub(crate) fn final_measure(columns: &[Column], values: &[String]) -> Option<Measure> {
    let (index, max_score) = final_grade(columns)?;
    let rounding = rounding_of(columns, index).and_then(|rounded| match columns[rounded].kind {
        ColumnKind::Round { decimals, up_from, .. } => {
            Some(Rounding { decimals, up_from: own_round_up_from(&values[rounded]).unwrap_or(up_from) })
        }
        _ => None,
    });
    Some(Measure { max_score, rounding })
}

/// The class's first final grade column, its index and maximum.
fn final_grade(columns: &[Column]) -> Option<(usize, f64)> {
    columns.iter().enumerate().find_map(|(index, column)| match column.kind {
        ColumnKind::Weighted { max_score } => Some((index, max_score)),
        _ => None,
    })
}

/// What the class's first final grade is out of; `None` without a final grade column.
pub(crate) fn final_max_score(columns: &[Column]) -> Option<f64> {
    final_grade(columns).map(|(_, max_score)| max_score)
}

/// One row's exact final grade, before any rounding, as a share of its maximum.
pub(crate) fn final_share(columns: &[Column], values: &[String]) -> Option<f64> {
    let (index, max_score) = final_grade(columns)?;
    row_numbers(columns, values)[index].map(|grade| grade / max_score)
}

/// Whether every normal test and group that weighs something has a mark in some row, so nobody's
/// final grade is still low only because a test hasn't been marked for anyone. False with no such
/// test.
pub(crate) fn is_marked(columns: &[Column], rows: &[&[String]]) -> bool {
    let numbers: Vec<Vec<Option<f64>>> = rows.iter().map(|values| row_numbers(columns, values)).collect();
    let mut counted = columns.iter().enumerate().filter(|(_, column)| counts_in_the_hundred(column)).peekable();
    counted.peek().is_some() && counted.all(|(index, _)| numbers.iter().any(|row| row[index].is_some()))
}

/// The first column rounding the one at `index`.
fn rounding_of(columns: &[Column], index: usize) -> Option<usize> {
    let rounded = columns[index].id;
    columns.iter().position(|column| matches!(column.kind, ColumnKind::Round { source, .. } if source == Some(rounded)))
}

/// Whether the class has a grade to tell who passes by: a final grade column.
pub fn judges_standing(columns: &[Column]) -> bool {
    final_grade(columns).is_some()
}

/// Whether one row passes, by `final_measure`; `None` when the class has no final grade column or
/// the pupil has no grade yet.
pub fn standing(columns: &[Column], values: &[String]) -> Option<Standing> {
    let share = final_share(columns, values)?;
    final_measure(columns, values).map(|measure| measure.standing(share))
}

/// Whether the class rounds its final grade, so that someone could pass thanks to it.
pub fn rounds_final_grade(columns: &[Column]) -> bool {
    final_grade(columns).is_some_and(|(index, _)| rounding_of(columns, index).is_some())
}

/// Whether one row passes only thanks to the rounding: the final grade, as it shows, fails, and its
/// rounding passes (a rose pill beside a green one).
pub fn passes_by_rounding(columns: &[Column], values: &[String]) -> bool {
    let judged = final_share(columns, values).zip(final_measure(columns, values));
    judged.is_some_and(|(share, measure)| rounded_into_a_pass(share, measure))
}

fn rounded_into_a_pass(share: f64, measure: Measure) -> bool {
    let shown = Measure { rounding: None, ..measure };
    shown.standing(share) == Standing::Failing && measure.standing(share) == Standing::Passing
}

/// `None` when the class has no final grade column or nobody has a final grade yet.
pub fn grade_summary(columns: &[Column], rows: &[Vec<String>]) -> Option<GradeSummary> {
    let grades: Vec<(f64, Measure)> =
        rows.iter().filter_map(|values| final_share(columns, values).zip(final_measure(columns, values))).collect();
    if grades.is_empty() {
        return None;
    }
    let passing = grades.iter().filter(|(share, measure)| measure.standing(*share) == Standing::Passing).count();
    Some(GradeSummary {
        average: grades.iter().map(|(share, measure)| share * measure.max_score).sum::<f64>() / grades.len() as f64,
        passing,
        failing: grades.len() - passing,
        by_rounding: grades.iter().filter(|(share, measure)| rounded_into_a_pass(*share, *measure)).count(),
    })
}

/// Calculates every cell of one row from the typed values (one per column, in order).
pub fn evaluate_row(columns: &[Column], values: &[String]) -> Vec<Evaluated> {
    let numbers = row_numbers(columns, values);
    columns
        .iter()
        .zip(values)
        .zip(&numbers)
        .map(|((column, raw), number)| {
            let tone = tone(shown_number(column.kind, *number), scale(columns, column));
            display(column.kind, raw, *number, tone)
        })
        .collect()
}

/// The maximum a column's numbers are measured against; a rounded column uses its source's.
pub fn scale(columns: &[Column], column: &Column) -> Option<f64> {
    match column.kind {
        ColumnKind::FirstName | ColumnKind::Surname | ColumnKind::Info => None,
        ColumnKind::Test { max_score, .. }
        | ColumnKind::Group { max_score, .. }
        | ColumnKind::Part { max_score, .. }
        | ColumnKind::Weighted { max_score }
        | ColumnKind::Average { max_score } => Some(max_score),
        ColumnKind::Round { source, .. } => {
            let source = columns.iter().find(|candidate| Some(candidate.id) == source)?;
            source.kind.can_be_rounded().then(|| scale(columns, source)).flatten()
        }
    }
}

/// The number as the cell shows it, which is what passes or fails: a final grade of 4.996 shows
/// as 5, so it passes. Typed scores show as typed, and rounded columns are rounded already.
fn shown_number(kind: ColumnKind, number: Option<f64>) -> Option<f64> {
    match kind {
        ColumnKind::Group { .. } | ColumnKind::Weighted { .. } | ColumnKind::Average { .. } => {
            number.map(|value| round_to(value, DISPLAY_DECIMALS))
        }
        _ => number,
    }
}

/// Whether a number out of `max_score` is a pass.
pub fn passes(value: f64, max_score: f64) -> bool {
    value >= max_score * PASS_FRACTION
}

fn tone(number: Option<f64>, scale: Option<f64>) -> Tone {
    match (number, scale) {
        (Some(value), Some(max)) if passes(value, max) => Tone::Pass,
        (Some(_), Some(_)) => Tone::Fail,
        _ => Tone::Neutral,
    }
}

fn display(kind: ColumnKind, raw: &str, number: Option<f64>, tone: Tone) -> Evaluated {
    let (text, is_invalid) = match kind {
        // names and notes show as they are, never read as numbers
        ColumnKind::FirstName | ColumnKind::Surname | ColumnKind::Info => (raw.to_owned(), false),
        ColumnKind::Test { .. } | ColumnKind::Part { .. } => {
            (raw.to_owned(), !raw.trim().is_empty() && number.is_none())
        }
        ColumnKind::Round { decimals, .. } => {
            (number.map(|value| format!("{value:.*}", usize::from(decimals))).unwrap_or_default(), false)
        }
        ColumnKind::Group { .. } | ColumnKind::Weighted { .. } | ColumnKind::Average { .. } => {
            (number.map(format_number).unwrap_or_default(), false)
        }
    };
    Evaluated { text, is_invalid, tone }
}

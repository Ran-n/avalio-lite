/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:54.047841
+ Revised: 	2026/12/07 15:50:54.953081
*/

//! Grade calculation: the number, the text and the tone of every cell in a row, and a class's summary. Pure
//! functions over the model, with no database. Reading and rounding numbers is in `numbers`, how the
//! weights add up in `weights`, the number behind each cell in `marks`.

mod marks;
mod numbers;
mod weights;

use super::model::{Column, ColumnKind};
use marks::row_numbers;

pub use numbers::{DISPLAY_DECIMALS, format_number, parse_number, round_from, round_to};
pub use weights::{
    FULL_WEIGHT, bonus_weight_total, depends_on_weights, grades_are_provisional, weight_total, weights_add_up,
};

/// A mark passes at half of its scale (5 out of 10).
pub const PASS_FRACTION: f64 = 0.5;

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

/// The class at a glance, from its first final grade column.
#[derive(Debug, Clone, PartialEq)]
pub struct GradeSummary {
    pub average: f64,
    pub passing: usize,
    pub failing: usize,
}

/// `None` when the class has no final grade column or nobody has a final grade yet.
pub fn grade_summary(columns: &[Column], rows: &[Vec<String>]) -> Option<GradeSummary> {
    let (index, max_score) = columns.iter().enumerate().find_map(|(index, column)| match column.kind {
        ColumnKind::Weighted { max_score } => Some((index, max_score)),
        _ => None,
    })?;
    let grades: Vec<f64> = rows.iter().filter_map(|values| row_numbers(columns, values)[index]).collect();
    if grades.is_empty() {
        return None;
    }
    let passing = grades.iter().filter(|grade| passes(round_to(**grade, DISPLAY_DECIMALS), max_score)).count();
    Some(GradeSummary {
        average: grades.iter().sum::<f64>() / grades.len() as f64,
        passing,
        failing: grades.len() - passing,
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

fn passes(value: f64, max_score: f64) -> bool {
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

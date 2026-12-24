/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/25 09:12:05.667334
+ Revised: 	2026/12/24 23:02:21.435806
*/

//! What one pupil is shown of a class: their own marks and grades, and nothing else. Info columns
//! are left out (they hold the teacher's notes), and so is a typed score that isn't a valid mark.
//! `avalio-lite-ui-pupil-view` wires the view, which covers the whole window while a pupil is at the computer.

use avalio_lite_gradebook::compute::{
    DISPLAY_DECIMALS, Standing, Tone, depends_on_weights, evaluate_row, format_number, round_to, scale, weights_add_up,
};
use avalio_lite_gradebook::model::{Column, ColumnKind, ColumnTitles, ColumnType, Sheet};
use avalio_lite_gradebook::year::ClassYear;

/// A test's or group's share of the final grade; a bonus one's counts on top of the others' 100 %.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Weight {
    pub percent: f64,
    pub bonus: bool,
}

/// One mark or grade as its pupil sees it.
#[derive(Debug, Clone, PartialEq)]
pub struct Grade {
    pub title: String,
    /// The mark as the sheet shows it; empty when there is none yet.
    pub text: String,
    /// Calculated rather than typed, so it is shown with the language's decimal separator.
    pub computed: bool,
    /// What the mark is out of; `None` for a rounded column that rounds nothing yet.
    pub max_score: Option<f64>,
    /// `None` for a calculated grade other than a group, and for a part (it counts through its group).
    pub weight: Option<Weight>,
    pub tone: Tone,
    /// A final grade while the tests' weights don't add up to 100 %.
    pub provisional: bool,
    /// Fails though the number reads as a pass, held back by an evaluation that must be passed.
    pub fails_anyway: bool,
}

/// The marks and grades of `pupil_id`, in sheet order; `None` when they aren't in the class.
pub fn pupil_grades(sheet: &Sheet, pupil_id: i64) -> Option<Vec<Grade>> {
    let row = sheet.rows.iter().find(|row| row.pupil.id == pupil_id)?;
    let complete = weights_add_up(&sheet.columns);
    let grades = evaluate_row(&sheet.columns, &row.values)
        .into_iter()
        .zip(&sheet.columns)
        .filter(|(_, column)| is_grade(column.kind))
        .map(|(cell, column)| Grade {
            title: column.title.clone(),
            text: if cell.is_invalid { String::new() } else { cell.text.trim().to_owned() },
            computed: column.kind.is_computed(),
            max_score: scale(&sheet.columns, column),
            weight: weight(column),
            tone: cell.tone,
            provisional: !complete && depends_on_weights(&sheet.columns, column),
            fails_anyway: false,
        })
        .collect();
    Some(grades)
}

/// The year of `pupil_id`: what each evaluation counts as, after any resit, the year's grade and its
/// rounding, named by `titles`; `None` when they aren't in the class.
pub fn pupil_year(year: &ClassYear, pupil_id: i64, titles: impl ColumnTitles) -> Option<Vec<Grade>> {
    let row = year.rows.iter().find(|row| row.pupil.id == pupil_id)?;
    let evaluations = year.evaluations.iter().enumerate().map(|(index, evaluation)| {
        let share = row.year.evaluations[index];
        let grade = share.zip(evaluation.max_score).map(|(share, max_score)| share * max_score);
        Grade {
            title: titles.evaluation_name(&evaluation.evaluation),
            text: grade.map(shown).unwrap_or_default(),
            computed: true,
            max_score: evaluation.max_score,
            weight: Some(Weight { percent: round_to(evaluation.weight, 1), bonus: false }),
            tone: tone(row.year.standings[index]),
            provisional: evaluation.provisional,
            fails_anyway: false,
        }
    });
    let rules = &year.settings.rules;
    let of_the_year = |column_type, text: Option<String>| Grade {
        title: titles.default_title(column_type, 1),
        text: text.unwrap_or_default(),
        computed: true,
        max_score: Some(rules.max_score),
        weight: None,
        tone: tone(row.year.standing),
        provisional: row.year.provisional,
        fails_anyway: row.fails_despite_grade(rules.max_score),
    };
    let decimals = usize::from(rules.decimals);
    let finals = [
        of_the_year(ColumnType::Weighted, row.year.grade.map(shown)),
        of_the_year(ColumnType::Round, row.year.rounded.map(|rounded| format!("{rounded:.decimals$}"))),
    ];
    Some(evaluations.chain(finals).collect())
}

/// A calculated grade as the sheet shows it.
fn shown(grade: f64) -> String {
    format_number(round_to(grade, DISPLAY_DECIMALS))
}

fn tone(standing: Option<Standing>) -> Tone {
    match standing {
        Some(Standing::Passing) => Tone::Pass,
        Some(Standing::Failing) => Tone::Fail,
        None => Tone::Neutral,
    }
}

/// The columns a pupil sees. Listed one by one, so a new kind has to be decided on here.
fn is_grade(kind: ColumnKind) -> bool {
    match kind {
        ColumnKind::Test { .. }
        | ColumnKind::Group { .. }
        | ColumnKind::Part { .. }
        | ColumnKind::Weighted { .. }
        | ColumnKind::Average { .. }
        | ColumnKind::Round { .. } => true,
        ColumnKind::FirstName | ColumnKind::Surname | ColumnKind::Info => false,
    }
}

fn weight(column: &Column) -> Option<Weight> {
    match column.kind {
        ColumnKind::Test { weight, bonus, .. } | ColumnKind::Group { weight, bonus, .. } => {
            Some(Weight { percent: weight, bonus })
        }
        _ => None,
    }
}

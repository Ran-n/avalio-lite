/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.311379
+ Revised: 	2026/12/24 23:02:20.044831
*/

//! A class's year: every evaluation's final grade side by side, with resits and the year exam, and the
//! year's grade they make. Read here from the evaluations' sheets; the calculation is in
//! `compute::year_of`, and changing the settings and the typed marks in `settings`.

mod settings;

use std::collections::HashMap;

use rusqlite::Connection;

use super::compute::{
    DISPLAY_DECIMALS, EvaluationResult, GradeSummary, Measure, Standing, WeightProblem, Year, YearRules,
    evaluation_weights, final_max_score, final_measure, final_share, grades_are_provisional, is_marked, parse_number,
    passes, round_to, year_of,
};
use super::evaluations::list_evaluations;
use super::model::{Evaluation, Pupil, Sheet};
use super::pupils::list_class_pupils;
use super::sheet::load_sheet;
use avalio_lite_error::Result;

pub use settings::{
    AFTER_FAIL, AFTER_PASS, YearSettings, copy_year, copy_year_marks, set_after_fail, set_after_pass,
    set_evaluation_weight, set_must_pass, set_resit, set_resits_shown, set_year_decimals, set_year_exam,
    set_year_max_score, set_year_round_up_from, year_settings,
};

/// How an evaluation without a final grade column is judged: it has neither grades nor resits, so nothing is.
const UNGRADED: Measure = Measure { max_score: 10.0, rounding: None };

/// One evaluation as the year's sheet heads its column.
#[derive(Debug, Clone, PartialEq)]
pub struct YearEvaluation {
    pub evaluation: Evaluation,
    /// what its final grade is out of; `None` when its sheet has no final grade column
    pub max_score: Option<f64>,
    /// what the teacher typed, in %; `None` for an equal share of what the others leave
    pub typed_weight: Option<f64>,
    /// what it counts, in %
    pub weight: f64,
    pub must_pass: bool,
    /// every test in it has been marked for someone, so it counts towards the year
    pub finished: bool,
    /// its grades may still change: it isn't finished, or its tests' weights don't add up to 100 %
    pub provisional: bool,
}

/// One pupil's row of the year's sheet. The typed marks are kept as typed, and one that isn't a
/// number in range counts nowhere.
#[derive(Debug, Clone, PartialEq)]
pub struct YearRow {
    pub pupil: Pupil,
    /// each evaluation's own final grade, out of its maximum, before any resit
    pub grades: Vec<Option<f64>>,
    pub standings: Vec<Option<Standing>>,
    pub resits: Vec<String>,
    pub exam: String,
    pub year: Year,
}

#[derive(Debug, Clone, PartialEq)]
pub struct ClassYear {
    pub evaluations: Vec<YearEvaluation>,
    pub settings: YearSettings,
    /// why the evaluations' weights can't be graded by yet
    pub weight_problem: Option<WeightProblem>,
    pub rows: Vec<YearRow>,
}

impl YearRow {
    /// Passes only thanks to the rounding: the year's grade, as it shows, is under half.
    pub fn passes_by_rounding(&self, max_score: f64) -> bool {
        self.year.standing == Some(Standing::Passing)
            && self.year.grade.is_some_and(|grade| !passes(round_to(grade, DISPLAY_DECIMALS), max_score))
    }

    /// Fails though the rounded grade reads as a pass, held back by an evaluation that must be passed.
    pub fn fails_despite_grade(&self, max_score: f64) -> bool {
        self.year.standing == Some(Standing::Failing)
            && self.year.rounded.is_some_and(|rounded| passes(rounded, max_score))
    }
}

impl ClassYear {
    /// The class at a glance by the year's grade; `None` while nobody has one.
    pub fn summary(&self) -> Option<GradeSummary> {
        let grades: Vec<f64> = self.rows.iter().filter_map(|row| row.year.grade).collect();
        if grades.is_empty() {
            return None;
        }
        let standing = |wanted| self.rows.iter().filter(|row| row.year.standing == Some(wanted)).count();
        let max_score = self.settings.rules.max_score;
        Some(GradeSummary {
            average: grades.iter().sum::<f64>() / grades.len() as f64,
            passing: standing(Standing::Passing),
            failing: standing(Standing::Failing),
            by_rounding: self.rows.iter().filter(|row| row.passes_by_rounding(max_score)).count(),
        })
    }
}

/// What a class's evaluations store for the year besides their sheets.
struct Stored {
    evaluation: Evaluation,
    weight: Option<f64>,
    must_pass: bool,
    sheet: Sheet,
    resits: HashMap<i64, String>,
}

pub fn load_year(connection: &Connection, class_id: i64) -> Result<ClassYear> {
    let settings = year_settings(connection, class_id)?;
    let stored = list_evaluations(connection, class_id)?
        .into_iter()
        .map(|evaluation| load_stored(connection, evaluation))
        .collect::<Result<Vec<_>>>()?;
    let mut exams = settings::year_exams(connection, class_id)?;
    let weights = evaluation_weights(&stored.iter().map(|stored| stored.weight).collect::<Vec<_>>());
    let evaluations: Vec<YearEvaluation> =
        stored.iter().zip(&weights.each).map(|(stored, weight)| heading(stored, *weight)).collect();
    // weights that don't add up, or an evaluation not settled yet, make only provisional grades
    let provisional = weights.problem.is_some() || evaluations.iter().any(|evaluation| evaluation.provisional);
    let rows = list_class_pupils(connection, class_id)?
        .into_iter()
        .enumerate()
        .map(|(index, pupil)| {
            let exam = exams.remove(&pupil.id).unwrap_or_default();
            let mut row = year_row((index, pupil), (&stored, &evaluations), exam, &settings.rules);
            row.year.provisional |= provisional;
            row
        })
        .collect();
    Ok(ClassYear { evaluations, settings, weight_problem: weights.problem, rows })
}

fn load_stored(connection: &Connection, evaluation: Evaluation) -> Result<Stored> {
    let (weight, must_pass) = settings::counting(connection, evaluation.id)?;
    let sheet = load_sheet(connection, evaluation.id)?;
    let resits = settings::resits(connection, evaluation.id)?;
    Ok(Stored { evaluation, weight, must_pass, sheet, resits })
}

fn heading(stored: &Stored, weight: f64) -> YearEvaluation {
    let values: Vec<&[String]> = stored.sheet.rows.iter().map(|row| row.values.as_slice()).collect();
    let finished = is_marked(&stored.sheet.columns, &values);
    YearEvaluation {
        evaluation: stored.evaluation.clone(),
        max_score: final_max_score(&stored.sheet.columns),
        typed_weight: stored.weight,
        weight,
        must_pass: stored.must_pass,
        finished,
        provisional: !finished || grades_are_provisional(&stored.sheet.columns),
    }
}

/// The row of the pupil at `index`, who has that place in every evaluation's sheet: they all list the
/// class's pupils in its order.
fn year_row(
    (index, pupil): (usize, Pupil),
    (stored, evaluations): (&[Stored], &[YearEvaluation]),
    exam: String,
    rules: &YearRules,
) -> YearRow {
    let resits: Vec<String> =
        stored.iter().map(|stored| stored.resits.get(&pupil.id).cloned().unwrap_or_default()).collect();
    let results: Vec<EvaluationResult> = stored
        .iter()
        .zip(evaluations)
        .zip(&resits)
        .map(|((stored, evaluation), resit)| {
            let (columns, values) = (&stored.sheet.columns, &stored.sheet.rows[index].values);
            EvaluationResult {
                grade: final_share(columns, values),
                measure: final_measure(columns, values).unwrap_or(UNGRADED),
                resit: evaluation.max_score.and_then(|max| typed_share(resit, max)),
                weight: evaluation.weight,
                must_pass: evaluation.must_pass,
                finished: evaluation.finished,
            }
        })
        .collect();
    let grades = results
        .iter()
        .zip(evaluations)
        .map(|(result, evaluation)| Some(result.grade? * evaluation.max_score?))
        .collect();
    YearRow {
        pupil,
        grades,
        standings: results.iter().map(|result| result.grade.map(|grade| result.measure.standing(grade))).collect(),
        resits,
        year: year_of(&results, typed_share(&exam, rules.max_score), rules),
        exam,
    }
}

/// A typed mark as a share of `max`; `None` when it is empty or not a number from 0 to `max`.
pub fn typed_share(text: &str, max: f64) -> Option<f64> {
    parse_number(text).filter(|mark| (0.0..=max).contains(mark)).map(|mark| mark / max)
}

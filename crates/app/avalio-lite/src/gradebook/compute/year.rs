/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.027042
+ Revised: 	2026/12/23 19:51:50.319953
*/

//! The year's grade: the mean of a class's evaluations, with resits, the year exam and the
//! evaluations that must be passed. Pure functions over one pupil's grades; an evaluation's own final
//! grade is worked out in the parent module.
//!
//! Grades are shares of their maximum here (0.65 for 6.5 out of 10), since evaluations may be marked
//! out of different maximums.

use super::numbers::{DISPLAY_DECIMALS, round_from, round_to};
use super::weights::{FULL_WEIGHT, WEIGHT_TOLERANCE};
use super::{PASS_FRACTION, Standing, passes};

/// What counts when a pupil who had failed takes a resit or the year exam.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AfterFail {
    /// the new mark, also when it is lower
    #[default]
    NewMark,
    Higher,
    Average,
    /// the higher, but the new mark lifts the grade to a bare pass at most
    HigherUpToPass,
}

/// What counts when a pupil who had passed takes one for a better grade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AfterPass {
    #[default]
    Higher,
    /// the new mark, also when it is lower
    NewMark,
    Average,
}

/// How a class works out its year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearRules {
    /// what the year's grade is out of
    pub max_score: f64,
    /// the rounded grade's decimals, and where it rounds up from in hundredths of its last place
    pub decimals: u8,
    pub up_from: u8,
    pub after_fail: AfterFail,
    pub after_pass: AfterPass,
}

/// What each evaluation of a class counts, in %, and what is wrong with it.
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluationWeights {
    pub each: Vec<f64>,
    pub problem: Option<WeightProblem>,
}

/// Why the evaluations' weights can't be graded by, with what the typed ones add up to.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum WeightProblem {
    /// every evaluation has a weight, and they don't make 100 %
    NotTheHundred(f64),
    /// the typed weights leave nothing for the evaluations without one
    NothingLeft(f64),
}

/// The weights of a class's evaluations from those typed: one without a weight takes an equal share of
/// what the typed ones leave of the 100 %, so with none typed they all count the same.
pub fn evaluation_weights(typed: &[Option<f64>]) -> EvaluationWeights {
    let total: f64 = typed.iter().flatten().sum();
    let sharing = typed.iter().filter(|weight| weight.is_none()).count();
    let rest = (FULL_WEIGHT - total).max(0.0);
    let is_full = (FULL_WEIGHT - total).abs() < WEIGHT_TOLERANCE;
    let problem = if sharing == 0 {
        (!is_full).then_some(WeightProblem::NotTheHundred(total))
    } else {
        (is_full || total > FULL_WEIGHT).then_some(WeightProblem::NothingLeft(total))
    };
    EvaluationWeights { each: typed.iter().map(|weight| weight.unwrap_or(rest / sharing as f64)).collect(), problem }
}

/// One pupil's evaluation, as the year sees it.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct EvaluationResult {
    /// the exact final grade; `None` while there is none
    pub grade: Option<f64>,
    /// whether the pupil passes the evaluation on its own sheet, where its rounding may decide
    pub standing: Option<Standing>,
    pub resit: Option<f64>,
    /// what it counts next to the others, in %
    pub weight: f64,
    pub must_pass: bool,
    /// every test of the evaluation has been marked for someone (see `year_of`)
    pub finished: bool,
}

/// One pupil's year.
#[derive(Debug, Clone, PartialEq)]
pub struct Year {
    /// what each evaluation counts as, after its resit
    pub evaluations: Vec<Option<f64>>,
    /// whether each evaluation is passed, after its resit
    pub standings: Vec<Option<Standing>>,
    /// the year's grade and its rounding, out of `YearRules::max_score`
    pub grade: Option<f64>,
    pub rounded: Option<f64>,
    pub standing: Option<Standing>,
    /// some evaluation is still missing from the grade
    pub provisional: bool,
    /// failed before the year exam, which decides who the exam is for
    pub failed_before_exam: bool,
}

/// Works out a pupil's year. The mean takes the evaluations finished so far that the pupil has a
/// grade in, each by its weight: an evaluation half marked would pull every grade down, since its
/// unmarked tests count as 0. A pupil fails with a grade under half, by the rounded one, or with an
/// evaluation failed that must be passed, until the year exam decides.
pub fn year_of(results: &[EvaluationResult], exam: Option<f64>, rules: &YearRules) -> Year {
    let settled: Vec<Settled> = results.iter().map(|result| settle(result, rules)).collect();
    let mean = mean(results, &settled);
    let must_failed = results
        .iter()
        .zip(&settled)
        .any(|(result, settled)| result.must_pass && result.finished && settled.standing == Some(Standing::Failing));
    let so_far = mean.map(|mean| match year_standing(mean, rules) {
        Standing::Passing if !must_failed => Standing::Passing,
        _ => Standing::Failing,
    });
    let share = match (mean, exam) {
        (Some(mean), Some(exam)) => Some(combined((mean, so_far), exam, rules)),
        (mean, exam) => mean.or(exam),
    };
    // a pupil held back by one evaluation has to pass the exam itself: their mean may be a pass already
    let held_back = must_failed && exam.is_none_or(|exam| exam < PASS_FRACTION);
    Year {
        evaluations: settled.iter().map(|settled| settled.grade).collect(),
        standings: settled.iter().map(|settled| settled.standing).collect(),
        grade: share.map(|share| share * rules.max_score),
        rounded: share.map(|share| rounded(share, rules)),
        standing: share.map(|share| if held_back { Standing::Failing } else { year_standing(share, rules) }),
        provisional: results
            .iter()
            .any(|result| !result.finished || (result.grade.is_none() && result.resit.is_none())),
        failed_before_exam: so_far == Some(Standing::Failing),
    }
}

/// An evaluation once its resit is taken into account.
struct Settled {
    grade: Option<f64>,
    standing: Option<Standing>,
}

fn settle(result: &EvaluationResult, rules: &YearRules) -> Settled {
    match (result.grade, result.resit) {
        (Some(grade), Some(resit)) => {
            let counts = combined((grade, result.standing), resit, rules);
            // the resit changed nothing: the evaluation's own sheet, which may round, still says
            let same = (counts - grade).abs() < f64::EPSILON;
            let standing = if same { result.standing } else { Some(share_standing(counts)) };
            Settled { grade: Some(counts), standing }
        }
        (None, Some(resit)) => Settled { grade: Some(resit), standing: Some(share_standing(resit)) },
        (grade, None) => Settled { grade, standing: result.standing },
    }
}

/// What counts of the grade there was, passed or not, and the new mark.
fn combined((before, standing): (f64, Option<Standing>), new: f64, rules: &YearRules) -> f64 {
    let average = f64::midpoint(before, new);
    if standing == Some(Standing::Passing) {
        match rules.after_pass {
            AfterPass::Higher => before.max(new),
            AfterPass::NewMark => new,
            AfterPass::Average => average,
        }
    } else {
        match rules.after_fail {
            AfterFail::NewMark => new,
            AfterFail::Higher => before.max(new),
            AfterFail::Average => average,
            AfterFail::HigherUpToPass => before.max(new.min(PASS_FRACTION)),
        }
    }
}

/// The weighted mean of the finished evaluations with a grade; `None` with none of them, or when
/// those there are weigh nothing.
fn mean(results: &[EvaluationResult], settled: &[Settled]) -> Option<f64> {
    let counted = results.iter().zip(settled).filter(|(result, _)| result.finished);
    let (sum, weights) = counted
        .filter_map(|(result, settled)| Some((settled.grade?, result.weight)))
        .fold((0.0, 0.0), |(sum, weights), (grade, weight)| (sum + grade * weight, weights + weight));
    (weights > 0.0).then(|| sum / weights)
}

/// The share as the rounded column shows it, from the two decimals the grade shows: a grade that
/// reads 4.50 rounds as 4.5 (as an evaluation's rounded column does).
fn rounded(share: f64, rules: &YearRules) -> f64 {
    let exact = share * rules.max_score;
    let shown = if rules.decimals < DISPLAY_DECIMALS { round_to(exact, DISPLAY_DECIMALS).max(exact) } else { exact };
    round_from(shown, rules.decimals, rules.up_from)
}

/// Whether a share of the year's maximum passes, by the rounded grade.
fn year_standing(share: f64, rules: &YearRules) -> Standing {
    standing_at(rounded(share, rules), rules.max_score)
}

/// Whether a share passes as it shows out of 10, so 4.996 (shown 5) does.
fn share_standing(share: f64) -> Standing {
    standing_at(round_to(share * 10.0, DISPLAY_DECIMALS), 10.0)
}

fn standing_at(grade: f64, max_score: f64) -> Standing {
    if passes(grade, max_score) { Standing::Passing } else { Standing::Failing }
}

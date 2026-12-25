/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.027042
+ Revised: 	2026/12/25 03:49:54.375282
*/

//! The year's grade: the mean of a class's evaluations, with resits, the year exam and the
//! evaluations that must be passed. Pure functions over one pupil's grades; an evaluation's own final
//! grade is worked out in the parent module.
//!
//! Grades are shares of their maximum here (0.65 for 6.5 out of 10), since evaluations may be marked
//! out of different maximums.

use super::measure::{Measure, Rounding};
use super::weights::{FULL_WEIGHT, WEIGHT_TOLERANCE};
use super::{PASS_FRACTION, Standing};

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

impl YearRules {
    /// The year's grade always passes by its rounding.
    fn measure(&self) -> Measure {
        let rounding = Rounding { decimals: self.decimals, up_from: self.up_from };
        Measure { max_score: self.max_score, rounding: Some(rounding) }
    }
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
    /// how its own sheet tells a pass from a fail for the pupil, before a resit and after it
    pub measure: Measure,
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
    let measure = rules.measure();
    let mean = mean(results, &settled);
    let must_failed = results
        .iter()
        .zip(&settled)
        .any(|(result, settled)| result.must_pass && result.finished && settled.standing == Some(Standing::Failing));
    let so_far = mean.map(|mean| match measure.standing(mean) {
        Standing::Passing if !must_failed => Standing::Passing,
        _ => Standing::Failing,
    });
    let share = match (mean, exam) {
        (Some(mean), Some(exam)) => Some(combined((mean, so_far), exam, (rules, &measure))),
        (mean, exam) => mean.or(exam),
    };
    // a pupil held back by one evaluation has to pass the exam itself: their mean may be a pass already
    let held_back = must_failed && exam.is_none_or(|exam| exam < PASS_FRACTION);
    Year {
        evaluations: settled.iter().map(|settled| settled.grade).collect(),
        standings: settled.iter().map(|settled| settled.standing).collect(),
        grade: share.map(|share| share * rules.max_score),
        rounded: share.map(|share| measure.judged(share)),
        standing: share.map(|share| if held_back { Standing::Failing } else { measure.standing(share) }),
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
    let standing = |grade| result.measure.standing(grade);
    let grade = match (result.grade, result.resit) {
        (Some(grade), Some(resit)) => Some(combined((grade, Some(standing(grade))), resit, (rules, &result.measure))),
        (grade, resit) => grade.or(resit),
    };
    Settled { grade, standing: grade.map(standing) }
}

/// What counts of the grade there was, passed or not, and the new mark, by the rules and what tells a pass.
fn combined((before, standing): (f64, Option<Standing>), new: f64, (rules, measure): (&YearRules, &Measure)) -> f64 {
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
            AfterFail::HigherUpToPass => before.max(new.min(measure.bare_pass())),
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

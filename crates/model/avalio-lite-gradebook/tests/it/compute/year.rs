/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.857182
+ Revised: 	2026/12/25 03:49:54.623046
*/

//! The year's grade: the mean of the evaluations, those that must be passed, resits and the year exam.

use proptest::prelude::*;

use avalio_lite_gradebook::compute::{
    AfterFail, AfterPass, EvaluationResult, Measure, Rounding, Standing, WeightProblem, Year, YearRules,
    evaluation_weights, year_of,
};

const RULES: YearRules = YearRules {
    max_score: 10.0,
    decimals: 0,
    up_from: 50,
    after_fail: AfterFail::NewMark,
    after_pass: AfterPass::Higher,
};

const UNROUNDED: Measure = Measure { max_score: 10.0, rounding: None };
/// Rounded to a whole mark, half up.
const ROUNDED: Measure = Measure { max_score: 10.0, rounding: Some(Rounding { decimals: 0, up_from: 50 }) };

/// A finished evaluation with this grade out of 10.
fn marked(grade: f64) -> EvaluationResult {
    EvaluationResult {
        grade: Some(grade / 10.0),
        measure: UNROUNDED,
        resit: None,
        weight: 100.0,
        must_pass: false,
        finished: true,
    }
}

fn with_resit(grade: f64, resit: f64) -> EvaluationResult {
    EvaluationResult { resit: Some(resit / 10.0), ..marked(grade) }
}

fn must_pass(grade: f64) -> EvaluationResult {
    EvaluationResult { must_pass: true, ..marked(grade) }
}

/// The year's grade to two decimals, and whether it is a pass.
fn outcome(year: &Year) -> (f64, bool) {
    let grade = (year.grade.unwrap() * 100.0).round() / 100.0;
    (grade, year.standing == Some(Standing::Passing))
}

fn year(results: &[EvaluationResult]) -> Year {
    year_of(results, None, &RULES)
}

#[test]
fn the_year_is_the_mean_of_however_many_evaluations_there_are() {
    assert_eq!(outcome(&year(&[marked(4.0), marked(6.0), marked(7.0)])), (5.67, true));
    assert_eq!(outcome(&year(&[marked(4.0), marked(6.0), marked(7.0), marked(9.0), marked(4.0)])), (6.0, true));
    assert_eq!(year(&[marked(4.0), marked(6.0), marked(7.0)]).rounded, Some(6.0));
}

#[test]
fn weights_change_what_each_evaluation_counts() {
    let weigh = |grade, weight| EvaluationResult { weight, ..marked(grade) };
    assert_eq!(outcome(&year(&[weigh(4.0, 30.0), weigh(6.0, 30.0), weigh(8.0, 40.0)])), (6.2, true));
    assert_eq!(year(&[weigh(4.0, 0.0)]).grade, None, "an evaluation that weighs nothing makes no grade");
}

#[test]
fn an_evaluation_not_finished_or_without_a_grade_stays_out_and_the_year_is_provisional() {
    let started = EvaluationResult { finished: false, ..marked(1.0) };
    let missing = EvaluationResult { grade: None, ..marked(0.0) };
    for third in [started, missing] {
        let year = year(&[marked(7.0), marked(8.0), third]);
        assert_eq!((outcome(&year), year.provisional), ((7.5, true), true));
    }
    assert!(!year(&[marked(7.0), marked(8.0)]).provisional);
    assert_eq!((year(&[missing]).grade, year(&[missing]).standing), (None, None));
}

#[test]
fn failing_an_evaluation_that_must_be_passed_fails_the_year() {
    assert_eq!(outcome(&year(&[marked(7.0), marked(7.0), must_pass(4.0)])), (6.0, false));
    assert_eq!(outcome(&year(&[marked(7.0), marked(7.0), must_pass(5.0)])), (6.33, true));
    let resat = EvaluationResult { resit: Some(0.6), ..must_pass(4.0) };
    assert_eq!(outcome(&year(&[marked(7.0), marked(7.0), resat])), (6.67, true), "its resit puts it right");
    let started = EvaluationResult { finished: false, ..must_pass(1.0) };
    assert_eq!(outcome(&year(&[marked(7.0), started])), (7.0, true), "not judged before it is finished");
}

#[test]
fn a_resit_after_a_fail_follows_its_rule() {
    let with = |after_fail, resit| {
        year_of(&[with_resit(3.0, resit)], None, &YearRules { after_fail, ..RULES }).evaluations[0].unwrap() * 10.0
    };
    let close = |left: f64, right: f64| assert!((left - right).abs() < 1e-9, "{left} is not {right}");
    close(with(AfterFail::NewMark, 7.0), 7.0);
    close(with(AfterFail::NewMark, 2.0), 2.0);
    close(with(AfterFail::Higher, 2.0), 3.0);
    close(with(AfterFail::Average, 7.0), 5.0);
    close(with(AfterFail::HigherUpToPass, 7.0), 5.0);
    close(with(AfterFail::HigherUpToPass, 2.0), 3.0);
}

#[test]
fn a_resit_after_a_pass_follows_its_own_rule() {
    let with = |after_pass| {
        year_of(&[with_resit(6.0, 4.0)], None, &YearRules { after_pass, ..RULES }).evaluations[0].unwrap() * 10.0
    };
    assert!((with(AfterPass::Higher) - 6.0).abs() < 1e-9, "a worse one takes nothing away");
    assert!((with(AfterPass::NewMark) - 4.0).abs() < 1e-9);
    assert!((with(AfterPass::Average) - 5.0).abs() < 1e-9);
}

#[test]
fn an_evaluation_passed_by_its_own_rounding_stays_passed_when_its_resit_changes_nothing() {
    let rounded_up = EvaluationResult { measure: ROUNDED, ..with_resit(4.6, 3.0) };
    assert_eq!(year(&[rounded_up]).standings, [Some(Standing::Passing)]);
}

#[test]
fn regression_a_better_resit_is_judged_by_the_evaluations_own_rounding() {
    // a 4.6 rounded to 5 passed; resat for 4.8, which was compared unrounded, it failed
    let standing = |measure, grade, resit| {
        let result = EvaluationResult { measure, must_pass: true, ..with_resit(grade, resit) };
        year(&[result]).standings[0]
    };
    assert_eq!(standing(ROUNDED, 4.6, 4.8), Some(Standing::Passing));
    assert_eq!(standing(ROUNDED, 4.0, 4.6), Some(Standing::Passing), "as a 4.6 on the sheet does");
    assert_eq!(standing(ROUNDED, 4.0, 4.4), Some(Standing::Failing));
    assert_eq!(standing(UNROUNDED, 4.0, 4.6), Some(Standing::Failing));
    let strict = Measure { rounding: Some(Rounding { decimals: 0, up_from: 90 }), ..UNROUNDED };
    assert_eq!(standing(strict, 4.0, 4.8), Some(Standing::Failing), "a rounding harder to reach counts too");
}

#[test]
fn regression_a_resit_just_under_half_of_100_fails_as_the_same_grade_does() {
    // 49.96 out of 100 was rounded on a scale of 10, to a 5
    let out_of_100 = Measure { max_score: 100.0, rounding: None };
    let resat = EvaluationResult { measure: out_of_100, ..with_resit(3.0, 4.996) };
    assert_eq!(year(&[resat]).standings, [Some(Standing::Failing)]);
    assert_eq!(
        year(&[EvaluationResult { resit: None, grade: Some(0.4996), ..resat }]).standings,
        [Some(Standing::Failing)]
    );
}

/// Out of 5 and rounded up from .60, half (2.5) rounds down to a 2: a resit capped there failed whatever its mark.
#[test]
fn regression_a_resit_up_to_a_bare_pass_passes_where_half_rounds_down() {
    let measure = Measure { max_score: 5.0, rounding: Some(Rounding { decimals: 0, up_from: 60 }) };
    let rules = YearRules { max_score: 5.0, up_from: 60, after_fail: AfterFail::HigherUpToPass, ..RULES };
    let resat = |resit| year_of(&[EvaluationResult { measure, ..with_resit(4.0, resit) }], None, &rules);
    let passed = resat(10.0);
    assert_eq!(passed.standings, [Some(Standing::Passing)]);
    assert!((passed.evaluations[0].unwrap() * 5.0 - 2.6).abs() < 1e-9, "{passed:?}");
    assert_eq!(resat(5.0).standings, [Some(Standing::Failing)], "a 2.5 is a 2, as on the sheet");
    let exam = year_of(&[EvaluationResult { measure, ..marked(4.0) }], Some(1.0), &rules);
    assert_eq!((exam.rounded, exam.standing), (Some(3.0), Some(Standing::Passing)));
}

proptest! {
    #[test]
    fn a_bare_pass_passes_and_a_new_mark_that_passes_reaches_it(
        max_score in 1.0f64..=100.0,
        rounding in proptest::option::of((0u8..=3, 1u8..=99)),
        new in 0.0f64..=1.0,
    ) {
        let measure = Measure { max_score, rounding: rounding.map(|(decimals, up_from)| Rounding { decimals, up_from }) };
        // a whole mark can be more than the maximum itself: out of 1.2 from .30, no grade rounds to a pass
        prop_assume!(measure.standing(1.0) == Standing::Passing);
        prop_assert_eq!(measure.standing(measure.bare_pass()), Standing::Passing);
        if measure.standing(new) == Standing::Passing {
            prop_assert_eq!(measure.standing(new.min(measure.bare_pass())), Standing::Passing);
        }
    }

    #[test]
    fn a_higher_resit_never_turns_a_pass_into_a_fail(
        grade in 0.0f64..=10.0,
        better in 0.0f64..=10.0,
        rounding in proptest::option::of((0u8..=3, 1u8..=99)),
        max_score in prop_oneof![Just(10.0), Just(5.0), Just(7.0), Just(100.0), Just(2.5)],
        after_fail in prop_oneof![
            Just(AfterFail::NewMark), Just(AfterFail::Higher), Just(AfterFail::Average), Just(AfterFail::HigherUpToPass),
        ],
        after_pass in prop_oneof![Just(AfterPass::Higher), Just(AfterPass::NewMark), Just(AfterPass::Average)],
    ) {
        let rounding = rounding.map(|(decimals, up_from)| Rounding { decimals, up_from });
        let measure = Measure { max_score, rounding };
        let resit = grade.max(better);
        let judge = |result| year_of(&[result], None, &YearRules { after_fail, after_pass, ..RULES }).standings[0];
        let before = judge(EvaluationResult { measure, ..marked(grade) });
        let after = judge(EvaluationResult { measure, ..with_resit(grade, resit) });
        prop_assert!(before != Some(Standing::Passing) || after == Some(Standing::Passing));
    }
}

#[test]
fn the_year_exam_decides_for_a_pupil_who_failed() {
    let failed = [marked(4.0), marked(4.4)];
    assert!(year(&failed).failed_before_exam);
    assert_eq!(outcome(&year_of(&failed, Some(0.6), &RULES)), (6.0, true));
    assert_eq!(outcome(&year_of(&failed, Some(0.3), &RULES)), (3.0, false));
}

/// The mean alone would pass, so under every rule only a pass in the exam itself passes them.
#[test]
fn a_pupil_held_back_by_one_evaluation_passes_only_by_passing_the_exam() {
    let held_back = [marked(8.0), must_pass(4.0)];
    for after_fail in [AfterFail::NewMark, AfterFail::Higher, AfterFail::Average, AfterFail::HigherUpToPass] {
        let rules = YearRules { after_fail, ..RULES };
        let standing = |exam| year_of(&held_back, Some(exam), &rules).standing;
        assert_eq!(standing(0.5), Some(Standing::Passing), "{after_fail:?}");
        assert_eq!(standing(0.4), Some(Standing::Failing), "{after_fail:?}");
    }
}

#[test]
fn a_pupil_who_passed_keeps_the_higher_grade_after_the_exam() {
    assert_eq!(outcome(&year_of(&[marked(6.0)], Some(0.4), &RULES)), (6.0, true));
    assert_eq!(outcome(&year_of(&[marked(6.0)], Some(0.8), &RULES)), (8.0, true));
}

#[test]
fn the_rounded_grade_decides_who_passes() {
    assert_eq!(outcome(&year(&[marked(4.5)])), (4.5, true));
    let strict = YearRules { up_from: 60, ..RULES };
    assert_eq!(outcome(&year_of(&[marked(4.5)], None, &strict)), (4.5, false));
}

#[test]
fn evaluations_out_of_different_maximums_count_by_their_share() {
    let rules = YearRules { max_score: 100.0, ..RULES };
    assert_eq!(outcome(&year_of(&[marked(6.0), marked(8.0)], None, &rules)), (70.0, true));
}

#[test]
fn evaluations_without_a_weight_share_what_is_left() {
    let weights = |typed: &[Option<f64>]| {
        let weights = evaluation_weights(typed);
        (weights.each, weights.problem)
    };
    assert_eq!(weights(&[None; 4]), (vec![25.0; 4], None), "none typed: all the same");
    assert_eq!(weights(&[Some(40.0), None, None]), (vec![40.0, 30.0, 30.0], None));
    assert_eq!(weights(&[Some(30.0), Some(30.0), Some(40.0)]).1, None);
    assert_eq!(weights(&[Some(33.3), Some(33.3), Some(33.3)]).1, Some(WeightProblem::NotTheHundred(33.3 * 3.0)));
    assert_eq!(
        weights(&[Some(60.0), Some(40.0), None]),
        (vec![60.0, 40.0, 0.0], Some(WeightProblem::NothingLeft(100.0)))
    );
    assert_eq!(weights(&[Some(120.0), None]).1, Some(WeightProblem::NothingLeft(120.0)));
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.405686
+ Revised: 	2026/12/23 19:52:24.897937
*/

//! What the year's sheet stores: how the class works out its year, what each evaluation counts, and
//! the resits and year exams typed in.

use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Row, params};

use crate::gradebook::columns::{MAX_DECIMALS, MAX_SCORE_LIMIT, MAX_WEIGHT, parse_round_up_from};
use crate::gradebook::compute::{AfterFail, AfterPass, YearRules, parse_number};
use crate::gradebook::evaluations::list_evaluations;
use crate::gradebook::update_one;
use avalio_lite_error::{AppError, NumberField, Result};

/// How a class works out and shows its year.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct YearSettings {
    pub rules: YearRules,
    /// the year's sheet has a column for each evaluation's resits and one for the year exam
    pub resits_shown: bool,
}

/// Every rule with the code the file keeps it by, in the order the settings list them.
pub const AFTER_FAIL: [(AfterFail, &str); 4] = [
    (AfterFail::NewMark, "new_mark"),
    (AfterFail::Higher, "higher"),
    (AfterFail::Average, "average"),
    (AfterFail::HigherUpToPass, "higher_up_to_pass"),
];

/// See `AFTER_FAIL`.
pub const AFTER_PASS: [(AfterPass, &str); 3] =
    [(AfterPass::Higher, "higher"), (AfterPass::NewMark, "new_mark"), (AfterPass::Average, "average")];

/// The value `text` stands for; the file's CHECK keeps any other text out.
fn from_code<T: Copy + Default>(codes: &[(T, &str)], text: &str) -> T {
    codes.iter().find(|(_, code)| *code == text).map(|(value, _)| *value).unwrap_or_default()
}

fn to_code<T: PartialEq>(codes: &[(T, &'static str)], value: &T) -> &'static str {
    codes.iter().find(|(candidate, _)| candidate == value).map(|(_, code)| *code).expect("every rule has its code")
}

/// The class's settings; `NotEditable` when there is no such class.
pub fn year_settings(connection: &Connection, class_id: i64) -> Result<YearSettings> {
    let sql = "SELECT year_max_score, year_decimals, year_round_up_from, after_fail, after_pass, resits_shown
               FROM classes WHERE id = ?1";
    connection.query_row(sql, [class_id], settings_from_row).optional()?.ok_or(AppError::NotEditable)
}

fn settings_from_row(row: &Row) -> rusqlite::Result<YearSettings> {
    let rules = YearRules {
        max_score: row.get(0)?,
        decimals: row.get(1)?,
        up_from: row.get(2)?,
        after_fail: from_code(&AFTER_FAIL, &row.get::<_, String>(3)?),
        after_pass: from_code(&AFTER_PASS, &row.get::<_, String>(4)?),
    };
    Ok(YearSettings { rules, resits_shown: row.get(5)? })
}

pub fn set_year_max_score(connection: &Connection, class_id: i64, text: &str) -> Result<()> {
    let max_score = parse_number(text)
        .filter(|max| *max > 0.0 && *max <= MAX_SCORE_LIMIT)
        .ok_or_else(|| AppError::InvalidNumber { field: NumberField::MaxScore, value: text.to_owned() })?;
    update_one(connection, "UPDATE classes SET year_max_score = ?2 WHERE id = ?1", params![class_id, max_score])?;
    log::info!("set the maximum of the year's grade of class {class_id} to {max_score}");
    Ok(())
}

pub fn set_year_decimals(connection: &Connection, class_id: i64, text: &str) -> Result<()> {
    let digits = text.trim();
    let decimals = (!digits.is_empty() && digits.bytes().all(|byte| byte.is_ascii_digit()))
        .then(|| digits.parse::<u8>().ok())
        .flatten()
        .filter(|decimals| *decimals <= MAX_DECIMALS)
        .ok_or_else(|| AppError::InvalidNumber { field: NumberField::Decimals, value: text.to_owned() })?;
    update_one(connection, "UPDATE classes SET year_decimals = ?2 WHERE id = ?1", params![class_id, decimals])?;
    log::info!("set the year's grade of class {class_id} to round to {decimals} decimals");
    Ok(())
}

pub fn set_year_round_up_from(connection: &Connection, class_id: i64, text: &str) -> Result<()> {
    let up_from = parse_round_up_from(text)?;
    update_one(connection, "UPDATE classes SET year_round_up_from = ?2 WHERE id = ?1", params![class_id, up_from])?;
    log::info!("set the year's grade of class {class_id} to round up from {up_from} hundredths");
    Ok(())
}

pub fn set_after_fail(connection: &Connection, class_id: i64, rule: AfterFail) -> Result<()> {
    let code = to_code(&AFTER_FAIL, &rule);
    update_one(connection, "UPDATE classes SET after_fail = ?2 WHERE id = ?1", params![class_id, code])?;
    log::info!("set what counts after a fail in class {class_id} to {code}");
    Ok(())
}

pub fn set_after_pass(connection: &Connection, class_id: i64, rule: AfterPass) -> Result<()> {
    let code = to_code(&AFTER_PASS, &rule);
    update_one(connection, "UPDATE classes SET after_pass = ?2 WHERE id = ?1", params![class_id, code])?;
    log::info!("set what counts after a pass in class {class_id} to {code}");
    Ok(())
}

/// Shows the resits and the year exam on the year's sheet, or hides them; hidden ones still count.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the yes/no value being saved or shown, not a switch between two behaviours"
)]
pub fn set_resits_shown(connection: &Connection, class_id: i64, shown: bool) -> Result<()> {
    update_one(connection, "UPDATE classes SET resits_shown = ?2 WHERE id = ?1", params![class_id, shown])?;
    log::info!("set the resits of class {class_id} shown: {shown}");
    Ok(())
}

/// Sets what an evaluation counts towards the year, in %; an empty text gives it back an equal share of
/// what the others leave (`compute::evaluation_weights`). Only what is typed is stored, so a number
/// saved half typed never changes the other evaluations.
pub fn set_evaluation_weight(connection: &Connection, evaluation_id: i64, text: &str) -> Result<()> {
    let weight = if text.trim().is_empty() { None } else { Some(parse_weight(text)?) };
    update_one(connection, "UPDATE evaluations SET weight = ?2 WHERE id = ?1", params![evaluation_id, weight])?;
    log::info!("set the weight of evaluation {evaluation_id} to {weight:?}");
    Ok(())
}

fn parse_weight(text: &str) -> Result<f64> {
    parse_number(text)
        .filter(|weight| (0.0..=MAX_WEIGHT).contains(weight))
        .ok_or_else(|| AppError::InvalidNumber { field: NumberField::Weight, value: text.to_owned() })
}

/// What an evaluation counts towards the year, in % (`None` for a share of the rest), and whether it
/// must be passed.
pub(super) fn counting(connection: &Connection, evaluation_id: i64) -> Result<(Option<f64>, bool)> {
    let sql = "SELECT weight, must_pass FROM evaluations WHERE id = ?1";
    Ok(connection.query_row(sql, [evaluation_id], |row| Ok((row.get(0)?, row.get(1)?)))?)
}

/// Whether failing the evaluation fails the year.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the yes/no value being saved or shown, not a switch between two behaviours"
)]
pub fn set_must_pass(connection: &Connection, evaluation_id: i64, must_pass: bool) -> Result<()> {
    let sql = "UPDATE evaluations SET must_pass = ?2 WHERE id = ?1";
    update_one(connection, sql, params![evaluation_id, must_pass])?;
    log::info!("set that evaluation {evaluation_id} must be passed: {must_pass}");
    Ok(())
}

/// Stores a pupil's resit of an evaluation as typed; an empty text clears it.
pub fn set_resit(connection: &Connection, evaluation_id: i64, pupil_id: i64, text: &str) -> Result<()> {
    if text.trim().is_empty() {
        let sql = "DELETE FROM resits WHERE evaluation_id = ?1 AND pupil_id = ?2";
        connection.execute(sql, params![evaluation_id, pupil_id])?;
        return Ok(());
    }
    // a pupil outside the class would never show it (`NotEditable`, as a cell)
    update_one(
        connection,
        "INSERT INTO resits (evaluation_id, pupil_id, mark)
         SELECT ?1, ?2, ?3 WHERE EXISTS (
             SELECT 1 FROM evaluations e JOIN class_pupils cp ON cp.class_id = e.class_id
             WHERE e.id = ?1 AND cp.pupil_id = ?2)
         ON CONFLICT (evaluation_id, pupil_id) DO UPDATE SET mark = excluded.mark",
        params![evaluation_id, pupil_id, text],
    )
}

/// Stores a pupil's year exam as typed; an empty text clears it.
pub fn set_year_exam(connection: &Connection, class_id: i64, pupil_id: i64, text: &str) -> Result<()> {
    if text.trim().is_empty() {
        let sql = "DELETE FROM year_exams WHERE class_id = ?1 AND pupil_id = ?2";
        connection.execute(sql, params![class_id, pupil_id])?;
        return Ok(());
    }
    update_one(
        connection,
        "INSERT INTO year_exams (class_id, pupil_id, mark)
         SELECT class_id, pupil_id, ?3 FROM class_pupils WHERE class_id = ?1 AND pupil_id = ?2
         ON CONFLICT (class_id, pupil_id) DO UPDATE SET mark = excluded.mark",
        params![class_id, pupil_id, text],
    )
}

/// Gives class `class_id`, whose evaluations are copies of `source_class`'s in the same order, that
/// class's year settings and its evaluations' weights. Callers hold a transaction.
pub fn copy_year(connection: &Connection, class_id: i64, source: &Connection, source_class: i64) -> Result<()> {
    let YearSettings { rules, resits_shown } = year_settings(source, source_class)?;
    update_one(
        connection,
        "UPDATE classes SET year_max_score = ?2, year_decimals = ?3, year_round_up_from = ?4, after_fail = ?5,
             after_pass = ?6, resits_shown = ?7
         WHERE id = ?1",
        params![
            class_id,
            rules.max_score,
            rules.decimals,
            rules.up_from,
            to_code(&AFTER_FAIL, &rules.after_fail),
            to_code(&AFTER_PASS, &rules.after_pass),
            resits_shown
        ],
    )?;
    let copies = list_evaluations(connection, class_id)?;
    for (copy, original) in copies.iter().zip(list_evaluations(source, source_class)?) {
        let (weight, must_pass) = counting(source, original.id)?;
        let sql = "UPDATE evaluations SET weight = ?2, must_pass = ?3 WHERE id = ?1";
        update_one(connection, sql, params![copy.id, weight, must_pass])?;
    }
    Ok(())
}

/// Copies the resits and year exams typed in `source_class` to class `class_id`, whose evaluations are
/// copies of its in the same order. `enrolled` maps each pupil of `source` to theirs here. Callers
/// hold a transaction.
pub fn copy_year_marks(
    connection: &Connection,
    class_id: i64,
    (source, source_class): (&Connection, i64),
    enrolled: &HashMap<i64, i64>,
) -> Result<()> {
    let copies = list_evaluations(connection, class_id)?;
    for (copy, original) in copies.iter().zip(list_evaluations(source, source_class)?) {
        for (pupil_id, mark) in resits(source, original.id)? {
            set_resit(connection, copy.id, enrolled[&pupil_id], &mark)?;
        }
    }
    for (pupil_id, mark) in year_exams(source, source_class)? {
        set_year_exam(connection, class_id, enrolled[&pupil_id], &mark)?;
    }
    Ok(())
}

/// pupil id -> the resit typed for them in an evaluation.
pub(super) fn resits(connection: &Connection, evaluation_id: i64) -> Result<HashMap<i64, String>> {
    typed_marks(connection, "SELECT pupil_id, mark FROM resits WHERE evaluation_id = ?1", evaluation_id)
}

/// pupil id -> the year exam typed for them in a class.
pub(super) fn year_exams(connection: &Connection, class_id: i64) -> Result<HashMap<i64, String>> {
    typed_marks(connection, "SELECT pupil_id, mark FROM year_exams WHERE class_id = ?1", class_id)
}

fn typed_marks(connection: &Connection, sql: &str, id: i64) -> Result<HashMap<i64, String>> {
    let mut statement = connection.prepare(sql)?;
    let marks = statement.query_map([id], |row| Ok((row.get(0)?, row.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(marks)
}

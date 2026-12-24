/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:23:35.735511
+ Revised: 	2026/12/24 12:10:41.302652
*/

//! Saves a class's year as an .xlsx workbook: the Final tab as it shows on screen, on one tab.

use std::path::Path;

use rusqlite::Connection;
use rust_xlsxwriter::{Workbook, XlsxError};

use super::{CutCells, Value, column_number, row_number, save, tab_name, write_error, write_header, write_value};
use crate::gradebook::classes;
use crate::gradebook::compute::{DISPLAY_DECIMALS, parse_number, round_to};
use crate::gradebook::model::ColumnType;
use crate::gradebook::year::{ClassYear, YearRow, load_year, typed_share};
use crate::i18n::{self, Language};
use avalio_lite_error::Result;

/// The name columns, which stay in view while scrolling sideways.
const NAME_COLUMNS: u16 = 2;

/// Saves the year of class `class_id` to `path`, replacing the file there. Says which texts were cut
/// because Excel's cells couldn't hold them.
pub fn export_year(connection: &Connection, class_id: i64, language: Language, path: &Path) -> Result<CutCells> {
    let class_name = classes::class_name(connection, class_id)?;
    let year = load_year(connection, class_id)?;
    let (mut workbook, cuts) = year_workbook(&class_name, &year, language).map_err(|error| write_error(path, error))?;
    save(&mut workbook, path)?;
    log::info!("exported the year of class {class_id} to {}, {} texts cut", path.display(), cuts.count());
    Ok(cuts)
}

fn year_workbook(
    class_name: &str,
    year: &ClassYear,
    language: Language,
) -> std::result::Result<(Workbook, CutCells), XlsxError> {
    let mut cuts = CutCells::default();
    let labels = i18n::export_labels(language);
    let with_resits = shows_resits(year);
    let mut workbook = Workbook::new();
    let tab = workbook.add_worksheet().set_name(tab_name(class_name, labels.sheet))?;
    let headers = headers(year, language);
    write_header(tab, headers.iter().map(String::as_str), &mut cuts)?;
    for (index, row) in year.rows.iter().enumerate() {
        for (column, value) in values(year, row, with_resits).into_iter().enumerate() {
            if write_value(tab, row_number(index + 1)?, column_number(column)?, value)? {
                cuts.add(Some(&row.pupil), &headers[column]);
            }
        }
    }
    tab.set_freeze_panes(1, NAME_COLUMNS)?;
    tab.autofit();
    Ok((workbook, cuts))
}

/// Resits and exams go out while the tab shows them, and hidden ones too once some are typed, since
/// they count and the grades would make no sense without them.
fn shows_resits(year: &ClassYear) -> bool {
    let typed = |row: &YearRow| !row.exam.is_empty() || row.resits.iter().any(|resit| !resit.is_empty());
    year.settings.resits_shown || year.rows.iter().any(typed)
}

fn headers(year: &ClassYear, language: Language) -> Vec<String> {
    let labels = i18n::export_labels(language);
    let with_resits = shows_resits(year);
    let mut headers = vec![labels.first_name.to_owned(), labels.surname.to_owned()];
    for evaluation in &year.evaluations {
        let name = i18n::evaluation_name(language, &evaluation.evaluation);
        let resit = with_resits.then(|| format!("{name}: {}", labels.resit));
        headers.push(name);
        headers.extend(resit);
    }
    headers.extend(with_resits.then(|| labels.year_exam.to_owned()));
    headers.push(i18n::default_column_title(language, ColumnType::Weighted, 1));
    headers.push(i18n::default_column_title(language, ColumnType::Round, 1));
    headers
}

/// One pupil's row, in the order of `headers`.
#[expect(clippy::fn_params_excessive_bools, reason = "worked out once for every row, not a switch of behaviour")]
fn values<'a>(year: &ClassYear, row: &'a YearRow, with_resits: bool) -> Vec<Value<'a>> {
    let mut values = vec![name(&row.pupil.first_name), name(&row.pupil.surname)];
    for ((evaluation, grade), resit) in year.evaluations.iter().zip(&row.grades).zip(&row.resits) {
        values.push(calculated(*grade));
        if with_resits {
            values.push(typed(resit, evaluation.max_score.unwrap_or_default()));
        }
    }
    if with_resits {
        values.push(typed(&row.exam, year.settings.rules.max_score));
    }
    values.push(calculated(row.year.grade));
    values.push(row.year.rounded.map_or(Value::Empty, Value::Number));
    values
}

fn name(text: &str) -> Value<'_> {
    if text.is_empty() { Value::Empty } else { Value::Text(text) }
}

/// A calculated grade as the screen shows it.
fn calculated(grade: Option<f64>) -> Value<'static> {
    grade.map_or(Value::Empty, |grade| Value::Number(round_to(grade, DISPLAY_DECIMALS)))
}

/// A typed mark: a number when it counts, else the text as it was typed.
fn typed(text: &str, max_score: f64) -> Value<'_> {
    if typed_share(text, max_score).is_some() {
        parse_number(text).map_or(Value::Empty, Value::Number)
    } else {
        name(text)
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:13:31.077103
+ Revised: 	2026/12/23 19:52:03.779349
*/

//! Fixed labels: the words of an exported workbook, column type names and new columns' titles and evaluations' names.

use super::{LANGUAGES, Language, words_of};
use crate::gradebook::model::{ColumnTitles, ColumnType, Evaluation};

/// The fixed words of an exported workbook.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExportLabels {
    /// the headers over the pupils' first names and surnames
    pub first_name: &'static str,
    pub surname: &'static str,
    /// the sheet tab's name when the class name leaves nothing usable
    pub sheet: &'static str,
    pub columns_tab: &'static str,
    /// the headers over the resits of an evaluation, after its name, and over the year exams
    pub resit: &'static str,
    pub year_exam: &'static str,
    /// the columns tab's header: column, kind, weight %, maximum, bonus, rounds, decimals, rounds up
    /// from, part of
    pub column_headers: [&'static str; 9],
    /// what the bonus column says for a bonus test
    pub yes: &'static str,
}

pub fn export_labels(language: Language) -> ExportLabels {
    words_of(language).export.clone()
}

/// The surname header of every language, which an import recognises in column B whatever the
/// interface language is.
pub fn surname_headers() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|language| export_labels(*language).surname)
}

/// The first-name and surname headers of every language, which an import looks for in the first
/// row whatever the interface language is.
pub fn first_name_headers() -> impl Iterator<Item = &'static str> {
    LANGUAGES.iter().map(|language| export_labels(*language).first_name)
}

/// A name column's title: the same words the export writes over it. `None` for the other kinds,
/// whose titles are their own.
pub fn name_column_title(language: Language, column_type: ColumnType) -> Option<&'static str> {
    let labels = export_labels(language);
    match column_type {
        ColumnType::FirstName => Some(labels.first_name),
        ColumnType::Surname => Some(labels.surname),
        _ => None,
    }
}

/// A column kind's name, as the columns tab of an export lists it.
pub fn column_type_name(language: Language, column_type: ColumnType) -> &'static str {
    (words_of(language).kind_name)(column_type)
}

/// The interface language words the titles the gradebook gives new columns.
impl ColumnTitles for Language {
    fn default_title(&self, column_type: ColumnType, number: usize) -> String {
        default_column_title(*self, column_type, number)
    }
}

/// Title given to a new column; `number` counts tests ("Test 3"). A name column's is its header.
pub fn default_column_title(language: Language, column_type: ColumnType, number: usize) -> String {
    (words_of(language).new_column_title)(column_type, number)
}

/// An evaluation's name: the teacher's, or its place in `language` ("1st evaluation") without one.
pub fn evaluation_name(language: Language, evaluation: &Evaluation) -> String {
    if evaluation.title.is_empty() {
        default_evaluation_name(language, evaluation.number)
    } else {
        evaluation.title.clone()
    }
}

/// What evaluation number `number` (from 1) is called until the teacher names it.
pub fn default_evaluation_name(language: Language, number: usize) -> String {
    (words_of(language).evaluation_name)(number)
}

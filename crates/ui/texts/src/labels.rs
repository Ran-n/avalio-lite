/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:13:31.077103
+ Revised: 	2026/12/25 03:50:08.685448
*/

//! Fixed labels: the words of an exported workbook, column type names and new columns' titles and evaluations' names.

use super::{LANGUAGES, Language, Message, SpreadsheetMessage, localize_number, text, words_of};
use avalio_lite_gradebook::model::{ColumnTitles, ColumnType, Evaluation};
use avalio_lite_spreadsheet::export::{ExportLabels, ExportTexts};

pub fn export_labels(language: Language) -> ExportLabels {
    words_of(language).export.clone()
}

/// The surname header of every language, which an import recognises in the first row whatever the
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
    export_labels(language).name_title(column_type)
}

/// A column kind's name, as the columns tab of an export lists it.
pub fn column_type_name(language: Language, column_type: ColumnType) -> &'static str {
    (words_of(language).kind_name)(column_type)
}

/// The words the model crates ask for through their ports (`ColumnTitles`, `ExportTexts`), in one
/// language. A type of its own because `Language` is the settings crate's and the ports are the model's.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Wording(pub Language);

impl ColumnTitles for Wording {
    fn default_title(&self, column_type: ColumnType, number: usize) -> String {
        default_column_title(self.0, column_type, number)
    }

    fn evaluation_name(&self, evaluation: &Evaluation) -> String {
        evaluation_name(self.0, evaluation)
    }
}

impl ExportTexts for Wording {
    fn labels(&self) -> ExportLabels {
        export_labels(self.0)
    }

    fn kind_name(&self, column_type: ColumnType) -> &'static str {
        column_type_name(self.0, column_type)
    }

    fn localize_number(&self, number: &str) -> String {
        localize_number(self.0, number)
    }

    fn weights_warning(&self, total: &str) -> String {
        text(self.0, &Message::Spreadsheet(SpreadsheetMessage::ExportWeightsWarning { total }))
    }

    fn held_back(&self) -> String {
        text(self.0, &Message::Spreadsheet(SpreadsheetMessage::ExportHeldBack))
    }

    fn year_provisional(&self) -> String {
        text(self.0, &Message::Spreadsheet(SpreadsheetMessage::ExportYearProvisional))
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

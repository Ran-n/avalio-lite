/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:26:18.583629
+ Revised: 	2026/12/24 23:02:22.782748
*/

//! The words an exported workbook needs, asked for through a port: the texts are the interface's, and the
//! export doesn't know the interface language.

use avalio_lite_gradebook::model::{ColumnTitles, ColumnType};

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

impl ExportLabels {
    /// A name column's header; `None` for the other kinds, whose titles are their own.
    pub fn name_title(&self, column_type: ColumnType) -> Option<&'static str> {
        match column_type {
            ColumnType::FirstName => Some(self.first_name),
            ColumnType::Surname => Some(self.surname),
            _ => None,
        }
    }
}

/// What the export asks of the interface's texts, all in one language.
pub trait ExportTexts: ColumnTitles {
    fn labels(&self) -> ExportLabels;
    /// A column kind's name, as the columns tab lists it.
    fn kind_name(&self, column_type: ColumnType) -> &'static str;
    /// Swaps the decimal point of a formatted number for the language's separator.
    fn localize_number(&self, number: &str) -> String;
    /// The note under the marks while the weights add up to `total` instead of 100 %.
    fn weights_warning(&self, total: &str) -> String;
    /// The note on the year's grade while it can still change.
    fn year_provisional(&self) -> String;
    /// The note on a grade that is a pass by its number, of a pupil who fails for one evaluation.
    fn held_back(&self) -> String;
}

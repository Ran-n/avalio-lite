/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:30.498408
+ Revised: 	2026/12/23 19:51:56.367084
*/

//! The fixed words in English: an exported workbook's headers, column kinds, new columns' titles and
//! the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "First name",
    surname: "Surname",
    sheet: "Sheet",
    columns_tab: "Columns",
    resit: "Resit",
    year_exam: "Year exam",
    column_headers: [
        "Column",
        "Kind",
        "Weight %",
        "Maximum",
        "Bonus",
        "Rounds",
        "Decimals",
        "Rounds up from",
        "Part of",
    ],
    yes: "Yes",
};

/// The Shift key's name on English keyboards.
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Info",
        ColumnType::Test => "Test",
        ColumnType::Group => "Group",
        ColumnType::Part => "Part",
        ColumnType::Weighted => "Final grade",
        ColumnType::Average => "Average",
        ColumnType::Round => "Rounded",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Notes".to_owned(),
        ColumnType::Test => format!("Test {number}"),
        ColumnType::Group => "Group".to_owned(),
        ColumnType::Part => format!("Part {number}"),
        ColumnType::Weighted => "Final grade".to_owned(),
        ColumnType::Average => "Average".to_owned(),
        ColumnType::Round => "Rounded".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Lock",
        Action::ToggleTheme => "Switch between light and dark",
        Action::ToggleColumnSettings => "Show or hide weights and scales",
        Action::ToggleSidebar => "Collapse or expand the sidebar",
        Action::OpenSettings => "Open Settings",
        Action::NextClass => "Next class",
        Action::PreviousClass => "Previous class",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    let suffix = match (number % 10, number % 100) {
        (_, 11..=13) => "th",
        (1, _) => "st",
        (2, _) => "nd",
        (3, _) => "rd",
        _ => "th",
    };
    format!("{number}{suffix} evaluation")
}

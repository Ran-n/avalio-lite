/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:55.563383
+ Revised: 	2026/12/23 19:52:07.102563
*/

//! The fixed words in High Valyrian: an exported workbook's headers, column kinds, new columns' titles and the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Ñoma",
    surname: "Hōrdon",
    sheet: "Papyrā",
    columns_tab: "Kolūmnai",
    resit: "Resit",
    year_exam: "Jēdro eksamen",
    column_headers: ["Kolūmna", "Gēnis", "Pēsa %", "Maximon", "Bonus", "Rōndit", "Desimāli", "Rōndit bē", "Pār hen"],
    yes: "Ōjī",
};

/// The Shift key's name on this language's keyboards (no real keyboards exist for these: use "Shift").
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Anōta",
        ColumnType::Test => "Tēsta",
        ColumnType::Group => "Grūpa",
        ColumnType::Part => "Pār",
        ColumnType::Weighted => "Fīnal nota",
        ColumnType::Average => "Mezzon",
        ColumnType::Round => "Rōndit",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Anōtai".to_owned(),
        ColumnType::Test => format!("Tēsta {number}"),
        ColumnType::Group => "Grūpa".to_owned(),
        ColumnType::Part => format!("Pār {number}"),
        ColumnType::Weighted => "Fīnal nota".to_owned(),
        ColumnType::Average => "Mezzon".to_owned(),
        ColumnType::Round => "Rōndit".to_owned(),
    }
}

/// What the shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Lōrvi",
        Action::ToggleTheme => "Dāvi inter lūkson ja dōrkon",
        Action::ToggleColumnSettings => "Sōvi ō ōdi pēsai ja skalai",
        Action::ToggleSidebar => "Lōrvi pe ōvi sīdbār",
        Action::OpenSettings => "Ōvi Tōrhys",
        Action::NextClass => "Hanōr nēxt",
        Action::PreviousClass => "Hanōr ōdan",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("Evalvātion {number}")
}

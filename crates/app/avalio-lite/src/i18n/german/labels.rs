/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:58.457711
+ Revised: 	2026/12/23 19:52:00.222818
*/

//! The fixed words in German: an exported workbook's headers, column kinds, new columns' titles
//! and the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Vorname",
    surname: "Nachname",
    sheet: "Blatt",
    columns_tab: "Spalten",
    resit: "Nachprüfung",
    year_exam: "Jahresprüfung",
    column_headers: [
        "Spalte",
        "Art",
        "Gewicht %",
        "Maximum",
        "Bonus",
        "Rundung",
        "Dezimalstellen",
        "Aufrunden ab",
        "Teil von",
    ],
    yes: "Ja",
};

/// The Shift key's name on this language's keyboards.
pub(in crate::i18n) const SHIFT: &str = "Umschalt";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Information",
        ColumnType::Test => "Test",
        ColumnType::Group => "Gruppe",
        ColumnType::Part => "Teil",
        ColumnType::Weighted => "Gesamtnote",
        ColumnType::Average => "Durchschnitt",
        ColumnType::Round => "Gerundet",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Bemerkungen".to_owned(),
        ColumnType::Test => format!("Test {number}"),
        ColumnType::Group => "Gruppe".to_owned(),
        ColumnType::Part => format!("Teil {number}"),
        ColumnType::Weighted => "Gesamtnote".to_owned(),
        ColumnType::Average => "Durchschnitt".to_owned(),
        ColumnType::Round => "Gerundet".to_owned(),
    }
}

/// What the shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Sperren",
        Action::ToggleTheme => "Zwischen hell und dunkel wechseln",
        Action::ToggleColumnSettings => "Gewichte und Skalen ein- oder ausblenden",
        Action::ToggleSidebar => "Seitenleiste ein- oder ausklappen",
        Action::OpenSettings => "Einstellungen öffnen",
        Action::NextClass => "Nächste Klasse",
        Action::PreviousClass => "Vorherige Klasse",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("{number}. Bewertung")
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:58.701948
+ Revised: 	2026/12/23 19:51:53.508405
*/

//! The fixed words in Catalan: an exported workbook's headers, column kinds, new columns' titles and
//! shortcut actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Nom",
    surname: "Cognoms",
    sheet: "Full",
    columns_tab: "Columnes",
    resit: "Recuperació",
    year_exam: "Examen final",
    column_headers: ["Columna", "Tipus", "Pes %", "Màxim", "Extra", "Arrodoneix", "Decimals", "Puja des de", "Part de"],
    yes: "Sí",
};

/// The Shift key's name on this language's keyboards (Catalan: "Majús").
pub(in crate::i18n) const SHIFT: &str = "Majús";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Informació",
        ColumnType::Test => "Prova",
        ColumnType::Group => "Grup",
        ColumnType::Part => "Part",
        ColumnType::Weighted => "Nota final",
        ColumnType::Average => "Mitjana",
        ColumnType::Round => "Arrodoniment",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Observacions".to_owned(),
        ColumnType::Test => format!("Prova {number}"),
        ColumnType::Group => "Grup".to_owned(),
        ColumnType::Part => format!("Part {number}"),
        ColumnType::Weighted => "Nota final".to_owned(),
        ColumnType::Average => "Mitjana".to_owned(),
        ColumnType::Round => "Arrodoniment".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Bloqueja",
        Action::ToggleTheme => "Canvia entre clar i fosc",
        Action::ToggleColumnSettings => "Mostra o amaga pesos i escales",
        Action::ToggleSidebar => "Replega o desplega la barra lateral",
        Action::OpenSettings => "Obre la configuració",
        Action::NextClass => "Classe següent",
        Action::PreviousClass => "Classe anterior",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("{number}a avaluació")
}

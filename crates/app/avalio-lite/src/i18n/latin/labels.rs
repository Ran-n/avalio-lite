/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:18.476431
+ Revised: 	2026/12/23 19:52:04.579517
*/

//! The fixed words in Latin: an exported workbook's headers, column kinds, new columns' titles and the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Praenomen",
    surname: "Cognomen",
    sheet: "Charta",
    columns_tab: "Columnae",
    resit: "Probatio iterata",
    year_exam: "Examen annuum",
    column_headers: [
        "Columna",
        "Genus",
        "Pondus %",
        "Maximum",
        "Additicium",
        "Rotundat",
        "Decimales",
        "Sursum ab",
        "Pars ex",
    ],
    yes: "Ita",
};

/// The Shift key's name on this language's keyboards (no real keyboards exist for these: use "Shift").
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Annotatio",
        ColumnType::Test => "Probatio",
        ColumnType::Group => "Coetus",
        ColumnType::Part => "Pars",
        ColumnType::Weighted => "Nota finalis",
        ColumnType::Average => "Media",
        ColumnType::Round => "Rotundata",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Annotationes".to_owned(),
        ColumnType::Test => format!("Probatio {number}"),
        ColumnType::Group => "Coetus".to_owned(),
        ColumnType::Part => format!("Pars {number}"),
        ColumnType::Weighted => "Nota finalis".to_owned(),
        ColumnType::Average => "Media".to_owned(),
        ColumnType::Round => "Rotundata".to_owned(),
    }
}

/// What the shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Obserare",
        Action::ToggleTheme => "Muta inter lucidum et obscurum",
        Action::ToggleColumnSettings => "Pondera et scalas ostende aut occulta",
        Action::ToggleSidebar => "Contrahe aut expande paginam lateralem",
        Action::OpenSettings => "Aperi optiones",
        Action::NextClass => "Classis sequens",
        Action::PreviousClass => "Classis antecedens",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("Aestimatio {number}")
}

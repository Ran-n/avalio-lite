/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:35.002427
+ Revised: 	2026/12/23 19:51:57.674863
*/

//! The fixed words in Esperanto: an exported workbook's headers, column kinds, new columns' titles and the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Antaŭnomo",
    surname: "Familinomo",
    sheet: "Folio",
    columns_tab: "Kolumnoj",
    resit: "Reekzameno",
    year_exam: "Jara ekzameno",
    column_headers: [
        "Kolumno",
        "Speco",
        "Pezo %",
        "Maksimumo",
        "Bonuso",
        "Rondigas",
        "Decimaloj",
        "Supren ekde",
        "Parto de",
    ],
    yes: "Jes",
};

/// The Shift key's name on this language's keyboards (no real keyboards exist for these: use "Shift").
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Informo",
        ColumnType::Test => "Testo",
        ColumnType::Group => "Grupo",
        ColumnType::Part => "Parto",
        ColumnType::Weighted => "Fina takso",
        ColumnType::Average => "Meznombro",
        ColumnType::Round => "Rondigita",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Rimarkoj".to_owned(),
        ColumnType::Test => format!("Testo {number}"),
        ColumnType::Group => "Grupo".to_owned(),
        ColumnType::Part => format!("Parto {number}"),
        ColumnType::Weighted => "Fina takso".to_owned(),
        ColumnType::Average => "Meznombro".to_owned(),
        ColumnType::Round => "Rondigita".to_owned(),
    }
}

/// What the shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Ŝlosi",
        Action::ToggleTheme => "Ŝanĝi inter hela kaj malhela",
        Action::ToggleColumnSettings => "Montri aŭ kaŝi pezojn kaj skalojn",
        Action::ToggleSidebar => "Faldi aŭ etendi la flankan panelon",
        Action::OpenSettings => "Malfermi Agordojn",
        Action::NextClass => "Sekva klaso",
        Action::PreviousClass => "Antaŭa klaso",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("{number}-a taksado")
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:44.292856
+ Revised: 	2026/12/25 03:50:03.044450
*/

//! The fixed words in Basque: an exported workbook's headers, column kinds, new columns' titles and
//! shortcut actions.

use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_shortcuts::Action;
use avalio_lite_spreadsheet::export::ExportLabels;

/// The fixed words of an exported workbook.
pub(crate) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Izena",
    surname: "Abizenak",
    sheet: "Orria",
    columns_tab: "Zutabeak",
    resit: "Errekuperazioa",
    year_exam: "Ikasturteko azterketa",
    column_headers: [
        "Zutabea",
        "Mota",
        "Pisua %",
        "Gehienez",
        "Gehigarria",
        "Biribiltzen du",
        "Hamartarrak",
        "Gorantz hemendik",
        "Honen zatia",
    ],
    yes: "Bai",
};

/// The Shift key's name on this language's keyboards (Basque: "Maiuskula").
pub(crate) const SHIFT: &str = "Maiuskula";

/// A column kind's name, as the columns tab of an export lists it.
pub(crate) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Informazioa",
        ColumnType::Test => "Proba",
        ColumnType::Group => "Taldea",
        ColumnType::Part => "Zatia",
        ColumnType::Weighted => "Azken nota",
        ColumnType::Average => "Batezbestekoa",
        ColumnType::Round => "Biribildua",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(crate) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Oharrak".to_owned(),
        ColumnType::Test => format!("Proba {number}"),
        ColumnType::Group => "Taldea".to_owned(),
        ColumnType::Part => format!("Zatia {number}"),
        ColumnType::Weighted => "Azken nota".to_owned(),
        ColumnType::Average => "Batezbestekoa".to_owned(),
        ColumnType::Round => "Biribildua".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(crate) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Blokeatu",
        Action::ToggleTheme => "Aldatu argiaren eta ilunaren artean",
        Action::ToggleColumnSettings => "Erakutsi edo ezkutatu pisuak eta eskalak",
        Action::ToggleSidebar => "Tolestu edo zabaldu alboko barra",
        Action::OpenSettings => "Ireki ezarpenak",
        Action::NextClass => "Hurrengo klasea",
        Action::PreviousClass => "Aurreko klasea",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(crate) fn evaluation_name(number: usize) -> String {
    format!("{number}. ebaluazioa")
}

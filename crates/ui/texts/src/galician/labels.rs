/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:53.848732
+ Revised: 	2026/12/23 19:51:58.964056
*/

//! The fixed words in Galician: an exported workbook's headers, column kinds, new columns' titles and
//! the shortcuts' actions.

use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_shortcuts::Action;
use avalio_lite_spreadsheet::export::ExportLabels;

/// The fixed words of an exported workbook.
pub(crate) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Nome",
    surname: "Apelidos",
    sheet: "Folla",
    columns_tab: "Columnas",
    resit: "Recuperación",
    year_exam: "Exame final",
    column_headers: ["Columna", "Tipo", "Peso %", "Máximo", "Extra", "Redondea", "Decimais", "Sobe desde", "Parte de"],
    yes: "Si",
};

/// The Shift key's name on Galician keyboards.
pub(crate) const SHIFT: &str = "Maiús";

/// A column kind's name, as the columns tab of an export lists it.
pub(crate) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Información",
        ColumnType::Test => "Proba",
        ColumnType::Group => "Grupo",
        ColumnType::Part => "Parte",
        ColumnType::Weighted => "Nota final",
        ColumnType::Average => "Media",
        ColumnType::Round => "Redondeo",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(crate) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Observacións".to_owned(),
        ColumnType::Test => format!("Proba {number}"),
        ColumnType::Group => "Grupo".to_owned(),
        ColumnType::Part => format!("Parte {number}"),
        ColumnType::Weighted => "Nota final".to_owned(),
        ColumnType::Average => "Media".to_owned(),
        ColumnType::Round => "Redondeo".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(crate) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Bloquear",
        Action::ToggleTheme => "Cambiar entre claro e escuro",
        Action::ToggleColumnSettings => "Amosar ou agochar pesos e escalas",
        Action::ToggleSidebar => "Contraer ou expandir a barra lateral",
        Action::OpenSettings => "Abrir os axustes",
        Action::NextClass => "Clase seguinte",
        Action::PreviousClass => "Clase anterior",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(crate) fn evaluation_name(number: usize) -> String {
    format!("{number}ª avaliación")
}

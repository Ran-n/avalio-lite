/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:26.242402
+ Revised: 	2026/12/23 19:52:05.188567
*/

//! The fixed words in Portuguese: an exported workbook's headers, column kinds, new columns' titles and
//! the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Primeiro nome",
    surname: "Apelido",
    sheet: "Folha",
    columns_tab: "Colunas",
    resit: "Recuperação",
    year_exam: "Exame final",
    column_headers: [
        "Coluna",
        "Tipo",
        "Peso %",
        "Máximo",
        "Bónus",
        "Arredonda",
        "Casas decimais",
        "Sobe a partir de",
        "Parte de",
    ],
    yes: "Sim",
};

/// The Shift key's name on Portuguese keyboards.
pub(in crate::i18n) const SHIFT: &str = "Shift";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Informação",
        ColumnType::Test => "Teste",
        ColumnType::Group => "Grupo",
        ColumnType::Part => "Parte",
        ColumnType::Weighted => "Classificação final",
        ColumnType::Average => "Média",
        ColumnType::Round => "Arredondamento",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Observações".to_owned(),
        ColumnType::Test => format!("Teste {number}"),
        ColumnType::Group => "Grupo".to_owned(),
        ColumnType::Part => format!("Parte {number}"),
        ColumnType::Weighted => "Classificação final".to_owned(),
        ColumnType::Average => "Média".to_owned(),
        ColumnType::Round => "Arredondamento".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Bloquear",
        Action::ToggleTheme => "Alternar entre claro e escuro",
        Action::ToggleColumnSettings => "Mostrar ou ocultar pesos e escalas",
        Action::ToggleSidebar => "Recolher ou expandir a barra lateral",
        Action::OpenSettings => "Abrir as definições",
        Action::NextClass => "Turma seguinte",
        Action::PreviousClass => "Turma anterior",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("{number}.ª avaliação")
}

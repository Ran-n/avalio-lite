/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:08.565066
+ Revised: 	2026/12/23 19:52:01.408287
*/

//! The fixed words in Italian: an exported workbook's headers, column kinds, new columns' titles and
//! the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Nome",
    surname: "Cognome",
    sheet: "Foglio",
    columns_tab: "Colonne",
    resit: "Recupero",
    year_exam: "Esame finale",
    column_headers: [
        "Colonna",
        "Tipo",
        "Peso %",
        "Massimo",
        "Bonus",
        "Arrotonda",
        "Decimali",
        "Per eccesso da",
        "Parte di",
    ],
    yes: "Sì",
};

/// The Shift key's name on Italian keyboards.
pub(in crate::i18n) const SHIFT: &str = "Maiusc";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Informazione",
        ColumnType::Test => "Verifica",
        ColumnType::Group => "Gruppo",
        ColumnType::Part => "Parte",
        ColumnType::Weighted => "Voto finale",
        ColumnType::Average => "Media",
        ColumnType::Round => "Arrotondamento",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Note".to_owned(),
        ColumnType::Test => format!("Verifica {number}"),
        ColumnType::Group => "Gruppo".to_owned(),
        ColumnType::Part => format!("Parte {number}"),
        ColumnType::Weighted => "Voto finale".to_owned(),
        ColumnType::Average => "Media".to_owned(),
        ColumnType::Round => "Arrotondamento".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Blocca",
        Action::ToggleTheme => "Passa tra chiaro e scuro",
        Action::ToggleColumnSettings => "Mostra o nascondi pesi e scale",
        Action::ToggleSidebar => "Comprimi o espandi la barra laterale",
        Action::OpenSettings => "Apri le impostazioni",
        Action::NextClass => "Classe successiva",
        Action::PreviousClass => "Classe precedente",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    format!("{number}ª valutazione")
}

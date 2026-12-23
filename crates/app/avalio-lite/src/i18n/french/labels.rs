/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:46.604044
+ Revised: 	2026/12/23 19:51:58.428926
*/

//! The fixed words in French: an exported workbook's headers, column kinds, new columns' titles and
//! the shortcuts' actions.

use crate::gradebook::model::ColumnType;
use crate::i18n::labels::ExportLabels;
use crate::shortcuts::Action;

/// The fixed words of an exported workbook.
pub(in crate::i18n) const EXPORT: ExportLabels = ExportLabels {
    first_name: "Prénom",
    surname: "Nom",
    sheet: "Feuille",
    columns_tab: "Colonnes",
    resit: "Rattrapage",
    year_exam: "Examen final",
    column_headers: [
        "Colonne",
        "Type",
        "Poids %",
        "Maximum",
        "Bonus",
        "Arrondi",
        "Décimales",
        "Vers le haut dès",
        "Partie de",
    ],
    yes: "Oui",
};

/// The Shift key's name on French keyboards.
pub(in crate::i18n) const SHIFT: &str = "Maj";

/// A column kind's name, as the columns tab of an export lists it.
pub(in crate::i18n) fn kind_name(column_type: ColumnType) -> &'static str {
    match column_type {
        ColumnType::FirstName => EXPORT.first_name,
        ColumnType::Surname => EXPORT.surname,
        ColumnType::Info => "Information",
        ColumnType::Test => "Contrôle",
        ColumnType::Group => "Groupe",
        ColumnType::Part => "Partie",
        ColumnType::Weighted => "Note finale",
        ColumnType::Average => "Moyenne",
        ColumnType::Round => "Arrondi",
    }
}

/// The title given to a new column; `number` counts tests ("Test 3").
pub(in crate::i18n) fn new_column_title(column_type: ColumnType, number: usize) -> String {
    match column_type {
        ColumnType::FirstName | ColumnType::Surname => kind_name(column_type).to_owned(),
        ColumnType::Info => "Remarques".to_owned(),
        ColumnType::Test => format!("Contrôle {number}"),
        ColumnType::Group => "Groupe".to_owned(),
        ColumnType::Part => format!("Partie {number}"),
        ColumnType::Weighted => "Note finale".to_owned(),
        ColumnType::Average => "Moyenne".to_owned(),
        ColumnType::Round => "Arrondi".to_owned(),
    }
}

/// What a shortcut does, as Settings lists it.
pub(in crate::i18n) fn action_label(action: Action) -> &'static str {
    match action {
        Action::Lock => "Verrouiller",
        Action::ToggleTheme => "Basculer entre clair et sombre",
        Action::ToggleColumnSettings => "Afficher ou masquer les poids et échelles",
        Action::ToggleSidebar => "Réduire ou développer la barre latérale",
        Action::OpenSettings => "Ouvrir les paramètres",
        Action::NextClass => "Classe suivante",
        Action::PreviousClass => "Classe précédente",
    }
}

/// The name of the class's evaluation number `number` (from 1) until the teacher gives it one.
pub(in crate::i18n) fn evaluation_name(number: usize) -> String {
    let suffix = if number == 1 { "re" } else { "e" };
    format!("{number}{suffix} évaluation")
}

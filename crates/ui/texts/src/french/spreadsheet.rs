/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:52.393631
+ Revised: 	2026/12/24 23:02:40.127315
*/

//! The texts about Excel exports and imports, in French.

use super::plural;
use crate::messages::SpreadsheetMessage;

/// A spreadsheet text in French.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Classe {class} enregistrée dans {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Classeur Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Les poids des contrôles font {total} %, et non 100 % : les notes finales sont provisoires.")
        }
        SpreadsheetMessage::ExportHeldBack => {
            "Échoue : une évaluation à réussir obligatoirement ne l'est pas.".to_owned()
        }
        SpreadsheetMessage::ExportYearProvisional => {
            "Les notes de l'année sont provisoires : elles peuvent encore changer.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let what =
                if *count > 1 { "notes ou observations déjà saisies" } else { "note ou observation déjà saisie" };
            format!("Importer remplacera {count} {what} dans {class}. Continuer ?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{} : {headers}.", plural(*count, "Laissé de côté", "Laissés de côté"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 texte était trop long pour Excel et est coupé dans le fichier : {first}.")
    } else {
        format!("{count} textes étaient trop longs pour Excel et sont coupés dans le fichier. Le premier : {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 {
        format!(" ({new_pupils} {})", plural(new_pupils, "nouveau", "nouveaux"))
    } else {
        String::new()
    };
    format!(
        "Import terminé : {pupils} {}{added} et {marks} {} dans {class}.",
        plural(pupils, "élève", "élèves"),
        plural(marks, "note ou observation", "notes ou observations")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count > 1 {
        format!("{count} cellules avec des erreurs Excel ont été ignorées.")
    } else {
        "1 cellule avec une erreur Excel a été ignorée.".to_owned()
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count > 1 {
        format!("{count} lignes sans prénom ont été ignorées.")
    } else {
        "1 ligne sans prénom a été ignorée.".to_owned()
    }
}

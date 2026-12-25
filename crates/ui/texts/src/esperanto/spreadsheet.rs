/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:38.854056
+ Revised: 	2026/12/25 03:50:07.348356
*/

//! The texts about Excel exports and imports, in Esperanto.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Esperanto.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("{class} konserviĝis en {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Excel-laborlibro".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("La pezoj de la testoj sumiĝas al {total} %, ne 100 %: la finaj taksoj estas provizoraj.")
        }
        SpreadsheetMessage::ExportHeldBack => "Ne trapasis: taksado, kiu devas esti trapasita, ne estas.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => {
            "La jaraj notoj estas provizoraj: ili ankoraŭ povas ŝanĝiĝi.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let what = plural(*count, "noton aŭ rimarkon", "notojn aŭ rimarkojn");
            format!("Importado anstataŭigas {count} {what} jam en {class}. Daŭrigi?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{}: {headers}.", plural(*count, "Preterlasita", "Preterlasitaj"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 teksto estis tro longa por Excel kaj estas tranĉita en la dosiero: {first}.")
    } else {
        format!("{count} tekstoj estis tro longaj por Excel kaj estas tranĉitaj en la dosiero. La unua: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added =
        if new_pupils > 0 { format!(" ({new_pupils} {})", plural(new_pupils, "nova", "novaj")) } else { String::new() };
    format!(
        "Importiĝis {pupils} {}{added} kaj {marks} {} en {class}.",
        plural(pupils, "lernanto", "lernantoj"),
        plural(marks, "noto aŭ rimarko", "notoj aŭ rimarkoj")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Preterlasiĝis 1 ĉelo kun eraro de Excel.".to_owned()
    } else {
        format!("Preterlasiĝis {count} ĉeloj kun eraroj de Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 {
        "Preterlasiĝis 1 vico sen antaŭnomo.".to_owned()
    } else {
        format!("Preterlasiĝis {count} vicoj sen antaŭnomo.")
    }
}

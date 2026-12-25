/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:58.202150
+ Revised: 	2026/12/25 10:33:04.587296
*/

//! The texts about Excel exports and imports, in High Valyrian.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in High Valyrian.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Savi {class} ō {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Excel laborlibro".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Tēstai pēsa sūmi {total} %, nē 100 %: fīnal notai ir tēmpōr.")
        }
        SpreadsheetMessage::ExportHeldBack => "Nē trapasagon: evalvātion ke trapasagon bēvilza nē ir.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => "Notai hen jēdar ir tēmpōr: ōmi kepa dāvi.".to_owned(),
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let what = plural(*count, "notan ja anōtan", "notai ja anōtai");
            format!("Importi dāvi {count} {what} ke ir tōr ēsse {class}. Jaqi?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, .. } => format!("Nē importi: {headers}."),
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 tēksta tolī bōsa syt Excel īles, se ir fīla mirrī ēza: {first}.")
    } else {
        format!("{count} tēkstai tolī bōsa syt Excel īlis, se ir fīla mirrī ēzi. Ēlī: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 { format!(" ({new_pupils} nūvi)") } else { String::new() };
    format!(
        "Importi {pupils} {}{added} ja {marks} {} ir {class}.",
        plural(pupils, "zȳrā", "zȳrāi"),
        plural(marks, "nota ja anōta", "notai ja anōtai")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "1 cella ke ir Excel nōtiv nē importi.".to_owned()
    } else {
        format!("{count} celai ke ir Excel nōtiv nē importi.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 { "1 ordi nē ñoma nē importi.".to_owned() } else { format!("{count} ordi nē ñoma nē importi.") }
}

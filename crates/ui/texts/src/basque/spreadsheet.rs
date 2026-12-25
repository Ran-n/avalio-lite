/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:47.678810
+ Revised: 	2026/12/25 03:50:03.428109
*/

//! The texts about Excel exports and imports, in Basque.

use super::data::numbered;
use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Basque.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("{class} {path}-n gorde da"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Excel liburua".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Proben pisuen batura % {total}, ez % 100: azken notak behin-behinekoak dira.")
        }
        SpreadsheetMessage::ExportHeldBack => "Ez du gainditu: gainditu beharreko ebaluazio bat falta zaio.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => {
            "Ikasturteko notak behin-behinekoak dira: oraindik alda daitezke.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => confirm_overwrite(*count, class),
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{}: {headers}.", plural(*count, "Kanpoan geratu da", "Kanpoan geratu dira"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The question before an import replaces marks already in the class.
fn confirm_overwrite(count: usize, class: &str) -> String {
    if count == 1 {
        format!("Inportatzean, {class}-n jada dagoen nota edo ohar bat ordezkatuko da. Jarraitu?")
    } else {
        format!("Inportatzean, {class}-n jada dauden {count} nota edo oharrak ordezkatuko dira. Jarraitu?")
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("Testu bat luzeegia zen Excelentzat, eta moztuta dago fitxategian: {first}.")
    } else {
        format!("{count} testu luzeegiak ziren Excelentzat, eta moztuta daude fitxategian. Lehenengoa: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 { format!(" ({})", numbered(new_pupils, "berri")) } else { String::new() };
    let (pupils, marks) = (numbered(pupils, "ikasle"), numbered(marks, "nota edo ohar"));
    format!("{class}-n {pupils}{added} eta {marks} inportatu dira.")
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Excelen errore bat zuen gelaxka bat saltatu da.".to_owned()
    } else {
        format!("Excelen errore bat zuten {count} gelaxka saltatu dira.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 {
        "Izenik gabeko lerro bat saltatu da.".to_owned()
    } else {
        format!("Izenik gabeko {count} lerro saltatu dira.")
    }
}

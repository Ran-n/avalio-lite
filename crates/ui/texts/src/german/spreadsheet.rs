/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:03.130539
+ Revised: 	2026/12/24 23:02:43.903914
*/

//! The texts about Excel exports and imports, in German.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in German.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("{class} gespeichert in {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Excel-Arbeitsmappe".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Die Gewichte der Tests ergeben zusammen {total} %, nicht 100 %: Die Gesamtnoten sind vorläufig.")
        }
        SpreadsheetMessage::ExportHeldBack => {
            "Nicht bestanden: Eine Bewertung, die bestanden werden muss, ist es nicht.".to_owned()
        }
        SpreadsheetMessage::ExportYearProvisional => {
            "Die Jahresnoten sind vorläufig: Sie können sich noch ändern.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let (verb, what, existing) = if *count == 1 {
                ("wird", "Note oder Anmerkung", "ist")
            } else {
                ("werden", "Noten oder Anmerkungen", "sind")
            };
            format!("Beim Import {verb} {count} {what} ersetzt, die in {class} schon vorhanden {existing}. Fortfahren?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{}: {headers}.", plural(*count, "Nicht übernommen wurde", "Nicht übernommen wurden"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 Text war zu lang für Excel und ist in der Datei gekürzt: {first}.")
    } else {
        format!("{count} Texte waren zu lang für Excel und sind in der Datei gekürzt. Der erste: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 { format!(" (davon {new_pupils} neu)") } else { String::new() };
    let verb = plural(pupils, "Importiert wurde", "Importiert wurden");
    format!(
        "{verb} {pupils} Schüler{added} und {marks} {} in {class}.",
        plural(marks, "Note oder Anmerkung", "Noten oder Anmerkungen")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "1 Zelle mit einem Excel-Fehler wurde übersprungen.".to_owned()
    } else {
        format!("{count} Zellen mit Excel-Fehlern wurden übersprungen.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 {
        "1 Zeile ohne Vornamen wurde übersprungen.".to_owned()
    } else {
        format!("{count} Zeilen ohne Vornamen wurden übersprungen.")
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:12.355628
+ Revised: 	2026/12/24 23:02:45.969486
*/

//! The texts about Excel exports and imports, in Italian.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Italian.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Classe {class} salvata in {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Cartella di lavoro di Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("I pesi delle verifiche sommano {total}%, non 100%: i voti finali sono provvisori.")
        }
        SpreadsheetMessage::ExportHeldBack => "Non supera: una valutazione che va superata non lo è.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => {
            "I voti dell'anno sono provvisori: possono ancora cambiare.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let (verb, what) = if *count == 1 {
                ("si sostituisce", "voto o osservazione")
            } else {
                ("si sostituiscono", "voti o osservazioni")
            };
            format!("Importando {verb} {count} {what} già presenti in {class}. Continuare?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{}: {headers}.", plural(*count, "Esclusa", "Escluse"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 testo era troppo lungo per Excel ed è tagliato nel file: {first}.")
    } else {
        format!("{count} testi erano troppo lunghi per Excel e sono tagliati nel file. Il primo: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 {
        format!(" ({new_pupils} {})", plural(new_pupils, "nuovo", "nuovi"))
    } else {
        String::new()
    };
    format!(
        "Importati {pupils} {}{added} e {marks} {} in {class}.",
        plural(pupils, "alunno", "alunni"),
        plural(marks, "voto o osservazione", "voti o osservazioni")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Saltata 1 cella con un errore di Excel.".to_owned()
    } else {
        format!("Saltate {count} celle con errori di Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 { "Saltata 1 riga senza nome.".to_owned() } else { format!("Saltate {count} righe senza nome.") }
}

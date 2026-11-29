// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:12.355628
//+ Revised: 	2026/11/28 21:28:12.355628
// -----------------------------------------------------------------------------

//! The texts about Excel exports and imports, in Italian.

use crate::i18n::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Italian.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Classe {class} salvata in {path}"),
        SpreadsheetMessage::SpreadsheetFileType => "Cartella di lavoro di Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("I pesi delle verifiche sommano {total}%, non 100%: i voti finali sono provvisori.")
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

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:09.237531
+ Revised: 	2026/12/24 23:02:35.231360
*/

//! The texts about Excel exports and imports, in Catalan.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Catalan.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("S'ha desat {class} a {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Llibre d'Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Els pesos de les proves sumen {total} %, no el 100 %: les notes finals són provisionals.")
        }
        SpreadsheetMessage::ExportHeldBack => "No aprova: té suspesa una avaluació que cal aprovar.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => {
            "Les notes del curs són provisionals: encara poden canviar.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let (verb, what) = if *count == 1 {
                ("es substituirà", "nota o anotació")
            } else {
                ("es substituiran", "notes o anotacions")
            };
            format!("En importar {verb} {count} {what} que ja hi ha a {class}. Continuar?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{} fora: {headers}.", plural(*count, "Ha quedat", "Han quedat"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 text era massa llarg per a Excel i surt tallat al fitxer: {first}.")
    } else {
        format!("{count} textos eren massa llargs per a Excel i surten tallats al fitxer. El primer: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added =
        if new_pupils > 0 { format!(" ({new_pupils} {})", plural(new_pupils, "nou", "nous")) } else { String::new() };
    let verb = plural(pupils, "S'ha importat", "S'han importat");
    format!(
        "{verb} {pupils} {}{added} i {marks} {} a {class}.",
        plural(pupils, "alumne", "alumnes"),
        plural(marks, "nota o anotació", "notes o anotacions")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "S'ha omès 1 cel·la amb un error d'Excel.".to_owned()
    } else {
        format!("S'han omès {count} cel·les amb errors d'Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 { "S'ha omès 1 fila sense nom.".to_owned() } else { format!("S'han omès {count} files sense nom.") }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 00:26:09.087064
+ Revised: 	2026/12/24 23:02:41.713320
*/

//! The texts about Excel exports and imports, in Galician.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Galician.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Gardouse {class} en {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Libro de Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Os pesos das probas suman {total} %, non 100 %: as notas finais son provisionais.")
        }
        SpreadsheetMessage::ExportHeldBack => "Suspende: ten suspensa unha avaliación que hai que aprobar.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => {
            "As notas do curso son provisionais: aínda poden cambiar.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let (verb, what) = if *count == 1 {
                ("substitúese", "nota ou anotación")
            } else {
                ("substitúense", "notas ou anotacións")
            };
            format!("Ao importar {verb} {count} {what} que xa hai en {class}. Continuar?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{} fóra: {headers}.", plural(*count, "Quedou", "Quedaron"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 texto era longo de máis para Excel e vai cortado no ficheiro: {first}.")
    } else {
        format!("{count} textos eran longos de máis para Excel e van cortados no ficheiro. O primeiro: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added =
        if new_pupils > 0 { format!(" ({new_pupils} {})", plural(new_pupils, "novo", "novos")) } else { String::new() };
    let verb = plural(pupils, "Importouse", "Importáronse");
    format!(
        "{verb} {pupils} {}{added} e {marks} {} en {class}.",
        plural(pupils, "alumno", "alumnos"),
        plural(marks, "nota ou anotación", "notas ou anotacións")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Saltouse 1 cela cun erro de Excel.".to_owned()
    } else {
        format!("Saltáronse {count} celas con erros de Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 { "Saltouse 1 fila sen nome.".to_owned() } else { format!("Saltáronse {count} filas sen nome.") }
}

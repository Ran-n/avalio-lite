/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:51.795681
+ Revised: 	2026/12/24 12:10:38.573213
*/

//! The texts about Excel exports and imports, in Spanish.

use crate::i18n::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Spanish.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Se ha guardado {class} en {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Libro de Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Los pesos de las pruebas suman {total} %, no el 100 %: las notas finales son provisionales.")
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let (verb, what) = if *count == 1 {
                ("se sustituirá", "nota u observación")
            } else {
                ("se sustituirán", "notas u observaciones")
            };
            format!("Al importar {verb} {count} {what} que ya hay en {class}. ¿Continuar?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{} fuera: {headers}.", plural(*count, "Quedó", "Quedaron"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 texto era demasiado largo para Excel y está cortado en el archivo: {first}.")
    } else {
        format!("{count} textos eran demasiado largos para Excel y están cortados en el archivo. El primero: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 {
        format!(" ({new_pupils} {})", plural(new_pupils, "nuevo", "nuevos"))
    } else {
        String::new()
    };
    let verb = plural(pupils, "Se ha importado", "Se han importado");
    format!(
        "{verb} {pupils} {}{added} y {marks} {} en {class}.",
        plural(pupils, "alumno", "alumnos"),
        plural(marks, "nota u observación", "notas u observaciones")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Se omitió 1 celda con un error de Excel.".to_owned()
    } else {
        format!("Se omitieron {count} celdas con errores de Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 {
        "Se omitió 1 fila sin nombre.".to_owned()
    } else {
        format!("Se omitieron {count} filas sin nombre.")
    }
}

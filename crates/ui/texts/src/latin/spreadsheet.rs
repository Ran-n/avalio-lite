/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:21.846210
+ Revised: 	2026/12/25 03:50:09.764015
*/

//! The texts about Excel exports and imports, in Latin.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Latin.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Servata est {class} in {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Liber Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Pondera probationum summam {total} % efficiunt, non 100 %: notae finales provisoriae sunt.")
        }
        SpreadsheetMessage::ExportHeldBack => "Non superavit: aestimatio superanda superata non est.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => "Notae anni provisoriae sunt: adhuc mutari possunt.".to_owned(),
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let what = plural(*count, "notam aut annotationem", "notas aut annotationes");
            format!("Importatio {count} {what} iam in {class} delebit, ut importata ponantur. Pergere?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{}: {headers}.", plural(*count, "Omissa est", "Omissae sunt"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 textus longior erat quam Excel capit et in fasciculo decurtatus est: {first}.")
    } else {
        format!("{count} textus longiores erant quam Excel capit et in fasciculo decurtati sunt. Primus: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added =
        if new_pupils > 0 { format!(" ({new_pupils} {})", plural(new_pupils, "novus", "novi")) } else { String::new() };
    let verb = plural(pupils, "Importatus est", "Importati sunt");
    format!(
        "{verb} {pupils} {}{added} et {marks} {} in {class}.",
        plural(pupils, "discipulus", "discipuli"),
        plural(marks, "nota aut annotatio", "notae aut annotationes")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Omissa est 1 cella cum errore Excel.".to_owned()
    } else {
        format!("Omissae sunt {count} cellae cum erroribus Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 {
        "Omissus est 1 ordo sine praenomine.".to_owned()
    } else {
        format!("Omissi sunt {count} ordines sine praenomine.")
    }
}

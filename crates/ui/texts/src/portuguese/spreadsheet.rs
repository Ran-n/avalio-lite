/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:30.409968
+ Revised: 	2026/12/25 03:50:14.036633
*/

//! The texts about Excel exports and imports, in Portuguese.

use crate::messages::{SpreadsheetMessage, plural};

/// A spreadsheet text in Portuguese.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Guardou-se {class} em {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Livro do Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Os pesos dos testes somam {total}%, não 100%: as classificações finais são provisórias.")
        }
        SpreadsheetMessage::ExportHeldBack => "Reprova: não tem positiva numa avaliação que a exige.".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => {
            "As classificações do ano são provisórias: ainda podem mudar.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let (verb, what) = if *count == 1 {
                ("substitui-se", "nota ou observação")
            } else {
                ("substituem-se", "notas ou observações")
            };
            format!("Ao importar, {verb} {count} {what} que já há em {class}. Continuar?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{} de fora: {headers}.", plural(*count, "Ficou", "Ficaram"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 texto era demasiado longo para o Excel e está cortado no ficheiro: {first}.")
    } else {
        format!("{count} textos eram demasiado longos para o Excel e estão cortados no ficheiro. O primeiro: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added =
        if new_pupils > 0 { format!(" ({new_pupils} {})", plural(new_pupils, "novo", "novos")) } else { String::new() };
    let verb = plural(pupils, "Importou-se", "Importaram-se");
    format!(
        "{verb} {pupils} {}{added} e {marks} {} em {class}.",
        plural(pupils, "aluno", "alunos"),
        plural(marks, "nota ou observação", "notas ou observações")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    if count == 1 {
        "Saltou-se 1 célula com um erro do Excel.".to_owned()
    } else {
        format!("Saltaram-se {count} células com erros do Excel.")
    }
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    if count == 1 {
        "Saltou-se 1 linha sem primeiro nome.".to_owned()
    } else {
        format!("Saltaram-se {count} linhas sem primeiro nome.")
    }
}

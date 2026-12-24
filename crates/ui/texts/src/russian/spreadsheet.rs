/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:40.053711
+ Revised: 	2026/12/24 23:02:51.986542
*/

//! The texts about Excel exports and imports, in Russian.

use super::{counted, plural};
use crate::messages::SpreadsheetMessage;

/// A spreadsheet text in Russian.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("Класс {class} сохранён в {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Книга Excel".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("Веса контрольных в сумме дают {total} %, а не 100 %: итоговые оценки предварительные.")
        }
        SpreadsheetMessage::ExportHeldBack => {
            "Не сдано: не сдано оценивание, которое нужно сдать обязательно.".to_owned()
        }
        SpreadsheetMessage::ExportYearProvisional => {
            "Годовые оценки предварительные: они ещё могут измениться.".to_owned()
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            let verb = plural(*count, "будет заменена", "будут заменены", "будут заменены");
            let what = counted(*count, "оценка или заметка", "оценки или заметки", "оценок или заметок");
            format!("В классе {class} при импорте {verb} {what}. Продолжить?")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count } => {
            format!("{}: {headers}.", plural(*count, "Пропущен столбец", "Пропущены столбцы", "Пропущено столбцов"))
        }
        SpreadsheetMessage::ImportErrorCells { count } => error_cells(*count),
        SpreadsheetMessage::ImportUnnamedRows { count } => unnamed_rows(*count),
    }
}

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("1 текст слишком длинный для Excel и обрезан в файле: {first}.")
    } else {
        format!("Слишком длинные для Excel тексты обрезаны в файле: {count}. Первый: {first}.")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 { format!(" (новых: {new_pupils})") } else { String::new() };
    format!(
        "В {class} импортировано: {}{added} и {}.",
        counted(pupils, "ученик", "ученика", "учеников"),
        counted(marks, "оценка или заметка", "оценки или заметки", "оценок или заметок")
    )
}

/// The cells an import skipped because Excel showed an error in them.
fn error_cells(count: usize) -> String {
    format!("{} с ошибкой Excel.", counted(count, "пропущена ячейка", "пропущены ячейки", "пропущено ячеек"))
}

/// The rows an import skipped because they have no first name.
fn unnamed_rows(count: usize) -> String {
    format!("{} без имени.", counted(count, "пропущена строка", "пропущены строки", "пропущено строк"))
}

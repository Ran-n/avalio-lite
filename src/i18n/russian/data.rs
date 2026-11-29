// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:34.831957
//+ Revised: 	2026/11/28 21:28:34.831957
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Russian.

use super::counted;
use crate::i18n::messages::{DataMessage, renamings};

/// A data text in Russian.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("База данных перемещена в {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "База данных перемещена в {path}, но старую копию в {old} не удалось удалить. Удалите её сами, когда её не использует другая программа."
        ),
        DataMessage::LogsMoved { path } => format!("Журналы перемещены в {path}"),
        DataMessage::DatabaseFileType => "База данных avalio lite".to_owned(),
        DataMessage::BackupFileType => "Резервная копия avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Копия сохранена в {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Восстановлена копия {file}."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Переименованы, потому что такое название уже занято: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "В копии нет классов; ничего не добавлено.".to_owned(),
        DataMessage::LockNeedsPin => "Задайте PIN-код в настройках, чтобы заблокировать программу.".to_owned(),
        DataMessage::PinTurnedOn => "База данных теперь зашифрована вашим PIN-кодом.".to_owned(),
        DataMessage::PinChanged => "PIN-код изменён; база данных заново зашифрована им.".to_owned(),
        DataMessage::PinTurnedOff => "PIN-код удалён; база данных больше не зашифрована.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Заменить всё в программе содержимым копии {file} ({}, {})?\n\nВсе нынешние классы, ученики и оценки будут заменены. Это нельзя отменить. Если они могут понадобиться, сначала экспортируйте их в копию.",
        counted(classes, "класс", "класса", "классов"),
        counted(pupils, "ученик", "ученика", "учеников"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        _ => format!(" ({})", counted(existing, "класс уже был", "класса уже были", "классов уже были")),
    };
    format!(
        "Из {file} добавлено: {} и {}{already}.",
        counted(classes, "класс", "класса", "классов"),
        counted(pupils, "ученик", "ученика", "учеников")
    )
}

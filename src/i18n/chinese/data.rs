// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:13.845640
//+ Revised: 	2026/11/28 21:27:13.845640
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Chinese.

use crate::i18n::messages::{DataMessage, renamings};

/// A data text in Chinese.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("数据库已移动到 {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => {
            format!("数据库已移动到 {path}，但无法删除 {old} 处的旧副本。请在没有其他程序使用时自行删除。")
        }
        DataMessage::LogsMoved { path } => format!("日志已移动到 {path}"),
        DataMessage::DatabaseFileType => "avalio lite 数据库".to_owned(),
        DataMessage::BackupFileType => "avalio lite 备份".to_owned(),
        DataMessage::BackupExported { path } => format!("备份已保存到 {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("已恢复备份 {file}。"),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("因名称已被占用而重命名：{}。", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "备份中没有班级；未添加任何内容。".to_owned(),
        DataMessage::LockNeedsPin => "请先在设置中设置 PIN码，才能锁定程序。".to_owned(),
        DataMessage::PinTurnedOn => "数据库现已用您的 PIN码加密。".to_owned(),
        DataMessage::PinChanged => "PIN码已更改；数据库已用新 PIN码重新加密。".to_owned(),
        DataMessage::PinTurnedOff => "PIN码已删除；数据库现已不再加密。".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "用备份 {file}（{classes} 个班级，{pupils} 名学生）替换程序中的全部内容？\n\n现有的所有班级、学生和成绩都将被替换，此操作无法撤销。如果以后可能还需要它们，请先导出备份。"
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        _ => format!("（其中 {existing} 个班级已存在）"),
    };
    format!("已从 {file} 添加 {classes} 个班级和 {pupils} 名学生{already}。")
}

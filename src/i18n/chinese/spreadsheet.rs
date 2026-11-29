// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:28.628183
//+ Revised: 	2026/11/28 21:27:28.628183
// -----------------------------------------------------------------------------

//! The texts about Excel exports and imports, in Chinese.

use crate::i18n::messages::SpreadsheetMessage;

/// A spreadsheet text in Chinese.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("{class} 已保存到 {path}"),
        SpreadsheetMessage::SpreadsheetFileType => "Excel 工作簿".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("测验权重合计 {total}%，而不是 100%：总评成绩为暂定。")
        }
        SpreadsheetMessage::ConfirmImportOverwrite { count, class } => {
            format!("导入时将替换 {class} 中已有的 {count} 条成绩或备注。是否继续？")
        }
        SpreadsheetMessage::ImportDone { pupils, new_pupils, marks, class } => {
            import_done(*pupils, *new_pupils, *marks, class)
        }
        SpreadsheetMessage::ImportLeftOut { headers, count: _ } => format!("未导入：{headers}。"),
        SpreadsheetMessage::ImportErrorCells { count } => format!("已跳过 {count} 个含 Excel 错误的单元格。"),
        SpreadsheetMessage::ImportUnnamedRows { count } => format!("已跳过 {count} 行没有名字的数据。"),
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 { format!("（其中新增 {new_pupils} 名）") } else { String::new() };
    format!("已导入 {class}：{pupils} 名学生{added}，以及 {marks} 条成绩或备注。")
}

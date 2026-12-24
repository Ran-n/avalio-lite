/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:28.628183
+ Revised: 	2026/12/24 23:02:36.254254
*/

//! The texts about Excel exports and imports, in Chinese.

use crate::messages::SpreadsheetMessage;

/// A spreadsheet text in Chinese.
pub(super) fn message(message: &SpreadsheetMessage) -> String {
    match message {
        SpreadsheetMessage::SheetExported { class, path } => format!("{class} 已保存到 {path}"),
        SpreadsheetMessage::ExportCutCells { count, first } => cut_cells(*count, first),
        SpreadsheetMessage::SpreadsheetFileType => "Excel 工作簿".to_owned(),
        SpreadsheetMessage::ExportWeightsWarning { total } => {
            format!("测验权重合计 {total}%，而不是 100%：总评成绩为暂定。")
        }
        SpreadsheetMessage::ExportHeldBack => "不及格：有一次必须及格的评估未及格。".to_owned(),
        SpreadsheetMessage::ExportYearProvisional => "学年成绩为暂定：仍可能更改。".to_owned(),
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

/// The texts an export cut because a cell of Excel couldn't hold them.
fn cut_cells(count: usize, first: &str) -> String {
    if count == 1 {
        format!("有 1 段文字超出 Excel 的长度限制，已在文件中截断：{first}。")
    } else {
        format!("有 {count} 段文字超出 Excel 的长度限制，已在文件中截断。第一处：{first}。")
    }
}

/// The summary after an import: the pupils and marks it brought in.
fn import_done(pupils: usize, new_pupils: usize, marks: usize, class: &str) -> String {
    let added = if new_pupils > 0 { format!("（其中新增 {new_pupils} 名）") } else { String::new() };
    format!("已导入 {class}：{pupils} 名学生{added}，以及 {marks} 条成绩或备注。")
}

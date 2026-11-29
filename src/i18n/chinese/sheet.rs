// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:25.076937
//+ Revised: 	2026/11/28 21:27:25.076937
// -----------------------------------------------------------------------------

//! The sheet's texts in Chinese: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Chinese.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => {
            format!("删除班级“{class}”及其所有列和成绩？\n\n其中的学生仍保留在其他班级中。")
        }
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("从 {class} 中移除 {pupil}？\n\n其在本班级的成绩将被删除，该学生仍保留在其他班级中。")
        }
        SheetMessage::ConfirmDeleteColumn { column } => format!("删除列“{column}”及其中的所有内容？"),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("删除 {pupil}？该学生不在任何班级中；此操作无法撤销。")
        }
        SheetMessage::UntitledColumn { letter } => format!("第 {letter} 列（无标题）"),
        SheetMessage::EverythingSaved => "所有内容已保存。avalio lite 会在您输入时保存每项更改。".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "您最后一次更改未保存。请重新输入；如果仍然失败，提示会说明原因。".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("删除 {pupil} 的照片？"),
        SheetMessage::PictureFileType => "图片".to_owned(),
        SheetMessage::PupilViewWhileUpdating => {
            "正在下载将重启 avalio lite 的更新。请等待更新完成或取消更新后，再向学生展示成绩。".to_owned()
        }
        SheetMessage::PupilNotInClass => "该学生已不在这个班级中。".to_owned(),
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:38.050199
//+ Revised: 	2026/11/28 21:28:38.050199
// -----------------------------------------------------------------------------

//! The sheet's texts in Russian: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Russian.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Удалить класс «{class}» со всеми его столбцами и оценками?\n\nЕго ученики останутся в других классах."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("Убрать {pupil} из класса {class}?\n\nЕго оценки в этом классе будут удалены. Ученик останется в других классах.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Удалить столбец «{column}» и всё, что в нём записано?")
        }
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Удалить {pupil}? Ученик не состоит ни в одном классе; это нельзя отменить.")
        }
        SheetMessage::UntitledColumn { letter } => format!("столбец {letter} (без названия)"),
        SheetMessage::EverythingSaved => {
            "Всё сохранено. avalio lite сохраняет каждое изменение сразу, при вводе.".to_owned()
        }
        SheetMessage::LastChangeNotSaved => {
            "Ваше последнее изменение не сохранено. Введите его снова; если снова не получится, в сообщении будет сказано почему.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Удалить фото: {pupil}?"),
        SheetMessage::PictureFileType => "Изображение".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "Загружается обновление, которое перезапустит avalio lite. Дождитесь его окончания или отмените его, прежде чем показывать ученику оценки.".to_owned(),
        SheetMessage::PupilNotInClass => "Этого ученика уже нет в классе.".to_owned(),
    }
}

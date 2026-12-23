/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:56.934347
+ Revised: 	2026/12/23 17:19:38.196247
*/

//! The sheet's texts in High Valyrian: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in High Valyrian.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => {
            format!("Dōvi hanōr «{class}» ja ōmi ēs kolūmnai ja notai?\n\nZȳrāi ēs ir ōdi hanōri nē dāvi.")
        }
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Dōvi «{evaluation}» ja ōmi ēs kolūmnai ja notai?\n\nZȳrāi ir hanōr nē dāvi, ja notai ēs ir ōdi evalvātioni."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("Dōvi zȳrā {pupil} ō {class}?\n\nNotai ēs ir ēsse hanōr dōvi. Zȳrā ir ōdi hanōri nē dāvi.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Dōvi kolūmna «{column}» ja ōmi ke tajpat ir ēs?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => {
            format!("Dōvi grūpa «{column}»?\n\nPāri ēza tegot, kesīr notai, hen tēsta pēsa 0 %.")
        }
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Dōvi zȳrā {pupil}? Nē ir ēsse hanōr; nē pōte ōdi.")
        }
        SheetMessage::UntitledColumn { letter } => format!("kolūmna {letter} (nē nōmi)"),
        SheetMessage::EverythingSaved => "Ōmi ir savi. avalio lite savi ōmi dāvi dum tajpis.".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "Ēs lasta dāvi nē ir savi. Tajpis ō anōn; ke ir ōdi, mesāj sōvi kiḫ.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Dōvi imāj dō {pupil}?"),
        SheetMessage::PictureFileType => "Imāj".to_owned(),
        SheetMessage::PupilViewWhileUpdating => {
            "Nūvis ir elōdōn ke avalio lite zirāni. Jaqi ō ēs, pe ōvi ō ēs; ōdan ō, ēnkor sōvi notai zȳrā.".to_owned()
        }
        SheetMessage::PupilNotInClass => "Ēs zȳrā nē ir ēsse hanōr nūn.".to_owned(),
    }
}

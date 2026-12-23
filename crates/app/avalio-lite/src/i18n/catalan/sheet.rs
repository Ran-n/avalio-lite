/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:06.395350
+ Revised: 	2026/12/23 17:19:08.327978
*/

//! The sheet's texts in Catalan: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Catalan.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Vols eliminar la classe «{class}» amb totes les seves columnes i notes?\n\nEls seus alumnes continuen a les altres classes."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Vols eliminar «{evaluation}» amb totes les seves columnes i notes?\n\nEls alumnes continuen a la classe, amb les seves notes a les altres avaluacions."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("Treure {pupil} de {class}?\n\nS'esborren les seves notes en aquesta classe. Continua a les altres classes.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Eliminar la columna «{column}» i tot el que s'hi ha escrit?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Eliminar el grup «{column}»?\n\nLes seves parts es queden, amb les notes, com a proves que pesen un 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Eliminar {pupil}? No és a cap classe; no es pot desfer.")
        }
        SheetMessage::UntitledColumn { letter } => format!("columna {letter} (sense títol)"),
        SheetMessage::EverythingSaved => "Tot està desat. avalio lite desa cada canvi en escriure'l.".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "El teu últim canvi no s'ha desat. Torna-l'hi a escriure; si torna a fallar, el missatge diu per què.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Eliminar la foto de {pupil}?"),
        SheetMessage::PictureFileType => "Imatge".to_owned(),
        SheetMessage::PupilViewWhileUpdating => {
            "S'està descarregant una actualització que reiniciarà avalio lite. Espera que acabi, o cancel·la-la, abans de mostrar les notes a un alumne.".to_owned()
        }
        SheetMessage::PupilNotInClass => "Aquest alumne ja no és en aquesta classe.".to_owned(),
    }
}

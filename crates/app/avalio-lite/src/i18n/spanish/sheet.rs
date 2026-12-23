/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:50.549892
+ Revised: 	2026/12/23 17:19:36.649231
*/

//! The sheet's texts in Spanish: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Spanish.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "¿Eliminar la clase «{class}» con todas sus columnas y notas?\n\nSus alumnos siguen en las otras clases."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "¿Eliminar «{evaluation}» con todas sus columnas y notas?\n\nLos alumnos siguen en la clase, con sus notas en las otras evaluaciones."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("¿Quitar a {pupil} de {class}?\n\nSus notas en esta clase se borran. Sigue en las otras clases.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("¿Eliminar la columna «{column}» y todo lo que se escribió en ella?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "¿Eliminar el grupo «{column}»?\n\nSus partes se quedan, con sus notas, como pruebas que pesan un 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("¿Eliminar a {pupil}? No está en ninguna clase; no se puede deshacer.")
        }
        SheetMessage::UntitledColumn { letter } => format!("columna {letter} (sin título)"),
        SheetMessage::EverythingSaved => "Todo está guardado. avalio lite guarda cada cambio al escribirlo.".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "Tu último cambio no se ha guardado. Vuelve a escribirlo; si vuelve a fallar, el mensaje dice por qué.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("¿Eliminar la foto de {pupil}?"),
        SheetMessage::PictureFileType => "Imagen".to_owned(),
        SheetMessage::PupilViewWhileUpdating => {
            "Se está descargando una actualización que reiniciará avalio lite. Espera a que termine, o cancélala, antes de mostrarle las notas a un alumno.".to_owned()
        }
        SheetMessage::PupilNotInClass => "Ese alumno ya no está en esta clase.".to_owned(),
    }
}

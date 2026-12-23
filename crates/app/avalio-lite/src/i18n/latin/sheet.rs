/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:20.350413
+ Revised: 	2026/12/23 17:19:26.292898
*/

//! The sheet's texts in Latin: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Latin.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Delere classem «{class}» cum omnibus columnis et notis?\n\nEius discipuli in aliis classibus manent."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Delere «{evaluation}» cum omnibus columnis et notis?\n\nDiscipuli in classe manent, cum notis suis in aliis aestimationibus."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => format!(
            "Discipulum {pupil} ex {class} removere?\n\nNotae eius in hac classe delebuntur. In aliis classibus manet."
        ),
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Delere columnam «{column}» et omnia, quae in ea scripta sunt?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Delere coetum «{column}»?\n\nPartes eius cum notis manent, ut probationes ponderis 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Delere {pupil}? In nulla classe est; hoc revocari non potest.")
        }
        SheetMessage::UntitledColumn { letter } => format!("columna {letter} (sine titulo)"),
        SheetMessage::EverythingSaved => "Omnia servata sunt. avalio lite omnem mutationem dum scribis servat.".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "Ultima tua mutatio servata non est. Iterum scribe eam; si adhuc deficit, nuntius dicit cur.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Imaginem {pupil} delere?"),
        SheetMessage::PictureFileType => "Imago".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "Renovatio deponitur, quae avalio lite reincipiet. Expecta eam aut irrita, antequam notas discipulo ostendas.".to_owned(),
        SheetMessage::PupilNotInClass => "Ille discipulus iam in hac classe non est.".to_owned(),
    }
}

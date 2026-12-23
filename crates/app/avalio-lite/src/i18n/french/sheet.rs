/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:49.703434
+ Revised: 	2026/12/23 17:19:15.963622
*/

//! The sheet's texts in French: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in French.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Supprimer la classe « {class} » avec toutes ses colonnes et notes ?\n\nSes élèves restent dans leurs autres classes."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Supprimer « {evaluation} » avec toutes ses colonnes et notes ?\n\nLes élèves restent dans la classe, avec leurs notes des autres évaluations."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("Retirer {pupil} de {class} ?\n\nSes notes dans cette classe seront supprimées. L'élève reste dans ses autres classes.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Supprimer la colonne « {column} » et tout ce qui y est saisi ?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Supprimer le groupe « {column} » ?\n\nSes parties restent, avec leurs notes, comme des contrôles pesant 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Supprimer {pupil} ? Cet élève n'est dans aucune classe ; cette action est irréversible.")
        }
        SheetMessage::UntitledColumn { letter } => format!("colonne {letter} (sans titre)"),
        SheetMessage::EverythingSaved => {
            "Tout est enregistré. avalio lite enregistre chaque modification au fil de ta saisie.".to_owned()
        }
        SheetMessage::LastChangeNotSaved => {
            "Ta dernière modification n'a pas été enregistrée. Saisis-la à nouveau ; si cela échoue encore, le message indique pourquoi.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Supprimer la photo de {pupil} ?"),
        SheetMessage::PictureFileType => "Image".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "Une mise à jour est en cours de téléchargement et va redémarrer avalio lite. Attends-la, ou annule-la, avant de montrer ses notes à un élève.".to_owned(),
        SheetMessage::PupilNotInClass => "Cet élève ne fait plus partie de cette classe.".to_owned(),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:10.498817
+ Revised: 	2026/12/23 17:19:22.964988
*/

//! The sheet's texts in Italian: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Italian.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Eliminare la classe «{class}» con tutte le sue colonne e i suoi voti?\n\nI suoi alunni restano nelle altre classi."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Eliminare «{evaluation}» con tutte le sue colonne e i suoi voti?\n\nGli alunni restano nella classe, con i loro voti nelle altre valutazioni."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("Rimuovere {pupil} da {class}?\n\nI suoi voti in questa classe verranno eliminati. Resta nelle altre classi.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Eliminare la colonna «{column}» e tutto ciò che vi è scritto?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Eliminare il gruppo «{column}»?\n\nLe sue parti restano, con i loro voti, come verifiche che pesano lo 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Eliminare {pupil}? Non è in nessuna classe; non si può annullare.")
        }
        SheetMessage::UntitledColumn { letter } => format!("colonna {letter} (senza titolo)"),
        SheetMessage::EverythingSaved => {
            "Tutto è salvato. avalio lite salva ogni modifica mentre scrivi.".to_owned()
        }
        SheetMessage::LastChangeNotSaved => {
            "L'ultima modifica non è stata salvata. Scrivila di nuovo; se continua a non riuscire, il messaggio dice perché.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Eliminare la foto di {pupil}?"),
        SheetMessage::PictureFileType => "Immagine".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "È in corso il download di un aggiornamento che riavvierà avalio lite. Aspetta che finisca, oppure annullalo, prima di mostrare i voti a un alunno.".to_owned(),
        SheetMessage::PupilNotInClass => "Quell'alunno non è più in questa classe.".to_owned(),
    }
}

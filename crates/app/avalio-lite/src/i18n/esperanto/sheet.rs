/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:36.783637
+ Revised: 	2026/12/23 17:19:14.456861
*/

//! The sheet's texts in Esperanto: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Esperanto.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Ĉu forigi la klason «{class}» kun ĉiuj ĝiaj kolumnoj kaj notoj?\n\nLiaj lernantoj restas en iliaj aliaj klasoj."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Ĉu forigi «{evaluation}» kun ĉiuj ĝiaj kolumnoj kaj notoj?\n\nLa lernantoj restas en la klaso, kun siaj notoj en la aliaj taksadoj."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => format!(
            "Ĉu forigi la lernanton {pupil} el {class}?\n\nLa notoj de la lernanto en ĉi tiu klaso estos forigitaj. La lernanto restas en siaj aliaj klasoj."
        ),
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Ĉu forigi la kolumnon «{column}» kaj ĉion, kio estas tajpita en ĝi?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Ĉu forigi la grupon «{column}»?\n\nĜiaj partoj restas, kun siaj notoj, kiel testoj kun pezo de 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Ĉu forigi la lernanton {pupil}? Lernanto ne estas en iu ajn klaso; tio ne eblas malfari.")
        }
        SheetMessage::UntitledColumn { letter } => format!("kolumno {letter} (sen titolo)"),
        SheetMessage::EverythingSaved => "Ĉio estas konservita. avalio lite konservas ĉiun ŝanĝon dum vi tajpas.".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "Via lasta ŝanĝo ne estis konservita. Tajpu ĝin denove; se ĝi denove malsukcesas, la mesaĝo diras kial.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Ĉu forigi la bildon de {pupil}?"),
        SheetMessage::PictureFileType => "Bildo".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "Ĝisdatigo elŝutiĝas kaj rekomencigos avalio lite. Atendu ĝin, aŭ nuligu ĝin, antaŭ ol montri al lernanto liajn notojn.".to_owned(),
        SheetMessage::PupilNotInClass => "Tiu lernanto jam ne estas en ĉi tiu klaso.".to_owned(),
    }
}

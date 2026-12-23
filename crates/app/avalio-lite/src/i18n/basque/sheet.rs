/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:46.383238
+ Revised: 	2026/12/23 17:19:06.679713
*/

//! The sheet's texts in Basque: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Basque.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "«{class}» klasea eta bere zutabe eta nota guztiak ezabatu?\n\nIkasleak beste klaseetan jarraituko dute."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "«{evaluation}» eta bere zutabe eta nota guztiak ezabatu?\n\nIkasleak klasean geratzen dira, beste ebaluazioetako notekin."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("{pupil} «{class}» klasetik kendu?\n\nKlase honetako notak ezabatuko dira. Beste klaseetan jarraitzen du.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("«{column}» zutabea eta bertan idatzitako guztia ezabatu?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "«{column}» taldea ezabatu?\n\nBere zatiak geratzen dira, notekin, % 0 pisatzen duten proba gisa."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("{pupil} ezabatu? Ez dago inongo klasetan; ezin da desegin.")
        }
        SheetMessage::UntitledColumn { letter } => format!("{letter} zutabea (izenbururik gabe)"),
        SheetMessage::EverythingSaved => "Dena gordeta dago. avalio lite aldaketa bakoitza idaztean gordetzen du.".to_owned(),
        SheetMessage::LastChangeNotSaved => {
            "Azken aldaketa ez da gorde. Idatzi berriro; berriro huts egiten badu, mezuak zergatia esaten du.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("{pupil}-ren argazkia ezabatu?"),
        SheetMessage::PictureFileType => "Irudia".to_owned(),
        SheetMessage::PupilViewWhileUpdating => {
            "Avalio lite berrabiaraziko duen eguneratze bat deskargatzen ari da. Itxaron amaitu arte, edo utzi, ikasle bati notak erakutsi aurretik.".to_owned()
        }
        SheetMessage::PupilNotInClass => "Ikasle hori ez dago klase honetan jada.".to_owned(),
    }
}

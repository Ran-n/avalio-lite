/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:00.233131
+ Revised: 	2026/12/23 17:19:20.551750
*/

//! The sheet's texts in German: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in German.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Klasse „{class}“ mit allen Spalten und Noten löschen?\n\nIhre Schüler bleiben in den anderen Klassen."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "„{evaluation}“ mit allen Spalten und Noten löschen?\n\nDie Schüler bleiben in der Klasse, mit ihren Noten in den anderen Bewertungen."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("{pupil} aus {class} entfernen?\n\nDessen Noten in dieser Klasse werden gelöscht. Der Schüler bleibt in den anderen Klassen.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Spalte „{column}“ und alles, was darin eingetragen wurde, löschen?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Gruppe „{column}“ löschen?\n\nIhre Teile bleiben mit ihren Noten erhalten, als Tests mit 0 % Gewicht."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("{pupil} löschen? Der Schüler ist in keiner Klasse; das kann nicht rückgängig gemacht werden.")
        }
        SheetMessage::UntitledColumn { letter } => format!("Spalte {letter} (ohne Titel)"),
        SheetMessage::EverythingSaved => {
            "Alles ist gespeichert. avalio lite speichert jede Änderung beim Schreiben.".to_owned()
        }
        SheetMessage::LastChangeNotSaved => {
            "Ihre letzte Änderung wurde nicht gespeichert. Geben Sie sie erneut ein; wenn es immer noch fehlschlägt, sagt die Meldung, warum.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Foto von {pupil} löschen?"),
        SheetMessage::PictureFileType => "Bild".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "Eine Aktualisierung wird heruntergeladen, die avalio lite neu startet. Warten Sie, bis sie fertig ist, oder brechen Sie sie ab, bevor Sie einem Schüler seine Noten zeigen.".to_owned(),
        SheetMessage::PupilNotInClass => "Dieser Schüler ist nicht mehr in dieser Klasse.".to_owned(),
    }
}

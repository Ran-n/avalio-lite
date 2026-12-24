/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 00:26:09.757616
+ Revised: 	2026/12/23 17:19:46.833193
*/

//! The sheet's texts: one of each, checked in both languages.

use avalio_lite_ui_texts::{Message, SheetMessage};

use super::assert_messages_translated;

/// One of each sheet message. The match below has no wildcard, so a new variant won't compile until
/// it is added here too, and then this topic's test checks its translation.
pub fn every_sheet_message() -> Vec<Message<'static>> {
    let all = [
        SheetMessage::ConfirmDeleteClass { class: "1A" },
        SheetMessage::ConfirmDeleteEvaluation { evaluation: "2nd evaluation" },
        SheetMessage::ConfirmRemovePupil { pupil: "Ana", class: "1A" },
        SheetMessage::ConfirmDeleteColumn { column: "Exam" },
        SheetMessage::ConfirmDeleteGroup { column: "Projects" },
        SheetMessage::ConfirmDeletePupil { pupil: "Ana" },
        SheetMessage::UntitledColumn { letter: "D" },
        SheetMessage::EverythingSaved,
        SheetMessage::LastChangeNotSaved,
        SheetMessage::ConfirmRemovePicture { name: "Ana" },
        SheetMessage::PictureFileType,
        SheetMessage::PupilViewWhileUpdating,
        SheetMessage::PupilNotInClass,
    ];
    for message in &all {
        match message {
            SheetMessage::ConfirmDeleteClass { .. }
            | SheetMessage::ConfirmDeleteEvaluation { .. }
            | SheetMessage::ConfirmRemovePupil { .. }
            | SheetMessage::ConfirmDeleteColumn { .. }
            | SheetMessage::ConfirmDeleteGroup { .. }
            | SheetMessage::ConfirmDeletePupil { .. }
            | SheetMessage::UntitledColumn { .. }
            | SheetMessage::EverythingSaved
            | SheetMessage::LastChangeNotSaved
            | SheetMessage::ConfirmRemovePicture { .. }
            | SheetMessage::PictureFileType
            | SheetMessage::PupilViewWhileUpdating
            | SheetMessage::PupilNotInClass => {}
        }
    }
    all.into_iter().map(Message::Sheet).collect()
}

#[test]
fn every_sheet_message_is_translated_and_keeps_its_details() {
    assert_messages_translated(&every_sheet_message());
}

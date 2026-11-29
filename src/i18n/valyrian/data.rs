// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:54.325726
//+ Revised: 	2026/11/28 21:28:54.325726
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in High Valyrian.

use crate::i18n::messages::{DataMessage, counted, renamings};

/// A data text in High Valyrian.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Databāsa mōzi ō {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Databāsa mōzi ō {path}, pe ōdi kopia ir {old} nē pōte dōvi. Dōvi ēs ipse, ke nēmen anōn programi ēsse lōnas."
        ),
        DataMessage::LogsMoved { path } => format!("Rekordi mōzi ō {path}"),
        DataMessage::DatabaseFileType => "avalio lite databāsa".to_owned(),
        DataMessage::BackupFileType => "avalio lite kopia".to_owned(),
        DataMessage::BackupExported { path } => format!("Kopia savi ō {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Zirāni kopia {file}."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Nūvi nōma dō ñoma ōdi ir tōr: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "Kopia nē hanōri ōmi; nēmen ir ēs nūvi.".to_owned(),
        DataMessage::LockNeedsPin => "Nūvi PIN ir Tōrhys ke lōrvi aplikāsa.".to_owned(),
        DataMessage::PinTurnedOn => "Databāsa ir kryptat ke ēs PIN.".to_owned(),
        DataMessage::PinChanged => "PIN dāvi; databāsa ir kryptat ke ēs kiḫ.".to_owned(),
        DataMessage::PinTurnedOff => "PIN dōvi; databāsa nē ir kryptat.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Dāvi ōmi ir aplikāsa ke kopia {file} ({}, {})?\n\nOmi hanōri, zȳrāi ja notai ke ir nūn ir aplikāsa, ōmi dāvi. Nē pōte ōdi. Savi kopia ēdra, ke ēs ñōvi kōria ōmi.",
        counted(classes, "hanōr", "hanōri"),
        counted(pupils, "zȳrā", "zȳrāi"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 ir tōr)".to_owned(),
        _ => format!(" ({existing} ir tōr)"),
    };
    format!("Nūvi {} ja {}{already} ō {file}.", counted(classes, "hanōr", "hanōri"), counted(pupils, "zȳrā", "zȳrāi"))
}

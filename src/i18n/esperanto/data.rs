// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:33.347627
//+ Revised: 	2026/11/28 21:27:33.347627
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Esperanto.

use crate::i18n::messages::{DataMessage, counted, renamings};

/// A data text in Esperanto.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Datumbazo movita al {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Datumbazo movita al {path}, sed la malnova kopio ĉe {old} ne povis esti forigita. Forigu ĝin mem, kiam neniu alia programo uzas ĝin."
        ),
        DataMessage::LogsMoved { path } => format!("Protokoloj movitaj al {path}"),
        DataMessage::DatabaseFileType => "avalio lite datumbazo".to_owned(),
        DataMessage::BackupFileType => "avalio lite savkopio".to_owned(),
        DataMessage::BackupExported { path } => format!("Savkopio konservita al {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Restarigita la savkopio {file}."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Renomitaj, ĉar la nomo jam ekzistis: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "La savkopio ne havas klasojn; nenio estis aldonita.".to_owned(),
        DataMessage::LockNeedsPin => "Agordu PIN en Agordoj por ŝlosi la aplikaĵon.".to_owned(),
        DataMessage::PinTurnedOn => "La datumbazo nun estas ĉifrita per via PIN.".to_owned(),
        DataMessage::PinChanged => "PIN ŝanĝita; la datumbazo estas denove ĉifrita per ĝi.".to_owned(),
        DataMessage::PinTurnedOff => "PIN forigita; la datumbazo ne plu estas ĉifrita.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Ĉu anstataŭigi ĉion en la aplikaĵo per la savkopio {file} ({}, {})?\n\nĈiuj klasoj, lernantoj kaj notoj, kiuj nun estas en la aplikaĵo, estos anstataŭigitaj. Oni ne povas malfari tion. Eksportu savkopion antaŭe, se vi eble bezonos ilin.",
        counted(classes, "klaso", "klasoj"),
        counted(pupils, "lernanto", "lernantoj"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 jam estis ĉi tie)".to_owned(),
        _ => format!(" ({existing} jam estis ĉi tie)"),
    };
    format!(
        "Aldoniĝis {} kaj {}{already} el {file}.",
        counted(classes, "klaso", "klasoj"),
        counted(pupils, "lernanto", "lernantoj")
    )
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:06.901575
//+ Revised: 	2026/11/28 21:28:06.901575
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Italian.

use crate::i18n::messages::{DataMessage, counted, renamings};

/// A data text in Italian.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Database spostato in {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Database spostato in {path}, ma non è stato possibile eliminare la vecchia copia in {old}. Eliminala tu quando nessun altro programma la usa."
        ),
        DataMessage::LogsMoved { path } => format!("Registri spostati in {path}"),
        DataMessage::DatabaseFileType => "Database di avalio lite".to_owned(),
        DataMessage::BackupFileType => "Backup di avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Backup salvato in {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Backup {file} ripristinato."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Rinominate perché il nome era già in uso: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "Il backup non contiene classi; non è stato aggiunto nulla.".to_owned(),
        DataMessage::LockNeedsPin => "Imposta un PIN nelle Impostazioni per bloccare l'app.".to_owned(),
        DataMessage::PinTurnedOn => "Il database è ora cifrato con il tuo PIN.".to_owned(),
        DataMessage::PinChanged => "PIN cambiato; il database è stato cifrato di nuovo con il nuovo PIN.".to_owned(),
        DataMessage::PinTurnedOff => "PIN rimosso; il database non è più cifrato.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Sostituire tutto ciò che c'è nell'app con il backup {file} ({}, {})?\n\nVerranno sostituite tutte le classi, gli alunni e i voti presenti ora. Non si può annullare. Esporta prima un backup, se potresti averne bisogno.",
        counted(classes, "classe", "classi"),
        counted(pupils, "alunno", "alunni"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 era già presente)".to_owned(),
        _ => format!(" ({existing} erano già presenti)"),
    };
    format!(
        "Aggiunti {} e {}{already} da {file}.",
        counted(classes, "classe", "classi"),
        counted(pupils, "alunno", "alunni")
    )
}

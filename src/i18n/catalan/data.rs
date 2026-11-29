// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:54.218078
//+ Revised: 	2026/11/28 21:26:54.218078
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Catalan.

use crate::i18n::messages::{DataMessage, counted, plural, renamings};

/// A data text in Catalan.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Base de dades moguda a {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Base de dades moguda a {path}, però no s'ha pogut esborrar la còpia antiga de {old}. Esborra-la tu quan cap altre programa no la faci servir."
        ),
        DataMessage::LogsMoved { path } => format!("Registres moguts a {path}"),
        DataMessage::DatabaseFileType => "Base de dades d'avalio lite".to_owned(),
        DataMessage::BackupFileType => "Còpia de seguretat d'avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Còpia desada a {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("S'ha restaurat la còpia {file}."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Reanomenades perquè el nom ja existia: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "La còpia no té classes; no s'ha afegit res.".to_owned(),
        DataMessage::LockNeedsPin => "Defineix un PIN a Configuració per bloquejar l'aplicació.".to_owned(),
        DataMessage::PinTurnedOn => "La base de dades ja està xifrada amb el teu PIN.".to_owned(),
        DataMessage::PinChanged => "PIN canviat; la base de dades s'ha tornat a xifrar amb ell.".to_owned(),
        DataMessage::PinTurnedOff => "PIN eliminat; la base de dades ja no està xifrada.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Substituir tot el que hi ha a l'aplicació per la còpia {file} ({}, {})?\n\nS'substitueixen totes les classes, alumnes i notes que hi ha ara. No es pot desfer. Exporta abans una còpia si la pots necessitar.",
        counted(classes, "classe", "classes"),
        counted(pupils, "alumne", "alumnes"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 ja hi era)".to_owned(),
        _ => format!(" ({existing} ja hi eren)"),
    };
    let verb = plural(classes, "S'ha afegit", "S'han afegit");
    format!(
        "{verb} {} i {}{already} des de {file}.",
        counted(classes, "classe", "classes"),
        counted(pupils, "alumne", "alumnes")
    )
}

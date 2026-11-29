// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:43.954533
//+ Revised: 	2026/11/28 21:27:43.954533
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in French.

use super::counted;
use crate::i18n::messages::{DataMessage, renamings};

/// A data text in French.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Base de données déplacée vers {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Base de données déplacée vers {path}, mais l'ancienne copie dans {old} n'a pas pu être supprimée. Supprime-la toi-même quand aucun autre programme ne l'utilise."
        ),
        DataMessage::LogsMoved { path } => format!("Journaux déplacés vers {path}"),
        DataMessage::DatabaseFileType => "Base de données avalio lite".to_owned(),
        DataMessage::BackupFileType => "Sauvegarde avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Sauvegarde enregistrée dans {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("La sauvegarde {file} a été restaurée."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Renommées car le nom était déjà pris : {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "La sauvegarde ne contient aucune classe ; rien n'a été ajouté.".to_owned(),
        DataMessage::LockNeedsPin => {
            "Définis un code PIN dans les Paramètres pour verrouiller l'application.".to_owned()
        }
        DataMessage::PinTurnedOn => "La base de données est maintenant chiffrée avec ton code PIN.".to_owned(),
        DataMessage::PinChanged => "Code PIN modifié ; la base de données a été rechiffrée avec le nouveau.".to_owned(),
        DataMessage::PinTurnedOff => "Code PIN retiré ; la base de données n'est plus chiffrée.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Remplacer tout ce qui se trouve dans l'application par la sauvegarde {file} ({}, {}) ?\n\nToutes les classes, tous les élèves et toutes les notes actuels seront remplacés. Cette action est irréversible. Exporte d'abord une sauvegarde si tu pourrais en avoir besoin.",
        counted(classes, "classe", "classes"),
        counted(pupils, "élève", "élèves"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 était déjà là)".to_owned(),
        _ => format!(" ({existing} étaient déjà là)"),
    };
    format!(
        "Ajout de {} et {}{already} depuis {file}.",
        counted(classes, "classe", "classes"),
        counted(pupils, "élève", "élèves")
    )
}

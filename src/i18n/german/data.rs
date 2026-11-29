// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:56.339889
//+ Revised: 	2026/11/28 21:27:56.339889
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in German.

use crate::i18n::messages::{DataMessage, counted, plural, renamings};

/// A data text in German.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Datenbank nach {path} verschoben"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Datenbank nach {path} verschoben, aber die alte Kopie unter {old} konnte nicht gelöscht werden. Löschen Sie sie, wenn kein anderes Programm sie mehr verwendet."
        ),
        DataMessage::LogsMoved { path } => format!("Protokolle nach {path} verschoben"),
        DataMessage::DatabaseFileType => "avalio lite-Datenbank".to_owned(),
        DataMessage::BackupFileType => "avalio lite-Sicherungskopie".to_owned(),
        DataMessage::BackupExported { path } => format!("Sicherungskopie gespeichert in {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Sicherungskopie {file} wiederhergestellt."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Umbenannt, weil der Name schon vergeben war: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => {
            "Die Sicherungskopie enthält keine Klassen; es wurde nichts hinzugefügt.".to_owned()
        }
        DataMessage::LockNeedsPin => "Legen Sie in den Einstellungen eine PIN fest, um die App zu sperren.".to_owned(),
        DataMessage::PinTurnedOn => "Die Datenbank ist jetzt mit Ihrer PIN verschlüsselt.".to_owned(),
        DataMessage::PinChanged => "PIN geändert; die Datenbank wurde damit neu verschlüsselt.".to_owned(),
        DataMessage::PinTurnedOff => "PIN entfernt; die Datenbank ist jetzt nicht mehr verschlüsselt.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Alles in der App durch die Sicherungskopie {file} ersetzen ({}, {})?\n\nAlle aktuellen Klassen, Schüler und Noten werden ersetzt. Das kann nicht rückgängig gemacht werden. Exportieren Sie vorher eine Sicherungskopie, falls Sie die jetzigen Daten noch brauchen könnten.",
        counted(classes, "Klasse", "Klassen"),
        counted(pupils, "Schüler", "Schüler"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 war schon vorhanden)".to_owned(),
        _ => format!(" ({existing} waren schon vorhanden)"),
    };
    let verb = plural(classes, "Hinzugefügt wurde", "Hinzugefügt wurden");
    format!(
        "{verb} {} und {}{already} aus {file}.",
        counted(classes, "Klasse", "Klassen"),
        counted(pupils, "Schüler", "Schüler")
    )
}

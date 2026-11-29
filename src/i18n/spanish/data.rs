// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:43.401192
//+ Revised: 	2026/11/28 21:28:43.401192
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Spanish.

use crate::i18n::messages::{DataMessage, counted, plural, renamings};

/// A data text in Spanish.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Base de datos movida a {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Base de datos movida a {path}, pero no se pudo borrar la copia antigua de {old}. Bórrala tú cuando ningún otro programa la use."
        ),
        DataMessage::LogsMoved { path } => format!("Registros movidos a {path}"),
        DataMessage::DatabaseFileType => "Base de datos de avalio lite".to_owned(),
        DataMessage::BackupFileType => "Copia de seguridad de avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Copia guardada en {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Se ha restaurado la copia {file}."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Renombradas porque el nombre ya existía: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "La copia no tiene clases; no se ha añadido nada.".to_owned(),
        DataMessage::LockNeedsPin => "Define un PIN en Ajustes para bloquear la aplicación.".to_owned(),
        DataMessage::PinTurnedOn => "La base de datos ya está cifrada con tu PIN.".to_owned(),
        DataMessage::PinChanged => "PIN cambiado; la base de datos se ha vuelto a cifrar con él.".to_owned(),
        DataMessage::PinTurnedOff => "PIN eliminado; la base de datos ya no está cifrada.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "¿Sustituir todo lo que hay en la aplicación por la copia {file} ({}, {})?\n\nSe sustituyen todas las clases, alumnos y notas que hay ahora. No se puede deshacer. Exporta antes una copia si puede que la necesites.",
        counted(classes, "clase", "clases"),
        counted(pupils, "alumno", "alumnos"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 ya estaba)".to_owned(),
        _ => format!(" ({existing} ya estaban)"),
    };
    let verb = plural(classes, "Se ha añadido", "Se han añadido");
    format!(
        "{verb} {} y {}{already} desde {file}.",
        counted(classes, "clase", "clases"),
        counted(pupils, "alumno", "alumnos")
    )
}

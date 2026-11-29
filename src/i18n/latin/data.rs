// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:16.134273
//+ Revised: 	2026/11/28 21:28:16.134273
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Latin.

use crate::i18n::messages::{DataMessage, counted, plural, renamings};

/// A data text in Latin.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Tabula datorum mota est ad {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Tabula datorum mota est ad {path}, sed vetus exemplar ad {old} deleri non potuit. Dele tu ipse, cum nullus alius programmatis id utitur."
        ),
        DataMessage::LogsMoved { path } => format!("Commentarii moti ad {path}"),
        DataMessage::DatabaseFileType => "Tabula datorum avalio lite".to_owned(),
        DataMessage::BackupFileType => "Exemplar avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Exemplar servatum ad {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Exemplar {file} restitutum."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Renominatae, quia nomen iam occupatum erat: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "Exemplar classes non habet; nihil additum est.".to_owned(),
        DataMessage::LockNeedsPin => "Pone PIN in Optionibus ut applicationem obseres.".to_owned(),
        DataMessage::PinTurnedOn => "Tabula datorum nunc PIN tuo cryptatur.".to_owned(),
        DataMessage::PinChanged => "PIN mutatum; tabula datorum eo de novo cryptatur.".to_owned(),
        DataMessage::PinTurnedOff => "PIN sublatum; tabula datorum iam non cryptatur.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Substituere omnia in applicatione exemplari {file} ({}, {})?\n\nOmnes classes, discipuli et notae, quae nunc in applicatione sunt, substituentur. Hoc revocari non potest. Exemplar prius exporta, si ea fortasse desideras.",
        counted(classes, "classis", "classes"),
        counted(pupils, "discipulus", "discipuli"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 iam aderat)".to_owned(),
        _ => format!(" ({existing} iam aderant)"),
    };
    let verb = plural(classes, "Addita est", "Additae sunt");
    format!(
        "{verb} {} et {}{already} ex {file}.",
        counted(classes, "classis", "classes"),
        counted(pupils, "discipulus", "discipuli")
    )
}

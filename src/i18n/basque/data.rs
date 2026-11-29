// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:39.630360
//+ Revised: 	2026/11/28 21:26:39.630360
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Basque.

use crate::i18n::messages::{DataMessage, counted, plural, renamings};

/// A data text in Basque.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Datu-basea {path}-ra mugitu da"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Datu-basea {path}-ra mugitu da, baina ezin izan da {old}-ko kopia zaharra ezabatu. Ezabatu zuk beste programarik erabiltzen ez duenean."
        ),
        DataMessage::LogsMoved { path } => format!("Erregistroak {path}-ra mugitu dira"),
        DataMessage::DatabaseFileType => "avalio lite-ko datu-basea".to_owned(),
        DataMessage::BackupFileType => "avalio lite-ko babeskopia".to_owned(),
        DataMessage::BackupExported { path } => format!("Kopia {path}-n gorde da"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("{file} kopia berreskuratu da."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Izena aldatu da, izena jada zegoelako: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "Kopiak ez du klaserik; ez da ezer gehitu.".to_owned(),
        DataMessage::LockNeedsPin => "Ezarri PIN bat Ezarpenetan aplikazioa blokeatzeko.".to_owned(),
        DataMessage::PinTurnedOn => "Datu-basea zure PINarekin zifratuta dago jada.".to_owned(),
        DataMessage::PinChanged => "PINa aldatu da; datu-basea berriro zifratu da PIN berriarekin.".to_owned(),
        DataMessage::PinTurnedOff => "PINa ezabatu da; datu-basea ez dago zifratuta jada.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "{file} kopiarekin aplikazioan dagoen dena ordezkatu ({}, {})?\n\nOrain dauden klase, ikasle eta nota guztiak ordezkatuko dira. Ezin da desegin. Esportatu aurretik kopia bat, beharko bazenu.",
        counted(classes, "klase", "klase"),
        counted(pupils, "ikasle", "ikasle"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 jada zegoen)".to_owned(),
        _ => format!(" ({existing} jada zeuden)"),
    };
    let verb = plural(classes, "gehitu da", "gehitu dira");
    format!(
        "{} eta {}{already} {verb}, {file}-tik.",
        counted(classes, "klase", "klase"),
        counted(pupils, "ikasle", "ikasle")
    )
}

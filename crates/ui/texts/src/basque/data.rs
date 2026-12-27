/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:39.630360
+ Revised: 	2026/12/27 20:41:28.466551
*/

//! The texts about the database, the logs, backups, the PIN and the lock, in Basque.

use crate::messages::{DataMessage, renamings};

/// A data text in Basque.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Datu-basea {path}-ra mugitu da"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Datu-basea {path}-ra mugitu da, baina ezin izan da {old}-ko kopia zaharra ezabatu. Ezabatu zuk beste inongo programak erabiltzen ez duenean."
        ),
        DataMessage::LogsMoved { path } => format!("Erregistroak {path}-ra mugitu dira"),
        DataMessage::DatabaseFileType => "avalio lite-ren datu-basea".to_owned(),
        DataMessage::BackupFileType => "avalio lite-ren babeskopia".to_owned(),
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

/// "1 klase" is said "klase 1": the number one goes after its noun, the others before it.
pub(super) fn numbered(count: usize, noun: &str) -> String {
    if count == 1 { format!("{noun} 1") } else { format!("{count} {noun}") }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Aplikazioan dagoen dena {file} kopiarekin ({}, {}) ordezkatu?\n\nOrain dauden klase, ikasle eta nota guztiak ordezkatuko dira. Ezin da desegin. Esportatu aurretik kopia bat, beharko bazenu.",
        numbered(classes, "klase"),
        numbered(pupils, "ikasle"),
    )
}

/// What a restore added, and how many of the pupils were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 jada zegoen)".to_owned(),
        _ => format!(" ({existing} jada zeuden)"),
    };
    format!("{} eta {}{already} gehitu dira, {file}-tik.", numbered(classes, "klase"), numbered(pupils, "ikasle"))
}

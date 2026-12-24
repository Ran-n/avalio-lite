/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:03.980196
+ Revised: 	2026/12/24 23:02:44.085635
*/

//! The update texts in German: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in German.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Version {version} · Release-Version für {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Version {version} · aus dem Quellcode erstellt")
        }
        UpdateMessage::SourceBuild => {
            "Diese Kopie wurde aus dem Quellcode erstellt. Aktualisieren Sie sie mit git pull und einem neuen Build.".to_owned()
        }
        UpdateMessage::NotChecked => "Es wurde noch nicht nach Aktualisierungen gesucht.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite ist auf dem neuesten Stand (geprüft um {time})."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} ist verfügbar (geprüft um {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("avalio lite {version} ist erschienen, für dieses System gibt es aber noch keine Version.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} ist verfügbar; Sie haben entschieden, diese Version zu überspringen (geprüft um {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} ist verfügbar."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("avalio lite {version} wird installiert… Wenn Windows um Erlaubnis fragt, stimmen Sie zu.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("avalio lite wurde auf Version {version} aktualisiert."),
        UpdateMessage::NotRestarted => {
            "avalio lite wurde aktualisiert, konnte aber nicht von selbst neu gestartet werden. Öffnen Sie es erneut über das Startmenü oder seinen Ordner.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Ein altes avalio lite für alle Benutzer liegt noch in {location}; seine Symbole öffnen die alte Version.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Die alte Kopie konnte nicht entfernt werden: {reason}. Deinstallieren Sie „avalio-lite“ unter Windows-Einstellungen › Apps.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Nach Aktualisierungen konnte nicht gesucht werden: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("avalio lite {version} wird heruntergeladen… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("avalio lite {version} wird heruntergeladen… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("avalio lite {version} wird heruntergeladen…"),
    }
}

/// A failed source's reason in German, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "die Antwort war nicht lesbar".to_owned(),
        CheckError::BrokeOff => "die Prüfung wurde unterbrochen".to_owned(),
    }
}

/// Why a request failed, in short words in German.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "die Wartezeit wurde überschritten".to_owned(),
        NetworkError::NoServer => "der Server wurde nicht gefunden".to_owned(),
        NetworkError::ConnectionFailed => "die Verbindung ist fehlgeschlagen".to_owned(),
        NetworkError::TooLarge => "die Antwort war zu groß".to_owned(),
        NetworkError::NotHttps => "der Server hat kein HTTPS verwendet".to_owned(),
        NetworkError::Tls => "die sichere Verbindung ist fehlgeschlagen".to_owned(),
        NetworkError::Status(status) => format!("der Server antwortete mit {status}"),
    }
}

/// A failed download or install in German: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "Der Download von avalio lite {version} stimmt nicht mit seiner Prüfsumme überein, daher wurde nichts installiert."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "Der Download von avalio lite {version} ist nicht mit dem Veröffentlichungsschlüssel von avalio lite signiert, daher wurde nichts installiert."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "in den Ordner kann nicht geschrieben werden"
            } else {
                "die Datei wird verwendet oder kann nicht geändert werden"
            };
            return format!(
                "avalio lite konnte {path} nicht ersetzen: {reason}. Laden Sie es von der Seite der Version herunter: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Ob avalio lite unter {path} ersetzt wurde, steht noch nicht fest. Öffnen Sie es in einigen Minuten erneut; ist es noch die alte Version, laden Sie die neue herunter: {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "es konnte auf diesem Computer nicht gespeichert werden".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "der Download wurde unterbrochen".to_owned(),
    };
    format!(
        "avalio lite {version} konnte nicht heruntergeladen werden: {reason}. Versuchen Sie es erneut oder laden Sie es unter {page} herunter"
    )
}

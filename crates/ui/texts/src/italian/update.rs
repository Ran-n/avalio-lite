/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:13.802761
+ Revised: 	2026/12/24 23:02:46.160689
*/

//! The update texts in Italian: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Italian.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versione {version} · versione pubblicata per {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versione {version} · compilata dal codice sorgente")
        }
        UpdateMessage::SourceBuild => {
            "Questa copia è stata compilata dal codice sorgente. Aggiornala con git pull e una nuova compilazione.".to_owned()
        }
        UpdateMessage::NotChecked => "Non sono ancora stati cercati aggiornamenti.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite è aggiornato (controllato alle {time})."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} è disponibile (controllato alle {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("È uscito avalio lite {version}, ma non esiste ancora una versione per questo sistema.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} è disponibile; hai scelto di saltarlo (controllato alle {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} è disponibile."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("Installazione di avalio lite {version}… Se Windows chiede il permesso, accetta.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Aggiornato ad avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite è stato aggiornato, ma non è riuscito a riaprirsi da solo. Riaprilo dal menu Start o dalla sua cartella.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("C'è ancora un vecchio avalio lite per tutti gli utenti in {location}; le sue icone aprono la vecchia versione.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Non è stato possibile rimuovere la vecchia copia: {reason}. Disinstalla «avalio-lite» da Impostazioni › App di Windows.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Impossibile cercare aggiornamenti: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Download di avalio lite {version}… {percent}%"),
        Some(Progress::Bytes(bytes)) => {
            format!("Download di avalio lite {version}… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("Download di avalio lite {version}…"),
    }
}

/// A failed source's reason in Italian, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "la risposta non è stata compresa".to_owned(),
        CheckError::BrokeOff => "la verifica è stata interrotta".to_owned(),
    }
}

/// Why a request failed, in short words in Italian.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "la richiesta è scaduta".to_owned(),
        NetworkError::NoServer => "il server non è stato trovato".to_owned(),
        NetworkError::ConnectionFailed => "la connessione non è riuscita".to_owned(),
        NetworkError::TooLarge => "la risposta era troppo grande".to_owned(),
        NetworkError::NotHttps => "il server non usava HTTPS".to_owned(),
        NetworkError::Tls => "la connessione sicura non è riuscita".to_owned(),
        NetworkError::Status(status) => format!("il server ha risposto {status}"),
    }
}

/// A failed download or install in Italian: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "Il download di avalio lite {version} non corrispondeva al suo checksum, quindi non è stato installato."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "Il download di avalio lite {version} non è firmato con la chiave di rilascio di avalio lite, quindi non è stato installato."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "la sua cartella non è scrivibile"
            } else {
                "il file è in uso o non può essere modificato"
            };
            return format!(
                "avalio lite non è riuscito a sostituirsi in {path}: {reason}. Scaricalo dalla pagina della versione: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Non si sa ancora se avalio lite è stato sostituito in {path}. Riaprilo tra qualche minuto; se è ancora la vecchia versione, scarica la nuova da {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "non è stato possibile salvarlo su questo computer".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "il download è stato interrotto".to_owned(),
    };
    format!("Impossibile scaricare avalio lite {version}: {reason}. Riprova, oppure scaricalo da {page}")
}

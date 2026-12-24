/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:10.194639
+ Revised: 	2026/12/24 23:02:35.435362
*/

//! The update texts in Catalan: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Catalan.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versió {version} · versió publicada per a {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versió {version} · compilada des del codi font")
        }
        UpdateMessage::SourceBuild => {
            "Aquesta còpia s'ha compilat des del codi font. Actualitza-la amb git pull i una nova compilació."
                .to_owned()
        }
        UpdateMessage::NotChecked => "Encara no s'han buscat actualitzacions.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite està al dia (comprovat a les {time})."),
        UpdateMessage::Available { version, time } => {
            format!("Ja està disponible avalio lite {version} (comprovat a les {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("Ha sortit avalio lite {version}, però encara no hi ha versió per a aquest sistema.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("Ja està disponible avalio lite {version}; has triat saltar-la (comprovat a les {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("Ja està disponible avalio lite {version}."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("Instal·lant avalio lite {version}… Si Windows demana permís, accepta-ho.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Actualitzat a avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite s'ha actualitzat, però no s'ha pogut tornar a obrir sol. Obre'l de nou des del menú Inici o des de la seva carpeta.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Encara hi ha un avalio lite antic per a tots els usuaris a {location}; les seves icones obren la versió antiga.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("No s'ha pogut treure la còpia antiga: {reason}. Desinstal·la «avalio-lite» a Configuració › Aplicacions de Windows.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("No s'han pogut buscar actualitzacions: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Descarregant avalio lite {version}… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("Descarregant avalio lite {version}… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("Descarregant avalio lite {version}…"),
    }
}

/// A failed source's reason in Catalan, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "no s'ha entès la resposta".to_owned(),
        CheckError::BrokeOff => "la comprovació s'ha interromput".to_owned(),
    }
}

/// Why a request failed, in short words in Catalan.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "s'ha esgotat el temps d'espera".to_owned(),
        NetworkError::NoServer => "no s'ha trobat el servidor".to_owned(),
        NetworkError::ConnectionFailed => "ha fallat la connexió".to_owned(),
        NetworkError::TooLarge => "la resposta era massa gran".to_owned(),
        NetworkError::NotHttps => "el servidor no ha usat HTTPS".to_owned(),
        NetworkError::Tls => "ha fallat la connexió segura".to_owned(),
        NetworkError::Status(status) => format!("el servidor ha respost {status}"),
    }
}

/// A failed download or install in Catalan: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "La descàrrega d'avalio lite {version} no coincidia amb la seva suma de verificació, així que no s'ha instal·lat."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "La descàrrega d'avalio lite {version} no està signada amb la clau de publicació d'avalio lite, així que no s'ha instal·lat."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "no es pot escriure a la seva carpeta"
            } else {
                "el fitxer està en ús o no es pot canviar"
            };
            return format!(
                "avalio lite no s'ha pogut substituir a {path}: {reason}. Descarrega'l des de la pàgina de la versió: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Encara no se sap si avalio lite s'ha substituït a {path}. Torna'l a obrir d'aquí a uns minuts; si encara és la versió antiga, descarrega la nova des de {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "no s'ha pogut desar en aquest ordinador".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "la descàrrega s'ha interromput".to_owned(),
    };
    format!("No s'ha pogut descarregar avalio lite {version}: {reason}. Torna-ho a provar o descarrega'l des de {page}")
}

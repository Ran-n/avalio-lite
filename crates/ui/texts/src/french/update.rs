/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:53.513140
+ Revised: 	2026/12/25 03:50:07.936136
*/

//! The update texts in French: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in French.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Version {version} · version publiée pour {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Version {version} · compilée depuis le code source")
        }
        UpdateMessage::SourceBuild => {
            "Cette copie a été compilée depuis le code source. Mets-la à jour avec git pull puis une nouvelle compilation.".to_owned()
        }
        UpdateMessage::NotChecked => "Aucune recherche de mise à jour n'a encore été faite.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite est à jour (vérifié à {time})."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} est disponible (vérifié à {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("avalio lite {version} est sorti, mais il n'existe pas encore de version pour ce système.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} est disponible ; tu as choisi de l'ignorer (vérifié à {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} est disponible."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("Installation d'avalio lite {version}… Si Windows demande l'autorisation, accepte.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("avalio lite a été mis à jour vers la version {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite a été mis à jour, mais n'a pas pu se relancer seul. Relance-le depuis le menu Démarrer ou depuis son dossier.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Un ancien avalio lite pour tous les utilisateurs se trouve encore dans {location} ; ses icônes ouvrent l'ancienne version.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("L'ancienne copie n'a pas pu être supprimée : {reason}. Désinstalle « avalio-lite » dans Paramètres › Applications de Windows.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source} : {}", check_reason(error))).collect();
    format!("Impossible de rechercher les mises à jour : {}.", reasons.join("\u{a0}; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Téléchargement d'avalio lite {version}… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("Téléchargement d'avalio lite {version}… {} Mio", mebibytes(*bytes, ','))
        }
        None => format!("Téléchargement d'avalio lite {version}…"),
    }
}

/// A failed source's reason in French, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "la réponse n'a pas été comprise".to_owned(),
        CheckError::BrokeOff => "la vérification a été interrompue".to_owned(),
    }
}

/// Why a request failed, in short words in French.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "le délai d'attente a été dépassé".to_owned(),
        NetworkError::NoServer => "le serveur est introuvable".to_owned(),
        NetworkError::ConnectionFailed => "la connexion a échoué".to_owned(),
        NetworkError::TooLarge => "la réponse était trop volumineuse".to_owned(),
        NetworkError::NotHttps => "le serveur n'utilisait pas HTTPS".to_owned(),
        NetworkError::Tls => "la connexion sécurisée a échoué".to_owned(),
        NetworkError::Status(status) => format!("le serveur a répondu {status}"),
    }
}

/// A failed download or install in French: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "Le téléchargement d'avalio lite {version} ne correspond pas à sa somme de contrôle, il n'a donc pas été installé."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "Le téléchargement d'avalio lite {version} n'est pas signé avec la clé de publication d'avalio lite, il n'a donc pas été installé."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "son dossier n'est pas accessible en écriture"
            } else {
                "le fichier est utilisé ou ne peut pas être modifié"
            };
            return format!(
                "avalio lite n'a pas pu se remplacer à {path} : {reason}. Télécharge-le depuis la page de la version : {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "On ne sait pas encore si avalio lite a été remplacé dans {path}. Relance-le dans quelques minutes ; si c'est encore l'ancienne version, télécharge la nouvelle depuis {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "il n'a pas pu être enregistré sur cet ordinateur".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "le téléchargement a été interrompu".to_owned(),
    };
    format!("Impossible de télécharger avalio lite {version} : {reason}. Réessaie, ou télécharge-le depuis {page}")
}

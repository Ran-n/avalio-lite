/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:22.565809
+ Revised: 	2026/12/25 03:50:09.909492
*/

//! The update texts in Latin: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Latin.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versio {version} · compositio edita pro {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versio {version} · ex fonte composita")
        }
        UpdateMessage::SourceBuild => {
            "Hoc exemplar ex fonte compositum est. Renova id per git pull et novam compositionem.".to_owned()
        }
        UpdateMessage::NotChecked => "Renovationes nondum quaesitae sunt.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite recens est (quaesitum {time})."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} praesto est (quaesitum {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("avalio lite {version} prodiit, sed nondum compositio pro hoc systemate est.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} praesto est; elegisti eam omittere (quaesitum {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} praesto est."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("avalio lite {version} instituitur… Si Windows veniam rogat, concede.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Renovatum ad avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite renovata est, sed per se iterum aperiri non potuit. Aperi eam iterum ex ordine Initii aut ex scrinio suo.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Vetus avalio lite omnibus usoribus adhuc est in {location}; icones eius veterem versionem aperiunt.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Vetus exemplar removeri non potuit: {reason}. Remove «avalio-lite» in Optionibus Windows › Applicationibus.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Renovationes quaeri non potuerunt: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("avalio lite {version} deponitur… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("avalio lite {version} deponitur… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("avalio lite {version} deponitur…"),
    }
}

/// A failed source's reason in Latin, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "responsum non intellectum est".to_owned(),
        CheckError::BrokeOff => "quaestio interrupta est".to_owned(),
    }
}

/// Why a request failed, in short words in Latin.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "tempus requisitionis excessit".to_owned(),
        NetworkError::NoServer => "servitor non inventus est".to_owned(),
        NetworkError::ConnectionFailed => "conexio defecit".to_owned(),
        NetworkError::TooLarge => "responsum nimis magnum erat".to_owned(),
        NetworkError::NotHttps => "servitor HTTPS non usus est".to_owned(),
        NetworkError::Tls => "conexio tuta defecit".to_owned(),
        NetworkError::Status(status) => format!("servitor respondit {status}"),
    }
}

/// A failed download or install in Latin: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "Fasciculus depositus avalio lite {version} cum sua summa probationis non congruebat, itaque institutus non est."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "Fasciculus depositus avalio lite {version} non signatus est clave publicationis avalio lite, itaque institutus non est."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "in scrinium eius scribi non potest"
            } else {
                "fasciculus in usu est aut mutari non potest"
            };
            return format!(
                "avalio lite se in {path} substituere non potuit: {reason}. Depone eam ex pagina dimissionis: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Nondum constat utrum avalio lite in {path} substituta sit. Aperi eam iterum post paucas minutas; si adhuc vetus versio est, novam depone ex {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "in hoc computatro servari non potuit".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "depositio interrupta est".to_owned(),
    };
    format!("avalio lite {version} deponi non potuit: {reason}. Iterum conare, aut depone ex {page}")
}

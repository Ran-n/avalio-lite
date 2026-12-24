/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:58.865637
+ Revised: 	2026/12/24 23:02:54.305354
*/

//! The update texts in High Valyrian: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in High Valyrian.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versīa {version} · kompōzit ēdra pro {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versīa {version} · kompōzit ō fōns kōdi")
        }
        UpdateMessage::SourceBuild => {
            "Ēs kopia ir kompōzit ō fōns kōdi. Nūvi ēs ō git pull ja nūvi kompōzit.".to_owned()
        }
        UpdateMessage::NotChecked => "Nē nūvis ēkhi ir ēsse nūn.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite ir nūn (ēkhi {time})."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} ir ōvi (ēkhi {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("avalio lite {version} ir ōdi, pe nē kompōzit pro ēs sistēm sōnda.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} ir ōvi; tū dōvi ō ōdi ir (ēkhi {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} ir ōvi."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("Insitat avalio lite {version}… Se Windows permīs ōdi, dōvi kessa.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Nūvi ō avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite nūvi ir, pe nē ōvi anōn ir kiḫ. Ōvi anōn ex Start-mēnu pe ēs ōrdi.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Avalio lite sīr ēza ēlī ēngos ir {location}; ēzi ēngōz avalio lite sīr ōvis.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Avalio lite sīr nē jemagon ir: {reason}. Jemagon «avalio-lite» ex Windows Settings › Apps.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Nē pōte ēkhi nūvis: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Elōdōn avalio lite {version}… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("Elōdōn avalio lite {version}… {} MiB", mebibytes(*bytes, '.'))
        }
        None => format!("Elōdōn avalio lite {version}…"),
    }
}

/// A failed source's reason in High Valyrian, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "ōdan nē ir kōria".to_owned(),
        CheckError::BrokeOff => "ēkhi nē ōmi".to_owned(),
    }
}

/// Why a request failed, in short words in High Valyrian.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "dōvi tempa".to_owned(),
        NetworkError::NoServer => "servitor nē ir ōvi".to_owned(),
        NetworkError::ConnectionFailed => "konekt nē ōvi".to_owned(),
        NetworkError::TooLarge => "ōdan ir nimis ōmi".to_owned(),
        NetworkError::NotHttps => "servitor nē HTTPS ir".to_owned(),
        NetworkError::Tls => "sekūr konekt nē ōvi".to_owned(),
        NetworkError::Status(status) => format!("servitor respondi {status}"),
    }
}

/// A failed download or install in High Valyrian: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!("Elōdōn avalio lite {version} nē kongruī ke ir kontrolsum, pe nē ir insitat.");
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "Elōdōn avalio lite {version} nē ir signat ke ir publik kessa dō avalio lite, pe nē ir insitat."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied { "eksa ōrdi nē pōte skriv" } else { "fayla ir ōdan ēsse ō nē pōte mōzi" };
            return format!("avalio lite nē pōte zirāni sōn ō {path}: {reason}. Elōdōn ēs ex release-pāj: {page}");
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Nē sōnda ir kiḫ lo avalio lite ir zirāni ō {path}. Ōvi anōn ir minuti; se ir sōnda versīa sīr, elōdōn nūvi ō {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "nē ōvi ir savi ēsse kōmpūtar".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "elōdōn ir dōvi".to_owned(),
    };
    format!("avalio lite {version} nē ōvi elōdōn: {reason}. Tāzi anōn, pe elōdōn ō {page}")
}

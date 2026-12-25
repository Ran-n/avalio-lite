/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:39.876805
+ Revised: 	2026/12/25 03:50:07.500275
*/

//! The update texts in Esperanto: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Esperanto.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versio {version} · eldona konstruo por {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versio {version} · konstruita el fontkodo")
        }
        UpdateMessage::SourceBuild => {
            "Ĉi tiu kopio estis konstruita el fontkodo. Ĝisdatigu ĝin per git pull kaj nova konstruado.".to_owned()
        }
        UpdateMessage::NotChecked => "Ankoraŭ ne serĉitaj ĝisdatigoj.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite estas ĝisdata (kontrolite je {time})."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} haveblas (kontrolite je {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("avalio lite {version} eliris, sed ankoraŭ ne estas konstruo por ĉi tiu sistemo.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} haveblas; vi elektis ĝin preterpasi (kontrolite je {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} haveblas."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("Instalado de avalio lite {version}… Se Windows petas permeson, konsentu.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Ĝisdatigita al avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite estis ĝisdatigita, sed ne povis malfermiĝi denove per si mem. Malfermu ĝin denove el la Startmenuo aŭ ĝia dosierujo.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Malnova avalio lite por ĉiuj uzantoj ankoraŭ estas en {location}; ĝiaj piktogramoj malfermas la malnovan version.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Ne eblis forigi la malnovan kopion: {reason}. Malinstalu «avalio-lite» en Agordoj › Aplikaĵoj de Windows.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Ne eblis serĉi ĝisdatigojn: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Elŝutiĝas avalio lite {version}… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("Elŝutiĝas avalio lite {version}… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("Elŝutiĝas avalio lite {version}…"),
    }
}

/// A failed source's reason in Esperanto, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "la respondo ne estis komprenita".to_owned(),
        CheckError::BrokeOff => "la kontrolo interrompiĝis".to_owned(),
    }
}

/// Why a request failed, in short words in Esperanto.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "la peto eltempiĝis".to_owned(),
        NetworkError::NoServer => "la servilo ne troviĝis".to_owned(),
        NetworkError::ConnectionFailed => "la konekto malsukcesis".to_owned(),
        NetworkError::TooLarge => "la respondo estis tro granda".to_owned(),
        NetworkError::NotHttps => "la servilo ne uzis HTTPS".to_owned(),
        NetworkError::Tls => "la sekura konekto malsukcesis".to_owned(),
        NetworkError::Status(status) => format!("la servilo respondis {status}"),
    }
}

/// A failed download or install in Esperanto: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "La elŝuto de avalio lite {version} ne kongruis kun sia kontrolsumo, do ĝi ne estis instalita."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "La elŝuto de avalio lite {version} ne estas subskribita per la publikiga ŝlosilo de avalio lite, do ĝi ne estis instalita."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "ne eblas skribi en ĝia dosierujo"
            } else {
                "la dosiero estas en uzo aŭ ne eblas ŝanĝi ĝin"
            };
            return format!(
                "avalio lite ne povis anstataŭigi sin en {path}: {reason}. Elŝutu ĝin de la eldona paĝo: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Ankoraŭ ne estas sciate, ĉu avalio lite estis anstataŭigita en {path}. Malfermu ĝin denove post kelkaj minutoj; se ĝi ankoraŭ estas la malnova versio, elŝutu la novan de {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "ĝi ne povis esti konservita en ĉi tiu komputilo".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "la elŝuto interrompiĝis".to_owned(),
    };
    format!("avalio lite {version} ne povis esti elŝutita: {reason}. Provu denove, aŭ elŝutu ĝin de {page}")
}

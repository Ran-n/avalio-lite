/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:48.719604
+ Revised: 	2026/12/25 03:50:03.685661
*/

//! The update texts in Basque: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Basque.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Bertsioa {version} · {target} plataformarako argitaratua")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Bertsioa {version} · iturburu-kodetik konpilatua")
        }
        UpdateMessage::SourceBuild => {
            "Kopia hau iturburu-kodetik konpilatu da. Eguneratu git pull eta konpilazio berri batekin.".to_owned()
        }
        UpdateMessage::NotChecked => "Oraindik ez da eguneratzerik bilatu.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite eguneratuta dago ({time}-etan egiaztatua)."),
        UpdateMessage::Available { version, time } => {
            format!("avalio lite {version} jada eskuragarri dago ({time}-etan egiaztatua).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("avalio lite {version} atera da, baina oraindik ez dago bertsiorik sistema honetarako.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} jada eskuragarri dago; hura saltatzea aukeratu duzu ({time}-etan egiaztatua).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} jada eskuragarri dago."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("avalio lite {version} instalatzen… Windowsek baimena eskatzen badu, onartu.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("avalio lite {version}-ra eguneratu da."),
        UpdateMessage::NotRestarted => {
            "avalio lite eguneratu da, baina ezin izan da berez berriro ireki. Ireki berriro Hasiera menutik edo bere karpetatik.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Erabiltzaile guztientzako avalio lite zahar bat dago oraindik {location} karpetan; bere ikonoek bertsio zaharra irekitzen dute.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Ezin izan da kopia zaharra kendu: {reason}. Desinstalatu «avalio-lite» Windowsen Ezarpenak › Aplikazioak atalean.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Ezin izan dira eguneratzeak bilatu: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("avalio lite {version} deskargatzen… % {percent}"),
        Some(Progress::Bytes(bytes)) => {
            format!("avalio lite {version} deskargatzen… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("avalio lite {version} deskargatzen…"),
    }
}

/// A failed source's reason in Basque, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "ez da erantzuna ulertu".to_owned(),
        CheckError::BrokeOff => "egiaztapena eten da".to_owned(),
    }
}

/// Why a request failed, in short words in Basque.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "denbora-muga agortu da".to_owned(),
        NetworkError::NoServer => "ez da zerbitzaria aurkitu".to_owned(),
        NetworkError::ConnectionFailed => "konexioak huts egin du".to_owned(),
        NetworkError::TooLarge => "erantzuna handiegia zen".to_owned(),
        NetworkError::NotHttps => "zerbitzariak ez zuen HTTPS erabili".to_owned(),
        NetworkError::Tls => "konexio seguruak huts egin du".to_owned(),
        NetworkError::Status(status) => format!("zerbitzariak {status} erantzun du"),
    }
}

/// A failed download or install in Basque: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "avalio lite {version}-ren deskargak ez zuen bat egin bere egiaztapen-batuarekin, beraz ez da instalatu."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "avalio lite {version}-ren deskarga ez dago avalio lite-ren argitalpen-gakoarekin sinatuta, beraz ez da instalatu."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "ezin da bere karpetan idatzi"
            } else {
                "fitxategia erabiltzen ari dira edo ezin da aldatu"
            };
            return format!(
                "avalio lite ezin izan da {path}-n ordezkatu: {reason}. Deskargatu bertsioaren orritik: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Oraindik ez dakigu avalio lite ordezkatu den hemen: {path}. Ireki berriro minutu batzuk barru; oraindik bertsio zaharra bada, deskargatu berria hemendik: {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "ezin izan da ordenagailu honetan gorde".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "deskarga eten da".to_owned(),
    };
    format!("Ezin izan da avalio lite {version} deskargatu: {reason}. Saiatu berriro edo deskargatu {page}-tik")
}

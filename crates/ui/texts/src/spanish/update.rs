/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:52.404943
+ Revised: 	2026/12/24 23:02:53.492461
*/

//! The update texts in Spanish: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Spanish.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versión {version} · versión publicada para {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versión {version} · compilada desde el código fuente")
        }
        UpdateMessage::SourceBuild => {
            "Esta copia se compiló desde el código fuente. Actualízala con git pull y una nueva compilación.".to_owned()
        }
        UpdateMessage::NotChecked => "Todavía no se han buscado actualizaciones.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite está al día (comprobado a las {time})."),
        UpdateMessage::Available { version, time } => {
            format!("Ya está disponible avalio lite {version} (comprobado a las {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("Ha salido avalio lite {version}, pero todavía no hay versión para este sistema.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("Ya está disponible avalio lite {version}; elegiste saltarla (comprobado a las {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("Ya está disponible avalio lite {version}."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("Instalando avalio lite {version}… Si Windows pide permiso, acéptalo.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Actualizado a avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "avalio lite se ha actualizado, pero no se pudo volver a abrir solo. Ábrelo de nuevo desde el menú Inicio o desde su carpeta.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Todavía hay un avalio lite antiguo para todos los usuarios en {location}; sus iconos abren la versión antigua.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("No se pudo quitar la copia antigua: {reason}. Desinstala «avalio-lite» en Configuración › Aplicaciones de Windows.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("No se pudieron buscar actualizaciones: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Descargando avalio lite {version}… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("Descargando avalio lite {version}… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("Descargando avalio lite {version}…"),
    }
}

/// A failed source's reason in Spanish, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "no se entendió la respuesta".to_owned(),
        CheckError::BrokeOff => "la comprobación se interrumpió".to_owned(),
    }
}

/// Why a request failed, in short words in Spanish.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "se agotó el tiempo de espera".to_owned(),
        NetworkError::NoServer => "no se encontró el servidor".to_owned(),
        NetworkError::ConnectionFailed => "falló la conexión".to_owned(),
        NetworkError::TooLarge => "la respuesta era demasiado grande".to_owned(),
        NetworkError::NotHttps => "el servidor no usó HTTPS".to_owned(),
        NetworkError::Tls => "falló la conexión segura".to_owned(),
        NetworkError::Status(status) => format!("el servidor respondió {status}"),
    }
}

/// A failed download or install in Spanish: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "La descarga de avalio lite {version} no coincidió con su suma de verificación, así que no se instaló."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "La descarga de avalio lite {version} no está firmada con la clave de publicación de avalio lite, así que no se instaló."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "no se puede escribir en su carpeta"
            } else {
                "el archivo está en uso o no se puede cambiar"
            };
            return format!(
                "avalio lite no se pudo sustituir en {path}: {reason}. Descárgalo desde la página de la versión: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Aún no se sabe si avalio lite se ha sustituido en {path}. Ábrelo de nuevo dentro de unos minutos; si sigue siendo la versión antigua, descarga la nueva desde {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "no se pudo guardar en este ordenador".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "la descarga se interrumpió".to_owned(),
    };
    format!("No se pudo descargar avalio lite {version}: {reason}. Inténtalo de nuevo o descárgalo desde {page}")
}

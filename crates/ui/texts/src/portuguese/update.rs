/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:32.016929
+ Revised: 	2026/12/24 23:02:51.061845
*/

//! The update texts in Portuguese: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Portuguese.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Versão {version} · versão publicada para {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Versão {version} · compilada a partir do código-fonte")
        }
        UpdateMessage::SourceBuild => {
            "Esta cópia foi compilada a partir do código-fonte. Atualiza-a com git pull e uma nova compilação.".to_owned()
        }
        UpdateMessage::NotChecked => "Ainda não se procuraram atualizações.".to_owned(),
        UpdateMessage::UpToDate { time } => format!("O avalio lite está atualizado (verificado às {time})."),
        UpdateMessage::Available { version, time } => {
            format!("O avalio lite {version} já está disponível (verificado às {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("Saiu o avalio lite {version}, mas ainda não há versão para este sistema.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("O avalio lite {version} já está disponível; escolheste ignorá-lo (verificado às {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("O avalio lite {version} já está disponível."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("A instalar o avalio lite {version}… Se o Windows pedir autorização, aceita.")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Atualizado para o avalio lite {version}."),
        UpdateMessage::NotRestarted => {
            "O avalio lite foi atualizado, mas não conseguiu abrir-se outra vez sozinho. Abre-o de novo a partir do menu Iniciar ou da sua pasta.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("Ainda há um avalio lite antigo para todos os utilizadores em {location}; os seus ícones abrem a versão antiga.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Não foi possível remover a cópia antiga: {reason}. Desinstala «avalio-lite» em Definições › Aplicações do Windows.")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Não foi possível procurar atualizações: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("A transferir o avalio lite {version}… {percent}%"),
        Some(Progress::Bytes(bytes)) => {
            format!("A transferir o avalio lite {version}… {} MiB", mebibytes(*bytes, ','))
        }
        None => format!("A transferir o avalio lite {version}…"),
    }
}

/// A failed source's reason in Portuguese, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "não se percebeu a resposta".to_owned(),
        CheckError::BrokeOff => "a verificação foi interrompida".to_owned(),
    }
}

/// Why a request failed, in short words in Portuguese.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "o pedido excedeu o tempo limite".to_owned(),
        NetworkError::NoServer => "não se encontrou o servidor".to_owned(),
        NetworkError::ConnectionFailed => "a ligação falhou".to_owned(),
        NetworkError::TooLarge => "a resposta era demasiado grande".to_owned(),
        NetworkError::NotHttps => "o servidor não usou HTTPS".to_owned(),
        NetworkError::Tls => "falhou a ligação segura".to_owned(),
        NetworkError::Status(status) => format!("o servidor respondeu {status}"),
    }
}

/// A failed download or install in Portuguese: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "A transferência do avalio lite {version} não coincidiu com a sua soma de verificação, por isso não foi instalada."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "A transferência do avalio lite {version} não está assinada com a chave de publicação do avalio lite, por isso não foi instalada."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "não é possível escrever na sua pasta"
            } else {
                "o ficheiro está em uso ou não pode ser alterado"
            };
            return format!(
                "O avalio lite não se conseguiu substituir em {path}: {reason}. Transfere-o a partir da página da versão: {page}"
            );
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Ainda não se sabe se o avalio lite foi substituído em {path}. Abre-o de novo dentro de alguns minutos; se ainda for a versão antiga, transfere a nova de {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "não foi possível guardá-lo neste computador".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "a transferência foi interrompida".to_owned(),
    };
    format!("Não foi possível transferir o avalio lite {version}: {reason}. Tenta de novo ou transfere-o de {page}")
}

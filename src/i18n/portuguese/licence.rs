// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:27.459064
//+ Revised: 	2026/11/28 21:28:27.459064
// -----------------------------------------------------------------------------

//! The licence texts in Portuguese: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Portuguese.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Essa chave não é válida para o avalio lite. Verifica-a e tenta de novo.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!("Esta chave já está a ser usada noutro computador. Para a passar para este, escreve para {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Esta licença foi cancelada. Escreve para {email} se achares que é um erro.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("Neste momento não é possível licenciar o avalio lite. Escreve para {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Demasiadas tentativas. Tenta de novo dentro de {minutes} min."),
        LicenceMessage::Unreachable => {
            "Não é possível contactar o servidor de licenças. Verifica a ligação à Internet e tenta de novo.".to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Liga-te à Internet até {date} para continuares a usar o avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("A tua licença termina a {date}. Escreve para {email} para a renovar.")
        }
        LicenceMessage::Permanent => "Permanente".to_owned(),
        LicenceMessage::Until { date } => format!("Até {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Funciona sem ligação até {date}"),
        LicenceMessage::Confirmed => "Licença confirmada.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "O avalio lite precisa de uma chave de licença para funcionar. Recebeste-a por e-mail; tem este formato:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("A tua licença terminou em {date}. Escreve para {email} para a renovar."),
        None => format!("A tua licença terminou. Escreve para {email} para a renovar."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Liga-te à Internet para que o avalio lite possa confirmar a tua licença. Funciona sem ligação durante 30 dias seguidos."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Não foi possível guardar a licença neste computador. Verifica se há espaço livre e tenta de novo; o registo tem os detalhes."
        .to_owned()
}

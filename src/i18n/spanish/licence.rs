// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:49.896215
//+ Revised: 	2026/11/28 21:28:49.896215
// -----------------------------------------------------------------------------

//! The licence texts in Spanish: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Spanish.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Esa clave no es válida para avalio lite. Revísala e inténtalo de nuevo.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!("Esta clave ya se está usando en otro ordenador. Para pasarla a este, escribe a {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Esta licencia ha sido cancelada. Escribe a {email} si crees que es un error.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("Ahora mismo no se puede licenciar avalio lite. Escribe a {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Demasiados intentos. Inténtalo de nuevo en {minutes} min."),
        LicenceMessage::Unreachable => {
            "No se puede contactar con el servidor de licencias. Comprueba la conexión a internet e inténtalo de nuevo."
                .to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Conéctate a internet antes del {date} para seguir usando avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Tu licencia termina el {date}. Escribe a {email} para renovarla.")
        }
        LicenceMessage::Permanent => "Permanente".to_owned(),
        LicenceMessage::Until { date } => format!("Hasta el {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Funciona sin conexión hasta el {date}"),
        LicenceMessage::Confirmed => "Licencia confirmada.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite necesita una clave de licencia para funcionar. La recibiste por correo; tiene esta forma:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Tu licencia terminó el {date}. Escribe a {email} para renovarla."),
        None => format!("Tu licencia ha terminado. Escribe a {email} para renovarla."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Conéctate a internet para que avalio lite pueda confirmar tu licencia. Funciona sin conexión hasta 30 días seguidos."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "No se pudo guardar la licencia en este ordenador. Comprueba que hay espacio libre e inténtalo de nuevo; el registro tiene los detalles."
        .to_owned()
}

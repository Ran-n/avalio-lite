// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:05.034014
//+ Revised: 	2026/11/28 21:27:05.034014
// -----------------------------------------------------------------------------

//! The licence texts in Catalan: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Catalan.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Aquesta clau no és vàlida per a avalio lite. Revisa-la i torna-ho a provar.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!(
                "Aquesta clau ja s'està fent servir en un altre ordinador. Per passar-la a aquest, escriu a {email}."
            )
        }
        LicenceMessage::Revoked { email } => {
            format!("Aquesta llicència s'ha cancel·lat. Escriu a {email} si creus que és un error.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("Ara mateix no es pot llicenciar avalio lite. Escriu a {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Massa intents. Torna-ho a provar d'aquí a {minutes} min."),
        LicenceMessage::Unreachable => {
            "No es pot contactar amb el servidor de llicències. Comprova la connexió a internet i torna-ho a provar."
                .to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Connecta't a internet abans del {date} per seguir fent servir avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("La teva llicència acaba el {date}. Escriu a {email} per renovar-la.")
        }
        LicenceMessage::Permanent => "Permanent".to_owned(),
        LicenceMessage::Until { date } => format!("Fins al {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Funciona sense connexió fins al {date}"),
        LicenceMessage::Confirmed => "Llicència confirmada.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite necessita una clau de llicència per funcionar. T'ha arribat per correu; té aquesta forma:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("La teva llicència ha acabat el {date}. Escriu a {email} per renovar-la."),
        None => format!("La teva llicència ha acabat. Escriu a {email} per renovar-la."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Connecta't a internet perquè avalio lite pugui confirmar la teva llicència. Funciona sense connexió fins a 30 dies seguits."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "No s'ha pogut desar la llicència en aquest ordinador. Comprova que hi ha espai lliure i torna-ho a provar; el registre té els detalls."
        .to_owned()
}

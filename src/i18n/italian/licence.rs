// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:09.524453
//+ Revised: 	2026/11/28 21:28:09.524453
// -----------------------------------------------------------------------------

//! The licence texts in Italian: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Italian.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => "Quella chiave non è valida per avalio lite. Controllala e riprova.".to_owned(),
        LicenceMessage::InUseElsewhere { email } => {
            format!("Questa chiave è già in uso su un altro computer. Per spostarla qui, scrivi a {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Questa licenza è stata annullata. Scrivi a {email} se pensi che sia un errore.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("Al momento non è possibile concedere la licenza per avalio lite. Scrivi a {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Troppi tentativi. Riprova tra {minutes} min."),
        LicenceMessage::Unreachable => {
            "Impossibile contattare il server delle licenze. Controlla la connessione a internet e riprova.".to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Collegati a internet entro il {date} per continuare a usare avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("La tua licenza scade il {date}. Scrivi a {email} per rinnovarla.")
        }
        LicenceMessage::Permanent => "Permanente".to_owned(),
        LicenceMessage::Until { date } => format!("Fino al {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Funziona senza connessione fino al {date}"),
        LicenceMessage::Confirmed => "Licenza confermata.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite ha bisogno di una chiave di licenza per funzionare. L'hai ricevuta via e-mail; ha questo formato:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("La tua licenza è terminata il {date}. Scrivi a {email} per rinnovarla."),
        None => format!("La tua licenza è terminata. Scrivi a {email} per rinnovarla."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Collegati a internet affinché avalio lite possa confermare la tua licenza. Funziona senza connessione per un massimo di 30 giorni consecutivi."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Impossibile salvare la licenza su questo computer. Controlla che ci sia spazio libero e riprova; il registro contiene i dettagli."
        .to_owned()
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:35.921337
//+ Revised: 	2026/11/28 21:27:35.921337
// -----------------------------------------------------------------------------

//! The licence texts in Esperanto: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Esperanto.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Tiu ŝlosilo ne validas por avalio lite. Kontrolu ĝin kaj provu denove.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!("Ĉi tiu ŝlosilo jam estas en uzo en alia komputilo. Por movi ĝin ĉi tien, skribu al {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Ĉi tiu licenco estis nuligita. Skribu al {email}, se vi pensas ke tio estas eraro.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("avalio lite nun ne povas esti licencita. Skribu al {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Tro multaj provoj. Provu denove post {minutes} min."),
        LicenceMessage::Unreachable => {
            "La licenca servilo ne povas esti atingita. Kontrolu la interretan konekton kaj provu denove.".to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Konektiĝu al la interreto antaŭ {date} por daŭre uzi avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Via licenco finiĝas je {date}. Skribu al {email} por renovigi ĝin.")
        }
        LicenceMessage::Permanent => "Permanenta".to_owned(),
        LicenceMessage::Until { date } => format!("Ĝis {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Funkcias senkonekte ĝis {date}"),
        LicenceMessage::Confirmed => "Licenco konfirmita.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite bezonas licencan ŝlosilon por funkcii. Vi ricevis ĝin per retpoŝto; ĝi aspektas tiel:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Via licenco finiĝis je {date}. Skribu al {email} por renovigi ĝin."),
        None => format!("Via licenco finiĝis. Skribu al {email} por renovigi ĝin."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Konektiĝu al la interreto, por ke avalio lite povu konfirmi vian licencon. Ĝi funkcias senkonekte ĝis 30 tagoj sinsekve."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "La licenco ne povis esti konservita en ĉi tiu komputilo. Kontrolu, ke estas libera spaco, kaj provu denove; la protokolo enhavas la detalojn."
        .to_owned()
}

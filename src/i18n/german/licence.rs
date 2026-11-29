// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:59.219371
//+ Revised: 	2026/11/28 21:27:59.219371
// -----------------------------------------------------------------------------

//! The licence texts in German: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in German.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Dieser Schlüssel ist für avalio lite nicht gültig. Prüfen Sie ihn und versuchen Sie es erneut.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!(
                "Dieser Schlüssel wird bereits auf einem anderen Computer verwendet. Um ihn auf diesen zu übertragen, schreiben Sie an {email}."
            )
        }
        LicenceMessage::Revoked { email } => {
            format!(
                "Diese Lizenz wurde widerrufen. Schreiben Sie an {email}, wenn Sie glauben, dass dies ein Fehler ist."
            )
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("avalio lite kann derzeit nicht lizenziert werden. Schreiben Sie an {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Zu viele Versuche. Versuchen Sie es in {minutes} Min. erneut."),
        LicenceMessage::Unreachable => {
            "Der Lizenzserver ist nicht erreichbar. Prüfen Sie Ihre Internetverbindung und versuchen Sie es erneut."
                .to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Verbinden Sie sich bis zum {date} mit dem Internet, um avalio lite weiter zu verwenden.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Ihre Lizenz endet am {date}. Schreiben Sie an {email}, um sie zu verlängern.")
        }
        LicenceMessage::Permanent => "Unbefristet".to_owned(),
        LicenceMessage::Until { date } => format!("Bis {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Läuft ohne Verbindung bis {date}"),
        LicenceMessage::Confirmed => "Lizenz bestätigt.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite braucht einen Lizenzschlüssel, um zu funktionieren. Sie haben ihn per E-Mail erhalten; er hat diese Form:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Ihre Lizenz ist am {date} abgelaufen. Schreiben Sie an {email}, um sie zu verlängern."),
        None => format!("Ihre Lizenz ist abgelaufen. Schreiben Sie an {email}, um sie zu verlängern."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Verbinden Sie sich mit dem Internet, damit avalio lite Ihre Lizenz bestätigen kann. Ohne Verbindung läuft es 30 Tage am Stück."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Die Lizenz konnte auf diesem Computer nicht gespeichert werden. Prüfen Sie, ob genug Speicherplatz frei ist, und versuchen Sie es erneut; das Protokoll enthält die Details."
        .to_owned()
}

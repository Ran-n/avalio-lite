// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:56.168988
//+ Revised: 	2026/11/28 21:28:56.168988
// -----------------------------------------------------------------------------

//! The licence texts in High Valyrian: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in High Valyrian.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => "Ēs kessa nē ir valid pro avalio lite. Ēkhi ō, pe tāzi anōn.".to_owned(),
        LicenceMessage::InUseElsewhere { email } => {
            format!("Ēs kessa ir ōdan ēsse ōdi kōmpūtar. Ke dāvi ō ēs, skriv ō {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Ēs lisensa ir dōvi. Skriv ō {email} ke ēs tōsa ir ōdi.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("avalio lite nūn nē pōte lisensat. Skriv ō {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Nimis prōva. Tāzi anōn ir {minutes} min."),
        LicenceMessage::Unreachable => "Lisensa servitor nē ir ōvi. Ēkhi ēs ōnlain konekt, pe tāzi anōn.".to_owned(),
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Ōnlain konekt ir {date} ke ēs ōdi avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Ēs lisensa dōvi ir {date}. Skriv ō {email} ke ēs nūvi.")
        }
        LicenceMessage::Permanent => "Sōvgon dōvi".to_owned(),
        LicenceMessage::Until { date } => format!("Ō {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Funkcia ōnlain nē ō {date}"),
        LicenceMessage::Confirmed => "Lisensa konfirmat.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite lisensa kessa bezōn ke ōvi. Ēs kessa ir dōdi per retpōst; ēs ir kōmo:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Ēs lisensa ir dōvi ō {date}. Skriv ō {email} ke ēs nūvi."),
        None => format!("Ēs lisensa ir dōvi. Skriv ō {email} ke ēs nūvi."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Ōnlain konekt ke avalio lite ōdi ke konfirmat ēs lisensa. Funkcia ōnlain nē ō 30 dās zirāni.".to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Ēs lisensa nē ir savi ēsse kōmpūtar. Ēkhi ke ir sōnda spāca, pe tāzi anōn; rekordi ir ēs dātagor.".to_owned()
}

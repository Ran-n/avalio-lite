// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:19.131159
//+ Revised: 	2026/11/28 21:28:19.131159
// -----------------------------------------------------------------------------

//! The licence texts in Latin: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Latin.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Ea clavis non valet pro avalio lite. Recognosce eam et iterum conare.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!("Haec clavis iam in alio computatro usurpatur. Ut eam huc transferas, scribe ad {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Haec licentia revocata est. Scribe ad {email}, si putas id erratum esse.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("avalio lite nunc licentiari non potest. Scribe ad {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Nimis multa conamina. Iterum conare post {minutes} min."),
        LicenceMessage::Unreachable => {
            "Servitor licentiarum attingi non potest. Recognosce conexionem ad interretem et iterum conare.".to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Ad interretem ante {date} conectere, ut avalio lite ut antea uti possis.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Licentia tua die {date} finitur. Scribe ad {email} ut eam renoves.")
        }
        LicenceMessage::Permanent => "Perpetua".to_owned(),
        LicenceMessage::Until { date } => format!("Usque ad {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Sine conexione operatur usque ad {date}"),
        LicenceMessage::Confirmed => "Licentia confirmata.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite clavem licentiae ad currendum indiget. Eam per nuntium electronicum accepisti; talis est:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Licentia tua die {date} finita est. Scribe ad {email} ut eam renoves."),
        None => format!("Licentia tua finita est. Scribe ad {email} ut eam renoves."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Ad interretem conectere, ut avalio lite licentiam tuam confirmare possit. Sine conexione usque ad 30 dies continuos operatur."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Licentia in hoc computatro servari non potuit. Recognosce spatium liberum esse et iterum conare; commentarius rationes continet."
        .to_owned()
}

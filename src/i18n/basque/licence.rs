// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:26:45.242761
//+ Revised: 	2026/11/28 21:26:45.242761
// -----------------------------------------------------------------------------

//! The licence texts in Basque: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Basque.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Gako hori ez da baliozkoa avalio lite-rentzat. Berrikusi eta saiatu berriro.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!(
                "Gako hau dagoeneko beste ordenagailu batean erabiltzen ari da. Hona pasatzeko, idatzi {email} helbidera."
            )
        }
        LicenceMessage::Revoked { email } => {
            format!("Lizentzia hau bertan behera utzi da. Idatzi {email} helbidera uste baduzu akats bat dela.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("Orain ezin da avalio lite lizentziatu. Idatzi {email} helbidera.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Saiakera gehegi. Saiatu berriro {minutes} minutu barru."),
        LicenceMessage::Unreachable => {
            "Ezin da lizentzia-zerbitzariarekin harremanetan jarri. Egiaztatu internet konexioa eta saiatu berriro."
                .to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Konektatu internetera {date} baino lehen avalio lite erabiltzen jarraitzeko.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Zure lizentziak {date}-an amaitzen du. Idatzi {email} helbidera berritzeko.")
        }
        LicenceMessage::Permanent => "Iraunkorra".to_owned(),
        LicenceMessage::Until { date } => format!("{date} arte"),
        LicenceMessage::OfflineUntil { date } => format!("Konexiorik gabe funtzionatzen du {date} arte"),
        LicenceMessage::Confirmed => "Lizentzia baieztatuta.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite-k lizentzia-gako bat behar du funtzionatzeko. Posta bidez jaso zenuen; forma hau du:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Zure lizentziak {date}-an amaitu zuen. Idatzi {email} helbidera berritzeko."),
        None => format!("Zure lizentzia amaitu da. Idatzi {email} helbidera berritzeko."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Konektatu internetera avalio lite-k zure lizentzia baieztatu dezan. Konexiorik gabe funtzionatzen du 30 egun jarraian arte."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Ezin izan da lizentzia ordenagailu honetan gorde. Egiaztatu leku libre badagoela eta saiatu berriro; erregistroak xehetasunak ditu."
        .to_owned()
}

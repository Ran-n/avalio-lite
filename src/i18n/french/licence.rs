// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:48.824665
//+ Revised: 	2026/11/28 21:27:48.824665
// -----------------------------------------------------------------------------

//! The licence texts in French: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in French.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => "Cette clé n'est pas valide pour avalio lite. Vérifie-la et réessaie.".to_owned(),
        LicenceMessage::InUseElsewhere { email } => {
            format!("Cette clé est déjà utilisée sur un autre ordinateur. Pour la transférer ici, écris à {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Cette licence a été annulée. Écris à {email} si tu penses qu'il s'agit d'une erreur.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("avalio lite ne peut pas être sous licence pour le moment. Écris à {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Trop de tentatives. Réessaie dans {minutes} min."),
        LicenceMessage::Unreachable => {
            "Le serveur de licences est injoignable. Vérifie ta connexion à Internet et réessaie.".to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Connecte-toi à Internet avant le {date} pour continuer à utiliser avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Ta licence se termine le {date}. Écris à {email} pour la renouveler.")
        }
        LicenceMessage::Permanent => "Permanente".to_owned(),
        LicenceMessage::Until { date } => format!("Jusqu'au {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Fonctionne hors connexion jusqu'au {date}"),
        LicenceMessage::Confirmed => "Licence confirmée.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite a besoin d'une clé de licence pour fonctionner. Tu l'as reçue par e-mail ; elle ressemble à ceci :
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Ta licence a pris fin le {date}. Écris à {email} pour la renouveler."),
        None => format!("Ta licence a pris fin. Écris à {email} pour la renouveler."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Connecte-toi à Internet pour qu'avalio lite puisse confirmer ta licence. Il fonctionne hors connexion pendant 30 jours consécutifs au maximum."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "La licence n'a pas pu être enregistrée sur cet ordinateur. Vérifie qu'il reste de la place et réessaie ; le journal contient les détails."
        .to_owned()
}

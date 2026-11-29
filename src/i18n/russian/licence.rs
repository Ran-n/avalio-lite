// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:37.215592
//+ Revised: 	2026/11/28 21:28:37.215592
// -----------------------------------------------------------------------------

//! The licence texts in Russian: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Russian.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => {
            "Этот ключ не подходит для avalio lite. Проверьте его и попробуйте снова.".to_owned()
        }
        LicenceMessage::InUseElsewhere { email } => {
            format!("Этот ключ уже используется на другом компьютере. Чтобы перенести его сюда, напишите на {email}.")
        }
        LicenceMessage::Revoked { email } => {
            format!("Эта лицензия отозвана. Если вы считаете, что это ошибка, напишите на {email}.")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => {
            format!("Сейчас лицензировать avalio lite нельзя. Напишите на {email}.")
        }
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("Слишком много попыток. Повторите через {minutes} мин."),
        LicenceMessage::Unreachable => {
            "Не удаётся связаться с сервером лицензий. Проверьте подключение к интернету и попробуйте снова.".to_owned()
        }
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => {
            format!("Подключитесь к интернету до {date}, чтобы продолжить работу с avalio lite.")
        }
        LicenceMessage::EndsOn { date, email } => {
            format!("Срок действия вашей лицензии истекает {date}. Чтобы продлить её, напишите на {email}.")
        }
        LicenceMessage::Permanent => "Бессрочная".to_owned(),
        LicenceMessage::Until { date } => format!("До {date}"),
        LicenceMessage::OfflineUntil { date } => format!("Работает без подключения до {date}"),
        LicenceMessage::Confirmed => "Лицензия подтверждена.".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "Для работы avalio lite нужен ключ лицензии. Он был прислан вам по электронной почте; его вид такой:
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("Срок действия вашей лицензии истёк {date}. Чтобы продлить её, напишите на {email}."),
        None => format!("Срок действия вашей лицензии истёк. Чтобы продлить её, напишите на {email}."),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "Подключитесь к интернету, чтобы avalio lite смогла подтвердить вашу лицензию. Без подключения программа работает 30 дней подряд."
        .to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "Не удалось сохранить лицензию на этом компьютере. Проверьте, есть ли свободное место, и попробуйте снова; подробности есть в журнале."
        .to_owned()
}

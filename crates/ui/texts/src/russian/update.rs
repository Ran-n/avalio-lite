/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:40.865906
+ Revised: 	2026/12/24 23:02:52.170746
*/

//! The update texts in Russian: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Russian.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("Версия {version} · сборка для {target}")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("Версия {version} · собрано из исходного кода")
        }
        UpdateMessage::SourceBuild => {
            "Эта копия собрана из исходного кода. Обновите её через git pull и новую сборку.".to_owned()
        }
        UpdateMessage::NotChecked => "Обновления ещё не проверялись.".to_owned(),
        UpdateMessage::UpToDate { time } => {
            format!("Установлена последняя версия avalio lite (проверено в {time}).")
        }
        UpdateMessage::Available { version, time } => {
            format!("Доступна версия avalio lite {version} (проверено в {time}).")
        }
        UpdateMessage::NoBuild { version } => {
            format!("Вышла версия avalio lite {version}, но для этой системы сборки пока нет.")
        }
        UpdateMessage::Skipped { version, time } => {
            format!("Доступна версия avalio lite {version}; вы решили её пропустить (проверено в {time}).")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("Доступна версия avalio lite {version}."),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => installing(version),
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("Обновление avalio lite до версии {version} установлено."),
        UpdateMessage::NotRestarted => {
            "Обновление avalio lite установлено, но программу не удалось автоматически запустить снова. Откройте её из меню «Пуск» или из её папки.".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("В {location} всё ещё есть старый avalio lite для всех пользователей; его значки открывают старую версию.")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("Не удалось удалить старую копию: {reason}. Удалите «avalio-lite» в разделе «Параметры Windows › Приложения».")
        }
    }
}

/// The banner while the new version goes in place, which Windows may ask about.
fn installing(version: &str) -> String {
    format!("Установка avalio lite {version}… Если Windows запросит разрешение, согласитесь.")
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}: {}", check_reason(error))).collect();
    format!("Не удалось проверить обновления: {}.", reasons.join("; "))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("Загрузка avalio lite {version}… {percent} %"),
        Some(Progress::Bytes(bytes)) => {
            format!("Загрузка avalio lite {version}… {} МиБ", mebibytes(*bytes, ','))
        }
        None => format!("Загрузка avalio lite {version}…"),
    }
}

/// A failed source's reason in Russian, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "ответ не удалось разобрать".to_owned(),
        CheckError::BrokeOff => "проверка прервалась".to_owned(),
    }
}

/// Why a request failed, in short words in Russian.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "истекло время ожидания".to_owned(),
        NetworkError::NoServer => "сервер не найден".to_owned(),
        NetworkError::ConnectionFailed => "не удалось подключиться".to_owned(),
        NetworkError::TooLarge => "ответ слишком большой".to_owned(),
        NetworkError::NotHttps => "сервер не использовал HTTPS".to_owned(),
        NetworkError::Tls => "не удалось установить защищённое соединение".to_owned(),
        NetworkError::Status(status) => format!("сервер ответил {status}"),
    }
}

/// A failed download or install in Russian: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!(
                "Загрузка avalio lite {version} не совпала с контрольной суммой, поэтому ничего не установлено."
            );
        }
        UpdateError::NotSigned(_) => {
            return format!(
                "Загрузка avalio lite {version} не подписана ключом публикации avalio lite, поэтому ничего не установлено."
            );
        }
        UpdateError::Replace { path, denied } => {
            let reason = if *denied {
                "в папку нельзя записать"
            } else {
                "файл занят или его нельзя изменить"
            };
            return format!("avalio lite не удалось заменить {path}: {reason}. Скачайте её со страницы версии: {page}");
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "Пока неизвестно, заменена ли программа avalio lite в {path}. Откройте её снова через несколько минут; если это всё ещё старая версия, скачайте новую: {page}"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "не удалось сохранить на этом компьютере".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "загрузка прервалась".to_owned(),
    };
    format!("Не удалось загрузить avalio lite {version}: {reason}. Повторите попытку или скачайте со страницы {page}")
}

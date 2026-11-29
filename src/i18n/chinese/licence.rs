// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:24.408344
//+ Revised: 	2026/11/28 21:27:24.408344
// -----------------------------------------------------------------------------

//! The licence texts in Chinese: the licence screen's notices, the sheet's warnings and the Settings
//! card.

use crate::i18n::messages::LicenceMessage;

/// A licence text in Chinese.
pub(super) fn message(message: &LicenceMessage) -> String {
    match message {
        LicenceMessage::AskForKey => ask_for_key(),
        LicenceMessage::InvalidKey => "该密钥对 avalio lite 无效。请检查后重试。".to_owned(),
        LicenceMessage::InUseElsewhere { email } => {
            format!("该密钥已在另一台电脑上使用。如需转移到这台电脑，请写信至 {email}。")
        }
        LicenceMessage::Revoked { email } => {
            format!("该许可证已被撤销。如您认为这是错误，请写信至 {email}。")
        }
        LicenceMessage::Expired { date, email } => expired(*date, email),
        LicenceMessage::Withdrawn { email } => format!("目前无法为 avalio lite 授权。请写信至 {email}。"),
        LicenceMessage::NeedsInternet => needs_internet(),
        LicenceMessage::Wait { minutes } => format!("尝试次数过多。请在 {minutes} 分钟后重试。"),
        LicenceMessage::Unreachable => "无法连接许可证服务器。请检查网络连接后重试。".to_owned(),
        LicenceMessage::NotSaved => not_saved(),
        LicenceMessage::ConnectBy { date } => format!("请在 {date} 之前连接互联网，以便继续使用 avalio lite。"),
        LicenceMessage::EndsOn { date, email } => {
            format!("您的许可证将于 {date} 到期。请写信至 {email} 续期。")
        }
        LicenceMessage::Permanent => "永久".to_owned(),
        LicenceMessage::Until { date } => format!("有效期至 {date}"),
        LicenceMessage::OfflineUntil { date } => format!("离线可用，有效期至 {date}"),
        LicenceMessage::Confirmed => "许可证已确认。".to_owned(),
    }
}

/// The licence screen's first notice, with the format of a key.
fn ask_for_key() -> String {
    "avalio lite 需要许可证密钥才能运行。密钥已通过电子邮件发送给您，格式如下：
BRN-XXXX-XXXX-XXXX-XXXX"
        .to_owned()
}

/// The notice when a licence has ended, with its date when the server gave one.
fn expired(date: Option<&str>, email: &str) -> String {
    match date {
        Some(date) => format!("您的许可证已于 {date} 到期。请写信至 {email} 续期。"),
        None => format!("您的许可证已到期。请写信至 {email} 续期。"),
    }
}

/// The notice for a computer that has to connect to the internet to check the licence.
fn needs_internet() -> String {
    "请连接互联网，以便 avalio lite 确认您的许可证。离线状态下可连续使用 30 天。".to_owned()
}

/// The notice when the licence couldn't be written to this computer.
fn not_saved() -> String {
    "无法将许可证保存到这台电脑。请检查磁盘空间后重试；详细信息见日志。".to_owned()
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:27:12.618458
//+ Revised: 	2026/11/28 21:27:12.618458
// -----------------------------------------------------------------------------

//! The texts the whole app shows when something outside a screen fails, in Chinese.

use crate::i18n::messages::AppMessage;

/// An app-level text in Chinese.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => "无法启动 avalio lite。请关闭后重新打开；如果仍然出现，详细信息见日志。".to_owned(),
        AppMessage::BackgroundFailed => "无法启动。请重试；详细信息见日志。".to_owned(),
        AppMessage::LinkFailed { address } => format!("无法打开 {address}。请将地址复制到浏览器中打开。"),
    }
}

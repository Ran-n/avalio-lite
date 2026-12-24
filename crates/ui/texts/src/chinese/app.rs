/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:12.618458
+ Revised: 	2026/12/24 23:02:35.613911
*/

//! The texts the whole app shows when something outside a screen fails, in Chinese.

use crate::messages::AppMessage;

/// An app-level text in Chinese.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => "无法启动 avalio lite。请关闭后重新打开；如果仍然出现，详细信息见日志。".to_owned(),
        AppMessage::AlreadyOpen => "avalio lite 已经打开，但找不到它的窗口。请关闭后重试。".to_owned(),
        AppMessage::BackgroundFailed => "无法启动。请重试；详细信息见日志。".to_owned(),
        AppMessage::LinkFailed { address } => format!("无法打开 {address}。请将地址复制到浏览器中打开。"),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:30.112915
+ Revised: 	2026/12/25 03:50:06.748787
*/

//! The update texts in Chinese: the Settings status lines, the banner and the note after an update.

use crate::mebibytes;
use crate::messages::UpdateMessage;
use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, NetworkError, UpdateError};

/// An update text in Chinese.
pub(super) fn message(message: &UpdateMessage) -> String {
    match message {
        UpdateMessage::Version { version, target: Some(target) } => {
            format!("版本 {version} · {target} 的发布版")
        }
        UpdateMessage::Version { version, target: None } => {
            format!("版本 {version} · 由源代码构建")
        }
        UpdateMessage::SourceBuild => "此副本由源代码构建。请使用 git pull 并重新构建来更新。".to_owned(),
        UpdateMessage::NotChecked => "尚未检查更新。".to_owned(),
        UpdateMessage::UpToDate { time } => format!("avalio lite 已是最新版本（检查时间 {time}）。"),
        UpdateMessage::Available { version, time } => format!("avalio lite {version} 已可用（检查时间 {time}）。"),
        UpdateMessage::NoBuild { version } => format!("avalio lite {version} 已发布，但此系统尚无可用版本。"),
        UpdateMessage::Skipped { version, time } => {
            format!("avalio lite {version} 已可用；您已选择跳过（检查时间 {time}）。")
        }
        UpdateMessage::CheckFailed { reasons } => check_failed(reasons),
        UpdateMessage::Offer { version } => format!("avalio lite {version} 已可用。"),
        UpdateMessage::Downloading { version, progress } => downloading(version, progress),
        UpdateMessage::Installing { version } => {
            format!("正在安装 avalio lite {version}…… 如果 Windows 请求许可，请选择“是”。")
        }
        UpdateMessage::Failed { version, error, page } => update_failed(version, error, page),
        UpdateMessage::Updated { version } => format!("avalio lite 已更新到版本 {version}。"),
        UpdateMessage::NotRestarted => {
            "avalio lite 已更新，但无法在程序关闭后自动重新启动。请从开始菜单或其所在文件夹中重新打开。".to_owned()
        }
        UpdateMessage::OldCopy { location } => {
            format!("{location} 中仍有为所有用户安装的旧版 avalio lite；它的图标会打开旧版本。")
        }
        UpdateMessage::OldCopyNotRemoved { reason } => {
            format!("无法删除旧副本：{reason}。请在 Windows 设置 › 应用 中卸载“avalio-lite”。")
        }
    }
}

/// Every source's reason for failing, in order, as the Settings line shows them.
fn check_failed(reasons: &[(String, CheckError)]) -> String {
    let reasons: Vec<String> =
        reasons.iter().map(|(source, error)| format!("{source}：{}", check_reason(error))).collect();
    format!("无法检查更新：{}。", reasons.join("；"))
}

/// The banner while the update downloads: a percentage, a size, or nothing when neither is known.
fn downloading(version: &str, progress: &Option<Progress>) -> String {
    match progress {
        Some(Progress::Percent(percent)) => format!("正在下载 avalio lite {version}…… {percent}%"),
        Some(Progress::Bytes(bytes)) => {
            format!("正在下载 avalio lite {version}…… {} MiB", mebibytes(*bytes, '.'))
        }
        None => format!("正在下载 avalio lite {version}……"),
    }
}

/// A failed source's reason in Chinese, as the English `check_reason` says.
fn check_reason(error: &CheckError) -> String {
    match error {
        CheckError::Network(reason) => network_reason(*reason),
        CheckError::Unreadable(_) => "无法理解服务器的响应".to_owned(),
        CheckError::BrokeOff => "检查被中断".to_owned(),
    }
}

/// Why a request failed, in short words in Chinese.
fn network_reason(reason: NetworkError) -> String {
    match reason {
        NetworkError::TimedOut => "请求超时".to_owned(),
        NetworkError::NoServer => "找不到服务器".to_owned(),
        NetworkError::ConnectionFailed => "连接失败".to_owned(),
        NetworkError::TooLarge => "响应过大".to_owned(),
        NetworkError::NotHttps => "服务器未使用 HTTPS".to_owned(),
        NetworkError::Tls => "安全连接失败".to_owned(),
        NetworkError::Status(status) => format!("服务器返回 {status}"),
    }
}

/// A failed download or install in Chinese: its own sentence for a refused proof or a failed
/// replace, else the reason and where to download it by hand.
fn update_failed(version: &str, error: &UpdateError, page: &str) -> String {
    let reason = match error {
        UpdateError::ChecksumMismatch => {
            return format!("下载的 avalio lite {version} 校验和不匹配，因此未安装。");
        }
        UpdateError::NotSigned(_) => {
            return format!("下载的 avalio lite {version} 未使用 avalio lite 发布密钥签名，因此未安装。");
        }
        UpdateError::Replace { path, denied } => {
            let reason =
                if *denied { "无法写入其所在文件夹" } else { "文件正在使用中或无法更改" };
            return format!("avalio lite 无法替换 {path}：{reason}。请从版本页面手动下载：{page}");
        }
        UpdateError::ReplaceUnknown { path } => {
            return format!(
                "尚不清楚 {path} 处的 avalio lite 是否已被替换。请过几分钟重新打开；如果仍是旧版本，请从 {page} 下载新版本。"
            );
        }
        UpdateError::Network(reason) | UpdateError::TooLarge(reason) | UpdateError::TooSlow(reason) => {
            network_reason(*reason)
        }
        UpdateError::Disk(_) => "无法保存到这台电脑".to_owned(),
        UpdateError::BrokeOff | UpdateError::Cancelled => "下载已中断".to_owned(),
    };
    format!("无法下载 avalio lite {version}：{reason}。请重试，或从 {page} 下载。")
}

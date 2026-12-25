/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:21.470739
+ Revised: 	2026/12/25 03:50:05.647485
*/

//! The error texts in Chinese, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use super::labels::action_label;
use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::display;
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

/// An error in Chinese, as `error_message` describes. Each arm is sent to its group's function;
/// the groups match only their own errors, which this routing guarantees.
pub(crate) fn error(error: &AppError) -> String {
    match error {
        AppError::Database(_)
        | AppError::NewerSchema { .. }
        | AppError::IntegrityCheckFailed(_)
        | AppError::NotADatabase(_)
        | AppError::OpenDatabaseAsBackup(_)
        | AppError::KeptAside { .. }
        | AppError::NoDatabaseOpen => database(error),
        AppError::Io { .. }
        | AppError::ConfigParse { .. }
        | AppError::ConfigSerialize(_)
        | AppError::NoConfigDir
        | AppError::EmptyPath(_)
        | AppError::RelativePath(_)
        | AppError::NotFound(_)
        | AppError::AlreadyExists(_)
        | AppError::SpreadsheetWrite { .. }
        | AppError::SpreadsheetRead { .. }
        | AppError::PictureRead { .. }
        | AppError::NoPupilsInFile(_)
        | AppError::DuplicatePupilInFile(_)
        | AppError::AmbiguousPupilInFile(_) => files(error),
        AppError::EmptyName
        | AppError::DuplicateClassName(_)
        | AppError::DuplicateColumnTitle(_)
        | AppError::InvalidNumber { .. }
        | AppError::NotEditable
        | AppError::InvalidRoundSource
        | AppError::InvalidPin
        | AppError::PinMismatch
        | AppError::WrongPin
        | AppError::PinWait { .. } => fields(error),
    }
}

/// The database errors.
fn database(error: &AppError) -> String {
    match error {
        AppError::Database(source) => database_problem(source),
        AppError::NewerSchema { found, supported } => format!(
            "此数据库由更新版本的 avalio lite 创建（架构 {found}；本版本只能读取到 {supported}）。请更新程序后再打开。"
        ),
        AppError::IntegrityCheckFailed(path) => format!("{} 处的数据库已损坏。", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} 既不是备份文件，也不是 avalio lite 数据库。", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => {
            format!("{} 是程序当前正在使用的数据库，而不是备份。请选择一个备份文件。", path.display())
        }
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "操作失败，且数据无法放回原处。数据已安全保存在 {kept}。请关闭程序，将 {path} 处的文件移到别处，然后将已保存的副本改为该文件名，以便再次使用。"
            )
        }
        AppError::NoDatabaseOpen => "没有打开任何数据库。".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "其他程序正在使用数据库。请关闭该程序后重试。".to_owned(),
        DatabaseProblem::Damaged => "数据库文件已损坏，或不是 avalio lite 数据库。".to_owned(),
        DatabaseProblem::Full => "数据库所在磁盘空间不足。请释放空间后重试。".to_owned(),
        DatabaseProblem::Other => "数据库出现问题。请重试；详细信息见日志。".to_owned(),
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => format!("设置文件 {} 已损坏，无法读取。", path.display()),
        AppError::ConfigSerialize(_) => "无法保存您的设置。请重试；详细信息见日志。".to_owned(),
        AppError::NoConfigDir => "找不到您的设置文件夹。".to_owned(),
        AppError::EmptyPath(Folder::Database) => "请为数据库选择一个文件夹。".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "请为日志选择一个文件夹。".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"请输入数据库文件夹的完整路径（包括盘符），例如 D:\成绩。".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => r"请输入日志文件夹的完整路径（包括盘符），例如 D:\成绩。".to_owned(),
        AppError::NotFound(path) => format!("{} 不存在。", path.display()),
        AppError::AlreadyExists(path) => format!("{} 已存在。", path.display()),
        AppError::SpreadsheetWrite { path, .. } => {
            format!("无法保存 {}。请检查该文件是否已在 Excel 中打开，以及您是否有权限保存到那里。", path.display())
        }
        AppError::SpreadsheetRead { path, .. } => {
            format!("{} 不是可读取的工作簿。请确认它是有效的 Excel .xlsx 文件且没有损坏。", path.display())
        }
        AppError::PictureRead { path, .. } => {
            format!("{} 不是可读取的图片。请选择未损坏的 JPEG、PNG 或 WebP 文件。", path.display())
        }
        AppError::NoPupilsInFile(_) | AppError::DuplicatePupilInFile(_) | AppError::AmbiguousPupilInFile(_) => {
            pupils_in_file(error)
        }
        _ => unreachable!("error() sends only file errors to files()"),
    }
}

/// The errors about the pupils a spreadsheet names.
fn pupils_in_file(error: &AppError) -> String {
    match error {
        AppError::NoPupilsInFile(path) => format!(
            "{} 中没有学生：第一行需要“名”标题（或在第一列写上名字），每位学生占一行，位于标题之下。",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("文件中的“{name}”出现了两次；每位学生只能出现一次。")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "本班有不止一位“{name}”，文件无法说明这些成绩是谁的。请在工作表和文件中使用不同的姓名，或手动输入这些成绩。"
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("找不到 {path}。"),
        IoProblem::Denied => format!("avalio lite 无权使用 {path}。请选择其他位置，或检查权限。"),
        IoProblem::InUse => format!("其他程序正在使用 {path}。请关闭该程序后重试。"),
        IoProblem::Full => format!("{path} 所在磁盘空间不足。请释放空间或选择其他位置。"),
        IoProblem::Other => format!("无法访问 {path}。请确认它可以使用后重试；详细信息见日志。"),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "名称不能为空。".to_owned(),
        AppError::DuplicateClassName(name) => format!("已经有一个名为“{name}”的班级。"),
        AppError::DuplicateColumnTitle(name) => format!("已经有一个名为“{name}”的列。"),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("“{value}”不是有效的权重。请输入 0 到 1000 之间的数字。")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("“{value}”不是有效的满分。请输入大于 0 且不超过 10000 的数字。")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("“{value}”不是有效的小数位数。请输入 0、1、2 或 3。")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("“{value}”不是有效的向上取整起点。请输入 0.01 到 0.99 之间的数，例如 0.6。")
        }
        AppError::NotEditable => "此内容无法编辑。".to_owned(),
        AppError::InvalidRoundSource => "取整列只能对同一班级的一项测验、一个分组、总评成绩或平均分取整。".to_owned(),
        AppError::InvalidPin => "PIN码需为 4 到 128 个字符：数字、字母、空格或符号。".to_owned(),
        AppError::PinMismatch => "两次输入的 PIN码不一致。请输入两次相同的 PIN码。".to_owned(),
        AppError::WrongPin => "PIN码错误。".to_owned(),
        AppError::PinWait { seconds } => format!("PIN码错误次数过多。请 {seconds} 秒后重试。"),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => {
            format!("config.toml 中的部分键盘快捷键无效，已改用默认值：{}。", entries(problems))
        }
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => "该按键无法用于快捷键。".to_owned(),
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "请加上 Ctrl 或 Alt：单独的字母会被输入到单元格中。".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt 在许多键盘上是 AltGr 键，因此无法使用。".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => format!("Ctrl+{letter} 用于编辑文本。"),
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} 已用于“{}”。", display(Language::Chinese, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:31.081050
+ Revised: 	2026/12/24 23:02:56.122365
*/

//! The questions and file pickers Windows shows, and opening a link, behind the `Dialogs` trait, so tests
//! answer in their place. What each question says is in `avalio-lite-ui-texts`.

use std::cell::RefCell;
use std::path::{Path, PathBuf};

use avalio_lite_backup as backup;
use avalio_lite_ui_shared::ui::AppWindow;
use avalio_lite_ui_texts::{self as i18n, DataMessage, Language, Message, SheetMessage, SpreadsheetMessage};
use rfd::{FileDialog, MessageButtons, MessageDialog, MessageDialogResult, MessageLevel};
use slint::ComponentHandle;

/// The kinds of file the app opens and saves, each with its own filter in the file dialogs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FileKind {
    Database,
    Spreadsheet,
    Backup,
    Picture,
}

impl FileKind {
    /// What the open dialog shows: a spreadsheet may come from any program calamine reads, and a
    /// backup can also be a plain database file (a copied `avalio-lite.db`): it is the same format.
    pub fn open_extensions(self) -> &'static [&'static str] {
        match self {
            Self::Spreadsheet => &["xlsx", "xls", "ods"],
            Self::Database => self.save_extensions(),
            Self::Backup => &[backup::EXTENSION, "db"],
            Self::Picture => &["jpg", "jpeg", "png", "webp"],
        }
    }

    /// What the save dialog offers, the first being what the app writes.
    pub fn save_extensions(self) -> &'static [&'static str] {
        match self {
            Self::Database => &["db"],
            Self::Spreadsheet => &["xlsx"],
            Self::Backup => &[backup::EXTENSION],
            // pictures are only opened
            Self::Picture => &[],
        }
    }

    /// The filter's name in the file dialogs, such as "Excel workbook".
    pub fn filter_name(self, language: Language) -> String {
        let message = match self {
            Self::Database => Message::Data(DataMessage::DatabaseFileType),
            Self::Spreadsheet => Message::Spreadsheet(SpreadsheetMessage::SpreadsheetFileType),
            Self::Backup => Message::Data(DataMessage::BackupFileType),
            Self::Picture => Message::Sheet(SheetMessage::PictureFileType),
        };
        i18n::text(language, &message)
    }
}

/// The questions the app asks through the operating system. Behind a trait so tests can answer
/// them without a native dialog opening.
pub trait Dialogs {
    /// Every later dialog belongs to `window`: it stays in front of it, and the window takes no clicks or
    /// keys until it is answered. Nothing to do for dialogs that open no window.
    fn belong_to(&self, _window: &AppWindow) {}
    /// Folder picker, opened at `start` when it exists. `None` means the user cancelled.
    fn pick_folder(&self, start: &Path) -> Option<PathBuf>;
    /// Open dialog for a file of `kind`. `None` means the user cancelled.
    fn pick_file(&self, kind: FileKind) -> Option<PathBuf>;
    /// Save dialog for a file of `kind`, opened at `start` when it exists and proposing
    /// `file_name`. Windows itself asks before replacing a file. `None` means the user cancelled.
    fn save_file(&self, kind: FileKind, start: &Path, file_name: &str) -> Option<PathBuf>;
    /// Yes/No question before anything that deletes data.
    fn confirm(&self, question: &str) -> bool;
    /// Last-resort error shown when the main window can't be used to report it.
    fn show_fatal(&self, message: &str);
    /// Opens a web page in the default browser; `Err` says why it couldn't.
    fn open_link(&self, url: &str) -> Result<(), String>;
}

/// The Windows dialogs, through `rfd`.
#[derive(Default)]
pub struct NativeDialogs {
    /// The window they belong to, once there is one.
    owner: RefCell<Option<slint::Weak<AppWindow>>>,
}

impl NativeDialogs {
    /// `dialog` put in front of the app's window by `set_parent`, or as it is while there is none.
    fn owned<D>(&self, dialog: D, set_parent: fn(D, &slint::WindowHandle) -> D) -> D {
        let owner = self.owner.borrow().as_ref().and_then(slint::Weak::upgrade);
        match owner {
            Some(window) => set_parent(dialog, &window.window().window_handle()),
            None => dialog,
        }
    }

    fn owned_file_dialog(&self, dialog: FileDialog) -> FileDialog {
        self.owned(dialog, |dialog, window| dialog.set_parent(window))
    }

    fn owned_message(&self, dialog: MessageDialog) -> MessageDialog {
        self.owned(dialog, |dialog, window| dialog.set_parent(window))
    }
}

impl Dialogs for NativeDialogs {
    fn belong_to(&self, window: &AppWindow) {
        *self.owner.borrow_mut() = Some(window.as_weak());
    }

    fn pick_folder(&self, start: &Path) -> Option<PathBuf> {
        self.owned_file_dialog(opened_at(FileDialog::new(), start)).pick_folder()
    }

    fn pick_file(&self, kind: FileKind) -> Option<PathBuf> {
        self.owned_file_dialog(filtered(kind, kind.open_extensions())).pick_file()
    }

    fn save_file(&self, kind: FileKind, start: &Path, file_name: &str) -> Option<PathBuf> {
        let dialog = opened_at(filtered(kind, kind.save_extensions()), start).set_file_name(file_name);
        self.owned_file_dialog(dialog).save_file()
    }

    /// The question is in the app's language; the Yes and No buttons are Windows' own, in Windows'
    /// language, since the system dialog can't be given other words for them (a Galician app on an
    /// English Windows asks in Galician and answers "Yes"/"No"). A dialog of the app's own would
    /// fix that, at the cost of the system's look and its screen-reader support.
    fn confirm(&self, question: &str) -> bool {
        let dialog = message_box(MessageLevel::Warning, question, MessageButtons::YesNo);
        self.owned_message(dialog).show() == MessageDialogResult::Yes
    }

    fn show_fatal(&self, message: &str) {
        self.owned_message(message_box(MessageLevel::Error, message, MessageButtons::Ok)).show();
    }

    fn open_link(&self, url: &str) -> Result<(), String> {
        avalio_lite_windows::shell::open_with_default_program(url)
            .map_err(|code| format!("ShellExecuteW failed ({code})"))
    }
}

/// One of the app's message boxes, not yet shown.
fn message_box(level: MessageLevel, text: &str, buttons: MessageButtons) -> MessageDialog {
    MessageDialog::new()
        .set_level(level)
        .set_title(avalio_lite_config::DISPLAY_NAME)
        .set_description(text)
        .set_buttons(buttons)
}

/// A file dialog showing only files of `kind` with one of `extensions`.
fn filtered(kind: FileKind, extensions: &[&str]) -> FileDialog {
    FileDialog::new().add_filter(kind.filter_name(i18n::current()), extensions)
}

/// Starts the dialog in `start`, unless that folder is gone (Windows then picks the folder).
fn opened_at(dialog: FileDialog, start: &Path) -> FileDialog {
    if start.is_dir() { dialog.set_directory(start) } else { dialog }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_link_windows_cannot_open_is_an_error_with_its_code() {
        // a file that isn't there: Windows answers with an error code and shows nothing
        let missing = std::env::temp_dir().join("avalio-lite-no-such-folder").join("nothing.avalio-lite-test");
        assert!(!missing.exists());
        let refused = NativeDialogs::default().open_link(&missing.display().to_string()).unwrap_err();
        assert!(refused.starts_with("ShellExecuteW failed ("), "{refused}");
    }

    #[test]
    fn the_message_boxes_carry_the_apps_name_the_text_and_their_buttons() {
        let question = format!("{:?}", message_box(MessageLevel::Warning, "Delete 1A?", MessageButtons::YesNo));
        for part in ["avalio lite", "Delete 1A?", "Warning", "YesNo"] {
            assert!(question.contains(part), "{part} in {question}");
        }
        let fatal = format!("{:?}", message_box(MessageLevel::Error, "It broke", MessageButtons::Ok));
        for part in ["avalio lite", "It broke", "Error", "Ok"] {
            assert!(fatal.contains(part), "{part} in {fatal}");
        }
    }

    #[test]
    fn a_file_dialog_shows_the_kinds_files_and_starts_in_a_folder_that_exists() {
        let dialog = format!("{:?}", filtered(FileKind::Spreadsheet, FileKind::Spreadsheet.open_extensions()));
        for part in ["xlsx", "xls", "ods", &FileKind::Spreadsheet.filter_name(i18n::current())] {
            assert!(dialog.contains(part), "{part} in {dialog}");
        }
        let folder = std::env::temp_dir();
        let name = folder.file_name().unwrap().to_string_lossy().into_owned();
        assert!(format!("{:?}", opened_at(FileDialog::new(), &folder)).contains(&name));
        let gone = folder.join("avalio-lite-no-such-folder");
        assert!(!format!("{:?}", opened_at(FileDialog::new(), &gone)).contains("avalio-lite-no-such-folder"));
    }
}

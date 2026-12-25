/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:35.714627
+ Revised: 	2026/12/25 03:50:14.238333
*/

//! The error texts in Russian, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use super::labels::action_label;
use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::display;
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

/// An error in Russian, as `error_message` describes. Each arm is sent to its group's function;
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
            "Эта база данных создана более новой версией avalio lite (схема {found}; эта версия читает до {supported}). Обновите программу, чтобы открыть её."
        ),
        AppError::IntegrityCheckFailed(path) => format!("База данных в {} повреждена.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} — не резервная копия и не база данных avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} — это база данных, которую программа использует сейчас, а не копия. Выберите файл резервной копии.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Не получилось, и вернуть данные на место не удалось. Они сохранены в {kept}. Закройте программу, переместите файл {path} в другое место, а затем верните сохранённой копии прежнее имя, чтобы снова её использовать."
            )
        }
        AppError::NoDatabaseOpen => "Ни одна база данных не открыта.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Базу данных использует другая программа. Закройте её и попробуйте снова.".to_owned(),
        DatabaseProblem::Damaged => "Файл базы данных повреждён или не является базой данных avalio lite.".to_owned(),
        DatabaseProblem::Full => {
            "Для базы данных недостаточно свободного места. Освободите место и попробуйте снова.".to_owned()
        }
        DatabaseProblem::Other => {
            "С базой данных что-то пошло не так. Попробуйте снова; подробности есть в журнале.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("Файл настроек {} повреждён и не читается.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Не удалось сохранить настройки. Попробуйте снова; подробности есть в журнале.".to_owned()
        }
        AppError::NoConfigDir => "Папка настроек не найдена.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Выберите папку для базы данных.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Выберите папку для журналов.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Укажите полный путь к папке базы данных, с буквой диска, например D:\Оценки.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Укажите полный путь к папке журналов, с буквой диска, например D:\Оценки.".to_owned()
        }
        AppError::NotFound(path) => format!("{} не существует.", path.display()),
        AppError::AlreadyExists(path) => format!("{} уже существует.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "Не удалось сохранить {}. Проверьте, не открыт ли файл в Excel и есть ли право на запись.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} не является книгой, которую можно прочитать. Проверьте, что это файл .xlsx Excel и он не повреждён.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} не является читаемым изображением. Выберите неповреждённый файл JPEG, PNG или WebP.",
            path.display()
        ),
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
            "В {} нет учеников: в первой строке нужен заголовок Имя (или имена в первом столбце), а под ним по одному ученику в каждой строке.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("В файле «{name}» указан дважды; каждый ученик может быть в нём только один раз.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "В этом классе несколько учеников «{name}», и в файле не указано, чьи это оценки. Дайте им разные имена в таблице и в файле или введите эти оценки вручную."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("Не найдено: {path}."),
        IoProblem::Denied => {
            format!("У avalio lite нет доступа к {path}. Выберите другое место или проверьте права доступа.")
        }
        IoProblem::InUse => format!("{path} используется другой программой. Закройте её и попробуйте снова."),
        IoProblem::Full => format!("Недостаточно места для {path}. Освободите место или выберите другое расположение."),
        IoProblem::Other => format!(
            "Не удалось получить доступ к {path}. Проверьте, доступен ли он, и попробуйте снова; подробности есть в журнале."
        ),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Это поле не может быть пустым.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Класс с названием «{name}» уже есть."),
        AppError::DuplicateColumnTitle(name) => format!("Столбец с названием «{name}» уже есть."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» — недопустимый вес. Введите число от 0 до 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» — недопустимый максимум. Введите число больше 0 и не больше 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» — недопустимое количество знаков после запятой. Введите 0, 1, 2 или 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» — недопустимый порог округления вверх. Введите число от 0,01 до 0,99, например 0,6.")
        }
        AppError::NotEditable => "Это значение нельзя изменить.".to_owned(),
        AppError::InvalidRoundSource => {
            "Столбец округления может округлять только контрольную, группу, итоговую оценку или среднее того же класса."
                .to_owned()
        }
        AppError::InvalidPin => {
            "PIN-код должен содержать от 4 до 128 символов: цифры, буквы, пробелы или символы.".to_owned()
        }
        AppError::PinMismatch => "Два PIN-кода не совпадают. Введите один и тот же PIN-код дважды.".to_owned(),
        AppError::WrongPin => "Неверный PIN-код.".to_owned(),
        AppError::PinWait { seconds } => {
            format!("Слишком много неверных PIN-кодов. Попробуйте снова через {seconds} с.")
        }
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => {
            format!("Некоторые сочетания клавиш в config.toml неверны и заменены стандартными: {}.", entries(problems))
        }
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Эту клавишу нельзя использовать в сочетании.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Добавьте Ctrl или Alt: одна буква была бы написана в ячейке.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt на многих клавиатурах — это AltGr, поэтому это сочетание нельзя использовать.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} используется для редактирования текста.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} уже назначено действию «{}».", display(Language::Russian, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

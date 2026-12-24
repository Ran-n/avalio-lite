/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:57.175635
+ Revised: 	2026/12/24 23:02:42.834646
*/

//! The error texts in German, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use super::labels::action_label;
use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::display;
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

/// An error in German, as `error_message` describes. Each arm is sent to its group's function;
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
            "Diese Datenbank wurde mit einer neueren Version von avalio lite erstellt (Schema {found}; diese Version liest bis {supported}). Aktualisieren Sie die App, um sie zu öffnen."
        ),
        AppError::IntegrityCheckFailed(path) => format!("Die Datenbank unter {} ist beschädigt.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} ist weder eine Sicherungskopie noch eine avalio lite-Datenbank.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} ist die Datenbank, die die App gerade verwendet, keine Sicherungskopie. Wählen Sie eine Sicherungsdatei aus.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Das hat nicht funktioniert, und Ihre Daten konnten nicht an ihren Platz zurückgebracht werden. Sie sind sicher unter {kept} gespeichert. Schließen Sie die App, entfernen Sie alles unter {path} und geben Sie der gesicherten Kopie danach genau diesen Namen, um sie wieder zu verwenden."
            )
        }
        AppError::NoDatabaseOpen => "Es ist keine Datenbank geöffnet.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Ein anderes Programm verwendet die Datenbank. Schließen Sie es und versuchen Sie es erneut.".to_owned(),
        DatabaseProblem::Damaged => {
            "Die Datenbankdatei ist beschädigt oder keine avalio lite-Datenbank.".to_owned()
        }
        DatabaseProblem::Full => {
            "Auf dem Datenträger ist nicht genug Speicherplatz für die Datenbank. Schaffen Sie Platz und versuchen Sie es erneut.".to_owned()
        }
        DatabaseProblem::Other => {
            "Mit der Datenbank ist ein Fehler aufgetreten. Versuchen Sie es erneut; das Protokoll enthält die Details.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("Die Einstellungsdatei {} ist beschädigt und kann nicht gelesen werden.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Ihre Einstellungen konnten nicht gespeichert werden. Versuchen Sie es erneut; das Protokoll enthält die Details.".to_owned()
        }
        AppError::NoConfigDir => "Ihr Einstellungsordner wurde nicht gefunden.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Wählen Sie einen Ordner für die Datenbank.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Wählen Sie einen Ordner für die Protokolle.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Geben Sie den vollständigen Pfad des Datenbankordners mit Laufwerk an, z. B. D:\Noten.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Geben Sie den vollständigen Pfad des Protokollordners mit Laufwerk an, z. B. D:\Noten.".to_owned()
        }
        AppError::NotFound(path) => format!("{} existiert nicht.", path.display()),
        AppError::AlreadyExists(path) => format!("{} ist bereits vorhanden.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "{} konnte nicht gespeichert werden. Prüfen Sie, ob die Datei in Excel geöffnet ist und ob Sie dort speichern dürfen.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} ist keine lesbare Arbeitsmappe. Prüfen Sie, ob es eine Excel-Datei im Format .xlsx ist und ob sie nicht beschädigt ist.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} ist kein lesbares Bild. Wählen Sie eine JPEG-, PNG- oder WebP-Datei, die nicht beschädigt ist.",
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
            "{} enthält keine Schüler: Die erste Zeile braucht eine Überschrift Vorname (oder die Namen in der ersten Spalte), mit einem Schüler in jeder Zeile darunter.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("Die Datei enthält „{name}“ zweimal; jeder Schüler darf nur einmal vorkommen.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Diese Klasse hat mehr als einen Eintrag „{name}“; die Datei sagt nicht, wessen Noten das sind. Geben Sie ihnen in der Tabelle und in der Datei verschiedene Namen, oder tragen Sie diese Noten von Hand ein."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("{path} wurde nicht gefunden."),
        IoProblem::Denied => {
            format!(
                "avalio lite hat keine Berechtigung, {path} zu verwenden. Wählen Sie einen anderen Ort oder prüfen Sie die Berechtigungen."
            )
        }
        IoProblem::InUse => {
            format!("Ein anderes Programm verwendet {path}. Schließen Sie es und versuchen Sie es erneut.")
        }
        IoProblem::Full => {
            format!(
                "Auf dem Datenträger ist nicht genug Speicherplatz für {path}. Schaffen Sie Platz oder wählen Sie einen anderen Ort."
            )
        }
        IoProblem::Other => format!(
            "Auf {path} konnte nicht zugegriffen werden. Prüfen Sie, ob er verfügbar ist, und versuchen Sie es erneut; das Protokoll enthält die Details."
        ),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Der Name darf nicht leer sein.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Es gibt bereits eine Klasse namens „{name}“."),
        AppError::DuplicateColumnTitle(name) => format!("Es gibt bereits eine Spalte namens „{name}“."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("„{value}“ ist kein gültiges Gewicht. Verwenden Sie eine Zahl von 0 bis 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("„{value}“ ist keine gültige Höchstpunktzahl. Verwenden Sie eine Zahl größer als 0 und bis 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("„{value}“ ist keine gültige Anzahl an Dezimalstellen. Verwenden Sie 0, 1, 2 oder 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!(
                "„{value}“ ist keine gültige Schwelle zum Aufrunden. Verwenden Sie eine Zahl von 0,01 bis 0,99, etwa 0,6."
            )
        }
        AppError::NotEditable => "Dieser Wert kann nicht bearbeitet werden.".to_owned(),
        AppError::InvalidRoundSource => {
            "Eine Rundungsspalte kann nur einen Test, eine Gruppe, eine Gesamtnote oder einen Durchschnitt derselben Klasse runden."
                .to_owned()
        }
        AppError::InvalidPin => {
            "Die PIN muss 4 bis 128 Zeichen haben: Ziffern, Buchstaben, Leerzeichen oder Sonderzeichen.".to_owned()
        }
        AppError::PinMismatch => {
            "Die beiden PINs stimmen nicht überein. Geben Sie zweimal dieselbe PIN ein.".to_owned()
        }
        AppError::WrongPin => "Falsche PIN.".to_owned(),
        AppError::PinWait { seconds } => {
            format!("Zu viele falsche PINs. Versuchen Sie es in {seconds} s erneut.")
        }
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Einige Tastenkürzel in config.toml waren ungültig und verwenden die Standardwerte: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Diese Taste kann nicht für ein Tastenkürzel verwendet werden.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Fügen Sie Strg oder Alt hinzu: Ein einzelner Buchstabe würde in der Zelle geschrieben.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Strg+Alt ist auf vielen Tastaturen die AltGr-Taste, daher kann diese Kombination nicht verwendet werden."
                .to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Strg+{letter} wird zum Bearbeiten von Text verwendet.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} wird bereits für „{}“ verwendet.", display(Language::German, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

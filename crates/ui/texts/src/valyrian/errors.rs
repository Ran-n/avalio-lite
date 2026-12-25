/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:54.946786
+ Revised: 	2026/12/25 03:50:16.974125
*/

//! The error texts in High Valyrian, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::{action_label, display};
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

/// An error in High Valyrian, as `error_message` describes. Each arm is sent to its group's function;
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
            "Ēs databāsa ir mēk ō nūvi versīa dō avalio lite (skēma {found}; ēs versīa lēs ō {supported}). Nūvi ēs aplikāsa ke ōvi ir."
        ),
        AppError::IntegrityCheckFailed(path) => format!("Databāsa ō {} ir dānat.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} nē ir kopia nē databāsa dō avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => {
            format!("{} ir databāsa ke aplikāsa nūn lēs, nē kopia. Ēkhi kopia fayla.", path.display())
        }
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Ēs nē ōvi, ja ēs dātāi nē pōte zirāni ō ēs loka. Ir sekūr ir {kept}. Ke aplikāsa ir lōrvi, mōzi ex {path} ōmi ke ir, pe dōn ō sekūr kopia ēs ñoma ke lēs dō ōvi."
            )
        }
        AppError::NoDatabaseOpen => "Nēmen databāsa ir ōvi.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Anōn programi lēs databāsa. Lōrvi ō, pe tāzi anōn.".to_owned(),
        DatabaseProblem::Damaged => "Databāsa fayla ir dānat, ja nē ir avalio lite databāsa.".to_owned(),
        DatabaseProblem::Full => "Nē ir sōnda spāca lēra ō databāsa. Lēra spāca, pe tāzi anōn.".to_owned(),
        DatabaseProblem::Other => "Ōdi ir dōvi ēsse databāsa. Tāzi anōn; rekordi ir ēs dātagor.".to_owned(),
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("Tōrhys fayla {} ir dānat, pe nē pōte lēs.", path.display())
        }
        AppError::ConfigSerialize(_) => "Ēs tōrhys nē ōvi savi. Tāzi anōn; rekordi ir ēs dātagor.".to_owned(),
        AppError::NoConfigDir => "Ēs tōrhys ōrdi nē ōvi.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Kūdī ōrdi dō databāsa.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Kūdī ōrdi dō rekordi.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Dāvi ēs databāsa ōrdi ēsse ōmi, ko ēs diskopartiō, kōmo D:\Nōta.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Dāvi ēs rekordi ōrdi ēsse ōmi, ko ēs diskopartiō, kōmo D:\Nōta.".to_owned()
        }
        AppError::NotFound(path) => format!("{} nē ir.", path.display()),
        AppError::AlreadyExists(path) => format!("{} ir tōr.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => {
            format!("{} nē pōte savi. Ēkhi ke nē ir ōvi ēsse Excel, pe ke ēs pōte savi ōdan.", path.display())
        }
        AppError::SpreadsheetRead { path, .. } => {
            format!("{} nē ir laborlibro ke pōte lēs. Ēkhi ke ir Excel .xlsx fayla, pe ke nē ir dānat.", path.display())
        }
        AppError::PictureRead { path, .. } => {
            format!("{} nē ir imāj ke pōte lēs. Kūdī JPEG, PNG ja WebP fayla ke nē ir dānat.", path.display())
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
            "{} nē hanōri zȳrāi: ēs ōrdi ēsse ōmi kōmo Ñoma (ja nōmi ir ēs ōrdi kolūmna), ja zȳrā ir ēnu ordi sōnda.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("Fayla ir «{name}» du dōvi; ēnu zȳrā pōte ir ēsse nūr ēnu dō.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Kesy hanōr ir tolī «{name}», se fayla nē vestras spāre notai ir. Teptas ñomai tolie hen papyrā se fayla, ja tajpas notai."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("{path} nē ōvi ir."),
        IoProblem::Denied => {
            format!("avalio lite nē ir ōdi ke lēs {path}. Kūdī anōn lōka, ja ēkhi ēs ōdi.")
        }
        IoProblem::InUse => format!("Anōn programi lēs {path}. Lōrvi ō, pe tāzi anōn."),
        IoProblem::Full => {
            format!("Nē ir sōnda spāca lēra ō {path}. Lēra spāca ja kūdī anōn lōka.")
        }
        IoProblem::Other => format!("{path} nē ōvi ōdan. Ēkhi ke ir ōvi, pe tāzi anōn; rekordi ir ēs dātagor."),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Ñoma nē pōte ir vōsi.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Ir tōr hanōr nōmi «{name}»."),
        AppError::DuplicateColumnTitle(name) => format!("Ir tōr kolūmna nōmi «{name}»."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» nē ir valid pēsa. Usa nōmer ō 0 ō 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» nē ir valid maximon. Usa nōmer ōdi dō 0 ja ō 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» nē ir valid nōmer dō desimāli. Usa 0, 1, 2 ja 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» nē ir valid rōndit bē. Usa nōmer hen 0.01 ēza 0.99, kesir 0.6.")
        }
        AppError::NotEditable => "Ēs valōr nē pōte ir emendat.".to_owned(),
        AppError::InvalidRoundSource => {
            "Rōndit kolūmna pōte rōndit nūr tēsta, grūpa, fīnal nota ja mezzon dō ēnu hanōr.".to_owned()
        }
        AppError::InvalidPin => "PIN ir 4 ō 128 signai: nōmer, litteron, spāca ja simbōl.".to_owned(),
        AppError::PinMismatch => "Ēs du PIN nē kongruī. Tajpis ēnu PIN dō dōvi.".to_owned(),
        AppError::WrongPin => "PIN nē sōvi.".to_owned(),
        AppError::PinWait { seconds } => format!("Nimis PIN nē sōvi. Tāzi anōn ir {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => {
            format!("Kessa-kōri dō config.toml nē ir valid, pe ir ōdi ō ēs initiāl: {}.", entries(problems))
        }
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Ēs kessa nē pōte ir usat kōmo kessa-kōri.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Nūvi Ctrl ja Alt: simpl litteron ir scrīb ēs cellā.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt ir AltGr kessa ōdi klaviarōn, pe nē pōte ir usat.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} ir usat ke lēbon dāvi.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => format!(
            "{} ir ōdan usat ke {}.",
            display(Language::HighValyrian, keys),
            action_label(Language::HighValyrian, *taken_by)
        ),
        ShortcutChangeError::App(error) => self::error(error),
    }
}

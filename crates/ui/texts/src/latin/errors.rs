/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:16.834531
+ Revised: 	2026/12/25 03:50:09.204298
*/

//! The error texts in Latin, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::{action_label, display};
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

/// An error in Latin, as `error_message` describes. Each arm is sent to its group's function;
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
            "Haec tabula datorum a recentiore versione avalio lite facta est (schema {found}; haec versio usque ad {supported} legit). Applicationem renova, ut eam aperias."
        ),
        AppError::IntegrityCheckFailed(path) => format!("Tabula datorum ad {} laesa est.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} neque exemplar neque tabula datorum avalio lite est.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} est tabula datorum, qua applicatio nunc utitur, non exemplar. Elige fasciculum exemplaris.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Id non successit, et data tua in locum suum reponi non potuerunt. Salva sunt in {kept}. Applicatione clausa, move ex {path} quidquid est, et deinde da exemplari salvo illud nomen, ut iterum utaris."
            )
        }
        AppError::NoDatabaseOpen => "Nulla tabula datorum aperta est.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Aliud programma tabula datorum utitur. Claude et iterum conare.".to_owned(),
        DatabaseProblem::Damaged => {
            "Fasciculus tabulae datorum laesus est, aut tabula datorum avalio lite non est.".to_owned()
        }
        DatabaseProblem::Full => {
            "Non satis spatii liberi est pro tabula datorum. Spatium libera et iterum conare.".to_owned()
        }
        DatabaseProblem::Other => {
            "Aliquid cum tabula datorum male procedit. Iterum conare; commentarius rationes continet.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("Fasciculus optionum {} laesus est et legi non potest.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Optiones tuae servari non potuerunt. Iterum conare; commentarius rationes continet.".to_owned()
        }
        AppError::NoConfigDir => "Scrinium optionum tuarum inveniri non potuit.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Elige scrinium pro tabula datorum.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Elige scrinium pro commentariis.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Scrinium tabulae datorum plene indica, cum sua unitate, ut D:\Notae.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Scrinium commentariorum plene indica, cum sua unitate, ut D:\Notae.".to_owned()
        }
        AppError::NotFound(path) => format!("{} non est.", path.display()),
        AppError::AlreadyExists(path) => format!("{} iam est.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "{} servari non potuit. Recognosce num in Excel apertum non sit et num ibi servare possis.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} liber legi non potest. Recognosce num fasciculus Excel .xlsx sit et num laesus non sit.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => {
            format!("{} imago legi non potest. Elige fasciculum JPEG, PNG aut WebP non laesum.", path.display())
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
            "{} discipulos non habet: primus eius ordo titulum Praenomen (aut nomina in prima columna) requirit, cum uno discipulo in quoque ordine infra.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("Fasciculus «{name}» bis habet; quisque discipulus in eo semel tantum esse potest.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Haec classis plures «{name}» habet, nec fasciculus dicit cuius illae notae sint. Da eis nomina diversa in charta et in fasciculo, aut notas ipse scribe."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("{path} non inventum est."),
        IoProblem::Denied => {
            format!("avalio lite {path} uti non licet. Alium locum elige, aut iura eius recognosce.")
        }
        IoProblem::InUse => format!("Aliud programma {path} utitur. Claude et iterum conare."),
        IoProblem::Full => {
            format!("Non satis spatii liberi est pro {path}. Spatium libera aut alium locum elige.")
        }
        IoProblem::Other => {
            format!(
                "Ad {path} accedi non potuit. Recognosce num adsit et iterum conare; commentarius rationes continet."
            )
        }
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Nomen vacuum esse non potest.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Iam classis «{name}» est."),
        AppError::DuplicateColumnTitle(name) => format!("Iam columna «{name}» est."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» pondus validum non est. Numerum a 0 usque ad 1000 usurpa.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» maximum validum non est. Numerum maiorem quam 0 et usque ad 10000 usurpa.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» numerus decimalium validus non est. Usurpa 0, 1, 2 aut 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» limen validum sursum rotundandi non est. Usurpa numerum ab 0,01 ad 0,99, ut 0,6.")
        }
        AppError::NotEditable => "Is valor emendari non potest.".to_owned(),
        AppError::InvalidRoundSource => {
            "Columna rotundata tantum probationem, coetum, notam finalem aut mediam eiusdem classis rotundare potest."
                .to_owned()
        }
        AppError::InvalidPin => {
            "PIN ex 4 usque ad 128 notis constat: numeris, litteris, spatiis aut signis.".to_owned()
        }
        AppError::PinMismatch => "Duo PIN non congruunt. Idem PIN bis scribe.".to_owned(),
        AppError::WrongPin => "PIN falsum.".to_owned(),
        AppError::PinWait { seconds } => format!("Nimis multa PIN falsa. Iterum conare post {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Quaedam compendia claviaturae in config.toml invalida erant et sua initialia usurpant: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Ea clavis in compendio adhiberi non potest.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Adde Ctrl aut Alt: littera simplex in cellam scriberetur.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt in multis claviaturis clavis AltGr est, itaque adhiberi non potest.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} ad textum emendandum adhibetur.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} iam ad {} adhibetur.", display(Language::Latin, keys), action_label(Language::Latin, *taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

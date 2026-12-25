/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:40.429773
+ Revised: 	2026/12/25 03:50:02.838677
*/

//! The error texts in Basque, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

mod field_errors;
mod shortcut_errors;

use self::field_errors::fields;
pub(crate) use self::shortcut_errors::shortcut_error;
use crate::errors::{DatabaseProblem, IoProblem};
use avalio_lite_error::{AppError, Folder};

/// An error in Basque, as `error_message` describes. Each arm is sent to its group's function;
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
            "Datu-base hau avalio lite-ren bertsio berriago batekin sortu zen (eskema {found}; bertsio honek {supported}-raino irakurtzen du). Eguneratu aplikazioa irekitzeko."
        ),
        AppError::IntegrityCheckFailed(path) => format!("{}-ko datu-basea hondatuta dago.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} ez da avalio lite-ren babeskopia bat, ezta datu-base bat ere.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} aplikazioa orain erabiltzen ari den datu-basea da, ez kopia bat. Aukeratu babeskopia-fitxategi bat.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Ez du funtzionatu, eta zure datuak ezin izan dira beren lekura itzuli. Seguru daude hemen: {kept}. Aplikazioa itxita, kendu {path}-n dagoena eta gero jarri izen hori gordetako kopiari, berriro erabiltzeko."
            )
        }
        AppError::NoDatabaseOpen => "Ez dago datu-baserik irekita.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Beste programa bat datu-basea erabiltzen ari da. Itxi eta saiatu berriro.".to_owned(),
        DatabaseProblem::Damaged => {
            "Datu-basearen fitxategia hondatuta dago edo ez da avalio lite-ren datu-base bat.".to_owned()
        }
        DatabaseProblem::Full => {
            "Ez dago datu-basearentzako leku libre nahikorik. Askatu lekua eta saiatu berriro.".to_owned()
        }
        DatabaseProblem::Other => {
            "Zerbait gaizki atera da datu-basearekin. Saiatu berriro; erregistroak xehetasunak ditu.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("{} ezarpen-fitxategia hondatuta dago eta ezin da irakurri.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Ezin izan dira zure ezarpenak gorde. Saiatu berriro; erregistroak xehetasunak ditu.".to_owned()
        }
        AppError::NoConfigDir => "Ez da zure ezarpenen karpeta aurkitu.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Aukeratu karpeta bat datu-basearentzat.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Aukeratu karpeta bat erregistroentzat.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Adierazi datu-basearen karpeta osoa, bere unitatearekin, adibidez D:\Notak.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Adierazi erregistroen karpeta osoa, bere unitatearekin, adibidez D:\Notak.".to_owned()
        }
        AppError::NotFound(path) => format!("{} ez dago.", path.display()),
        AppError::AlreadyExists(path) => format!("{} dagoeneko existitzen da.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "Ezin izan da {} gorde. Egiaztatu ez dagoela Excelen irekita eta han gorde dezakezula.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} ez da irakur daitekeen liburu bat. Egiaztatu Exceleko .xlsx fitxategi bat dela eta ez dagoela hondatuta.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} ez da irakur daitekeen irudi bat. Aukeratu hondatuta ez dagoen JPEG, PNG edo WebP fitxategi bat.",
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
            "{} fitxategiak ez du ikaslerik: lehen lerroak Izena goiburua behar du (edo izenak lehen zutabean), eta beheko lerro bakoitzean ikasle bat.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("Fitxategian «{name}» bi aldiz dago; ikasle bakoitza behin bakarrik egon daiteke bertan.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Klase honek «{name}» bat baino gehiago ditu, eta fitxategiak ez du esaten noren notak diren. Eman izen desberdinak orrian eta fitxategian, edo idatzi nota horiek eskuz."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("{path} ez da aurkitu."),
        IoProblem::Denied => {
            format!(
                "avalio lite-k ez du baimenik {path} erabiltzeko. Aukeratu beste leku bat edo begiratu bere baimenak."
            )
        }
        IoProblem::InUse => format!("Beste programa bat {path} erabiltzen ari da. Itxi eta saiatu berriro."),
        IoProblem::Full => {
            format!("Ez dago {path}-rentzako leku libre nahikorik. Askatu lekua edo aukeratu beste leku bat.")
        }
        IoProblem::Other => format!(
            "Ezin izan da {path} atzitu. Egiaztatu erabilgarri dagoela eta saiatu berriro; erregistroak xehetasunak ditu."
        ),
    }
}

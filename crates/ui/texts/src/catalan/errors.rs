/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:55.694639
+ Revised: 	2026/12/24 23:02:34.323384
*/

//! The error texts in Catalan, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

mod field_errors;
mod shortcut_errors;

use self::field_errors::fields;
pub(crate) use self::shortcut_errors::shortcut_error;
use crate::errors::{DatabaseProblem, IoProblem};
use avalio_lite_error::{AppError, Folder};

/// An error in Catalan, as `error_message` describes. Each arm is sent to its group's function;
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
            "Aquesta base de dades es va crear amb una versió més nova d'avalio lite (esquema {found}; aquesta versió llegeix fins al {supported}). Actualitza l'aplicació per obrir-la."
        ),
        AppError::IntegrityCheckFailed(path) => format!("La base de dades de {} està malmesa.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} no és una còpia ni una base de dades d'avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} és la base de dades que l'aplicació fa servir ara, no una còpia. Tria un fitxer de còpia de seguretat.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "No ha funcionat, i les teves dades no s'han pogut tornar al seu lloc. Són a salvo a {kept}. Amb l'aplicació tancada, treu el que hi hagi a {path} i després posa aquest nom a la còpia desada per tornar-la a fer servir."
            )
        }
        AppError::NoDatabaseOpen => "No hi ha cap base de dades oberta.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => {
            "Un altre programa està fent servir la base de dades. Tanca'l i torna-ho a provar.".to_owned()
        }
        DatabaseProblem::Damaged => {
            "El fitxer de la base de dades està malmès o no és una base de dades d'avalio lite.".to_owned()
        }
        DatabaseProblem::Full => {
            "No hi ha prou espai lliure per a la base de dades. Allibera espai i torna-ho a provar.".to_owned()
        }
        DatabaseProblem::Other => {
            "Alguna cosa ha fallat amb la base de dades. Torna-ho a provar; el registre té els detalls.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("El fitxer de configuració {} està malmès i no es pot llegir.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "No s'ha pogut desar la teva configuració. Torna-ho a provar; el registre té els detalls.".to_owned()
        }
        AppError::NoConfigDir => "No s'ha trobat la teva carpeta de configuració.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Tria una carpeta per a la base de dades.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Tria una carpeta per als registres.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Indica la carpeta de la base de dades completa, amb la seva unitat, com D:\Notes.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Indica la carpeta dels registres completa, amb la seva unitat, com D:\Notes.".to_owned()
        }
        AppError::NotFound(path) => format!("{} no existeix.", path.display()),
        AppError::AlreadyExists(path) => format!("{} ja existeix.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => {
            format!("No s'ha pogut desar {}. Comprova que no està obert a Excel i que hi pots desar.", path.display())
        }
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} no és un llibre que es pugui llegir. Comprova que és un fitxer .xlsx d'Excel i que no està malmès.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} no és una imatge que es pugui llegir. Tria un fitxer JPEG, PNG o WebP que no estigui malmès.",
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
            "{} no té alumnes: la seva primera fila necessita una capçalera Nom (o els noms a la primera columna), amb un alumne a cada fila de sota.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("El fitxer té «{name}» dues vegades; cada alumne només pot ser-hi una vegada.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Aquesta classe té més d'un «{name}», i el fitxer no diu de qui són aquestes notes. Posa'ls noms diferents al full i al fitxer, o escriu aquestes notes a mà."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("No s'ha trobat {path}."),
        IoProblem::Denied => {
            format!("avalio lite no té permís per fer servir {path}. Tria un altre lloc o revisa els seus permisos.")
        }
        IoProblem::InUse => format!("Un altre programa està fent servir {path}. Tanca'l i torna-ho a provar."),
        IoProblem::Full => {
            format!("No hi ha prou espai lliure per a {path}. Allibera espai o tria un altre lloc.")
        }
        IoProblem::Other => format!(
            "No s'ha pogut accedir a {path}. Comprova que és disponible i torna-ho a provar; el registre té els detalls."
        ),
    }
}

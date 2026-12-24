/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:44.058249
+ Revised: 	2026/12/24 23:02:52.523204
*/

//! The error texts in Spanish, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

mod field_errors;
mod shortcut_errors;

use self::field_errors::fields;
pub(crate) use self::shortcut_errors::shortcut_error;
use crate::errors::{DatabaseProblem, IoProblem};
use avalio_lite_error::{AppError, Folder};

/// An error in Spanish, as `error_message` describes. Each arm is sent to its group's function;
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
            "Esta base de datos se creó con una versión más nueva de avalio lite (esquema {found}; esta versión lee hasta el {supported}). Actualiza la aplicación para abrirla."
        ),
        AppError::IntegrityCheckFailed(path) => format!("La base de datos de {} está dañada.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} no es una copia ni una base de datos de avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} es la base de datos que la aplicación está usando ahora, no una copia. Elige un archivo de copia de seguridad.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "No ha funcionado, y tus datos no se han podido devolver a su sitio. Están a salvo en {kept}. Con la aplicación cerrada, quita lo que haya en {path} y luego pon ese nombre a la copia guardada para volver a usarla."
            )
        }
        AppError::NoDatabaseOpen => "No hay ninguna base de datos abierta.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => {
            "Otro programa está usando la base de datos. Ciérralo e inténtalo de nuevo.".to_owned()
        }
        DatabaseProblem::Damaged => {
            "El archivo de la base de datos está dañado o no es una base de datos de avalio lite.".to_owned()
        }
        DatabaseProblem::Full => {
            "No hay espacio libre suficiente para la base de datos. Libera espacio e inténtalo de nuevo.".to_owned()
        }
        DatabaseProblem::Other => {
            "Algo ha fallado con la base de datos. Inténtalo de nuevo; el registro tiene los detalles.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("El archivo de ajustes {} está dañado y no se puede leer.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "No se pudieron guardar tus ajustes. Inténtalo de nuevo; el registro tiene los detalles.".to_owned()
        }
        AppError::NoConfigDir => "No se encontró tu carpeta de ajustes.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Elige una carpeta para la base de datos.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Elige una carpeta para los registros.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Indica la carpeta de la base de datos completa, con su unidad, como D:\Notas.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Indica la carpeta de los registros completa, con su unidad, como D:\Notas.".to_owned()
        }
        AppError::NotFound(path) => format!("{} no existe.", path.display()),
        AppError::AlreadyExists(path) => format!("{} ya existe.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "No se pudo guardar {}. Comprueba que no está abierto en Excel y que puedes guardar allí.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} no es un libro que se pueda leer. Comprueba que es un archivo .xlsx de Excel y que no está dañado.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} no es una imagen que se pueda leer. Elige un archivo JPEG, PNG o WebP que no esté dañado.",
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
            "{} no tiene alumnos: su primera fila necesita un encabezado Nombre (o los nombres en su primera columna), con un alumno en cada fila de debajo.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("El archivo tiene «{name}» dos veces; cada alumno solo puede estar en él una vez.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Esta clase tiene más de un «{name}», y el archivo no dice de quién son esas notas. Ponles nombres distintos en la hoja y en el archivo, o escribe esas notas a mano."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("No se encontró {path}."),
        IoProblem::Denied => {
            format!("avalio lite no tiene permiso para usar {path}. Elige otro lugar o revisa sus permisos.")
        }
        IoProblem::InUse => format!("Otro programa está usando {path}. Ciérralo e inténtalo de nuevo."),
        IoProblem::Full => {
            format!("No hay espacio libre suficiente para {path}. Libera espacio o elige otro lugar.")
        }
        IoProblem::Other => format!(
            "No se pudo acceder a {path}. Comprueba que está disponible e inténtalo de nuevo; el registro tiene los detalles."
        ),
    }
}

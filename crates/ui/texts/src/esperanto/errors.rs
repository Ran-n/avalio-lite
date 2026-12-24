/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:34.261231
+ Revised: 	2026/12/24 23:02:38.156977
*/

//! The error texts in Esperanto, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::{action_label, display};
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

/// An error in Esperanto, as `error_message` describes. Each arm is sent to its group's function;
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
            "Ĉi tiu datumbazo estis farita per pli nova versio de avalio lite (skemo {found}; ĉi tiu versio legas ĝis {supported}). Ĝisdatigu la aplikaĵon por malfermi ĝin."
        ),
        AppError::IntegrityCheckFailed(path) => format!("La datumbazo ĉe {} estas difektita.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} ne estas savkopio nek datumbazo de avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} estas la datumbazo, kiun la aplikaĵo nun uzas, ne savkopio. Elektu savkopian dosieron.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Tio ne funkciis, kaj viaj datumoj ne povis esti redonitaj al sia loko. Ili estas sekuraj en {kept}. Kun la aplikaĵo fermita, movu for ĉion, kio estas ĉe {path}, kaj poste donu al la sekura kopio tiun nomon por uzi ĝin denove."
            )
        }
        AppError::NoDatabaseOpen => "Neniu datumbazo estas malfermita.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Alia programo uzas la datumbazon. Fermu ĝin kaj provu denove.".to_owned(),
        DatabaseProblem::Damaged => {
            "La datumbaza dosiero estas difektita, aŭ ĝi ne estas datumbazo de avalio lite.".to_owned()
        }
        DatabaseProblem::Full => {
            "Ne estas sufiĉe da libera spaco por la datumbazo. Liberigu iom da spaco kaj provu denove.".to_owned()
        }
        DatabaseProblem::Other => {
            "Io malsukcesis kun la datumbazo. Provu denove; la protokolo enhavas la detalojn.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("La agorda dosiero {} estas difektita kaj ne povas esti legita.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Ne eblis konservi viajn agordojn. Provu denove; la protokolo enhavas la detalojn.".to_owned()
        }
        AppError::NoConfigDir => "Ne troviĝis via agorda dosierujo.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Elektu dosierujon por la datumbazo.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Elektu dosierujon por la protokoloj.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Indiku la kompletan datumbazan dosierujon, kun ĝia diskopartio, kiel D:\Notoj.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Indiku la kompletan protokolan dosierujon, kun ĝia diskopartio, kiel D:\Notoj.".to_owned()
        }
        AppError::NotFound(path) => format!("{} ne ekzistas.", path.display()),
        AppError::AlreadyExists(path) => format!("{} jam ekzistas.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "Ne eblis konservi {}. Kontrolu, ke ĝi ne estas malfermita en Excel kaj ke vi povas konservi tie.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} ne estas laborlibro, kiu povas esti legita. Kontrolu, ke ĝi estas Excel-dosiero .xlsx kaj ke ĝi ne estas difektita.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} ne estas bildo, kiu povas esti legita. Elektu JPEG-, PNG- aŭ WebP-dosieron, kiu ne estas difektita.",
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
            "{} ne havas lernantojn: ĝia unua vico bezonas kapon Antaŭnomo (aŭ la nomojn en ĝia unua kolumno), kun unu lernanto en ĉiu vico sube.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("La dosiero havas «{name}» du fojojn; ĉiu lernanto povas esti en ĝi nur unufoje.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Ĉi tiu klaso havas pli ol unu «{name}», do la dosiero ne diras, kies estas tiuj notoj. Donu al ili malsamajn nomojn en la folio kaj en la dosiero, aŭ tajpu tiujn notojn mem."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("Ne troviĝis {path}."),
        IoProblem::Denied => {
            format!("avalio lite ne rajtas uzi {path}. Elektu alian lokon, aŭ kontrolu ĝiajn permesojn.")
        }
        IoProblem::InUse => format!("Alia programo uzas {path}. Fermu ĝin kaj provu denove."),
        IoProblem::Full => {
            format!("Ne estas sufiĉe da libera spaco por {path}. Liberigu spacon aŭ elektu alian lokon.")
        }
        IoProblem::Other => format!(
            "Ne eblis aliri {path}. Kontrolu, ke ĝi estas disponebla, kaj provu denove; la protokolo enhavas la detalojn."
        ),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "La nomo ne povas resti malplena.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Jam estas klaso nomita «{name}»."),
        AppError::DuplicateColumnTitle(name) => format!("Jam estas kolumno nomita «{name}»."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» ne estas valida pezo. Uzu nombron de 0 ĝis 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» ne estas valida maksimumo. Uzu nombron pli granda ol 0 kaj ĝis 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» ne estas valida nombro de decimaloj. Uzu 0, 1, 2 aŭ 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» ne estas valida sojlo por rondigi supren. Uzu nombron de 0,01 ĝis 0,99, ekzemple 0,6.")
        }
        AppError::NotEditable => "Tiu valoro ne povas esti redaktita.".to_owned(),
        AppError::InvalidRoundSource => {
            "Rondigita kolumno povas rondigi nur teston, grupon, finan takson aŭ meznombron de la sama klaso."
                .to_owned()
        }
        AppError::InvalidPin => "PIN havas 4 ĝis 128 signojn: ciferojn, literojn, spacojn aŭ simbolojn.".to_owned(),
        AppError::PinMismatch => "La du PIN ne kongruas. Tajpu la saman PIN dufoje.".to_owned(),
        AppError::WrongPin => "Malĝusta PIN.".to_owned(),
        AppError::PinWait { seconds } => format!("Tro multaj malĝustaj PIN. Provu denove post {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Kelkaj klavaraj mallongigoj en config.toml ne estis validaj kaj uzas siajn defaŭltojn: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Tiu klavo ne povas esti uzata por mallongigo.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Aldonu Ctrl aŭ Alt: simpla litero tajpiĝus en la ĉelo.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt estas la klavo AltGr sur multaj klavaroj, do ĝi ne povas esti uzata.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} estas uzata por redakti tekston.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => format!(
            "{} jam estas uzata por {}.",
            display(Language::Esperanto, keys),
            action_label(Language::Esperanto, *taken_by)
        ),
        ShortcutChangeError::App(error) => self::error(error),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:27:45.117095
+ Revised: 	2026/12/24 23:02:39.650741
*/

//! The error texts in French, grouped by what went wrong: the database, files and folders, the fields
//! and PIN, and keyboard shortcuts.

use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::display;
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

use super::labels::action_label;

/// An error in French, as `error_message` describes. Each arm is sent to its group's function;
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
            "Cette base de données a été créée avec une version plus récente d'avalio lite (schéma {found} ; cette version lit jusqu'au {supported}). Mets l'application à jour pour l'ouvrir."
        ),
        AppError::IntegrityCheckFailed(path) => format!("La base de données de {} est endommagée.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} n'est ni une sauvegarde ni une base de données avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} est la base de données que l'application utilise actuellement, et non une sauvegarde. Choisis un fichier de sauvegarde.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Cela n'a pas fonctionné, et tes données n'ont pas pu être remises en place. Elles sont en sécurité dans {kept}. Application fermée, retire ce qui se trouve dans {path}, puis donne à la copie sauvegardée ce nom pour pouvoir la réutiliser."
            )
        }
        AppError::NoDatabaseOpen => "Aucune base de données n'est ouverte.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Une autre application utilise la base de données. Ferme-la et réessaie.".to_owned(),
        DatabaseProblem::Damaged => {
            "Le fichier de la base de données est endommagé, ou ce n'est pas une base de données avalio lite."
                .to_owned()
        }
        DatabaseProblem::Full => {
            "Il n'y a pas assez d'espace libre pour la base de données. Libère de la place et réessaie.".to_owned()
        }
        DatabaseProblem::Other => {
            "Un problème est survenu avec la base de données. Réessaie ; le journal contient les détails.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("Le fichier de paramètres {} est endommagé et ne peut pas être lu.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Impossible d'enregistrer tes paramètres. Réessaie ; le journal contient les détails.".to_owned()
        }
        AppError::NoConfigDir => "Impossible de trouver ton dossier de paramètres.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Choisis un dossier pour la base de données.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Choisis un dossier pour les journaux.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Indique le dossier complet de la base de données, avec son lecteur, comme D:\Notes.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Indique le dossier complet des journaux, avec son lecteur, comme D:\Notes.".to_owned()
        }
        AppError::NotFound(path) => format!("{} n'existe pas.", path.display()),
        AppError::AlreadyExists(path) => format!("{} existe déjà.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "Impossible d'enregistrer {}. Vérifie qu'il n'est pas ouvert dans Excel et que tu peux enregistrer à cet endroit.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} n'est pas un classeur lisible. Vérifie que c'est un fichier .xlsx d'Excel et qu'il n'est pas endommagé.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} n'est pas une image lisible. Choisis un fichier JPEG, PNG ou WebP non endommagé.",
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
            "{} ne contient aucun élève : sa première ligne doit avoir un en-tête Prénom (ou les prénoms dans sa première colonne), avec un élève sur chaque ligne en dessous.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("Le fichier contient « {name} » deux fois ; chaque élève ne peut y figurer qu'une fois.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Cette classe a plus d'un « {name} », et le fichier ne dit pas à qui sont ces notes. Donne-leur des noms différents sur la feuille et dans le fichier, ou saisis ces notes à la main."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("Impossible de trouver {path}."),
        IoProblem::Denied => {
            format!(
                "avalio lite n'a pas le droit d'utiliser {path}. Choisis un autre emplacement ou vérifie ses droits d'accès."
            )
        }
        IoProblem::InUse => format!("{path} est utilisé par une autre application. Ferme-la et réessaie."),
        IoProblem::Full => {
            format!(
                "Il n'y a pas assez d'espace libre pour {path}. Libère de la place ou choisis un autre emplacement."
            )
        }
        IoProblem::Other => format!(
            "Impossible d'accéder à {path}. Vérifie qu'il est disponible et réessaie ; le journal contient les détails."
        ),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Un nom ne peut pas être vide.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Il existe déjà une classe nommée « {name} »."),
        AppError::DuplicateColumnTitle(name) => format!("Il existe déjà une colonne nommée « {name} »."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("« {value} » n'est pas un poids valide. Utilise un nombre de 0 à 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("« {value} » n'est pas un maximum valide. Utilise un nombre supérieur à 0 et allant jusqu'à 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("« {value} » n'est pas un nombre de décimales valide. Utilise 0, 1, 2 ou 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!(
                "« {value} » n'est pas un seuil valide pour arrondir vers le haut. Utilise un nombre de 0,01 à 0,99, comme 0,6."
            )
        }
        AppError::NotEditable => "Cette valeur ne peut pas être modifiée.".to_owned(),
        AppError::InvalidRoundSource => {
            "Une colonne d'arrondi ne peut arrondir qu'un contrôle, un groupe, une note finale ou une moyenne de la même classe."
                .to_owned()
        }
        AppError::InvalidPin => {
            "Un code PIN comporte de 4 à 128 caractères : chiffres, lettres, espaces ou symboles.".to_owned()
        }
        AppError::PinMismatch => "Les deux codes PIN ne correspondent pas. Saisis deux fois le même code.".to_owned(),
        AppError::WrongPin => "Code PIN incorrect.".to_owned(),
        AppError::PinWait { seconds } => format!("Trop de codes PIN incorrects. Réessaie dans {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Certains raccourcis clavier de config.toml n'étaient pas valides et utilisent les valeurs par défaut : {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Cette touche ne peut pas être utilisée dans un raccourci.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Ajoute Ctrl ou Alt : une simple lettre s'écrirait dans la cellule.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt correspond à la touche AltGr sur de nombreux claviers, donc elle ne peut pas être utilisée."
                .to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} sert à modifier le texte.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} est déjà utilisé pour {}.", display(Language::French, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:07.796861
+ Revised: 	2026/12/24 23:02:45.178698
*/

//! The error texts in Italian, grouped by what went wrong: the database, files and folders, the fields
//! and PIN, and keyboard shortcuts.

use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::display;
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

use super::labels::action_label;

/// An error in Italian, as `error_message` describes. Each arm is sent to its group's function;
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
            "Questo database è stato creato con una versione più recente di avalio lite (schema {found}; questa versione legge fino a {supported}). Aggiorna l'app per aprirlo."
        ),
        AppError::IntegrityCheckFailed(path) => format!("Il database in {} è danneggiato.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} non è un backup né un database di avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} è il database che l'app sta usando ora, non un backup. Scegli un file di backup.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Non ha funzionato e non è stato possibile rimettere i tuoi dati al loro posto. Sono al sicuro in {kept}. Con l'app chiusa, sposta ciò che c'è in {path}, poi dai alla copia salvata quel nome per usarla di nuovo."
            )
        }
        AppError::NoDatabaseOpen => "Nessun database è aperto.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Il database è in uso da un altro programma. Chiudilo e riprova.".to_owned(),
        DatabaseProblem::Damaged => {
            "Il file del database è danneggiato, oppure non è un database di avalio lite.".to_owned()
        }
        DatabaseProblem::Full => {
            "Spazio libero insufficiente per il database. Libera un po' di spazio e riprova.".to_owned()
        }
        DatabaseProblem::Other => {
            "Qualcosa non ha funzionato con il database. Riprova; il registro contiene i dettagli.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("Il file delle impostazioni {} è danneggiato e non può essere letto.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Impossibile salvare le impostazioni. Riprova; il registro contiene i dettagli.".to_owned()
        }
        AppError::NoConfigDir => "Impossibile trovare la cartella delle impostazioni.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Scegli una cartella per il database.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Scegli una cartella per i registri.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Indica la cartella del database per intero, con la sua unità, come D:\Voti.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Indica la cartella dei registri per intero, con la sua unità, come D:\Voti.".to_owned()
        }
        AppError::NotFound(path) => format!("{} non esiste.", path.display()),
        AppError::AlreadyExists(path) => format!("{} esiste già.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "Impossibile salvare {}. Controlla che non sia aperto in Excel e che tu possa salvare lì.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} non è una cartella di lavoro leggibile. Controlla che sia un file .xlsx di Excel e che non sia danneggiato.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} non è un'immagine leggibile. Scegli un file JPEG, PNG o WebP che non sia danneggiato.",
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
            "{} non contiene alunni: la prima riga deve avere un'intestazione Nome (o i nomi nella prima colonna), con un alunno per ogni riga sotto.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("Il file contiene «{name}» due volte; ogni alunno può comparirvi una sola volta.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Questa classe ha più di un «{name}» e il file non dice di chi sono quei voti. Dai loro nomi diversi nel foglio e nel file, oppure scrivi quei voti a mano."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("Impossibile trovare {path}."),
        IoProblem::Denied => {
            format!("avalio lite non può usare {path}. Scegli un altro percorso o controlla i permessi.")
        }
        IoProblem::InUse => format!("{path} è in uso da un altro programma. Chiudilo e riprova."),
        IoProblem::Full => {
            format!("Spazio libero insufficiente per {path}. Libera spazio o scegli un altro percorso.")
        }
        IoProblem::Other => format!(
            "Impossibile accedere a {path}. Controlla che sia disponibile e riprova; il registro contiene i dettagli."
        ),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Il nome non può essere vuoto.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Esiste già una classe chiamata «{name}»."),
        AppError::DuplicateColumnTitle(name) => format!("Esiste già una colonna chiamata «{name}»."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» non è un peso valido. Usa un numero da 0 a 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» non è un massimo valido. Usa un numero maggiore di 0 e fino a 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» non è un numero di decimali valido. Usa 0, 1, 2 o 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» non è una soglia valida per arrotondare per eccesso. Usa un numero da 0,01 a 0,99, come 0,6.")
        }
        AppError::NotEditable => "Quel valore non si può modificare.".to_owned(),
        AppError::InvalidRoundSource => {
            "Una colonna di arrotondamento può arrotondare solo una verifica, un gruppo, un voto finale o una media della stessa classe."
                .to_owned()
        }
        AppError::InvalidPin => "Un PIN va da 4 a 128 caratteri: cifre, lettere, spazi o simboli.".to_owned(),
        AppError::PinMismatch => "I due PIN non coincidono. Scrivi due volte lo stesso PIN.".to_owned(),
        AppError::WrongPin => "PIN errato.".to_owned(),
        AppError::PinWait { seconds } => format!("Troppi PIN errati. Riprova tra {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Alcune scorciatoie da tastiera in config.toml non erano valide e usano i valori predefiniti: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Quel tasto non può essere usato in una scorciatoia.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Aggiungi Ctrl o Alt: una semplice lettera verrebbe scritta nella cella.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt è il tasto AltGr su molte tastiere, quindi non può essere usato.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} serve per modificare il testo.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} è già usato per {}.", display(Language::Italian, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

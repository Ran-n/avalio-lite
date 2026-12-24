/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:25.613327
+ Revised: 	2026/12/24 23:02:50.088887
*/

//! The error texts in Portuguese, grouped by what went wrong: the database, files and folders, the
//! fields and PIN, and keyboard shortcuts.

use crate::Language;
use crate::errors::{DatabaseProblem, IoProblem, entries};
use crate::shortcuts::display;
use avalio_lite_error::{AppError, Folder, NumberField};
use avalio_lite_shortcuts::{ShortcutChangeError, ShortcutError};

use super::labels::action_label;

/// An error in Portuguese, as `error_message` describes. Each arm is sent to its group's function;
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
            "Esta base de dados foi criada com uma versão mais recente do avalio lite (esquema {found}; esta versão lê até ao {supported}). Atualiza a aplicação para a abrir."
        ),
        AppError::IntegrityCheckFailed(path) => format!("A base de dados em {} está danificada.", path.display()),
        AppError::NotADatabase(path) => {
            format!("{} não é uma cópia de segurança nem uma base de dados do avalio lite.", path.display())
        }
        AppError::OpenDatabaseAsBackup(path) => format!(
            "{} é a base de dados que a aplicação está a usar agora, não uma cópia. Escolhe um ficheiro de cópia de segurança.",
            path.display()
        ),
        AppError::KeptAside { kept, path } => {
            let (kept, path) = (kept.display(), path.display());
            format!(
                "Não resultou, e os teus dados não puderam ser repostos no sítio. Estão em segurança em {kept}. Com a aplicação fechada, retira o que estiver em {path} e depois dá à cópia guardada esse nome para a voltares a usar."
            )
        }
        AppError::NoDatabaseOpen => "Não há nenhuma base de dados aberta.".to_owned(),
        _ => unreachable!("error() sends only database errors to database()"),
    }
}

/// What went wrong with the database, in words the user can act on.
fn database_problem(source: &rusqlite::Error) -> String {
    match DatabaseProblem::of(source) {
        DatabaseProblem::Busy => "Outro programa está a usar a base de dados. Fecha-o e tenta de novo.".to_owned(),
        DatabaseProblem::Damaged => {
            "O ficheiro da base de dados está danificado ou não é uma base de dados do avalio lite.".to_owned()
        }
        DatabaseProblem::Full => {
            "Não há espaço livre suficiente para a base de dados. Liberta espaço e tenta de novo.".to_owned()
        }
        DatabaseProblem::Other => {
            "Algo correu mal com a base de dados. Tenta de novo; o registo tem os detalhes.".to_owned()
        }
    }
}

/// The errors about files, folders, the settings file and spreadsheets.
fn files(error: &AppError) -> String {
    match error {
        AppError::Io { path, source } => io_problem(path, source),
        AppError::ConfigParse { path, .. } => {
            format!("O ficheiro de definições {} está danificado e não pode ser lido.", path.display())
        }
        AppError::ConfigSerialize(_) => {
            "Não foi possível guardar as tuas definições. Tenta de novo; o registo tem os detalhes.".to_owned()
        }
        AppError::NoConfigDir => "Não foi possível encontrar a tua pasta de definições.".to_owned(),
        AppError::EmptyPath(Folder::Database) => "Escolhe uma pasta para a base de dados.".to_owned(),
        AppError::EmptyPath(Folder::Logs) => "Escolhe uma pasta para os registos.".to_owned(),
        AppError::RelativePath(Folder::Database) => {
            r"Indica a pasta da base de dados completa, com a sua unidade, como D:\Notas.".to_owned()
        }
        AppError::RelativePath(Folder::Logs) => {
            r"Indica a pasta dos registos completa, com a sua unidade, como D:\Notas.".to_owned()
        }
        AppError::NotFound(path) => format!("{} não existe.", path.display()),
        AppError::AlreadyExists(path) => format!("{} já existe.", path.display()),
        AppError::SpreadsheetWrite { path, .. } => format!(
            "Não foi possível guardar {}. Verifica se não está aberto no Excel e se podes guardar ali.",
            path.display()
        ),
        AppError::SpreadsheetRead { path, .. } => format!(
            "{} não é um livro que se possa ler. Verifica se é um ficheiro .xlsx do Excel e se não está danificado.",
            path.display()
        ),
        AppError::PictureRead { path, .. } => format!(
            "{} não é uma imagem que se possa ler. Escolhe um ficheiro JPEG, PNG ou WebP que não esteja danificado.",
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
            "{} não tem alunos: a primeira linha precisa de um cabeçalho Primeiro nome (ou os nomes na primeira coluna), com um aluno em cada linha por baixo.",
            path.display()
        ),
        AppError::DuplicatePupilInFile(name) => {
            format!("O ficheiro tem «{name}» duas vezes; cada aluno só pode estar nele uma vez.")
        }
        AppError::AmbiguousPupilInFile(name) => format!(
            "Esta turma tem mais do que um «{name}», e o ficheiro não diz de quem são essas notas. Dá-lhes nomes diferentes na folha e no ficheiro, ou escreve essas notas à mão."
        ),
        _ => unreachable!("files() sends only pupil errors to pupils_in_file()"),
    }
}

/// What went wrong with a file, in words the user can act on.
fn io_problem(path: &std::path::Path, source: &std::io::Error) -> String {
    let path = path.display();
    match IoProblem::of(source) {
        IoProblem::NotFound => format!("Não se encontrou {path}."),
        IoProblem::Denied => {
            format!("O avalio lite não tem permissão para usar {path}. Escolhe outro sítio ou verifica as permissões.")
        }
        IoProblem::InUse => format!("Outro programa está a usar {path}. Fecha-o e tenta de novo."),
        IoProblem::Full => {
            format!("Não há espaço livre suficiente para {path}. Liberta espaço ou escolhe outro sítio.")
        }
        IoProblem::Other => format!(
            "Não foi possível aceder a {path}. Verifica se está disponível e tenta de novo; o registo tem os detalhes."
        ),
    }
}

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "O nome não pode ficar vazio.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Já existe uma turma chamada «{name}»."),
        AppError::DuplicateColumnTitle(name) => format!("Já existe uma coluna chamada «{name}»."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» não é um peso válido. Usa um número de 0 a 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» não é um máximo válido. Usa um número maior que 0 e até 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» não é um número de casas decimais válido. Usa 0, 1, 2 ou 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» não é um ponto válido a partir do qual subir. Usa um número de 0,01 a 0,99, como 0,6.")
        }
        AppError::NotEditable => "Esse valor não pode ser editado.".to_owned(),
        AppError::InvalidRoundSource => {
            "Uma coluna de arredondamento só pode arredondar um teste, um grupo, uma classificação final ou uma média da mesma turma."
                .to_owned()
        }
        AppError::InvalidPin => "O PIN tem de 4 a 128 caracteres: algarismos, letras, espaços ou símbolos.".to_owned(),
        AppError::PinMismatch => "Os dois PIN não coincidem. Escreve o mesmo PIN duas vezes.".to_owned(),
        AppError::WrongPin => "PIN incorreto.".to_owned(),
        AppError::PinWait { seconds } => format!("Demasiados PIN incorretos. Tenta de novo dentro de {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

/// The errors about keyboard shortcuts: a bad entry in the settings file, or a key that can't be used.
pub(crate) fn shortcut_error(error: &ShortcutChangeError) -> String {
    match error {
        ShortcutChangeError::Invalid(problems) => format!(
            "Alguns atalhos de teclado do config.toml não eram válidos e usam os predefinidos: {}.",
            entries(problems)
        ),
        ShortcutChangeError::Shortcut(ShortcutError::UnknownKey) => {
            "Essa tecla não pode ser usada num atalho.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::NeedsCtrlOrAlt) => {
            "Acrescenta Ctrl ou Alt: uma letra simples escrever-se-ia na célula.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::CtrlAlt) => {
            "Ctrl+Alt é a tecla AltGr em muitos teclados, por isso não pode ser usada.".to_owned()
        }
        ShortcutChangeError::Shortcut(ShortcutError::EditingKey(letter)) => {
            format!("Ctrl+{letter} é usado para editar texto.")
        }
        ShortcutChangeError::Shortcut(ShortcutError::Clash { keys, taken_by }) => {
            format!("{} já está a ser usado para {}.", display(Language::Portuguese, keys), action_label(*taken_by))
        }
        ShortcutChangeError::App(error) => self::error(error),
    }
}

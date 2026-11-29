// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:24.819246
//+ Revised: 	2026/11/28 21:28:24.819246
// -----------------------------------------------------------------------------

//! The texts about the database, the logs, backups, the PIN and the lock, in Portuguese.

use crate::i18n::messages::{DataMessage, counted, renamings};

/// A data text in Portuguese.
pub(super) fn message(message: &DataMessage) -> String {
    match message {
        DataMessage::DatabaseMoved { path } => format!("Base de dados movida para {path}"),
        DataMessage::DatabaseMovedOldKept { path, old } => format!(
            "Base de dados movida para {path}, mas não foi possível apagar a cópia antiga em {old}. Apaga-a tu quando nenhum outro programa a usar."
        ),
        DataMessage::LogsMoved { path } => format!("Registos movidos para {path}"),
        DataMessage::DatabaseFileType => "Base de dados do avalio lite".to_owned(),
        DataMessage::BackupFileType => "Cópia de segurança do avalio lite".to_owned(),
        DataMessage::BackupExported { path } => format!("Cópia guardada em {path}"),
        DataMessage::ConfirmRestore { file, classes, pupils } => confirm_restore(file, *classes, *pupils),
        DataMessage::BackupRestored { file } => format!("Cópia {file} restaurada."),
        DataMessage::BackupClassesAdded { classes, pupils, existing, file } => {
            classes_added(*classes, *pupils, *existing, file)
        }
        DataMessage::BackupClassesRenamed { pairs } => {
            format!("Renomeadas porque o nome já existia: {}.", renamings(pairs))
        }
        DataMessage::BackupHasNoClasses => "A cópia não tem turmas; não se acrescentou nada.".to_owned(),
        DataMessage::LockNeedsPin => "Define um PIN nas Definições para bloquear a aplicação.".to_owned(),
        DataMessage::PinTurnedOn => "A base de dados está agora encriptada com o teu PIN.".to_owned(),
        DataMessage::PinChanged => "PIN alterado; a base de dados foi encriptada de novo com ele.".to_owned(),
        DataMessage::PinTurnedOff => "PIN removido; a base de dados já não está encriptada.".to_owned(),
    }
}

/// The question before a restore replaces everything in the app.
fn confirm_restore(file: &str, classes: usize, pupils: usize) -> String {
    format!(
        "Substituir tudo o que há na aplicação pela cópia {file} ({}, {})?\n\nSubstituem-se todas as turmas, alunos e notas que existem agora. Não se pode desfazer. Exporta primeiro uma cópia, se possivelmente vieres a precisar delas.",
        counted(classes, "turma", "turmas"),
        counted(pupils, "aluno", "alunos"),
    )
}

/// What a restore added, and how many classes were already here.
fn classes_added(classes: usize, pupils: usize, existing: usize, file: &str) -> String {
    let already = match existing {
        0 => String::new(),
        1 => " (1 já existia)".to_owned(),
        _ => format!(" ({existing} já existiam)"),
    };
    format!(
        "Acrescentadas {} e {}{already} de {file}.",
        counted(classes, "turma", "turmas"),
        counted(pupils, "aluno", "alunos")
    )
}

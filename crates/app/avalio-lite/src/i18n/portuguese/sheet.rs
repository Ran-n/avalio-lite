/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:28.952221
+ Revised: 	2026/12/23 17:19:32.082848
*/

//! The sheet's texts in Portuguese: the confirmations and the note on Ctrl+S.

use crate::i18n::messages::SheetMessage;

/// A sheet text in Portuguese.
pub(super) fn message(message: &SheetMessage) -> String {
    match message {
        SheetMessage::ConfirmDeleteClass { class } => format!(
            "Eliminar a turma «{class}» com todas as suas colunas e notas?\n\nOs seus alunos continuam nas outras turmas."
        ),
        SheetMessage::ConfirmDeleteEvaluation { evaluation } => format!(
            "Eliminar «{evaluation}» com todas as suas colunas e notas?\n\nOs alunos continuam na turma, com as suas notas nas outras avaliações."
        ),
        SheetMessage::ConfirmRemovePupil { pupil, class } => {
            format!("Retirar {pupil} de {class}?\n\nAs suas notas nesta turma são eliminadas. Continua nas outras turmas.")
        }
        SheetMessage::ConfirmDeleteColumn { column } => {
            format!("Eliminar a coluna «{column}» e tudo o que lá está escrito?")
        }
        SheetMessage::ConfirmDeleteGroup { column } => format!(
            "Eliminar o grupo «{column}»?\n\nAs suas partes ficam, com as notas, como testes que pesam 0 %."
        ),
        SheetMessage::ConfirmDeletePupil { pupil } => {
            format!("Eliminar {pupil}? Não está em nenhuma turma; não se pode desfazer.")
        }
        SheetMessage::UntitledColumn { letter } => format!("coluna {letter} (sem título)"),
        SheetMessage::EverythingSaved => {
            "Está tudo guardado. O avalio lite guarda cada alteração à medida que escreves.".to_owned()
        }
        SheetMessage::LastChangeNotSaved => {
            "A tua última alteração não foi guardada. Escreve-a outra vez; se continuar a falhar, a mensagem diz porquê.".to_owned()
        }
        SheetMessage::ConfirmRemovePicture { name: pupil } => format!("Eliminar a foto de {pupil}?"),
        SheetMessage::PictureFileType => "Imagem".to_owned(),
        SheetMessage::PupilViewWhileUpdating => "Está a transferir-se uma atualização que vai reiniciar o avalio lite. Espera por ela, ou cancela-a, antes de mostrar as notas a um aluno.".to_owned(),
        SheetMessage::PupilNotInClass => "Esse aluno já não está nesta turma.".to_owned(),
    }
}

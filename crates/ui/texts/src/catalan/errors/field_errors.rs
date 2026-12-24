/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:56.387253
+ Revised: 	2026/12/24 23:02:34.607941
*/

//! The errors about values typed into fields, in Catalan: names, numbers, rounding sources and PINs.

use avalio_lite_error::{AppError, NumberField};

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
pub(super) fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "El nom no pot quedar buit.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Ja hi ha una classe que es diu «{name}»."),
        AppError::DuplicateColumnTitle(name) => format!("Ja hi ha una columna que es diu «{name}»."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» no és un pes vàlid. Fes servir un nombre de 0 a 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» no és un màxim vàlid. Fes servir un nombre més gran que 0 i fins a 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» no és un nombre de decimals vàlid. Fes servir 0, 1, 2 o 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» no és un punt vàlid des del qual pujar. Fes servir un nombre de 0,01 a 0,99, com ara 0,6.")
        }
        AppError::NotEditable => "Aquest valor no es pot editar.".to_owned(),
        AppError::InvalidRoundSource => {
            "Una columna d'arrodoniment només pot arrodonir una prova, un grup, una nota final o una mitjana de la mateixa classe."
                .to_owned()
        }
        AppError::InvalidPin => {
            "El PIN té de 4 a 128 caràcters: nombres, lletres, espais o símbols.".to_owned()
        }
        AppError::PinMismatch => "Els dos PIN no coincideixen. Escriu el mateix PIN dues vegades.".to_owned(),
        AppError::WrongPin => "PIN incorrecte.".to_owned(),
        AppError::PinWait { seconds } => format!("Massa PIN incorrectes. Torna-ho a provar d'aquí a {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

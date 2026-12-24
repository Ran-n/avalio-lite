/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:46.986787
+ Revised: 	2026/12/24 23:02:52.753972
*/

//! The errors about values typed into fields, in Spanish: names, numbers, rounding sources and PINs.

use avalio_lite_error::{AppError, NumberField};

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
pub(super) fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "El nombre no puede quedar vacío.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Ya hay una clase llamada «{name}»."),
        AppError::DuplicateColumnTitle(name) => format!("Ya hay una columna llamada «{name}»."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» no es un peso válido. Usa un número de 0 a 1000.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» no es un máximo válido. Usa un número mayor que 0 y hasta 10000.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» no es un número de decimales válido. Usa 0, 1, 2 o 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» no es un punto válido desde el que subir. Usa un número de 0,01 a 0,99, como 0,6.")
        }
        AppError::NotEditable => "Ese valor no se puede editar.".to_owned(),
        AppError::InvalidRoundSource => {
            "Una columna de redondeo solo puede redondear una prueba, un grupo, una nota final o una media de la misma clase."
                .to_owned()
        }
        AppError::InvalidPin => "El PIN tiene de 4 a 128 caracteres: números, letras, espacios o símbolos.".to_owned(),
        AppError::PinMismatch => "Los dos PIN no coinciden. Escribe el mismo PIN dos veces.".to_owned(),
        AppError::WrongPin => "PIN incorrecto.".to_owned(),
        AppError::PinWait { seconds } => format!("Demasiados PIN incorrectos. Inténtalo de nuevo en {seconds} s."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

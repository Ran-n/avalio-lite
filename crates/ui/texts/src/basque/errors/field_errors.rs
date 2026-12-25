/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:26:41.624131
+ Revised: 	2026/12/25 03:50:02.928127
*/

//! The errors about values typed into fields, in Basque: names, numbers, rounding sources and PINs.

use avalio_lite_error::{AppError, NumberField};

/// The errors about a value typed into a field: a name, a number, a rounding source or a PIN.
pub(super) fn fields(error: &AppError) -> String {
    match error {
        AppError::EmptyName => "Izena ezin da hutsik egon.".to_owned(),
        AppError::DuplicateClassName(name) => format!("Dagoeneko badago «{name}» izeneko klase bat."),
        AppError::DuplicateColumnTitle(name) => format!("Dagoeneko badago «{name}» izeneko zutabe bat."),
        AppError::InvalidNumber { field: NumberField::Weight, value } => {
            format!("«{value}» ez da baliozko pisu bat. Erabili 0tik 1000ra bitarteko zenbaki bat.")
        }
        AppError::InvalidNumber { field: NumberField::MaxScore, value } => {
            format!("«{value}» ez da baliozko gehieneko bat. Erabili 0 baino handiagoa eta gehienez 10000 den zenbaki bat.")
        }
        AppError::InvalidNumber { field: NumberField::Decimals, value } => {
            format!("«{value}» ez da baliozko hamartar kopuru bat. Erabili 0, 1, 2 edo 3.")
        }
        AppError::InvalidNumber { field: NumberField::RoundUpFrom, value } => {
            format!("«{value}» ez da gorantz biribiltzeko puntu baliozkoa. Erabili 0,01etik 0,99ra bitarteko zenbaki bat, adibidez 0,6.")
        }
        AppError::NotEditable => "Balio hori ezin da editatu.".to_owned(),
        AppError::InvalidRoundSource => {
            "Biribiltze-zutabe batek proba bat, talde bat, azken nota bat edo klase bereko batezbesteko bat bakarrik biribil dezake."
                .to_owned()
        }
        AppError::InvalidPin => {
            "PINak 4 eta 128 karaktere artean izan behar ditu: zenbakiak, letrak, zuriuneak edo ikurrak.".to_owned()
        }
        AppError::PinMismatch => "Bi PINak ez datoz bat. Idatzi PIN bera bi aldiz.".to_owned(),
        AppError::WrongPin => "PIN okerra.".to_owned(),
        AppError::PinWait { seconds } => format!("PIN oker gehiegi. Saiatu berriro {seconds} s barru."),
        _ => unreachable!("error() sends only field errors to fields()"),
    }
}

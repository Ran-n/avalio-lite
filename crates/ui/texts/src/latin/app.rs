/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:15.201295
+ Revised: 	2026/12/25 03:50:08.820841
*/

//! The texts the whole app shows when something outside a screen fails, in Latin.

use crate::messages::AppMessage;

/// An app-level text in Latin.
pub(super) fn message(message: &AppMessage) -> String {
    match message {
        AppMessage::WindowFailed => {
            "avalio lite incipere non potuit. Claude et iterum aperi; si id saepius accidit, commentarius rationes continet."
                .to_owned()
        }
        AppMessage::AlreadyOpen => {
            "avalio lite iam aperta est, sed fenestra eius inventa non est. Claude et iterum conare.".to_owned()
        }
        AppMessage::BackgroundFailed => {
            "Hoc incipi non potuit. Iterum conare; commentarius rationes continet.".to_owned()
        }
        AppMessage::LinkFailed { address } => format!("{address} aperiri non potuit. Describe id in navigatrum tuum."),
    }
}

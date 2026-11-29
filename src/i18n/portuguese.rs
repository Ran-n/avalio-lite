// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:23.394301
//+ Revised: 	2026/11/28 21:28:23.394301
// -----------------------------------------------------------------------------

//! The Rust-side texts and error messages in Portuguese (European), one file per topic so a translator
//! sees one topic at a time.

mod app;
mod data;
mod errors;
mod labels;
mod licence;
mod sheet;
mod shortcuts;
mod spreadsheet;
mod update;

pub(in crate::i18n) use errors::error;
pub(in crate::i18n) use labels::{EXPORT, SHIFT, action_label, kind_name, new_column_title};

use crate::i18n::messages::Message;

/// A message in Portuguese, from the file of its topic.
pub(super) fn message(message: &Message) -> String {
    match message {
        Message::Sheet(message) => sheet::message(message),
        Message::Data(message) => data::message(message),
        Message::Spreadsheet(message) => spreadsheet::message(message),
        Message::Shortcuts(message) => shortcuts::message(message),
        Message::Licence(message) => licence::message(message),
        Message::Update(message) => update::message(message),
        Message::App(message) => app::message(message),
    }
}

// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:32.658795
//+ Revised: 	2026/11/28 21:28:32.658795
// -----------------------------------------------------------------------------

//! The Rust-side texts and error messages in Russian, one file per topic so a translator sees one
//! topic at a time.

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

/// The Russian noun form for `count`: `one` for 1, 21, 31 …, `few` for 2–4, 22–24 …, `many` for the rest
/// (11–14 included).
fn plural(count: usize, one: &'static str, few: &'static str, many: &'static str) -> &'static str {
    let (last, last_two) = (count % 10, count % 100);
    if last == 1 && last_two != 11 {
        one
    } else if (2..=4).contains(&last) && !(12..=14).contains(&last_two) {
        few
    } else {
        many
    }
}

/// `count` with its Russian noun, in the form `plural` picks: "1 класс", "2 класса", "5 классов".
fn counted(count: usize, one: &'static str, few: &'static str, many: &'static str) -> String {
    format!("{count} {}", plural(count, one, few, many))
}

/// A message in Russian, from the file of its topic.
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

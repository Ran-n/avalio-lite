/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 09:31:17.826999
+ Revised: 	2026/12/23 17:19:04.575175
*/

//! Interface language. Slint strings are translated from `lang/<code>/LC_MESSAGES/avalio-lite.po`;
//! text produced in Rust (errors, questions, default titles) is translated here, one `match`
//! arm per language so a missing translation is a compile error.

mod basque;
mod catalan;
mod chinese;
mod english;
mod errors;
mod esperanto;
mod french;
mod galician;
mod german;
mod italian;
mod labels;
mod latin;
mod messages;
mod portuguese;
mod russian;
pub mod shortcuts;
mod spanish;
mod valyrian;
mod words;

use std::sync::atomic::{AtomicU8, Ordering};

pub use errors::{error_message, shortcut_error_message};
pub use labels::{
    ExportLabels, column_type_name, default_column_title, default_evaluation_name, evaluation_name, export_labels,
    first_name_headers, name_column_title, surname_headers,
};
pub use messages::{
    AppMessage, DataMessage, LicenceMessage, Message, SheetMessage, ShortcutsMessage, SpreadsheetMessage,
    UpdateMessage, licence_day, licence_notice, licence_reminder, text,
};
use words::{Profile, Words};

pub use avalio_lite_config::{LANGUAGES, Language};

static CURRENT: AtomicU8 = AtomicU8::new(0);

/// The language's table; the one `match` a new language adds an arm to.
fn profile(language: Language) -> &'static Profile {
    match language {
        Language::English => &words::ENGLISH,
        Language::Galician => &words::GALICIAN,
        Language::Spanish => &words::SPANISH,
        Language::Catalan => &words::CATALAN,
        Language::Basque => &words::BASQUE,
        Language::Portuguese => &words::PORTUGUESE,
        Language::French => &words::FRENCH,
        Language::Italian => &words::ITALIAN,
        Language::German => &words::GERMAN,
        Language::Russian => &words::RUSSIAN,
        Language::Chinese => &words::CHINESE,
        Language::Esperanto => &words::ESPERANTO,
        Language::Latin => &words::LATIN,
        Language::HighValyrian => &words::VALYRIAN,
    }
}

/// The functions and fixed words of `language`'s module.
fn words_of(language: Language) -> &'static Words {
    &profile(language).words
}

/// What the language picker and the number formatting show of a language, from its table here
/// (`Language` itself is the settings crate's, so these can't be its own methods).
pub trait LanguageDetails {
    /// The language's own name, as shown in the language picker.
    fn native_name(self) -> &'static str;
    /// A flag for the language, as SVG, which the language picker shows beside its name.
    fn flag_svg(self) -> &'static [u8];
    fn decimal_separator(self) -> char;
    fn date_format(self) -> &'static str;
}

impl LanguageDetails for Language {
    fn native_name(self) -> &'static str {
        profile(self).native_name
    }

    fn flag_svg(self) -> &'static [u8] {
        profile(self).flag
    }

    fn decimal_separator(self) -> char {
        profile(self).decimal_separator
    }

    fn date_format(self) -> &'static str {
        profile(self).date_format
    }
}

/// The language the interface is currently shown in. A process-wide setting, like the logger.
pub fn current() -> Language {
    let index = CURRENT.load(Ordering::Relaxed);
    LANGUAGES.get(usize::from(index)).copied().unwrap_or_default()
}

pub fn set_current(language: Language) {
    CURRENT.store(u8::try_from(language.index()).unwrap_or_default(), Ordering::Relaxed);
}

/// A byte count as mebibytes with one decimal, written with `separator`: 3.1 or 3,1.
fn mebibytes(bytes: u64, separator: char) -> String {
    let tenths = bytes * 10 / (1024 * 1024);
    format!("{}{separator}{}", tenths / 10, tenths % 10)
}

/// Swaps the decimal point of a number formatted by `compute` for the language's separator.
pub fn localize_number(language: Language, number: &str) -> String {
    number.replace('.', &language.decimal_separator().to_string())
}

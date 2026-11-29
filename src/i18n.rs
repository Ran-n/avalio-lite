// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/10/28 09:31:17.826999
//+ Revised: 	2026/11/29 01:41:22.617997
// -----------------------------------------------------------------------------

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

use serde::{Deserialize, Serialize};

pub use errors::error_message;
pub use labels::{
    ExportLabels, column_type_name, default_column_title, export_labels, first_name_headers, name_column_title,
    surname_headers,
};
pub use messages::{
    AppMessage, DataMessage, LicenceMessage, Message, SheetMessage, ShortcutsMessage, SpreadsheetMessage,
    UpdateMessage, licence_day, licence_notice, licence_reminder, text,
};
use words::{Profile, Words};

/// An interface language. Its code (the serde name) is also its folder under `lang/` and the value
/// saved in `config.toml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum Language {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "gl")]
    Galician,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "ca")]
    Catalan,
    #[serde(rename = "eu")]
    Basque,
    #[serde(rename = "pt")]
    Portuguese,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "it")]
    Italian,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "ru")]
    Russian,
    #[serde(rename = "zh")]
    Chinese,
    #[serde(rename = "eo")]
    Esperanto,
    #[serde(rename = "la")]
    Latin,
    #[serde(rename = "hval")]
    HighValyrian,
}

/// Every language, in the order the language picker lists them.
pub const LANGUAGES: [Language; 14] = [
    Language::English,
    Language::Galician,
    Language::Spanish,
    Language::Catalan,
    Language::Basque,
    Language::Portuguese,
    Language::French,
    Language::Italian,
    Language::German,
    Language::Russian,
    Language::Chinese,
    Language::Esperanto,
    Language::Latin,
    Language::HighValyrian,
];

static CURRENT: AtomicU8 = AtomicU8::new(0);

impl Language {
    /// The language's table; the one `match` a new language adds an arm to.
    fn profile(self) -> &'static Profile {
        match self {
            Self::English => &words::ENGLISH,
            Self::Galician => &words::GALICIAN,
            Self::Spanish => &words::SPANISH,
            Self::Catalan => &words::CATALAN,
            Self::Basque => &words::BASQUE,
            Self::Portuguese => &words::PORTUGUESE,
            Self::French => &words::FRENCH,
            Self::Italian => &words::ITALIAN,
            Self::German => &words::GERMAN,
            Self::Russian => &words::RUSSIAN,
            Self::Chinese => &words::CHINESE,
            Self::Esperanto => &words::ESPERANTO,
            Self::Latin => &words::LATIN,
            Self::HighValyrian => &words::VALYRIAN,
        }
    }

    /// The locale code, which is also the folder name under `lang/`.
    pub fn code(self) -> &'static str {
        self.profile().code
    }

    pub fn from_code(code: &str) -> Option<Self> {
        LANGUAGES.into_iter().find(|language| language.code() == code)
    }

    /// The language's own name, as shown in the language picker.
    pub fn native_name(self) -> &'static str {
        self.profile().native_name
    }

    /// The language Windows is set to (`gl`, `gl-ES`, `es-MX`, …) when the app has it, English
    /// otherwise. Only the part before the first `-` counts, so every region of a language is it.
    pub fn from_locale(locale: Option<&str>) -> Self {
        let primary = locale.and_then(|locale| locale.split(['-', '_']).next()).unwrap_or_default();
        Self::from_code(&primary.to_ascii_lowercase()).unwrap_or(Self::English)
    }

    pub fn from_system() -> Self {
        Self::from_locale(sys_locale::get_locale().as_deref())
    }

    /// A flag for the language, as SVG, which the language picker shows beside its name.
    pub fn flag_svg(self) -> &'static [u8] {
        self.profile().flag
    }

    pub fn decimal_separator(self) -> char {
        self.profile().decimal_separator
    }

    fn words(self) -> &'static Words {
        &self.profile().words
    }

    fn index(self) -> u8 {
        let position = LANGUAGES.iter().position(|language| *language == self).unwrap_or_default();
        u8::try_from(position).unwrap_or_default()
    }
}

/// The language the interface is currently shown in. A process-wide setting, like the logger.
pub fn current() -> Language {
    let index = CURRENT.load(Ordering::Relaxed);
    LANGUAGES.get(usize::from(index)).copied().unwrap_or_default()
}

pub fn set_current(language: Language) {
    CURRENT.store(language.index(), Ordering::Relaxed);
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

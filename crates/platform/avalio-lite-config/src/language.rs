/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:37.612484
+ Revised: 	2026/12/24 23:02:27.948903
*/

//! The interface languages: which there are, their codes, and the one Windows is set to. They live
//! here because the saved settings name the language picked; what each language's texts say is in
//! `avalio-lite-ui-texts` and the window's `lang/` files.

use serde::{Deserialize, Serialize};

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

impl Language {
    /// The locale code, which is also the folder name under `lang/` and the serde name above (a test
    /// checks they agree).
    pub fn code(self) -> &'static str {
        match self {
            Self::English => "en",
            Self::Galician => "gl",
            Self::Spanish => "es",
            Self::Catalan => "ca",
            Self::Basque => "eu",
            Self::Portuguese => "pt",
            Self::French => "fr",
            Self::Italian => "it",
            Self::German => "de",
            Self::Russian => "ru",
            Self::Chinese => "zh",
            Self::Esperanto => "eo",
            Self::Latin => "la",
            Self::HighValyrian => "hval",
        }
    }

    pub fn from_code(code: &str) -> Option<Self> {
        LANGUAGES.into_iter().find(|language| language.code() == code)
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

    /// The language's place in [`LANGUAGES`].
    pub fn index(self) -> usize {
        LANGUAGES.iter().position(|language| *language == self).unwrap_or_default()
    }
}

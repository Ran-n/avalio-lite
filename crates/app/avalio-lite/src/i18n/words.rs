/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/28 21:28:59.459445
+ Revised: 	2026/12/10 09:11:28.772233
*/

//! Each language's table: its code, its own name, its decimal separator, and the functions and fixed
//! words its module provides, so the shared code finds a language's texts without a `match` of
//! its own.

use super::labels::ExportLabels;
use super::messages::Message;
use super::{
    basque, catalan, chinese, english, esperanto, french, galician, german, italian, latin, portuguese, russian,
    spanish, valyrian,
};
use crate::error::AppError;
use crate::gradebook::model::ColumnType;
use crate::shortcuts::Action;

/// What sets one language apart.
pub(super) struct Profile {
    pub code: &'static str,
    pub native_name: &'static str,
    pub decimal_separator: char,
    /// a flag of the language, as SVG (`assets/flags/<code>.svg`), for the language picker
    pub flag: &'static [u8],
    pub words: Words,
}

/// What a language's module gives the shared code.
pub(super) struct Words {
    pub message: fn(&Message) -> String,
    pub error: fn(&AppError) -> String,
    pub export: ExportLabels,
    pub shift: &'static str,
    pub kind_name: fn(ColumnType) -> &'static str,
    pub new_column_title: fn(ColumnType, usize) -> String,
    pub action_label: fn(Action) -> &'static str,
}

/// The table of a language module: `words!(english)`.
macro_rules! words {
    ($module:ident) => {
        Words {
            message: $module::message,
            error: $module::error,
            export: $module::EXPORT,
            shift: $module::SHIFT,
            kind_name: $module::kind_name,
            new_column_title: $module::new_column_title,
            action_label: $module::action_label,
        }
    };
}

pub(super) static ENGLISH: Profile = Profile {
    code: "en",
    native_name: "English",
    decimal_separator: '.',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/en.svg")),
    words: words!(english),
};

pub(super) static GALICIAN: Profile = Profile {
    code: "gl",
    native_name: "Galego",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/gl.svg")),
    words: words!(galician),
};

pub(super) static SPANISH: Profile = Profile {
    code: "es",
    native_name: "Español",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/es.svg")),
    words: words!(spanish),
};

pub(super) static CATALAN: Profile = Profile {
    code: "ca",
    native_name: "Català",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/ca.svg")),
    words: words!(catalan),
};

pub(super) static BASQUE: Profile = Profile {
    code: "eu",
    native_name: "Euskara",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/eu.svg")),
    words: words!(basque),
};

pub(super) static PORTUGUESE: Profile = Profile {
    code: "pt",
    native_name: "Português",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/pt.svg")),
    words: words!(portuguese),
};

pub(super) static FRENCH: Profile = Profile {
    code: "fr",
    native_name: "Français",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/fr.svg")),
    words: words!(french),
};

pub(super) static ITALIAN: Profile = Profile {
    code: "it",
    native_name: "Italiano",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/it.svg")),
    words: words!(italian),
};

pub(super) static GERMAN: Profile = Profile {
    code: "de",
    native_name: "Deutsch",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/de.svg")),
    words: words!(german),
};

pub(super) static RUSSIAN: Profile = Profile {
    code: "ru",
    native_name: "Русский",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/ru.svg")),
    words: words!(russian),
};

pub(super) static CHINESE: Profile = Profile {
    code: "zh",
    native_name: "中文",
    decimal_separator: '.',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/zh.svg")),
    words: words!(chinese),
};

pub(super) static ESPERANTO: Profile = Profile {
    code: "eo",
    native_name: "Esperanto",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/eo.svg")),
    words: words!(esperanto),
};

pub(super) static LATIN: Profile = Profile {
    code: "la",
    native_name: "Latina",
    decimal_separator: ',',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/la.svg")),
    words: words!(latin),
};

pub(super) static VALYRIAN: Profile = Profile {
    code: "hval",
    native_name: "Valyrio",
    decimal_separator: '.',
    flag: include_bytes!(concat!(env!("AVALIO_LITE_REPO"), "/assets/flags/hval.svg")),
    words: words!(valyrian),
};

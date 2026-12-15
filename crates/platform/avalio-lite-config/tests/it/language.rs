/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:37.667482
+ Revised: 	2026/12/10 11:31:37.667482
*/

//! The interface languages: their codes, as the settings file and the `lang/` folders name them, and
//! the one Windows is set to.

use avalio_lite_config::{LANGUAGES, Language};

#[test]
fn language_codes_round_trip() {
    for language in LANGUAGES {
        assert_eq!(Language::from_code(language.code()), Some(language));
    }
    assert_eq!(Language::from_code("xx"), None);
    assert_eq!(Language::from_code("ES"), None, "codes are lower case, as the folders under lang/");
}

/// The code is the name the settings file saves, and each language's place in the list is its own.
#[test]
fn the_code_is_the_saved_name_and_the_index_its_place() {
    for (index, language) in LANGUAGES.into_iter().enumerate() {
        assert_eq!(toml::Value::try_from(language).unwrap().as_str(), Some(language.code()), "{language:?}");
        assert_eq!(language.index(), index, "{language:?}");
    }
}

/// Kills the mutant that makes `from_system` return the default language, wherever Windows isn't
/// set to English.
#[test]
fn the_system_language_follows_the_windows_locale() {
    assert_eq!(Language::from_system(), Language::from_locale(sys_locale::get_locale().as_deref()));
}

#[test]
fn windows_locale_picks_its_language_in_any_region_and_english_otherwise() {
    assert_eq!(Language::from_locale(Some("gl-ES")), Language::Galician);
    assert_eq!(Language::from_locale(Some("GL")), Language::Galician);
    assert_eq!(Language::from_locale(Some("es-ES")), Language::Spanish);
    assert_eq!(Language::from_locale(Some("es-MX")), Language::Spanish);
    assert_eq!(Language::from_locale(Some("ca_ES")), Language::Catalan);
    assert_eq!(Language::from_locale(Some("pt-BR")), Language::Portuguese);
    assert_eq!(Language::from_locale(Some("zh-Hans-CN")), Language::Chinese);
    assert_eq!(Language::from_locale(Some("ja-JP")), Language::English);
    assert_eq!(Language::from_locale(Some("")), Language::English);
    assert_eq!(Language::from_locale(Some("en-GB")), Language::English);
    for language in LANGUAGES {
        assert_eq!(Language::from_locale(Some(language.code())), language, "{language:?}");
    }
    assert_eq!(Language::from_locale(None), Language::English);
}

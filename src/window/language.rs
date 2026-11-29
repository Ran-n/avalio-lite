// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/10/28 09:31:16.441672
//+ Revised: 	2026/11/29 01:41:22.913581
// -----------------------------------------------------------------------------

//! Switches the whole window to a language. The texts are in `i18n` and `lang/`.

use slint::ComponentHandle;

use crate::i18n::{self, LANGUAGES, Language};
use crate::ui::{AppWindow, LanguageOption, Languages};
use crate::window::view::model;

/// Lists every language in the Settings picker, by its own name.
pub fn list(window: &AppWindow) {
    let options = LANGUAGES.iter().map(|language| LanguageOption {
        code: language.code().into(),
        name: language.native_name().into(),
        flag: flag(*language),
    });
    window.global::<Languages>().set_list(model(options.collect()));
}

/// The language's flag; none (and a log line) if its built-in drawing can't be read.
fn flag(language: Language) -> slint::Image {
    slint::Image::load_from_svg_data(language.flag_svg()).unwrap_or_else(|error| {
        log::error!("the flag of \"{}\" can't be drawn: {error:?}", language.code());
        slint::Image::default()
    })
}

/// Switches the whole interface: Slint's bundled translations, the Rust-side texts and the picker.
/// Must run after the window exists, because Slint loads its translations with the first component.
pub fn apply(window: &AppWindow, language: Language) {
    i18n::set_current(language);
    if let Err(error) = slint::select_bundled_translation(language.code()) {
        log::error!("could not switch the interface to \"{}\": {error:?}", language.code());
    }
    window.set_language_code(language.code().into());
    window.global::<Languages>().set_current_name(language.native_name().into());
    window.global::<Languages>().set_current_flag(flag(language));
    log::info!("interface language: {}", language.code());
}

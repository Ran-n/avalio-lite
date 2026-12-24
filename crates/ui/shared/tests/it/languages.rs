/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:56:27.644590
+ Revised: 	2026/12/24 12:56:27.644590
*/

//! Every bundled translation is found and shown: Slint looks for each language's `.po` under the name of the crate
//! that compiles the window, so a renamed crate or file would leave the window in English without an error.

use avalio_lite_ui_shared::testing;
use avalio_lite_ui_shared::ui::AppWindow;
use avalio_lite_ui_texts::{LANGUAGES, Language};
use slint::ComponentHandle;

/// The setup screen's button to make the first database, as `window` shows it now.
fn shown(window: &AppWindow) -> Vec<String> {
    testing::ElementQuery::from_root(window)
        .find_all()
        .iter()
        .filter_map(|e| e.accessible_label())
        .map(String::from)
        .collect()
}

#[test]
fn every_language_shows_translated_after_the_move() {
    testing::init_no_event_loop();
    let window = AppWindow::new().unwrap();
    window.set_setup_required(true);
    window.show().unwrap();
    slint::select_bundled_translation("").unwrap();
    let english = shown(&window);
    assert!(english.len() > 3, "the setup screen's labels: {english:?}");
    for language in LANGUAGES.into_iter().filter(|language| *language != Language::English) {
        slint::select_bundled_translation(language.code()).unwrap();
        let translated = shown(&window);
        assert_eq!(translated.len(), english.len(), "{language:?}");
        assert_ne!(translated, english, "{language:?} shows the English texts");
    }
}

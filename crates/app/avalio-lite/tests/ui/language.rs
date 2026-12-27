/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:31.847939
+ Revised: 	2026/12/27 19:57:08.112016
*/

//! Settings › language and theme, and the keyboard and screen-reader reach of those controls.

use crate::common::Ui;
use crate::driver::{
    PIN, choose_language, click, click_element, find, gradebook, key, language_button, press_enter, shows, shows_text,
    type_into, with_control,
};
use crate::fixtures::{cell_text, encrypted, open_settings, saved_preferences, seeded, unlock};
use crate::screens::{licence, unlicensed};
use avalio_lite_config::ThemeChoice;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::testing::ElementHandle;
use avalio_lite_ui_shared::ui::Theme;
use avalio_lite_ui_texts::{Language, LanguageDetails};
use avalio_lite_ui_workspace::theme::{apply_preference, dark_from, windows_prefers_dark};
use slint::ComponentHandle;
use slint::platform::Key;
use std::fs;

// ---------------------------------------------------------------------------------------------
// Settings: language and theme

#[test]
fn choosing_galician_switches_the_interface_and_numbers() {
    let ui = seeded();
    type_into(&ui, "Ana, Exam", "7.5");
    open_settings(&ui);
    choose_language(&ui, "Galego");
    assert_eq!(ui.session.window.get_language_code(), "gl");
    assert_eq!(saved_preferences(&ui.fixture).language, Some(Language::Galician));
    assert!(shows(&ui, "Escuro"), "the settings page is in Galician");
    assert_eq!(cell_text(&ui, 0, 1), "7,5", "calculated numbers use a decimal comma");
    assert_eq!(cell_text(&ui, 0, 0), "7.5", "typed text stays as typed");
    choose_language(&ui, "English");
    assert_eq!(cell_text(&ui, 0, 1), "7.5");
    assert_eq!(saved_preferences(&ui.fixture).language, Some(Language::English));
}

#[test]
fn the_theme_buttons_and_sidebar_toggle_switch_and_save() {
    let ui = seeded();
    let theme = ui.session.window.global::<Theme>();
    open_settings(&ui);
    click(&ui, "Dark");
    assert!(theme.get_dark());
    assert_eq!(saved_preferences(&ui.fixture).theme, Some(ThemeChoice::Dark));
    click(&ui, "Light");
    assert!(!theme.get_dark());
    assert_eq!(saved_preferences(&ui.fixture).theme, Some(ThemeChoice::Light));
    click(&ui, "Dark mode");
    assert!(theme.get_dark());
    click(&ui, "Light mode");
    assert!(!theme.get_dark());
    assert_eq!(saved_preferences(&ui.fixture).theme, Some(ThemeChoice::Light));
}

#[test]
fn without_a_choice_the_look_is_windows_own_and_a_choice_wins_over_it() {
    let ui = seeded();
    let theme = ui.session.window.global::<Theme>();
    let mut preferences = saved_preferences(&ui.fixture);
    preferences.theme = None;
    apply_preference(&ui.session.window, &preferences, true);
    assert!(theme.get_dark(), "a dark Windows");
    apply_preference(&ui.session.window, &preferences, false);
    assert!(!theme.get_dark(), "a light Windows");
    preferences.theme = Some(ThemeChoice::Light);
    apply_preference(&ui.session.window, &preferences, true);
    assert!(!theme.get_dark(), "the light choice on a dark Windows");
    preferences.theme = Some(ThemeChoice::Dark);
    apply_preference(&ui.session.window, &preferences, false);
    assert!(theme.get_dark(), "the dark choice on a light Windows");
}

#[test]
fn windows_dark_setting_is_read_as_windows_means_it() {
    assert!(dark_from(Ok(Some(0))), "AppsUseLightTheme 0 is dark");
    assert!(!dark_from(Ok(Some(1))));
    assert!(!dark_from(Ok(None)), "no value: Windows' own default, light");
    assert!(!dark_from(Err(std::io::Error::other("denied"))), "an unreadable registry: light, logged");
    // whatever this computer is set to, reading it works
    let _ = windows_prefers_dark();
}

#[test]
fn tab_reaches_the_sidebar_buttons_and_enter_or_space_presses_them() {
    let ui = seeded();
    let theme = ui.session.window.global::<Theme>();
    click(&ui, "New class");
    key(&ui, Key::Tab);
    press_enter(&ui);
    assert!(theme.get_dark(), "Tab moved from the field to the theme button and Enter pressed it");
    key(&ui, " ");
    assert!(!theme.get_dark(), "Space pressed it again");
    key(&ui, Key::Tab);
    press_enter(&ui);
    assert!(shows_text(&ui, "Appearance"), "the next Tab stop is Settings");
}

#[test]
fn screen_readers_can_press_the_custom_controls() {
    let ui = seeded();
    find(&ui, "Settings").invoke_accessible_default_action();
    assert!(shows_text(&ui, "Appearance"));
    find(&ui, "Dark").invoke_accessible_default_action();
    assert!(ui.session.window.global::<Theme>().get_dark());
}

#[test]
fn screen_readers_can_press_the_lock_screen_keys() {
    let ui = encrypted();
    find(&ui, "Letters").invoke_accessible_default_action();
    find(&ui, "q").invoke_accessible_default_action();
    find(&ui, "Numbers").invoke_accessible_default_action();
    find(&ui, "1").invoke_accessible_default_action();
    assert_eq!(ui.session.window.get_unlock_pin(), "q1");
    find(&ui, "Erase").invoke_accessible_default_action();
    find(&ui, "Erase").invoke_accessible_default_action();
    for digit in PIN.chars() {
        find(&ui, &digit.to_string()).invoke_accessible_default_action();
    }
    find(&ui, "Unlock").invoke_accessible_default_action();
    assert!(!ui.session.window.get_locked());
}

#[test]
fn preferences_that_cannot_be_saved_are_reported() {
    let ui = seeded();
    open_settings(&ui);
    // the settings folder turns into a file, so config.toml can't be written
    let config_dir = ui.fixture.path("config");
    fs::remove_dir_all(&config_dir).unwrap();
    fs::write(&config_dir, b"in the way").unwrap();
    click(&ui, "Dark");
    assert!(!ui.session.window.get_error_message().is_empty(), "theme");
    choose_language(&ui, "Galego");
    assert!(!ui.session.window.get_error_message().is_empty(), "language");
    assert_eq!(ui.session.window.get_language_code(), "en", "the language stays when it can't be saved");
    click(&ui, "1A");
    click(&ui, "More actions");
    click(&ui, "Hide weights & scales");
    assert!(gradebook(&ui).get_show_column_settings(), "the column settings stay shown");
    assert!(!ui.session.window.get_error_message().is_empty());
}

#[test]
fn the_picker_lists_every_language_by_its_own_name_and_each_switches_the_app() {
    let ui = seeded();
    open_settings(&ui);
    assert!(!shows(&ui, "Español"), "the list stays shut until asked for");
    click_element(&language_button(&ui));
    for language in avalio_lite_ui_texts::LANGUAGES {
        assert!(shows(&ui, language.native_name()), "{} is offered", language.native_name());
    }
    click(&ui, "Español");
    assert!(shows(&ui, "Idioma: Español"), "the picker names the language in use, in it");
    assert_eq!(ui.session.window.get_language_code(), "es");
    assert_eq!(saved_preferences(&ui.fixture).language, Some(Language::Spanish));
    assert!(shows(&ui, "Inicio"), "the sidebar is in Spanish");
    choose_language(&ui, "Deutsch");
    assert_eq!(saved_preferences(&ui.fixture).language, Some(Language::German));
    assert!(shows(&ui, "Start"), "and then in German");
    choose_language(&ui, "English");
}

#[test]
fn a_spanish_windows_opens_the_app_in_spanish() {
    let fixture = avalio_lite_state::test_support::Fixture::new();
    fixture.set_up().shutdown();
    let ui = crate::common::Ui::open_in(fixture, Language::from_locale(Some("es-MX")));
    assert_eq!(ui.session.window.get_language_code(), "es");
    assert!(shows(&ui, "Inicio") && !shows_text(&ui, "Start with a class"), "the home page is in Spanish");
}

// ---------------------------------------------------------------------------------------------
// The flag on the screens before the app

/// A screen before the app: its name, what opens it, and a text of its own in Galician.
type Screen = (&'static str, fn() -> Ui, &'static str);

#[test]
fn every_screen_before_the_app_changes_language_from_its_flag() {
    // opened one after the other: two apps can't be open in one test
    let screens: [Screen; 3] = [
        ("setup", || Ui::open(Fixture::new()), "Crear base de datos"),
        ("lock", encrypted, "Esqueciches o PIN?"),
        ("licence", unlicensed, "Facer copia dos meus datos"),
    ];
    for (screen, open, galician) in screens {
        let ui = open();
        assert!(shows(&ui, "Language: English"), "{screen}: the flag says the language to a screen reader");
        choose_language(&ui, "Galego");
        assert_eq!(ui.session.window.get_language_code(), "gl", "{screen}");
        assert!(shows(&ui, galician), "{screen}");
        assert!(!shows(&ui, "Deutsch"), "{screen}: the list closed");
        assert!(ui.session.window.get_error_message().is_empty(), "{screen}");
        assert_eq!(ui.session.state.borrow().preferences().language, Some(Language::Galician), "{screen}");
    }
}

#[test]
fn the_flag_goes_once_the_app_is_reached() {
    let ui = encrypted();
    unlock(&ui);
    let pickers = ElementHandle::find_by_element_id(&ui.session.window, "LanguagePicker::button");
    assert_eq!(pickers.count(), 0, "from here it is in Settings");
}

#[test]
fn a_language_picked_on_the_first_run_screen_is_saved_with_the_database() {
    let ui = Ui::open(Fixture::new());
    choose_language(&ui, "Galego");
    ui.session.window.set_setup_database_folder(ui.fixture.path("data").display().to_string().into());
    ui.session.window.set_setup_log_folder(ui.fixture.path("logs").display().to_string().into());
    click(&ui, "Crear base de datos");
    assert_eq!(saved_preferences(&ui.fixture).language, Some(Language::Galician));
}

#[test]
fn what_the_start_screens_say_themselves_follows_the_language() {
    let ui = unlicensed();
    licence(&ui).set_key("BRN-7K2M".into());
    let english = licence(&ui).get_notice();
    choose_language(&ui, "Galego");
    assert_ne!(licence(&ui).get_notice(), english, "the licence's notice");
    assert_eq!(licence(&ui).get_key(), "BRN-7K2M", "the key being typed stays");
    drop(ui);

    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    fs::write(fixture.path("config").join("config.toml"), "not = [toml").unwrap();
    let ui = Ui::open(fixture);
    ui.session.window.set_setup_database_folder("D:/typed".into());
    let english = ui.session.window.get_setup_notice_detail();
    assert!(!english.is_empty());
    choose_language(&ui, "Galego");
    assert_ne!(ui.session.window.get_setup_notice_detail(), english, "the reason the settings weren't read");
    assert_eq!(ui.session.window.get_setup_database_folder(), "D:/typed", "the folder typed stays");
}

/// The error the app started with is over once there is a database: a language chosen in Settings doesn't
/// word it again.
#[test]
fn the_start_error_is_not_reworded_once_setup_is_over() {
    let fixture = Fixture::new();
    fs::create_dir_all(fixture.path("config")).unwrap();
    fs::write(fixture.store().path(), "not = [valid").unwrap();
    let ui = Ui::open(fixture);
    let english = ui.session.window.get_setup_notice_detail();
    assert!(!english.is_empty());
    ui.session.window.set_setup_database_folder(ui.fixture.path("data").display().to_string().into());
    ui.session.window.set_setup_log_folder(ui.fixture.path("logs").display().to_string().into());
    click(&ui, "Create database");
    assert!(!ui.session.window.get_setup_required(), "{}", ui.session.window.get_error_message());
    open_settings(&ui);
    choose_language(&ui, "Galego");
    assert_eq!(ui.session.window.get_language_code(), "gl");
    assert_eq!(ui.session.window.get_setup_notice_detail(), english);
}

#[test]
fn a_wrong_pins_message_goes_with_the_language_it_was_in() {
    let ui = encrypted();
    ui.session.window.invoke_unlock("0000".into());
    assert!(!ui.session.window.get_unlock_error().is_empty());
    choose_language(&ui, "Galego");
    assert!(ui.session.window.get_unlock_error().is_empty());
}

/// The licence can come back by itself while the list is open: the list goes with its button, and the
/// keyboard is the app's.
#[test]
fn the_open_list_goes_when_the_app_is_reached() {
    let ui = unlicensed();
    click_element(&language_button(&ui));
    assert!(shows(&ui, "Deutsch"));
    licence(&ui).set_licensed(true);
    crate::update_schedule::pass(std::time::Duration::from_secs(1));
    assert!(!shows(&ui, "Deutsch"));
    with_control(&ui, "b");
    assert!(ui.session.state.borrow().preferences().sidebar_collapsed, "the shortcuts work");
}

/// The list hands shortcuts on to the window, which must not run them on a screen that has none.
#[test]
fn shortcuts_do_nothing_with_the_list_open_before_the_app() {
    let ui = encrypted();
    click_element(&language_button(&ui));
    with_control(&ui, "s");
    assert!(!gradebook(&ui).get_saved(), "nothing says that everything is saved");
    with_control(&ui, "b");
    assert!(!ui.session.state.borrow().preferences().sidebar_collapsed);
    assert!(ui.session.window.get_locked());
    click_element(&language_button(&ui));
    key(&ui, Key::Escape);
    assert!(!shows(&ui, "Deutsch"), "Escape closes the list");
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:31.666070
+ Revised: 	2026/12/24 23:02:13.613350
*/

//! Fields from the keyboard: Enter in the PIN and name fields, and refused values put back.

use crate::driver::{
    PIN, choose_language, click, click_element, english, error_text, gradebook, press_enter, replace_text, shows_text,
    type_into,
};
use crate::fixtures::{name_fields, open_pin_settings, open_settings, seeded, with_second_class};
use crate::screens::{error_on_screen, field_text};
use avalio_lite_error::AppError;
use avalio_lite_ui_texts::{DataMessage, Message};
use slint::Model;

#[test]
fn regression_enter_in_the_repeat_pin_field_sets_the_pin() {
    let ui = seeded();
    open_pin_settings(&ui);
    type_into(&ui, "PIN", PIN);
    type_into(&ui, "Repeat PIN", PIN);
    press_enter(&ui);
    assert!(ui.session.window.get_pin_set(), "{}", ui.session.window.get_error_message());
    assert_eq!(ui.session.window.get_status_message(), english(&Message::Data(DataMessage::PinTurnedOn)));
}

/// Saving as you type leaves a refused value (empty, a taken name) in the field; the field kept
/// it when left, out of step with what was saved.
#[test]
fn regression_a_refused_class_name_is_put_back_when_the_field_is_left() {
    let ui = with_second_class();
    click(&ui, "Class name");
    replace_text(&ui, "2B");
    assert_eq!(ui.session.window.get_error_message(), error_text(&AppError::DuplicateClassName("2B".into())));
    assert_eq!(field_text(&ui, "Class name"), "2B", "the refused text stays while typing");
    click(&ui, "First name…");
    // "2" was saved on the way to "2B" (saving as you type), and that is what the field goes back to
    assert_eq!(field_text(&ui, "Class name"), "2");
    assert_eq!(gradebook(&ui).get_class_name(), "2");
    assert!(ui.session.window.get_error_message().is_empty());
}

#[test]
fn regression_enter_puts_back_a_refused_pupil_name() {
    let ui = seeded();
    let ana = || name_fields(&ui, "First name").into_iter().find(|e| e.accessible_value().as_deref() == Some("Ana"));
    click_element(&ana().unwrap());
    replace_text(&ui, "");
    assert_eq!(ui.session.window.get_error_message(), error_text(&AppError::EmptyName));
    press_enter(&ui);
    assert!(ui.session.window.get_error_message().is_empty());
    assert_eq!(gradebook(&ui).get_rows().row_data(0).unwrap().full_name, "Ana");
    assert!(ana().is_some(), "the field shows the saved name again");
}

#[test]
fn regression_a_refused_column_value_is_put_back_when_the_panel_field_is_left() {
    let ui = seeded();
    click(&ui, "Exam");
    type_into(&ui, "Weight", "lots");
    error_on_screen(&ui);
    assert_eq!(field_text(&ui, "Weight"), "lots");
    type_into(&ui, "Out of", "10");
    assert_eq!(field_text(&ui, "Weight"), "100");
    assert!(ui.session.window.get_error_message().is_empty());
    type_into(&ui, "Title", "");
    assert_eq!(ui.session.window.get_error_message(), error_text(&AppError::EmptyName));
    press_enter(&ui);
    assert_eq!(field_text(&ui, "Title"), "Exam");
    assert!(ui.session.window.get_error_message().is_empty());
}

#[test]
fn a_value_that_was_saved_is_kept_when_the_field_is_left() {
    let ui = seeded();
    click(&ui, "Exam");
    type_into(&ui, "Title", "Quiz");
    type_into(&ui, "Weight", "60");
    assert_eq!(field_text(&ui, "Title"), "Quiz");
    assert_eq!(field_text(&ui, "Weight"), "60");
}

#[test]
fn regression_a_refused_new_class_or_pupil_stays_in_its_field() {
    let ui = seeded();
    type_into(&ui, "New class", "1A");
    press_enter(&ui);
    error_on_screen(&ui);
    assert_eq!(field_text(&ui, "New class"), "1A", "a refused name is not lost");
    replace_text(&ui, "3C");
    press_enter(&ui);
    assert_eq!(field_text(&ui, "New class"), "", "an accepted one empties the field");

    click(&ui, "1A");
    type_into(&ui, "First name…", "   ");
    press_enter(&ui);
    press_enter(&ui);
    error_on_screen(&ui);
    assert_eq!(field_text(&ui, "First name…"), "   ");
    replace_text(&ui, "Carla");
    press_enter(&ui);
    press_enter(&ui);
    assert_eq!(field_text(&ui, "First name…"), "");
}

#[test]
fn regression_the_weight_tag_follows_each_languages_percent_style() {
    let ui = seeded();
    assert!(shows_text(&ui, "100%"));
    open_settings(&ui);
    choose_language(&ui, "Galego");
    click(&ui, "1A");
    assert!(shows_text(&ui, "100 %"));
    assert!(!shows_text(&ui, "100%"));
}

/// Typing broke the title's binding to the open class's name, so it went on showing the class it was
/// typed for over another's marks, and the next letter renamed that one.
#[test]
fn regression_the_title_shows_the_open_class_after_a_rename() {
    let ui = with_second_class();
    type_into(&ui, "Class name", "1A bis");
    press_enter(&ui);
    slint::platform::update_timers_and_animations();
    crate::fixtures::with_keys(&ui, false, slint::platform::Key::PageDown);
    slint::platform::update_timers_and_animations();
    assert_eq!(field_text(&ui, "Class name"), "2B");
    // also with the keyboard still in the title when the class changes
    type_into(&ui, "Class name", "2C");
    click(&ui, "1A bis");
    assert_eq!(field_text(&ui, "Class name"), "1A bis");
    crate::driver::type_text(&ui, "x");
    // wherever the caret was left, the letter goes in this class's name
    assert_ne!(gradebook(&ui).get_class_name(), "1A bis");
    assert_eq!(gradebook(&ui).get_class_name().replace('x', ""), "1A bis");
    let names: Vec<_> = gradebook(&ui).get_classes().iter().map(|class| class.name.to_string()).collect();
    assert!(names.contains(&"2C".to_owned()), "the other class keeps its name: {names:?}");
}

/// What is typed is saved trimmed, and the field must not take the space back under the caret.
#[test]
fn a_space_typed_in_the_title_stays_while_typing() {
    let ui = with_second_class();
    type_into(&ui, "Class name", "1A ");
    assert_eq!(field_text(&ui, "Class name"), "1A ");
    crate::driver::type_text(&ui, "x");
    assert_eq!(gradebook(&ui).get_class_name(), "1A x");
}

/// Whoever opened Settings next found the PIN filled in, and could remove the encryption with it.
#[test]
fn regression_a_pin_typed_in_settings_is_gone_once_settings_is_left() {
    let ui = seeded();
    let window = &ui.session.window;
    window.set_section(avalio_lite_ui_shared::ui::Section::Settings);
    slint::platform::update_timers_and_animations();
    window.set_pin_current(PIN.into());
    window.set_pin_new(PIN.into());
    window.set_pin_repeat(PIN.into());
    click(&ui, "Home");
    crate::driver::find(&ui, "Settings");
    let typed = [window.get_pin_current(), window.get_pin_new(), window.get_pin_repeat()];
    assert!(typed.iter().all(slint::SharedString::is_empty), "{typed:?}");
}

#[test]
fn regression_the_rounded_column_s_picker_has_a_name() {
    let ui = seeded();
    gradebook(&ui).invoke_add_column(avalio_lite_ui_shared::ui::ColumnType::Round);
    let index = i32::try_from(gradebook(&ui).get_columns().row_count()).unwrap() - 1;
    gradebook(&ui).invoke_open_column_panel(index);
    crate::driver::find(&ui, "Rounds");
}

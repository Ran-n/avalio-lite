/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 14:32:28.222694
+ Revised: 	2026/12/24 13:14:53.648023
*/

//! Long text in a field: it slides to keep the cursor in view while typed in, and shows its start
//! again at rest.

use crate::common::Ui;
use crate::driver::{click_element, count, gradebook, key, replace_text, type_into, type_text};
use crate::fixtures::{name_fields, seeded, text_and_box};
use crate::screens::with_modifier;
use slint::ComponentHandle;
use slint::platform::{Key, WindowEvent};

fn is_scrolled(ui: &Ui, label: &str, nth: usize) -> bool {
    let (text, field) = text_and_box(ui, label, nth);
    text.0 < field.0 - 0.5
}

fn shows_its_end(ui: &Ui, label: &str, nth: usize) -> bool {
    let (text, field) = text_and_box(ui, label, nth);
    (text.1 - field.1).abs() < 0.5 && text.0 < field.0 - 0.5
}

const LONG_NAME: &str = "Ana María Fernández de la Iglesia Rodríguez-Castelao y Pérez de Sotomayor e Outra";

#[test]
fn a_long_pupil_name_scrolls_to_the_cursor() {
    let ui = seeded();
    click_element(&name_fields(&ui, "First name")[0]);
    replace_text(&ui, LONG_NAME);
    assert!(LONG_NAME.chars().count() >= 80);
    assert!(shows_its_end(&ui, "First name", 0), "typing at the end keeps the cursor in view");
    key(&ui, Key::Home);
    assert!(!is_scrolled(&ui, "First name", 0), "Home shows the start");
    key(&ui, Key::End);
    assert!(shows_its_end(&ui, "First name", 0), "End shows the end");
    for _ in 0..10 {
        key(&ui, Key::LeftArrow);
    }
    assert!(is_scrolled(&ui, "First name", 0), "a few steps left from the end stays scrolled");
    assert_eq!(count(&ui, &format!("SELECT COUNT(*) FROM pupils WHERE first_name = '{LONG_NAME}'")), 1);
}

#[test]
fn leaving_the_field_shows_its_start_again() {
    let ui = seeded();
    click_element(&name_fields(&ui, "First name")[0]);
    replace_text(&ui, LONG_NAME);
    assert!(is_scrolled(&ui, "First name", 0));
    key(&ui, Key::Tab);
    assert!(!is_scrolled(&ui, "First name", 0), "the resting sheet shows the start of the name");
}

#[test]
fn a_short_name_does_not_move() {
    let ui = seeded();
    click_element(&name_fields(&ui, "First name")[0]);
    key(&ui, Key::End);
    type_text(&ui, " M.");
    let (text, field) = text_and_box(&ui, "First name", 0);
    assert_eq!(text, field, "a text that fits fills its box and never slides");
}

#[test]
fn shift_arrows_select_and_scroll_the_same_way() {
    let ui = seeded();
    click_element(&name_fields(&ui, "First name")[0]);
    replace_text(&ui, LONG_NAME);
    key(&ui, Key::Home);
    assert!(!is_scrolled(&ui, "First name", 0));
    for _ in 0..LONG_NAME.chars().count() {
        with_modifier(&ui, Key::Shift, Key::RightArrow);
    }
    assert!(shows_its_end(&ui, "First name", 0), "selecting to the end follows the cursor");
}

#[test]
fn a_long_note_in_a_text_cell_scrolls() {
    let ui = seeded();
    gradebook(&ui).invoke_add_column(avalio_lite_ui_shared::ui::ColumnType::Info);
    type_into(&ui, "Ana, Notes", LONG_NAME);
    assert!(shows_its_end(&ui, "Ana, Notes", 0));
    key(&ui, Key::Home);
    assert!(!is_scrolled(&ui, "Ana, Notes", 0));
    key(&ui, Key::Tab);
    assert!(!is_scrolled(&ui, "Ana, Notes", 0));
}

/// Was: losing the focus slid the text back to its start, and getting it back didn't slide it to
/// the cursor again, so after switching to another window and back the cursor at the end of a long
/// note was out of sight. Found by the desktop tests' dark captures, taken after a light one.
#[test]
fn regression_the_cursor_shows_again_when_the_window_is_active_again() {
    let ui = seeded();
    gradebook(&ui).invoke_add_column(avalio_lite_ui_shared::ui::ColumnType::Info);
    type_into(&ui, "Ana, Notes", LONG_NAME);
    assert!(shows_its_end(&ui, "Ana, Notes", 0));
    // `changed` handlers run once the event loop gets round to them, as it does between real events
    let active = |active: bool| {
        ui.session.window.window().dispatch_event(WindowEvent::WindowActiveChanged(active));
        slint::platform::update_timers_and_animations();
    };
    active(false);
    assert!(!is_scrolled(&ui, "Ana, Notes", 0), "an inactive window shows the note's start");
    active(true);
    assert!(shows_its_end(&ui, "Ana, Notes", 0), "back at the cursor, at the end");
    key(&ui, Key::Home);
    active(false);
    active(true);
    assert!(!is_scrolled(&ui, "Ana, Notes", 0), "a cursor at the start stays at the start");
}

#[test]
fn a_right_aligned_mark_cell_scrolls_mirrored() {
    let ui = seeded();
    let long = "1234567890123456789012345678901234567890";
    type_into(&ui, "Ana, Exam", long);
    // a number this long is past the test's maximum, so the cell now says it isn't a valid mark
    let flagged = "Ana, Exam (not a valid mark)";
    assert!(shows_its_end(&ui, flagged, 0), "the end of a long mark shows at the right edge");
    key(&ui, Key::Home);
    assert!(!is_scrolled(&ui, flagged, 0));
    type_into(&ui, "Bea, Exam", "7");
    let (text, field) = text_and_box(&ui, "Bea, Exam", 0);
    assert_eq!(text, field, "a short mark doesn't move");
}

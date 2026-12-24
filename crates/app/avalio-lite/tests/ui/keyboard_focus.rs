/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:12:32.553558
+ Revised: 	2026/12/24 23:02:57.567098
*/

//! The keyboard is never left without a holder: whatever closes or is drawn again, the shortcuts go on
//! working, and what the mouse reaches the keyboard reaches too.

use avalio_lite_ui_shared::testing::ElementHandle;
use avalio_lite_ui_shared::ui::YearSheet;
use slint::platform::Key;
use slint::{ComponentHandle, Model};

use crate::common::Ui;
use crate::driver::{click, click_element, count, elements, find, gradebook, key, press_enter, shows, type_text};
use crate::fixtures::{header, name_fields, seeded, with_keys, with_second_class};

/// Class "1A" with a test and a second evaluation, and class "2B".
fn two_classes_two_evaluations() -> Ui {
    let ui = with_second_class();
    click(&ui, "+ Evaluation");
    ui
}

/// Ctrl+H hides the columns' settings, whichever way they were.
fn assert_shortcuts_work(ui: &Ui, after: &str) {
    let shown = gradebook(ui).get_show_column_settings();
    with_keys(ui, false, "h");
    assert_ne!(gradebook(ui).get_show_column_settings(), shown, "no shortcut works after {after}");
}

/// Tabs until the control labelled `label` has the focus: Enter then does what a click on it does.
fn tab_until(ui: &Ui, reached: impl Fn(&Ui) -> bool) {
    for _ in 0..60 {
        if reached(ui) {
            return;
        }
        key(ui, Key::Tab);
    }
    panic!("Tab never got there");
}

#[test]
fn regression_shortcuts_work_after_a_side_panel_closes() {
    let ui = seeded();
    click_element(&header(&ui, "Exam"));
    key(&ui, Key::Escape);
    assert_shortcuts_work(&ui, "Escape closed the column panel");
    click_element(&header(&ui, "Exam"));
    click(&ui, "Close");
    assert_shortcuts_work(&ui, "× closed the column panel");
    click(&ui, "Picture of Ana");
    key(&ui, Key::Escape);
    assert_shortcuts_work(&ui, "Escape closed the pupil panel");
    click(&ui, "+ Evaluation");
    click(&ui, "Final");
    click(&ui, "Final");
    assert!(ui.session.window.global::<YearSheet>().get_panel_open());
    key(&ui, Key::Escape);
    assert_shortcuts_work(&ui, "Escape closed the year's settings");
}

/// Enter ends the typing of a name or of the last mark, and then no key reached the window.
#[test]
fn regression_shortcuts_work_after_enter_leaves_a_field() {
    let ui = seeded();
    click(&ui, "Class name");
    press_enter(&ui);
    settle();
    assert_shortcuts_work(&ui, "Enter in the class name");
    click(&ui, "Bea, Exam");
    press_enter(&ui);
    settle();
    assert_shortcuts_work(&ui, "Enter in the last mark");
}

/// The event loop's next turn, which the headless window doesn't take by itself after a key.
fn settle() {
    slint::platform::update_timers_and_animations();
}

/// The panel of the class that is left goes with it, and the focus inside it.
#[test]
fn regression_shortcuts_work_after_leaving_a_class_with_a_panel_open() {
    let ui = with_second_class();
    click(&ui, "Picture of Ana");
    for next in ["2B", "1A", "2B"] {
        with_keys(&ui, false, Key::PageDown);
        assert_eq!(gradebook(&ui).get_class_name(), next);
    }
}

/// Opening an evaluation made every tab again, the one with the focus included.
#[test]
fn regression_shortcuts_work_after_opening_a_tab_with_the_keyboard() {
    let ui = two_classes_two_evaluations();
    let open = gradebook(&ui).get_current_evaluation_id();
    tab_until(&ui, |ui| focus_ring_in(ui, "1st evaluation"));
    press_enter(&ui);
    assert_ne!(gradebook(&ui).get_current_evaluation_id(), open, "Enter opened the first evaluation");
    assert!(focus_ring_in(&ui, "1st evaluation"), "the tab keeps the focus");
    for next in ["2B", "1A"] {
        with_keys(&ui, false, Key::PageDown);
        assert_eq!(gradebook(&ui).get_class_name(), next);
    }
}

#[test]
fn regression_shortcuts_work_after_a_pupil_is_removed_with_the_keyboard() {
    let ui = seeded();
    tab_until(&ui, |ui| focus_ring_in(ui, "Ana: Remove from this class"));
    ui.dialogs.answer_next(true);
    press_enter(&ui);
    assert_eq!(gradebook(&ui).get_rows().row_count(), 1);
    assert_shortcuts_work(&ui, "the row with the focus went");
}

/// The Final tab's name fields never told the window they had the keyboard.
#[test]
fn regression_shortcuts_go_on_working_from_a_name_on_the_final_tab() {
    let ui = two_classes_two_evaluations();
    click(&ui, "Final");
    click_element(&name_fields(&ui, "First name")[0]);
    for next in ["2B", "1A", "2B"] {
        with_keys(&ui, false, Key::PageDown);
        assert_eq!(gradebook(&ui).get_class_name(), next);
    }
}

#[test]
fn regression_an_evaluation_is_deleted_with_the_keyboard_alone() {
    let ui = seeded();
    click(&ui, "+ Evaluation");
    tab_until(&ui, |ui| focus_ring_in(ui, "2nd evaluation"));
    press_enter(&ui);
    // the menu opens on the name, ready to be typed
    type_text(&ui, "B");
    assert!(gradebook(&ui).get_evaluations().iter().any(|evaluation| evaluation.name.contains('B')));
    key(&ui, Key::Tab);
    ui.dialogs.answer_next(true);
    press_enter(&ui);
    assert_eq!(count(&ui, "SELECT COUNT(*) FROM evaluations"), 1);
    assert!(!shows(&ui, "Delete evaluation"), "the menu closed");
    assert_shortcuts_work(&ui, "the evaluation was deleted");
}

/// Whether the control labelled `label` shows the focus ring.
fn focus_ring_in(ui: &Ui, label: &str) -> bool {
    let Some(control) = elements(ui, label).into_iter().next() else { return false };
    let (at, size) = (control.absolute_position(), control.size());
    ElementHandle::find_by_element_type_name(&ui.session.window, "FocusRing").any(|ring| {
        let (ring_at, ring_size) = (ring.absolute_position(), ring.size());
        (ring_at.x - at.x).abs() < 6.0
            && (ring_at.y - at.y).abs() < 6.0
            && (ring_size.width - size.width).abs() < 12.0
            && (ring_size.height - size.height).abs() < 12.0
    })
}

/// The newest evaluation is the one a class opens on, and with many its tab was past the edge.
#[test]
fn regression_the_open_tab_is_on_screen_however_many_there_are() {
    let ui = with_second_class();
    ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
    for _ in 0..7 {
        gradebook(&ui).invoke_add_evaluation();
    }
    for name in ["8th evaluation", "1st evaluation", "8th evaluation"] {
        let evaluation = gradebook(&ui).get_evaluations().iter().find(|shown| shown.name == name).unwrap();
        gradebook(&ui).invoke_select_evaluation(evaluation.id);
        settle();
        let tab = find(&ui, name);
        let (left, right) = (tab.absolute_position().x, tab.absolute_position().x + tab.size().width);
        assert!(left >= 0.0 && right <= 968.5, "{name} is from {left} to {right}");
    }
    // a class just opened as well
    for _ in 0..2 {
        gradebook(&ui).invoke_select_adjacent_class(1);
        settle();
    }
    let right = find(&ui, "8th evaluation").absolute_position().x + find(&ui, "8th evaluation").size().width;
    assert!(right <= 968.5, "the tab a class opens on ends at {right}");
}

/// Clicking another class closes the panel with the keyboard in it, without the page being changed.
#[test]
fn regression_shortcuts_work_after_a_click_on_another_class_closes_a_panel() {
    let ui = with_second_class();
    click(&ui, "Picture of Ana");
    click(&ui, "2B");
    assert_shortcuts_work(&ui, "a click opened the other class");
}

/// Each letter of a name made the open pupil panel again, which took the keyboard from the name.
#[test]
fn regression_a_name_is_typed_with_the_pupil_panel_open() {
    let ui = seeded();
    click(&ui, "Picture of Ana");
    click_element(&name_fields(&ui, "First name")[0]);
    crate::driver::replace_text(&ui, "Antía");
    assert_eq!(gradebook(&ui).get_rows().row_data(0).unwrap().first_name, "Antía");
    assert_eq!(gradebook(&ui).get_panel_pupil().row_data(0).unwrap().full_name, "Antía", "the panel follows");
}

#[test]
fn several_classes_are_typed_in_a_row_with_a_panel_open() {
    let ui = seeded();
    click(&ui, "Picture of Ana");
    crate::driver::type_into(&ui, "New class", "2B");
    press_enter(&ui);
    type_text(&ui, "3C");
    press_enter(&ui);
    let names: Vec<_> = gradebook(&ui).get_classes().iter().map(|class| class.name.to_string()).collect();
    assert_eq!(names, ["1A", "2B", "3C"]);
}

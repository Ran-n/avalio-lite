/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 14:27:49.944470
+ Revised: 	2026/12/25 16:05:20.999305
*/

//! The tabs of a class's evaluations: adding, opening, naming and deleting one, and which is open again.

use avalio_lite_ui_texts::{Message, SheetMessage};
use slint::Model;

use crate::common::Ui;
use crate::driver::{click, count, english, gradebook, press_enter, shows, type_into};
use crate::fixtures::{cell_text, seeded, with_second_class};

fn tabs(ui: &Ui) -> Vec<String> {
    gradebook(ui).get_evaluations().iter().map(|evaluation| evaluation.name.to_string()).collect()
}

/// The name of the evaluation on screen.
fn open_tab(ui: &Ui) -> String {
    let gradebook = gradebook(ui);
    let open = gradebook.get_current_evaluation_id();
    gradebook.get_evaluations().iter().find(|evaluation| evaluation.id == open).unwrap().name.to_string()
}

#[test]
fn a_new_evaluation_opens_with_the_same_columns_ready_to_be_marked() {
    let ui = seeded();
    gradebook(&ui).invoke_cell_edited(0, 2, "8".into());
    assert_eq!(tabs(&ui), ["1st evaluation"]);
    click(&ui, "+ Evaluation");
    assert_eq!(
        (tabs(&ui), open_tab(&ui).as_str()),
        (vec!["1st evaluation".into(), "2nd evaluation".into()], "2nd evaluation")
    );
    assert!(shows(&ui, "Exam"), "the same test");
    assert_eq!((gradebook(&ui).get_rows().row_count(), cell_text(&ui, 0, 0)), (2, String::new()));

    gradebook(&ui).invoke_cell_edited(0, 2, "5".into());
    click(&ui, "1st evaluation");
    assert_eq!(cell_text(&ui, 0, 0), "8", "each has its own marks");
    click(&ui, "2nd evaluation");
    assert_eq!(cell_text(&ui, 0, 0), "5");
}

#[test]
fn the_open_tab_s_menu_names_the_evaluation() {
    let ui = seeded();
    click(&ui, "1st evaluation");
    assert!(!shows(&ui, "Delete evaluation"), "a class keeps its only one");
    type_into(&ui, "Evaluation name", "Autumn");
    assert_eq!(tabs(&ui), ["Autumn"], "as it is typed");
    press_enter(&ui);
    assert!(!shows(&ui, "Evaluation name"), "Enter closes the menu");
    click(&ui, "Autumn");
    type_into(&ui, "Evaluation name", "");
    assert_eq!(tabs(&ui), ["1st evaluation"], "without a name it goes by its place");
}

#[test]
fn deleting_an_evaluation_asks_first() {
    let ui = seeded();
    click(&ui, "+ Evaluation");
    let question = english(&Message::Sheet(SheetMessage::ConfirmDeleteEvaluation { evaluation: "2nd evaluation" }));
    for (answer, left) in [(false, 2), (true, 1)] {
        ui.dialogs.answer_next(answer);
        click(&ui, "2nd evaluation");
        click(&ui, "Delete evaluation");
        assert_eq!(ui.dialogs.questions.borrow().last(), Some(&question));
        assert_eq!(count(&ui, "SELECT COUNT(*) FROM evaluations"), left);
    }
    assert_eq!(open_tab(&ui), "1st evaluation");
}

/// Each class opens on the evaluation it was left on, also after a restart; one never opened shows
/// its newest.
#[test]
fn deleting_an_evaluation_the_tabs_no_longer_show_is_refused() {
    let ui = seeded();
    gradebook(&ui).invoke_delete_evaluation(9_999);
    assert_ne!(ui.session.window.get_error_message(), "");
    assert_eq!(tabs(&ui).len(), 1);
}

#[test]
fn a_class_opens_on_the_evaluation_it_was_left_on() {
    let ui = with_second_class();
    click(&ui, "+ Evaluation");
    click(&ui, "+ Evaluation");
    click(&ui, "2nd evaluation");
    gradebook(&ui).invoke_select_adjacent_class(1);
    assert_eq!(gradebook(&ui).get_class_name(), "2B");
    gradebook(&ui).invoke_select_adjacent_class(1);
    assert_eq!((gradebook(&ui).get_class_name().as_str(), open_tab(&ui).as_str()), ("1A", "2nd evaluation"));
    let ui = ui.restart();
    assert_eq!((gradebook(&ui).get_class_name().as_str(), open_tab(&ui).as_str()), ("1A", "2nd evaluation"));
}

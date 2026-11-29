// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/29 01:41:19.129548
//+ Revised: 	2026/11/29 01:41:19.129548
// -----------------------------------------------------------------------------

//! A class's picture: chosen and removed from the round button before its name on the sheet, and
//! shown there, on its home card and in the sidebar, or its initials while it has none.

use crate::common::Ui;
use crate::driver::{click, english, gradebook, shows};
use crate::fixtures::seeded;
use crate::pupil_screens::sample_photo;
use avalio_lite::i18n::{Message, SheetMessage};
use slint::Model;

fn has_picture(ui: &Ui) -> bool {
    gradebook(ui).get_class_picture().size().width > 0
}

fn card_has_picture(ui: &Ui) -> bool {
    gradebook(ui).get_classes().row_data(0).unwrap().picture.size().width > 0
}

fn choose(ui: &Ui, option: &str) {
    let photo = sample_photo(&ui.fixture);
    ui.dialogs.pick_file_next(Some(&photo));
    click(ui, "Class picture");
    click(ui, option);
}

#[test]
fn a_class_without_a_picture_shows_its_initials() {
    let ui = seeded();
    assert!(!has_picture(&ui) && !card_has_picture(&ui));
    assert_eq!(gradebook(&ui).get_class_initials(), "1A");
    assert_eq!(gradebook(&ui).get_classes().row_data(0).unwrap().initials, "1A");
}

#[test]
fn a_class_picture_is_chosen_changed_and_removed() {
    let ui = seeded();
    choose(&ui, "Choose a picture…");
    assert!(has_picture(&ui) && card_has_picture(&ui), "the sheet, the card and the sidebar show it");
    assert_eq!(crate::driver::count(&ui, "SELECT COUNT(*) FROM class_pictures"), 1);
    choose(&ui, "Change the picture…");
    assert!(has_picture(&ui));
    ui.dialogs.answer_next(false);
    click(&ui, "Class picture");
    click(&ui, "Remove the picture");
    assert_eq!(
        ui.dialogs.questions.borrow().last().cloned().unwrap(),
        english(&Message::Sheet(SheetMessage::ConfirmRemovePicture { name: "1A" })),
        "it asks first"
    );
    assert!(has_picture(&ui), "no keeps it");
    ui.dialogs.answer_next(true);
    click(&ui, "Class picture");
    click(&ui, "Remove the picture");
    assert!(!has_picture(&ui) && !card_has_picture(&ui));
    assert!(!shows(&ui, "Remove the picture"), "the menu closed");
}

#[test]
fn a_cancelled_file_picker_changes_nothing() {
    let ui = seeded();
    ui.dialogs.pick_file_next(None);
    click(&ui, "Class picture");
    click(&ui, "Choose a picture…");
    assert!(!has_picture(&ui));
    assert!(ui.session.window.get_error_message().is_empty());
}

#[test]
fn a_file_that_is_not_a_picture_is_said() {
    let ui = seeded();
    let text = ui.fixture.path("notes.png");
    std::fs::write(&text, "not a picture").unwrap();
    ui.dialogs.pick_file_next(Some(&text));
    click(&ui, "Class picture");
    click(&ui, "Choose a picture…");
    assert!(!has_picture(&ui));
    assert!(!crate::screens::error_on_screen(&ui).is_empty());
}

#[test]
fn a_class_picture_survives_a_restart() {
    let ui = seeded();
    choose(&ui, "Choose a picture…");
    let ui = ui.restart();
    assert!(card_has_picture(&ui) && has_picture(&ui));
}

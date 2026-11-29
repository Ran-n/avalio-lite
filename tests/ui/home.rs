// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/28 21:28:59.900702
//+ Revised: 	2026/11/28 21:41:44.308888
// -----------------------------------------------------------------------------

//! The home page: where the app opens, a card per class with how it is doing, the card that
//! creates a class, the guide shown while there is none, and Home in the sidebar.

use crate::common::{Fixture, Ui};
use crate::driver::{click, gradebook, press_enter, shows, shows_text, type_into, type_text};
use crate::fixtures::seeded;
use avalio_lite::gradebook::model::ColumnType;
use avalio_lite::gradebook::{cells, classes, columns, pupils};
use avalio_lite::i18n::Language;
use avalio_lite::ui::Section;
use slint::Model;

/// Class "1A" with Ana, and class "2B" with Carla, on the page the app opens on.
fn with_second_class() -> Ui {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        let first = classes::create_class(connection, "1A").unwrap();
        pupils::add_new_pupil(connection, first, "Ana", "").unwrap();
        let second = classes::create_class(connection, "2B").unwrap();
        pupils::add_new_pupil(connection, second, "Carla", "").unwrap();
    }
    state.shutdown();
    Ui::open_on_home(fixture)
}

fn section(ui: &Ui) -> Section {
    ui.session.window.get_section()
}

#[test]
fn the_app_opens_on_the_home_page_with_a_card_per_class() {
    let ui = with_second_class();
    assert_eq!(section(&ui), Section::Home, "the app opens on the home page");
    assert!(shows_text(&ui, "Your classes"));
    assert!(shows(&ui, "1A, 1 pupil") && shows(&ui, "2B, 1 pupil"), "a card per class");
    assert!(shows_text(&ui, "New class"), "and the card that creates one");
    assert!(shows_text(&ui, "No final grades yet"), "a class without final grades says so");
}

#[test]
fn a_card_opens_its_class() {
    let ui = with_second_class();
    click(&ui, "2B, 1 pupil");
    assert_eq!(section(&ui), Section::Sheet);
    assert_eq!(gradebook(&ui).get_class_name(), "2B");
    assert_eq!(gradebook(&ui).get_rows().row_count(), 1, "its sheet is on screen, with Carla");
    assert!(shows_text(&ui, "+ Add column"));
}

#[test]
fn the_new_class_card_creates_and_opens_a_class() {
    let ui = with_second_class();
    type_into(&ui, "Class name, e.g. 2º ESO A", "3C");
    press_enter(&ui);
    assert_eq!(section(&ui), Section::Sheet, "Enter creates it and opens its sheet");
    assert_eq!(gradebook(&ui).get_class_name(), "3C");
    click(&ui, "Home");
    type_into(&ui, "Class name, e.g. 2º ESO A", "4D");
    click(&ui, "Create class");
    assert_eq!(gradebook(&ui).get_class_name(), "4D", "and so does the button");
    assert_eq!(gradebook(&ui).get_classes().row_count(), 4);
}

#[test]
fn a_name_already_taken_stays_on_the_home_page_and_says_why() {
    let ui = with_second_class();
    type_into(&ui, "Class name, e.g. 2º ESO A", "1A");
    press_enter(&ui);
    assert_eq!(section(&ui), Section::Home);
    assert!(shows_text(&ui, "There's already a class called \"1A\"."), "the reason is on the page");
}

#[test]
fn with_no_class_the_home_page_says_how_to_start() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let ui = Ui::open_on_home(fixture);
    assert_eq!(section(&ui), Section::Home);
    assert!(shows_text(&ui, "Start with a class"));
    assert!(shows_text(&ui, "Create a class: type its name in the card below."));
    assert!(!shows_text(&ui, "Your classes"));
    type_into(&ui, "Class name, e.g. 2º ESO A", "1A");
    press_enter(&ui);
    assert_eq!(gradebook(&ui).get_class_name(), "1A");
}

#[test]
fn home_in_the_sidebar_comes_back_from_the_sheet_and_from_settings() {
    let ui = with_second_class();
    click(&ui, "1A");
    assert_eq!(section(&ui), Section::Sheet);
    click(&ui, "Home");
    assert_eq!(section(&ui), Section::Home);
    click(&ui, "Settings");
    click(&ui, "Home");
    assert_eq!(section(&ui), Section::Home, "Settings has a way out too");
}

#[test]
fn deleting_the_last_class_falls_back_to_the_home_page() {
    let ui = seeded();
    click(&ui, "1A");
    ui.dialogs.answer_next(true);
    gradebook(&ui).invoke_delete_class();
    assert!(shows_text(&ui, "Start with a class"), "no sheet is left to show");
}

#[test]
fn a_card_shows_the_class_average_as_it_is_now() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        let class = classes::create_class(connection, "1A").unwrap();
        let ana = pupils::add_new_pupil(connection, class, "Ana", "").unwrap();
        pupils::add_new_pupil(connection, class, "Bea", "").unwrap();
        let exam = columns::add_column(connection, class, ColumnType::Test, Language::English).unwrap();
        columns::rename_column(connection, exam, "Exam").unwrap();
        columns::set_weight(connection, exam, "100").unwrap();
        columns::add_column(connection, class, ColumnType::Weighted, Language::English).unwrap();
        cells::set_cell(connection, exam, ana, "8").unwrap();
    }
    state.shutdown();
    let ui = Ui::open_on_home(fixture);
    let card = gradebook(&ui).get_classes().row_data(0).unwrap();
    assert!(card.has_summary);
    assert_eq!((card.passing, card.failing), (1, 0), "only graded pupils count");
    assert!(shows_text(&ui, "Class average 8"));

    click(&ui, "1A, 2 pupils");
    click(&ui, "Bea, Exam");
    type_text(&ui, "2");
    click(&ui, "Home");
    assert!(shows_text(&ui, "Class average 5"), "a mark typed since shows on the card");
    assert!(shows_text(&ui, "1 failing"));
}

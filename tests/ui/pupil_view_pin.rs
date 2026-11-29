// -----------------------------------------------------------------------------
//+ Authors: 	Ran# <ran.hash@proton.me>
//+ Created: 	2026/11/25 09:47:19.228698
//+ Revised: 	2026/11/28 21:41:45.733789
// -----------------------------------------------------------------------------

//! What asks for the PIN in the pupil view, and what doesn't, in either setting of Settings › PIN and
//! encryption.

use crate::driver::{PIN, click, shows, shows_text};
use crate::fixtures::{open_pin_settings, saved_preferences, type_pin_on_keypad};
use crate::pupil_screens::{
    assert_nothing_on_screen_has, grades, open, open_for, pupil_view, sample, sample_with_pin, shown_name, stage,
    unlock_with,
};
use avalio_lite::platform::config::PupilViewPin;
use avalio_lite::ui::{PinAsked, PupilView, PupilViewStage};

#[test]
fn opening_the_list_and_going_back_to_it_never_ask() {
    let ui = sample_with_pin();
    open(&ui);
    click(&ui, "Pérez, Ana");
    unlock_with(&ui, PIN);
    assert_eq!(stage(&ui), PupilViewStage::Grades);
    click(&ui, "Back to the list");
    assert_eq!(stage(&ui), PupilViewStage::Menu);
}

#[test]
fn every_pupil_picked_asks_even_the_same_one_again() {
    let ui = sample_with_pin();
    open(&ui);
    for (listed, name) in
        [("Pérez, Ana", "Ana Pérez"), ("Souto, Daniel", "Daniel Souto"), ("Souto, Daniel", "Daniel Souto")]
    {
        click(&ui, listed);
        assert_eq!(stage(&ui), PupilViewStage::Pin);
        assert!(shows_text(&ui, &format!("Your PIN, to show the grades of {name}")));
        unlock_with(&ui, PIN);
        assert_eq!(shown_name(&ui), name);
        click(&ui, "Back to the list");
    }
}

#[test]
fn next_asks_and_shows_the_pupil_after_by_number() {
    let ui = sample_with_pin();
    open_for(&ui, "Iglesias, Carla");
    click(&ui, "Next pupil");
    assert_eq!(stage(&ui), PupilViewStage::Pin);
    assert!(shows_text(&ui, "Your PIN, to show the grades of Brais Otero"));
    assert_nothing_on_screen_has(&ui, &["Carla", "Exam 1", "Pérez"]);
    unlock_with(&ui, PIN);
    assert_eq!(shown_name(&ui), "Brais Otero");
}

#[test]
fn leaving_the_list_asks() {
    let ui = sample_with_pin();
    open(&ui);
    click(&ui, "Back to the sheet");
    assert_eq!(stage(&ui), PupilViewStage::Pin);
    assert!(shows_text(&ui, "Your PIN, to go back to the sheet"));
    assert!(!shows(&ui, "More actions"));
    unlock_with(&ui, PIN);
    assert_eq!(stage(&ui), PupilViewStage::Off);
    assert!(shows(&ui, "More actions"));
}

#[test]
fn giving_up_on_the_pin_goes_back_to_the_list() {
    let ui = sample_with_pin();
    open(&ui);
    for asks in ["Pérez, Ana", "Back to the sheet"] {
        click(&ui, asks);
        type_pin_on_keypad(&ui, "12");
        click(&ui, "Back to the list");
        assert_eq!(stage(&ui), PupilViewStage::Menu);
        let view = pupil_view(&ui);
        assert!(view.get_pin().is_empty() && view.get_wanted_name().is_empty(), "nothing typed is left");
        assert_eq!(view.get_wanted_pupil(), -1);
    }
}

#[test]
fn with_no_pin_nothing_asks() {
    let ui = sample();
    open_for(&ui, "Iglesias, Carla");
    click(&ui, "Next pupil");
    assert_eq!(shown_name(&ui), "Brais Otero");
    click(&ui, "Back to the list");
    click(&ui, "Back to the sheet");
    assert_eq!(stage(&ui), PupilViewStage::Off);
}

#[test]
fn no_callback_skips_the_pin() {
    let ui = sample_with_pin();
    let view = pupil_view(&ui);
    let everything = |except_open: bool| {
        for invoke in [PupilView::invoke_next, PupilView::invoke_leave] {
            invoke(&view);
        }
        view.invoke_show_pupil(1);
        if !except_open {
            view.invoke_open();
        }
    };
    everything(true);
    view.invoke_back_to_list();
    view.invoke_unlock(PIN.into());
    assert_eq!(stage(&ui), PupilViewStage::Off, "nothing but open starts it");

    open_for(&ui, "Pérez, Ana");
    view.invoke_leave();
    view.invoke_show_pupil(2);
    view.invoke_unlock(PIN.into());
    view.invoke_open();
    assert_eq!(stage(&ui), PupilViewStage::Grades);
    assert_eq!(shown_name(&ui), "Ana Pérez", "only next and back do anything here");

    click(&ui, "Next pupil");
    everything(false);
    assert_eq!(stage(&ui), PupilViewStage::Pin);
    assert!(grades(&ui).is_empty());
    assert_eq!(view.get_wanted_name(), "Daniel Souto", "and what it is for can't be swapped");
    view.invoke_unlock("".into());
    assert_eq!(stage(&ui), PupilViewStage::Pin, "an empty PIN is a wrong one");
}

/// The sample behind `PIN`, set to ask for it only to leave the pupil view, and unlocked.
fn sample_asking_only_to_leave() -> crate::common::Ui {
    let fixture = crate::pupil_screens::sample_fixture(Some(PIN));
    let mut config = fixture.store().load().unwrap().unwrap();
    config.preferences.pupil_view_pin = PupilViewPin::OnlyToLeave;
    fixture.store().save(&config).unwrap();
    let ui = crate::common::Ui::open(fixture);
    type_pin_on_keypad(&ui, PIN);
    click(&ui, "Unlock");
    ui
}

#[test]
fn asking_only_to_leave_shows_pupils_one_after_another_without_the_pin() {
    let ui = sample_asking_only_to_leave();
    assert_eq!(pupil_view(&ui).get_pin_asked(), PinAsked::OnlyToLeave, "the saved choice shows");
    open(&ui);
    assert!(
        shows_text(
            &ui,
            "Each pupil sees only their own grades. Going back to the sheet asks for your PIN; showing a pupil doesn't (Settings › PIN and encryption)."
        ),
        "the list says so"
    );
    click(&ui, "Pérez, Ana");
    assert_eq!(stage(&ui), PupilViewStage::Grades, "no PIN before a pupil");
    assert_eq!(shown_name(&ui), "Ana Pérez");
    click(&ui, "Next pupil");
    assert_eq!(stage(&ui), PupilViewStage::Grades, "nor before the next one");
    click(&ui, "Back to the list");
    click(&ui, "Back to the sheet");
    assert_eq!(stage(&ui), PupilViewStage::Pin, "leaving still asks");
    assert!(shows_text(&ui, "Your PIN, to go back to the sheet"));
    unlock_with(&ui, PIN);
    assert_eq!(stage(&ui), PupilViewStage::Off);
}

#[test]
fn the_pin_card_switches_when_the_pin_is_asked_and_remembers_it() {
    let ui = sample_with_pin();
    assert_eq!(pupil_view(&ui).get_pin_asked(), PinAsked::EachPupil, "before each pupil until chosen");
    open_pin_settings(&ui);
    crate::fixtures::scroll_settings_to(&ui, "Only to go back to the sheet");
    click(&ui, "Only to go back to the sheet");
    assert_eq!(pupil_view(&ui).get_pin_asked(), PinAsked::OnlyToLeave);
    assert_eq!(saved_preferences(&ui.fixture).pupil_view_pin, PupilViewPin::OnlyToLeave, "the choice is saved");
    click(&ui, "Ask for the PIN before each pupil");
    assert_eq!(saved_preferences(&ui.fixture).pupil_view_pin, PupilViewPin::EachPupil);
}

#[test]
fn without_a_pin_the_card_offers_no_choice() {
    let ui = sample();
    crate::fixtures::open_settings(&ui);
    assert!(!shows(&ui, "Only to go back to the sheet"), "with no PIN nothing is asked anyway");
}

#[test]
fn a_failed_save_keeps_the_pin_asked_as_it_was() {
    let ui = sample_with_pin();
    open_pin_settings(&ui);
    crate::fixtures::scroll_settings_to(&ui, "Only to go back to the sheet");
    crate::screens::break_saving_the_settings(&ui);
    click(&ui, "Only to go back to the sheet");
    assert_eq!(pupil_view(&ui).get_pin_asked(), PinAsked::EachPupil, "nothing changes that wasn't saved");
    assert!(!crate::screens::error_on_screen(&ui).is_empty(), "and the failure is said");
}

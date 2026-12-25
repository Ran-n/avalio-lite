/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:31.941290
+ Revised: 	2026/12/25 03:49:52.074815
*/

//! Layout regressions: each text fits its window at the smallest size and in Galician.

use crate::common::Ui;
use crate::driver::{click, elements, find, gradebook};
use crate::fixtures::seeded;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_ui_shared::testing::ElementHandle;
use avalio_lite_ui_texts::{LANGUAGES, Language, Message, UpdateMessage};
use slint::ComponentHandle;

/// In Galician at the window's minimum width, the sheet's title row (class name, summary line and
/// the three buttons) was wider than the window: "+ Engadir columna" was cut off and "⋯" (with
/// "Delete class" behind it) was pushed out of sight. Found by the desktop tests' Galician check.
#[test]
fn regression_sheet_actions_fit_the_smallest_window_in_galician() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    avalio_lite_gradebook::test_support::sample_class(state.connection().unwrap());
    state.set_language(Language::Galician).unwrap();
    state.shutdown();
    let ui = Ui::open(fixture);
    ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
    for english in ["+ Add pupil", "+ Add column", "More actions"] {
        let label = crate::common::galician(english);
        let control = find(&ui, &label);
        let right = control.absolute_position().x + control.size().width;
        assert!(right <= 1000.0, "{label} ends at {right}, past the 1000 px window");
    }
}

/// Menu options had a fixed height: a hint that wrapped to two lines (most of the add-column
/// menu) overflowed it, so the title touched the menu's top edge and the last hint was cut off.
/// Found by the desktop tests' screenshots.
#[test]
fn regression_menu_options_are_tall_enough_for_their_hints() {
    let ui = seeded();
    click(&ui, "+ Add column");
    for (title, hint) in [
        ("Test", "A mark out of a maximum that counts towards the final grade"),
        ("Rounded", "Another column rounded to whole marks or decimals"),
    ] {
        let option = elements(&ui, title)
            .into_iter()
            .find(|element| element.accessible_description().is_some_and(|text| text == hint))
            .unwrap();
        let text = ElementHandle::find_by_accessible_label(&ui.session.window, hint).next().unwrap();
        let (top, bottom) = (option.absolute_position().y, option.absolute_position().y + option.size().height);
        let text_bottom = text.absolute_position().y + text.size().height;
        assert!(text.size().height > 20.0, "the {title} hint wraps to two lines in the 340 px menu");
        assert!(text_bottom <= bottom, "the {title} hint ends at {text_bottom}, below the option's bottom {bottom}");
        assert!(text.absolute_position().y > top, "inside the option");
    }
}

/// In Galician the column panel's three buttons ("‹ Mover á esquerda", "Mover á dereita ›",
/// "Eliminar") were wider than the panel, and "Eliminar" was pushed out of the window entirely,
/// so a column couldn't be deleted. Found by the desktop tests' Galician check.
#[test]
fn regression_column_panel_buttons_fit_in_galician() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    avalio_lite_gradebook::test_support::sample_class(state.connection().unwrap());
    state.set_language(Language::Galician).unwrap();
    state.shutdown();
    let ui = Ui::open(fixture);
    ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
    click(&ui, "Exam 1");
    let close = find(&ui, &crate::common::galician("Close"));
    let panel_right = close.absolute_position().x + close.size().width + 24.0;
    for english in
        ["Move left (Ctrl+←)", "Move right (Ctrl+→)", "Delete", "Previous column (Alt+←)", "Next column (Alt+→)"]
    {
        let label = crate::common::galician(english);
        let control = find(&ui, &label);
        let right = control.absolute_position().x + control.size().width;
        assert!(right <= panel_right.min(1000.0), "{label} ends at {right}, past the panel ({panel_right})");
    }
}

/// Number fields in the column panel sat in a box that asked the layout for no height, so once
/// the panel stopped stretching its settings the fields covered their own labels ("Weight",
/// "Out of"). Found reviewing the desktop baselines.
#[test]
fn regression_number_fields_sit_below_their_labels() {
    let ui = seeded();
    click(&ui, "Exam");
    for label in ["Weight", "Out of"] {
        let field = find(&ui, label);
        let text = ElementHandle::find_by_accessible_label(&ui.session.window, label)
            .find(|element| element.type_name().as_deref() == Some("FieldLabel"))
            .unwrap();
        let text_bottom = text.absolute_position().y + text.size().height;
        assert!(
            text_bottom <= field.absolute_position().y,
            "{label}: the label ends at {text_bottom}, below the field's top {}",
            field.absolute_position().y
        );
    }
}

/// The count of those passing thanks to the rounding has a line of its own, since the summary line
/// is full in the longer languages: it must fit there in all of them.
#[test]
fn the_rounding_s_count_fits_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let fixture = Fixture::new();
        let mut state = fixture.set_up();
        avalio_lite_gradebook::test_support::sample_class(state.connection().unwrap());
        state.set_language(language).unwrap();
        state.shutdown();
        let ui = Ui::open(fixture);
        ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
        let counts: Vec<ElementHandle> =
            ElementHandle::find_by_element_type_name(&ui.session.window, "FilterCount").collect();
        assert_eq!(counts.len(), 3, "{language:?}: passing, failing and thanks to the rounding");
        let lifted = counts.iter().max_by(|a, b| a.absolute_position().y.total_cmp(&b.absolute_position().y)).unwrap();
        let right = lifted.absolute_position().x + lifted.size().width;
        assert!(right <= 968.0, "{language:?}: the count ends at {right}");
    }
}

/// The rows of buttons in Settings ran past their card in the longer languages, the Backup card's in
/// seven of them: they go on in a second row instead.
#[test]
fn regression_settings_buttons_stay_inside_their_cards_in_every_language() {
    for language in LANGUAGES {
        let fixture = Fixture::new();
        let mut state = fixture.set_up();
        state.set_pin(crate::driver::PIN, crate::driver::PIN).unwrap();
        state.set_language(language).unwrap();
        state.shutdown();
        let ui = Ui::open(fixture);
        ui.session.window.invoke_unlock(crate::driver::PIN.into());
        ui.releases.set(Ok(crate::screens::release(&crate::screens::next_version())));
        crate::screens::automatic_check(&ui);
        ui.session.window.set_section(avalio_lite_ui_shared::ui::Section::Settings);
        // tall enough to hold every card, so nothing is scrolled out of the tests' sight
        ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 3600.0));
        let window = &ui.session.window;
        let card = ElementHandle::find_by_element_type_name(window, "BackupCard").next().unwrap();
        let (left, right) = (card.absolute_position().x, card.absolute_position().x + card.size().width - 20.0);
        let buttons: Vec<ElementHandle> = ElementHandle::find_by_element_type_name(window, "ActionButton")
            .filter(|button| button.absolute_position().x >= left)
            .collect();
        assert!(buttons.len() > 20, "{language:?}: the whole page is on screen, {}", buttons.len());
        for button in buttons {
            let end = button.absolute_position().x + button.size().width;
            let label = button.accessible_label().unwrap_or_default();
            assert!(end <= right + 0.5, "{language:?}: {label:?} ends at {end}, past {right}");
            assert!(inside_its_card(window, &button), "{language:?}: {label:?} runs past its card's bottom");
        }
    }
}

/// The summary line held more than its width in German and Russian until the first change was saved.
#[test]
fn regression_the_summary_line_fits_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let fixture = Fixture::new();
        let mut state = fixture.set_up();
        avalio_lite_gradebook::test_support::sample_class(state.connection().unwrap());
        state.set_language(language).unwrap();
        state.shutdown();
        let ui = Ui::open(fixture);
        ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
        let saved = ElementHandle::find_by_element_type_name(&ui.session.window, "SavedIndicator").next().unwrap();
        let right = saved.absolute_position().x + saved.size().width;
        assert!(right <= 968.5, "{language:?}: the line ends at {right}");
        // a whole class in the smallest window of all: the note goes under the figures where it has no room
        let window = &ui.session.window;
        window.set_fit_min_width(910.0);
        window.set_fit_min_height(470.0);
        window.window().set_size(slint::LogicalSize::new(910.0, 470.0));
        let gradebook = gradebook(&ui);
        gradebook.set_pupil_count(35);
        gradebook.set_class_average("6,45".into());
        gradebook.set_passing(18);
        gradebook.set_failing(17);
        for saved_already in [false, true] {
            gradebook.set_saved(saved_already);
            let note = ElementHandle::find_by_element_type_name(window, "SavedIndicator").next().unwrap();
            let figures = ElementHandle::find_by_element_id(window, "Summary::figures").next().unwrap();
            let end = |element: &ElementHandle| element.absolute_position().x + element.size().width;
            assert!(end(&note) <= 878.5 && end(&figures) <= 878.5, "{language:?}: {} {}", end(&note), end(&figures));
            let is_under = note.absolute_position().y >= figures.absolute_position().y + figures.size().height;
            assert!(is_under || end(&figures) <= note.absolute_position().x, "{language:?}: one over the other");
        }
    }
}

/// Whether `button` ends above the bottom of the card it starts in. A row of buttons that wraps inside a
/// nested layout didn't make its card taller, so the second row hung over the card's edge.
fn inside_its_card(window: &avalio_lite_ui_shared::ui::AppWindow, button: &ElementHandle) -> bool {
    let (top, bottom) = (button.absolute_position().y, button.absolute_position().y + button.size().height);
    let cards = ElementHandle::find_by_element_type_name(window, "Card");
    let card = cards.into_iter().find(|card| {
        let (start, end) = (card.absolute_position().y, card.absolute_position().y + card.size().height);
        start <= top && top < end
    });
    card.is_none_or(|card| bottom <= card.absolute_position().y + card.size().height - 8.0)
}

/// The screens before the sheet are one card each, taller than a small screen leaves room for (1366×768
/// at 150 % is about 910×470): the card scrolls, so its last button is reached by mouse too.
#[test]
fn regression_the_lock_and_setup_cards_scroll_on_a_small_screen() {
    let ui = crate::fixtures::encrypted();
    let window = &ui.session.window;
    window.set_fit_min_width(400.0);
    window.set_fit_min_height(300.0);
    window.window().set_size(slint::LogicalSize::new(910.0, 470.0));
    scroll_to_the_end(&ui);
    assert_inside(&ui, "Forgot the PIN?", 470.0);
    click(&ui, "Forgot the PIN?");
    scroll_to_the_end(&ui);
    assert_inside(&ui, "Back to the lock screen", 470.0);
    assert_inside(&ui, "Create database", 470.0);
}

/// The wheel turned over the middle of the window, further than any card is tall.
fn scroll_to_the_end(ui: &Ui) {
    let size = ui.session.window.window().size().to_logical(ui.session.window.window().scale_factor());
    let position = slint::LogicalPosition::new(size.width / 2.0, size.height / 2.0);
    let event = slint::platform::WindowEvent::PointerScrolled { position, delta_x: 0.0, delta_y: -2000.0 };
    ui.session.window.window().dispatch_event(event);
}

fn assert_inside(ui: &Ui, label: &str, height: f32) {
    let control = find(ui, label);
    let bottom = control.absolute_position().y + control.size().height;
    assert!(bottom <= height, "{label} ends at {bottom}, past the {height} px window");
}

/// "The old copy in … is still there" is the longest sentence the bar shows, with a folder in it.
#[test]
fn regression_the_old_copy_bar_fits_the_smallest_window_in_every_language() {
    for language in LANGUAGES {
        let fixture = Fixture::new();
        let mut state = fixture.set_up();
        state.set_language(language).unwrap();
        state.shutdown();
        let ui = Ui::open(fixture);
        ui.session.window.window().set_size(slint::LogicalSize::new(1000.0, 600.0));
        let update = ui.session.window.global::<avalio_lite_ui_shared::ui::Update>();
        let old = UpdateMessage::OldCopy { location: "C:\\Program Files\\avalio lite" };
        update.set_banner_text(avalio_lite_ui_texts::text(language, &Message::Update(old)).into());
        update.set_banner(avalio_lite_ui_shared::ui::UpdateBanner::OldCopy);
        for type_name in ["IconButton", "ActionButton"] {
            let bar = ElementHandle::find_by_element_type_name(&ui.session.window, type_name)
                .filter(|button| button.absolute_position().y < 40.0);
            for button in bar {
                let right = button.absolute_position().x + button.size().width;
                assert!(right <= 1000.0, "{language:?}: {type_name} ends at {right}");
            }
        }
    }
}

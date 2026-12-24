/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:29:48.767911
+ Revised: 	2026/12/21 00:42:26.587882
*/

//! A rounded column in the real window: its panel with Decimals and Round up from side by side and
//! the line saying what the threshold does, and its header saying it rounds up from 0.6, in every
//! look and in Galician at the minimum size.

use crate::desktop_support::{self, App};

use super::fixtures::{cells, config};
use super::screens::{assert_on_screen, every_look, every_look_after, galician_look, galician_window};

/// The sample class with a rounded column as its first mark column, rounding up from 0.6, so it is
/// on screen at every size and its header shows the threshold.
fn with_rounded_column() -> avalio_lite_state::test_support::Fixture {
    use avalio_lite_gradebook::model::ColumnType;
    use avalio_lite_gradebook::{classes, columns};
    use avalio_lite_ui_texts::{Language, Wording};
    let fixture = avalio_lite_state::test_support::Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        avalio_lite_gradebook::test_support::sample_class(connection);
        let class = classes::list_classes(connection).unwrap()[0].id;
        let rounded = columns::add_column(connection, class, ColumnType::Round, Wording(Language::English)).unwrap();
        columns::set_round_up_from(connection, rounded, "0.6").unwrap();
        columns::move_column_to(connection, rounded, super::fixtures::FIRST_MARK).unwrap();
    }
    state.shutdown();
    super::fixtures::relative_paths(&fixture);
    fixture
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_rounded_column_s_panel_looks_right() {
    let _turn = desktop_support::turn();
    let fixture = with_rounded_column();
    let mut app = App::start(&config(&fixture), "en");
    app.click("Rounded");
    every_look(&mut app, "rounded-panel", |app, image, _, _| {
        // the header's "Up from 0.6" is a tag, not a control: the images show it
        for control in ["Decimals", "Round up from"] {
            assert_on_screen(image, app.located(control), control);
        }
    });
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_rounded_column_s_panel_in_galician() {
    let _turn = desktop_support::turn();
    let fixture = with_rounded_column();
    let mut app = App::start(&config(&fixture), "gl");
    // the column was named when it was added, in English
    app.click("Rounded");
    let image = galician_look(&mut app, "rounded-panel");
    for english in ["Decimals", "Round up from"] {
        let label = crate::common::galician(english);
        assert_on_screen(&image, app.located(&label), &label);
    }
    app.quit();
}

/// Daniel's 4.4 is a 4 from 0.6 up; with his own rounding the box, the marked cell and the counts
/// follow, typed with real clicks and keys.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn a_pupil_s_own_rounding_is_typed_under_their_mark() {
    let _turn = desktop_support::turn();
    let fixture = with_rounded_column();
    let mut app = App::start(&config(&fixture), "en");
    app.click("Daniel Souto, Rounded: 4");
    app.type_in_popup("Daniel Souto, Round up from", "0.4");
    app.wait_for("his own rounding", |state| cells(state, 3)[0]["own_rounding"] == "0.4");
    assert_eq!(cells(&app.state(), 3)[0]["text"], "5", "his 4.4 rounds up from 0.4");
    app.press_enter();
    assert!(!app.popup_is_open(), "Enter closes the box");
    // a resize closes the box, so each look opens it again
    let open = |app: &mut App| app.click("Daniel Souto, Rounded: 5 (Up from 0.4)");
    every_look_after(&mut app, "own-rounding", open, |app, image, _, _| {
        let field = "Daniel Souto, Round up from";
        let found = app.locate_in_popup(field);
        assert_eq!(found.len(), 1, "{field}: {found:?}");
        assert_on_screen(image, found[0], field);
    });
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn a_pupil_s_own_rounding_in_galician() {
    let _turn = desktop_support::turn();
    let fixture = with_rounded_column();
    let mut app = App::start(&config(&fixture), "gl");
    galician_window(&mut app);
    app.click("Daniel Souto, Rounded: 4");
    app.type_in_popup(&format!("Daniel Souto, {}", crate::common::galician("Round up from")), "0,4");
    app.snapshot("own-rounding-gl-1000x600");
    app.quit();
}

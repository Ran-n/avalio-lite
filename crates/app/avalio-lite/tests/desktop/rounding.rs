/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:29:48.767911
+ Revised: 	2026/12/07 15:50:59.601795
*/

//! A rounded column in the real window: its panel with Decimals and Round up from side by side and
//! the line saying what the threshold does, and its header saying it rounds up from 0.6, in every
//! look and in Galician at the minimum size.

use crate::desktop_support::{self, App};

use super::fixtures::config;
use super::screens::{assert_on_screen, every_look, galician_look};

/// The sample class with a rounded column as its first mark column, rounding up from 0.6, so it is
/// on screen at every size and its header shows the threshold.
fn with_rounded_column() -> crate::common::Fixture {
    use avalio_lite::gradebook::model::ColumnType;
    use avalio_lite::gradebook::{classes, columns};
    use avalio_lite::i18n::Language;
    let fixture = crate::common::Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        crate::common::sample_class(connection);
        let class = classes::list_classes(connection).unwrap()[0].id;
        let rounded = columns::add_column(connection, class, ColumnType::Round, Language::English).unwrap();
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

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:59.131251
+ Revised: 	2026/11/30 11:58:53.098352
*/

//! Grouped tests in the real window: the group's panel with its parts' controls, and the sheet with
//! the parts folded away, in every look; a real click on "+ Add part" and on "Show the parts".

use crate::desktop_support::{self, App};

use super::fixtures::config;
use super::screens::{assert_on_screen, every_look};

/// The sample class with a group, its part and the group as the first mark columns, so they are on
/// screen at every size (added from the menu, they would be at the far right).
fn with_group() -> crate::common::Fixture {
    use avalio_lite::gradebook::model::ColumnType;
    use avalio_lite::gradebook::{classes, columns};
    use avalio_lite::i18n::Language;
    let fixture = crate::common::Fixture::new();
    let mut state = fixture.set_up();
    {
        let connection = state.connection().unwrap();
        crate::common::sample_class(connection);
        let class = classes::list_classes(connection).unwrap()[0].id;
        let group = columns::add_column(connection, class, ColumnType::Group, Language::English).unwrap();
        let part = columns::parts_of(&columns::list_columns(connection, class).unwrap(), group).next().unwrap().id;
        columns::move_column_to(connection, part, super::fixtures::FIRST_MARK).unwrap();
        columns::move_column_to(connection, group, super::fixtures::FIRST_MARK + 1).unwrap();
    }
    state.shutdown();
    super::fixtures::relative_paths(&fixture);
    fixture
}

fn column_titles(app: &mut App) -> Vec<String> {
    app.state()["columns"].as_array().unwrap().iter().map(|title| title.as_str().unwrap().to_owned()).collect()
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_group_panel_looks_right() {
    let _turn = desktop_support::turn();
    let fixture = with_group();
    let mut app = App::start(&config(&fixture), "en");
    app.click("Group");
    every_look(&mut app, "group-panel", |app, image, _, _| {
        for control in ["+ Add part", "Show the parts", "Bonus group", "Weight", "Out of"] {
            assert_on_screen(image, app.located(control), control);
        }
    });
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_sheet_with_the_parts_hidden_looks_right() {
    let _turn = desktop_support::turn();
    let fixture = with_group();
    let mut app = App::start(&config(&fixture), "en");
    app.click("Group");
    app.click("Show the parts");
    app.press_escape();
    assert!(!column_titles(&mut app).contains(&"Group 1".to_owned()), "a real click hid the part");
    every_look(&mut app, "group-parts-hidden", |app, image, _, _| {
        assert_on_screen(image, app.located("Group"), "Group");
    });
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn a_click_on_add_part_adds_one_before_the_group() {
    let _turn = desktop_support::turn();
    let fixture = with_group();
    let mut app = App::start(&config(&fixture), "en");
    app.click("Group");
    app.click("+ Add part");
    let titles = column_titles(&mut app);
    let at = |title: &str| titles.iter().position(|shown| shown == title).unwrap();
    assert_eq!((at("Group 2") + 1, at("Group 1") + 1), (at("Group"), at("Group 2")), "{titles:?}");
    app.quit();
}

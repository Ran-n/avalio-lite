/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 15:30:05.803933
+ Revised: 	2026/12/23 19:52:13.098878
*/

//! A class's evaluations in the real window: the tabs over the sheet and the open one's menu in every
//! look, and real clicks that add an evaluation, open another and mark each apart.

use crate::desktop_support::{self, App};

use super::fixtures::{cells, config, with_a_year, with_sample_class};
use super::screens::{assert_on_screen, every_look, every_look_after, galician_look};

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_tabs_and_their_menu_look_right() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    app.click("+ Evaluation");
    app.click("+ Evaluation");
    app.click("1st evaluation");
    every_look(&mut app, "evaluations", |app, image, _, _| {
        for tab in ["1st evaluation", "2nd evaluation", "3rd evaluation", "+ Evaluation"] {
            assert_on_screen(image, app.located(tab), tab);
        }
    });
    // a resize closes the menu, so each look opens it again
    every_look_after(
        &mut app,
        "evaluation-menu",
        |app| {
            if !app.popup_is_open() {
                app.click("1st evaluation");
            }
        },
        |_, _, _, _| {},
    );
    app.quit();

    let mut app = App::start(&config(&fixture), "gl");
    let image = galician_look(&mut app, "evaluations");
    assert_on_screen(&image, app.located("+ Avaliación"), "+ Avaliación");
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn real_clicks_add_an_evaluation_and_go_back_to_the_first() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    let marked = cells(&app.state(), 0)[0]["text"].clone();
    assert_ne!(marked, "");
    app.click("+ Evaluation");
    assert_eq!(cells(&app.state(), 0)[0]["text"], "", "the same test, not marked yet");
    app.click("1st evaluation");
    assert_eq!(cells(&app.state(), 0)[0]["text"], marked);
    app.quit();
}

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn the_final_tab_and_its_settings_look_right() {
    let _turn = desktop_support::turn();
    let fixture = with_a_year();
    let mut app = App::start(&config(&fixture), "en");
    app.click("Final");
    every_look(&mut app, "year", |app, image, _, (width, _)| {
        assert_on_screen(image, app.located("Final"), "Final");
        // the year's grade is what the tab is for, so it shows without scrolling where there is room
        if width >= 1280 {
            assert_on_screen(image, app.located("Rounded"), "Rounded");
        }
    });
    app.click("Final");
    app.click("Resits and year exam");
    every_look(&mut app, "year-settings", |app, image, _, _| {
        assert_on_screen(image, app.located("Close"), "Close");
    });
    app.quit();

    let mut app = App::start(&config(&fixture), "gl");
    app.click("Final");
    galician_look(&mut app, "year-settings");
    app.quit();
}

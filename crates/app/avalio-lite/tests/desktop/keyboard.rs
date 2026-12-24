/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 14:38:02.614966
+ Revised: 	2026/12/24 23:02:11.557810
*/

//! The keyboard moves the focus through a screen's controls, and Enter presses the focused one: the
//! focus ring is drawn in the accent colour, at each theme.

use crate::desktop_support::{self, App, ThemeColours};

use super::fixtures::{config, with_sample_class};

#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn keyboard_focus() {
    let _turn = desktop_support::turn();
    let colours = ThemeColours::load();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    for dark in [false, true] {
        app.theme(dark);
        app.click("New class");
        app.press_tab();
        let button = app.located(if dark { "Light mode" } else { "Dark mode" });
        let image = app.capture();
        // the focused button is outlined in the accent colour; inside the outline it is unchanged
        let edge = image.pixel(button.x + 1, button.y + button.height / 2);
        assert!(edge.near(colours.get("accent", dark), 24), "focus ring at the button's edge: {edge:?}");
        app.press_enter();
        assert_eq!(app.state()["dark"], !dark, "Enter pressed the focused theme button");
        app.theme(dark);
    }
    app.quit();
}

/// On a button filled with the accent, a ring in the accent showed nothing: there it is drawn inside the
/// button, in the colour of its text.
#[test]
#[ignore = "desktop: opens the real window; run with --ignored"]
fn regression_the_focus_ring_shows_on_a_primary_button() {
    let _turn = desktop_support::turn();
    let colours = ThemeColours::load();
    let fixture = with_sample_class();
    let mut app = App::start(&config(&fixture), "en");
    for dark in [false, true] {
        app.theme(dark);
        // the title's field, then "+ Add pupil", then "+ Add column"
        app.click("Class name");
        app.press_tab();
        app.press_tab();
        let button = app.located("+ Add column");
        let image = app.capture();
        // the ring is 3 to 5 px inside the edge, at half the button's height
        let inset = app.px(4.0);
        let ring = image.pixel(button.x + inset, button.y + button.height / 2);
        assert!(ring.near(colours.get("on-accent", dark), 40), "the ring inside the button: {ring:?}");
        let edge = image.pixel(button.x + 1, button.y + button.height / 2);
        assert!(edge.near(colours.get("accent", dark), 24), "the button's own colour around it: {edge:?}");
    }
    app.quit();
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.138124
+ Revised: 	2026/12/10 00:00:09.644447
*/

//! The first click on the app while another window is active: Windows activates the app with that
//! click, and the cell clicked must take it (not just the activation). The desktop tests switch the
//! active state through the driver, which never runs Windows' own activation on a click.

use std::time::{Duration, Instant};

use crate::desktop_support::{self, App};
use crate::fixtures::{cells, config, with_sample_class};
use crate::real_input::front::foreground;
use crate::real_input::{OtherWindow, RealInput};

const VK_CONTROL: u16 = 0x11;
const VK_A: u16 = 0x41;

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn the_first_click_on_an_inactive_window_lands_on_the_cell() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    let input = RealInput::take(&app);
    let target = input.middle_of(app.located("Carla Iglesias, Exam 1"));
    // over the window's top-left corner, the title bar and the sidebar, away from the sheet
    let corner = app.window.outer_rect();
    let other = OtherWindow::open(corner.left + 20, corner.top + 20);
    app.wait_for("the app is no longer the active window", |state| state["active"] == false);
    input.click_from_behind(target, &other);
    let deadline = Instant::now() + Duration::from_secs(3);
    while foreground() != input.hwnd() {
        assert!(Instant::now() < deadline, "the click didn't make the app the active window");
        std::thread::sleep(Duration::from_millis(20));
    }
    input.press(&[VK_CONTROL], VK_A);
    input.type_text("6");
    app.settle();
    assert_eq!(cells(&app.state(), 2)[0]["text"], "6", "the first click put the cursor in Carla's exam");
    drop(other);
    drop(input);
    app.quit();
}

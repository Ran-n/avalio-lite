/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/09 23:26:55.238303
+ Revised: 	2026/12/10 00:00:09.732090
*/

//! A mark cell under the real keyboard: Ctrl+A, Ctrl+C, Ctrl+V and Ctrl+Z, where Slint reads Ctrl
//! from the physical keyboard state and the clipboard is Windows' own; and Tab and Shift+Tab walking
//! the cells in order. Posted key messages leave the keyboard state untouched, so a posted Ctrl+V can
//! pass where the real one fails.

use crate::desktop_support::{self, App};
use crate::fixtures::{cells, config, with_sample_class};
use crate::real_input::{RealInput, clipboard};

const VK_TAB: u16 = 0x09;
const VK_SHIFT: u16 = 0x10;
const VK_CONTROL: u16 = 0x11;
const VK_A: u16 = 0x41;
const VK_C: u16 = 0x43;
const VK_V: u16 = 0x56;
const VK_Z: u16 = 0x5A;

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn ctrl_a_c_v_and_z_work_in_a_mark_cell() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    let input = RealInput::take(&app);
    clipboard::set_text("before the copy");
    input.click(input.middle_of(app.located("Ana Pérez, Exam 1")));
    input.press(&[VK_CONTROL], VK_A);
    input.press(&[VK_CONTROL], VK_C);
    app.settle();
    assert_eq!(clipboard::text().as_deref(), Some("8"), "Ctrl+C copied Ana's exam");
    input.click(input.middle_of(app.located("Brais Otero, Exam 1")));
    input.press(&[VK_CONTROL], VK_A);
    input.press(&[VK_CONTROL], VK_V);
    app.settle();
    assert_eq!(cells(&app.state(), 1)[0]["text"], "8", "Ctrl+V pasted it over Brais's");
    // Slint 1.18 keeps a paste over a selection as two undo steps (`i-slint-core` items/text.rs:
    // the selection removed, then the text put in), so the first Ctrl+Z takes the paste away and
    // the second brings the old mark back
    input.press(&[VK_CONTROL], VK_Z);
    app.settle();
    assert_eq!(cells(&app.state(), 1)[0]["text"], "", "the first Ctrl+Z took the paste away");
    input.press(&[VK_CONTROL], VK_Z);
    app.settle();
    assert_eq!(cells(&app.state(), 1)[0]["text"], "6,5", "the second Ctrl+Z put Brais's mark back");
    drop(input);
    app.quit();
}

#[test]
#[ignore = "real input: takes over the mouse and keyboard; run with --test desktop_real -- --ignored"]
fn tab_and_shift_tab_walk_the_cells_in_order() {
    let _turn = desktop_support::turn();
    let fixture = with_sample_class();
    let mut app = App::start_shown(&config(&fixture), "en");
    let input = RealInput::take(&app);
    input.click(input.middle_of(app.located("Ana Pérez, Exam 1")));
    input.press(&[], VK_TAB);
    replace_with(&input, "2");
    app.settle();
    let row = cells(&app.state(), 0);
    assert_eq!((&row[0]["text"], &row[1]["text"]), (&"8".into(), &"2".into()), "Tab went on to Lab report");
    input.press(&[VK_SHIFT], VK_TAB);
    replace_with(&input, "7");
    app.settle();
    let row = cells(&app.state(), 0);
    assert_eq!((&row[0]["text"], &row[1]["text"]), (&"7".into(), &"2".into()), "Shift+Tab came back to Exam 1");
    drop(input);
    app.quit();
}

/// Selects all of the focused cell and types `text` over it.
fn replace_with(input: &RealInput, text: &str) {
    input.press(&[VK_CONTROL], VK_A);
    input.type_text(text);
}

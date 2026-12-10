/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/02 00:13:29.743185
+ Revised: 	2026/12/02 03:56:43.319842
*/

//! A group's block on the sheet: its name on one band across its parts and its own mark, like merged
//! cells in a spreadsheet; the band opens the group's settings, adds a part and folds the parts away
//! with its own buttons; the block moves as one, by dragging or with the Move buttons, a part only
//! among its group's parts, and nothing lands inside it.

use crate::column_drag::{drag_header_to, header_left};
use crate::common::Ui;
use crate::driver::{click, count, find, gradebook, shows_text, type_into};
use crate::fixtures::{cell_text, header};
use crate::groups::{open_header, with_group};
use crate::screens::column_titles;
use slint::{ComponentHandle, Model};

/// The seeded class with a group of three parts: Exam, Final grade, Group 1, Group 2, Group 3,
/// Group.
fn with_three_parts() -> Ui {
    let ui = with_group();
    open_header(&ui, "Group");
    click(&ui, "+ Add part");
    click(&ui, "+ Add part");
    click(&ui, "Close");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group 2", "Group 3", "Group"]);
    ui
}

/// The right edge of the header labelled `label`, in window coordinates.
fn header_right(ui: &Ui, label: &str) -> f32 {
    let found = header(ui, label);
    found.absolute_position().x + found.size().width
}

#[test]
fn the_group_s_name_spans_its_parts_and_its_mark_like_a_merged_cell() {
    let ui = with_three_parts();
    let band = header(&ui, "Group");
    let (left, right) = (band.absolute_position().x, band.absolute_position().x + band.size().width);
    assert!((left - header_left(&ui, "Group 1")).abs() < 1.0, "it starts over the first part");
    assert!((right - header_right(&ui, "Group: mark")).abs() < 1.0, "it ends over the group's mark");
    assert!(band.absolute_position().y < header(&ui, "Group 1").absolute_position().y, "above the parts");
    assert!(shows_text(&ui, "Mark"), "the group's own column is its mark");
    let exam = header(&ui, "Exam");
    assert!(
        (exam.absolute_position().y - band.absolute_position().y).abs() < 1.0,
        "a test's header starts at the top too"
    );
}

#[test]
fn clicking_the_band_opens_the_group_s_settings() {
    let ui = with_three_parts();
    open_header(&ui, "Group");
    assert_eq!(gradebook(&ui).get_panel_index(), 7, "the group's own column, after the names and five others");
    assert_eq!(gradebook(&ui).get_panel_column().row_data(0).unwrap().title, "Group");
}

#[test]
fn dragging_the_band_moves_the_whole_block() {
    let ui = with_three_parts();
    drag_header_to(&ui, "Group", header_left(&ui, "Exam") + 4.0);
    assert_eq!(column_titles(&ui), ["Group 1", "Group 2", "Group 3", "Group", "Exam", "Final grade"]);
}

#[test]
fn a_column_dropped_inside_a_block_lands_at_its_nearer_edge() {
    let ui = with_three_parts();
    // just right of the middle of Group 1: nearer the block's start
    drag_header_to(&ui, "Exam", header_left(&ui, "Group 2") + 4.0);
    assert_eq!(column_titles(&ui), ["Final grade", "Exam", "Group 1", "Group 2", "Group 3", "Group"]);
    drag_header_to(&ui, "Exam", header_left(&ui, "Group: mark") + 4.0);
    assert_eq!(column_titles(&ui), ["Final grade", "Group 1", "Group 2", "Group 3", "Group", "Exam"]);
}

#[test]
fn a_part_dragged_out_of_its_block_stays_among_its_group_s_parts() {
    let ui = with_three_parts();
    drag_header_to(&ui, "Group 3", header_left(&ui, "Exam") + 4.0);
    assert_eq!(
        column_titles(&ui),
        ["Exam", "Final grade", "Group 3", "Group 1", "Group 2", "Group"],
        "not out of the block: its first part, the nearest place to the drop"
    );
    drag_header_to(&ui, "Group 3", header_left(&ui, "Group: mark") + 4.0);
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group 2", "Group 3", "Group"], "its last part");
}

/// Whether the panel's Move left and Move right can be pressed.
fn move_buttons(ui: &Ui) -> (bool, bool) {
    let enabled = |label| find(ui, label).accessible_enabled() == Some(true);
    (enabled("Move left (Ctrl+←)"), enabled("Move right (Ctrl+→)"))
}

#[test]
fn the_move_buttons_follow_the_block_and_dim_at_its_ends() {
    let ui = with_three_parts();
    open_header(&ui, "Group");
    assert_eq!(move_buttons(&ui), (true, false), "the block is last on the sheet");
    click(&ui, "Move left (Ctrl+←)");
    assert_eq!(column_titles(&ui), ["Exam", "Group 1", "Group 2", "Group 3", "Group", "Final grade"]);
    assert_eq!(move_buttons(&ui), (true, true));
    click(&ui, "Close");
    open_header(&ui, "Group 1");
    assert_eq!(move_buttons(&ui), (false, true), "the first part can't leave its group");
    click(&ui, "Move right (Ctrl+→)");
    assert_eq!(column_titles(&ui), ["Exam", "Group 2", "Group 1", "Group 3", "Group", "Final grade"]);
    click(&ui, "Move right (Ctrl+→)");
    assert_eq!(move_buttons(&ui), (true, false), "the last part stays before its group's mark");
}

#[test]
fn renaming_the_group_renames_its_band() {
    let ui = with_three_parts();
    open_header(&ui, "Group");
    type_into(&ui, "Title", "Drawings");
    click(&ui, "Close");
    assert!(header(&ui, "Drawings").size().width > header(&ui, "Group 1").size().width, "the band, renamed");
}

#[test]
fn the_band_s_add_part_adds_one_at_the_end_of_the_parts_without_the_panel() {
    let ui = with_group();
    click(&ui, "Add a part to Group");
    click(&ui, "Add a part to Group");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group 2", "Group 3", "Group"]);
    assert_eq!(gradebook(&ui).get_panel_index(), -1, "no settings panel to make sense of");
}

#[test]
fn the_band_s_buttons_stay_in_reach_when_the_block_is_wider_than_the_window() {
    let ui = with_group();
    for _ in 0..6 {
        click(&ui, "Add a part to Group");
    }
    assert_eq!(column_titles(&ui).len(), 10, "Exam, Final grade, seven parts and the group");
    let window = ui.session.window.window().size().to_logical(1.0).width;
    let add = find(&ui, "Add a part to Group");
    assert!(add.absolute_position().x + add.size().width <= window, "+ Add part on screen");
    click(&ui, "Show only the mark of Group");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group"]);
}

#[test]
fn the_band_folds_the_parts_away_and_back() {
    let ui = with_group();
    type_into(&ui, "Ana, Group 1", "7");
    click(&ui, "Show only the mark of Group");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group"]);
    assert_eq!(count(&ui, "SELECT COUNT(*) FROM sheet_columns WHERE kind = 'group' AND parts_hidden = 1"), 1, "kept");
    assert_eq!(cell_text(&ui, 0, 2), "7", "the mark still counts the hidden part");
    click(&ui, "Show the parts of Group");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group"]);
}

#[test]
fn adding_a_part_to_a_folded_group_shows_the_parts_with_the_new_one() {
    let ui = with_group();
    click(&ui, "Show only the mark of Group");
    click(&ui, "Add a part to Group");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group 2", "Group"]);
    assert_eq!(count(&ui, "SELECT COUNT(*) FROM sheet_columns WHERE kind = 'group' AND parts_hidden = 1"), 0);
}

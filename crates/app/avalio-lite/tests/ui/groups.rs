/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:59.055183
+ Revised: 	2026/12/25 17:08:46.496988
*/

//! Grouped tests on the sheet: adding a group from the menu, adding parts from its panel, typing
//! in a part, hiding the parts so only the group shows, and deleting a group. The block a group
//! makes on the sheet is in `group_blocks`.

use crate::common::Ui;
use crate::driver::{click, click_element, click_menu_option, count, english, gradebook, shows_text, type_into};
use crate::fixtures::{cell_text, header, seeded};
use crate::screens::column_titles;
use avalio_lite_ui_texts::{Message, SheetMessage};
use slint::Model;

/// The seeded class with a group added from the menu: Exam, Final grade, Group 1 (its part), Group.
pub(crate) fn with_group() -> Ui {
    let ui = seeded();
    click(&ui, "+ Add column");
    click_menu_option(&ui, "Group");
    ui
}

#[test]
fn a_group_is_added_from_the_menu_with_its_first_part() {
    let ui = with_group();
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group"]);
    let group = gradebook(&ui).get_columns().row_data(5).unwrap();
    assert_eq!((group.weight.as_str(), group.max_score.as_str(), group.part_count), ("0", "10", 1));
    assert_eq!(gradebook(&ui).get_columns().row_data(4).unwrap().group_title, "Group");
}

#[test]
fn the_groups_panel_adds_parts_next_to_it() {
    let ui = with_group();
    open_header(&ui, "Group");
    click(&ui, "+ Add part");
    click(&ui, "+ Add part");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group 2", "Group 3", "Group"]);
    let panel = gradebook(&ui).get_panel_column().row_data(0).unwrap();
    assert_eq!((panel.title.as_str(), panel.part_count), ("Group", 3), "the panel stays on the group");
}

#[test]
fn marks_typed_in_the_parts_make_the_groups_mark() {
    let ui = with_group();
    open_header(&ui, "Group");
    click(&ui, "+ Add part");
    // the panel covers the columns at its side of the sheet, so it is closed before each click there
    click(&ui, "Close");
    open_header(&ui, "Group 2");
    assert_eq!(gradebook(&ui).get_panel_column().row_data(0).unwrap().title, "Group 2");
    type_into(&ui, "Out of", "100");
    click(&ui, "Close");
    type_into(&ui, "Ana, Group 1", "8");
    type_into(&ui, "Ana, Group 2", "50");
    assert_eq!(cell_text(&ui, 0, 4), "6.5", "8/10 and 50/100");
}

#[test]
fn hiding_the_parts_shows_only_the_group_and_is_remembered() {
    let ui = with_group();
    type_into(&ui, "Ana, Group 1", "7");
    open_header(&ui, "Group");
    click(&ui, "Show the parts");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group"]);
    assert!(shows_text(&ui, "Parts hidden"));
    assert_eq!(cell_text(&ui, 0, 2), "7", "the group still counts its hidden parts");
    assert_eq!(count(&ui, "SELECT COUNT(*) FROM sheet_columns WHERE kind = 'group' AND parts_hidden = 1"), 1);
    assert_eq!(gradebook(&ui).get_panel_index(), 4, "the panel follows the group to its new place");

    click(&ui, "Show the parts");
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1", "Group"]);
    assert!(!shows_text(&ui, "Parts hidden"));
}

#[test]
fn moving_a_column_past_a_group_with_hidden_parts_moves_it_past_them() {
    let ui = with_group();
    open_header(&ui, "Group");
    click(&ui, "Show the parts");
    open_header(&ui, "Final grade");
    click(&ui, "Move right (Ctrl+→)");
    assert_eq!(column_titles(&ui), ["Exam", "Group", "Final grade"]);
    open_header(&ui, "Group");
    click(&ui, "Show the parts");
    assert_eq!(column_titles(&ui), ["Exam", "Group 1", "Group", "Final grade"], "the part stays before its group");
}

#[test]
fn deleting_a_group_says_its_parts_stay() {
    let ui = with_group();
    open_header(&ui, "Group");
    ui.dialogs.answer_next(true);
    click(&ui, "Delete");
    assert_eq!(
        ui.dialogs.questions.borrow()[0],
        english(&Message::Sheet(SheetMessage::ConfirmDeleteGroup { column: "Group" }))
    );
    assert_eq!(column_titles(&ui), ["Exam", "Final grade", "Group 1"]);
    assert_eq!(count(&ui, "SELECT COUNT(*) FROM sheet_columns WHERE kind = 'test' AND weight = 0"), 1);
}

#[test]
fn deleting_a_group_with_no_parts_left_asks_as_for_any_column() {
    let ui = with_group();
    for title in ["Group 1", "Group"] {
        open_header(&ui, title);
        ui.dialogs.answer_next(true);
        click(&ui, "Delete");
        let question = english(&Message::Sheet(SheetMessage::ConfirmDeleteColumn { column: title }));
        assert_eq!(ui.dialogs.questions.borrow().last(), Some(&question));
    }
    assert_eq!(column_titles(&ui), ["Exam", "Final grade"]);
}

/// Opens the settings of the column whose header is titled `title`.
pub(crate) fn open_header(ui: &Ui, title: &str) {
    click_element(&header(ui, title));
}

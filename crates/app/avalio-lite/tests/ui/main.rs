/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:32.370989
+ Revised: 	2026/12/24 23:02:14.361358
*/

//! The real window, wired as in the app, driven on Slint's headless backend: elements are found
//! by their accessible labels and clicked with pointer events, and text is typed as key events.
//! Dialogs are answered by `FakeDialogs`; data is checked in the database the app has open.
//!
//! One module per feature; `driver`, `fixtures`, `screens` and `pupil_screens` hold the helpers they
//! share.

mod about;
mod background;
mod backup;
mod cells;
mod class_picture;
mod classes;
mod column_drag;
mod column_menus;
mod column_panel;
mod column_widths;
mod columns;
#[path = "../common/mod.rs"]
mod common;
mod driver;
mod evaluations;
mod excel;
mod field_text;
mod fields;
mod filter;
mod fixtures;
mod group_blocks;
mod groups;
mod home;
mod keyboard_focus;
mod language;
mod layout;
mod licence_running;
mod licence_screen;
mod locations;
mod lock;
mod messages;
mod own_rounding;
mod pupil_panel;
mod pupil_screens;
mod pupil_view;
mod pupil_view_meanwhile;
mod pupil_view_menu;
mod pupil_view_pin;
mod pupil_view_shortcuts;
mod pupil_view_typing;
mod pupils;
mod restore;
mod round_up_from;
mod saved;
mod screens;
mod scroll;
mod shortcuts;
mod sidebar;
mod startup;
mod update_banner;
mod update_link;
mod update_newer_data;
mod update_old_copy;
mod update_restart;
mod update_schedule;
mod update_under_way;
mod year;

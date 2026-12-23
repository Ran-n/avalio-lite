/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:35.519994
+ Revised: 	2026/12/23 19:52:14.315573
*/

//! The gradebook model: classes, columns and their settings, cells, names and the storage errors.
//! One module per topic.

mod cells;
mod classes;
mod column_order;
mod column_settings;
mod column_widths;
#[path = "../common/mod.rs"]
mod common;
mod errors;
mod evaluations;
mod group_blocks;
mod group_links;
mod groups;
mod names;
mod own_rounding;
mod pictures;
mod refused_pictures;
mod round_up_from;
mod rounding;
mod stored_pictures;
mod support;
mod year;

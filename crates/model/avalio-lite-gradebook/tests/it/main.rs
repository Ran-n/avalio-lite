/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:34.882115
+ Revised: 	2026/12/24 13:14:57.888587
*/

//! The gradebook: classes, evaluations, pupils, columns, marks and pictures, one module per topic; the
//! calculated grades in `compute`, and the database migrations checked through the gradebook in `migrations`.

mod cells;
mod classes;
mod column_order;
mod column_settings;
mod column_widths;
mod compute;
mod duplicate;
mod errors;
mod evaluations;
mod group_blocks;
mod group_links;
mod groups;
mod migrations;
mod names;
mod own_rounding;
mod pictures;
mod refused_pictures;
mod round_up_from;
mod rounding;
mod stored_pictures;
mod support;
mod year;

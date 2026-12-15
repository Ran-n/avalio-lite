/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:35.996600
+ Revised: 	2026/12/10 11:31:53.544313
*/

//! The migrations whose effect is checked through the gradebook (its columns and sheet), which the
//! database crate's own tests (crates/platform/avalio-lite-db/tests/it/) can't use. One module per topic.

mod group_migration;
mod name_split_marks;
mod round_migration;
mod round_up_from_migration;

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:35.229822
+ Revised: 	2026/12/24 13:14:57.945122
*/

//! Migrations whose result is checked through the gradebook, which the database crate's own tests can't use.

mod group_migration;
mod name_split_marks;
mod round_migration;
mod round_up_from_migration;

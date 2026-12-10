/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:35.996600
+ Revised: 	2026/12/07 15:50:58.094941
*/

//! The database file: opening and creating it, encryption, export and verification, the migrations,
//! the schema rules and the stored column settings. One module per topic.

mod class_pictures;
mod columns;
#[path = "../common/mod.rs"]
mod common;
mod export_verify;
mod group_migration;
mod migrations;
mod name_migrations;
mod open;
mod pupil_pictures;
mod round_links;
mod round_migration;
mod round_up_from_migration;
mod schema;
mod support;

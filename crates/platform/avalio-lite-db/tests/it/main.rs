/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:37.778249
+ Revised: 	2026/12/23 19:52:20.188951
*/

//! The database file: opening and creating it, encryption, export and verification, the migrations,
//! the schema rules and the stored column settings. One module per topic. Migrations checked through
//! the gradebook are the app crate's (`tests/db/`).

mod class_pictures;
mod columns;
mod evaluations;
mod export_verify;
mod migrations;
mod name_migrations;
mod open;
mod pupil_pictures;
mod round_links;
mod schema;
mod year;

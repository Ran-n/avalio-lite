/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:34.320964
+ Revised: 	2026/12/24 13:15:01.508213
*/

//! Helpers for the updater's tests in every crate (the `test-support` feature): a tiny HTTP server with
//! canned replies (`http`) and releases published on it (`releases`).

pub mod http;
pub mod releases;

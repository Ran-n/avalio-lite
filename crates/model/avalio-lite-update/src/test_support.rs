/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:34.320964
+ Revised: 	2026/12/24 23:02:26.770214
*/

//! Helpers for the updater's tests in every crate (the `test-support` feature): a tiny HTTP server with
//! canned replies (`http`), releases published on it (`releases`) and a source with a set answer (`fixed`).

pub mod fixed;
pub mod http;
pub mod releases;

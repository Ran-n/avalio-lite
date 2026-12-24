/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:36.286020
+ Revised: 	2026/12/24 13:15:01.929331
*/

//! Updating: the check (`check`, `forge_answers`, `network_errors`), the download, replacing the program
//! (`install`, `elevated`, `old_copy`), asset names (`targets`) and the test overrides. What needs the built
//! programs is in the app crate's `tests/update/`.

mod check;
mod download;
mod elevated;
mod forge_answers;
mod install;
mod network_errors;
mod old_copy;
mod overrides;
mod support;
mod targets;

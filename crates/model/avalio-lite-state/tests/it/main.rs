/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:37.174421
+ Revised: 	2026/12/24 13:15:00.868131
*/

//! App state kept between runs: setup and the remembered preferences, shortcuts, moving the database and
//! the logs, and the copies kept beside the database. One module per topic.

mod database_files;
mod encryption;
mod moves;
mod preferences;
mod running;
mod shortcuts;
mod support;

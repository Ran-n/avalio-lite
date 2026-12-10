/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:30.675075
+ Revised: 	2026/11/30 22:19:15.849157
*/

//! The exe's entry point: `--version`, the updater's helper with administrator rights
//! (`update::elevated`), or the app itself.

// Release builds are GUI-only; debug builds keep the console so stderr logging is visible.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    // `avalio-lite --version` prints `avalio lite X.Y.Z` and opens no window
    if std::env::args().nth(1).as_deref() == Some("--version") {
        return avalio_lite::app::print_version();
    }
    // the updater's helper with administrator rights, for a copy installed for all users
    #[cfg(windows)]
    if std::env::args().nth(1).as_deref() == Some(avalio_lite::update::elevated::REPLACE_ARGUMENT) {
        let arguments: Vec<String> = std::env::args().skip(2).collect();
        return avalio_lite::update::elevated::run_replace_helper(&arguments);
    }
    avalio_lite::app::run()
}

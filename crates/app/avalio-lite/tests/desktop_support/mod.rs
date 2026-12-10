/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 15:53:07.485818
+ Revised: 	2026/12/10 09:11:31.629489
*/

//! The desktop test harness: the real app started through the driver (`examples/app_driver/`), its
//! window driven through Win32 (`window`), and its pixels checked against theme colours and reviewed
//! baselines (`pixels`, `capture`). `App` is what the tests hold: its process and replies (`app`),
//! its window setup (`setup`), clicks and keys (`input`), finders (`locate`) and page-level moves
//! (`pages`). `real_app` runs the shipped exe with its own dialogs, for the one test that needs them.
#![expect(
    dead_code,
    reason = "two test binaries include this module, the desktop tests and the real-input ones, and each uses only part of it"
)]

mod app;
mod binaries;
mod capture;
mod input;
mod locate;
mod pages;
pub mod pixels;
pub mod real_app;
pub mod scale;
mod setup;
mod theme;
pub mod window;

use std::path::PathBuf;

pub use app::App;
pub use binaries::turn;
pub use theme::ThemeColours;

/// The package root (the folder holding the app's Cargo.toml): where `tests/` and the baselines sit.
fn manifest_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

/// The repository's root (AVALIO_LITE_REPO, from .cargo/config.toml): where the shared target/ folder is.
fn repo_dir() -> PathBuf {
    PathBuf::from(env!("AVALIO_LITE_REPO"))
}

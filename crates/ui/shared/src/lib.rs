/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:56:26.649788
+ Revised: 	2026/12/24 12:56:26.649788
*/

//! The window itself: every `ui/**/*.slint` file compiled once, with its bundled translations, and the types
//! Slint generates from them, which every UI crate shares.

/// The generated types: `AppWindow`, its globals and the items they show.
pub mod ui {
    slint::include_modules!();
}

/// Slint's headless backend, pinned to the exact Slint version it belongs to.
#[cfg(feature = "test-support")]
pub use i_slint_backend_testing as testing;

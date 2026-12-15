/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.038127
+ Revised: 	2026/12/10 11:31:38.038127
*/

//! File helpers for the tests of every crate (the `test-support` feature): a file held open the way
//! another program might hold it, and scratch folders for tests whose files can reach the screen. Those
//! live under the shared profile, `%PUBLIC%\avalio-lite-tests\`, never under the user's own profile, so
//! no path a test shows or captures can name the Windows user; each folder checks that of itself when it
//! is made.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};

use tempfile::TempDir;

use crate::personal::{names_any, user_names};

/// Holds `path` open the way another program might: nobody else can open it at all.
///
/// # Panics
/// When `path` can't be opened.
#[cfg(windows)]
pub fn hold_exclusively(path: &Path) -> File {
    use std::os::windows::fs::OpenOptionsExt;
    OpenOptions::new().read(true).share_mode(0).open(path).unwrap()
}

/// Holds `path` open shared for reading and writing but not deleting, so it can still be used
/// but not removed or renamed.
///
/// # Panics
/// When `path` can't be opened.
#[cfg(windows)]
pub fn hold_against_removal(path: &Path) -> File {
    use std::os::windows::fs::OpenOptionsExt;
    const FILE_SHARE_READ: u32 = 1;
    const FILE_SHARE_WRITE: u32 = 2;
    OpenOptions::new().read(true).share_mode(FILE_SHARE_READ | FILE_SHARE_WRITE).open(path).unwrap()
}

/// `%PUBLIC%\avalio-lite-tests`, created if needed.
///
/// # Panics
/// When `PUBLIC` isn't set or the folder can't be made.
pub fn scratch_root() -> PathBuf {
    let public = std::env::var_os("PUBLIC").expect("PUBLIC is set on every Windows account");
    let root = Path::new(&public).join("avalio-lite-tests");
    std::fs::create_dir_all(&root).unwrap_or_else(|error| panic!("{}: {error}", root.display()));
    root
}

/// A new `run-*` folder under [`scratch_root`], deleted when dropped.
pub fn scratch_dir() -> TempDir {
    scratch_dir_in(&scratch_root(), &user_names())
}

/// A new `run-*` folder in `root`.
///
/// # Panics
/// When the folder can't be made, or its path names any of `names`.
pub fn scratch_dir_in(root: &Path, names: &[String]) -> TempDir {
    let dir = tempfile::Builder::new()
        .prefix("run-")
        .tempdir_in(root)
        .unwrap_or_else(|error| panic!("{}: {error}", root.display()));
    assert!(
        !names_any(&dir.path().to_string_lossy(), names),
        "the test scratch folder {} names the Windows user; it must be outside the user profile",
        dir.path().display()
    );
    dir
}

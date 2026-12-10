/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 15:53:06.706242
+ Revised: 	2026/12/07 15:50:59.897903
*/

//! Files that outlive an app version, pinned as checked-in samples in `tests/golden/`: the settings
//! file and the database, in every format a user may still have, and the Excel export. Each is built from fixed data,
//! so the samples only change when the format does.
//!
//! One module per kind of file; the samples sit beside them in this folder.
//!
//! `AVALIO_UPDATE_GOLDEN=1 cargo test --test golden` rewrites the samples of the *current* formats
//! after a deliberate format change (review the diff, then commit). Samples of older formats are
//! frozen: they stand for files already on users' disks, so they are only ever added, never rebuilt.

mod database;
mod early_formats;
mod export;
mod recent_formats;
mod settings;
mod signatures;

use std::fs;
use std::path::PathBuf;

pub(crate) const UPDATE_ENV: &str = "AVALIO_UPDATE_GOLDEN";
pub(crate) const PIN: &str = "2468";

pub(crate) fn golden(name: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden").join(name)
}

pub(crate) fn updating() -> bool {
    std::env::var_os(UPDATE_ENV).is_some_and(|value| value == "1")
}

/// A scratch copy of a golden file, so opening (and migrating) it never touches the sample.
pub(crate) fn scratch_copy(name: &str) -> (tempfile::TempDir, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(name);
    fs::copy(golden(name), &path).unwrap_or_else(|error| panic!("missing golden file {name}: {error}"));
    (dir, path)
}

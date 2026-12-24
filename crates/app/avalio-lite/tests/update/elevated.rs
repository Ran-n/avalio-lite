/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:36.138895
+ Revised: 	2026/12/24 23:02:15.907664
*/

//! The updater's helper with administrator rights, as `main` runs it: the real program, copied to a scratch
//! folder, replacing itself there. Run without those rights, so nothing asks Windows' question. What it
//! refuses is tested in the update crate.

use avalio_lite_signature::test_support::{release_key, signed, version};
use avalio_lite_signature::{KEY_VARIABLE, hex};
use avalio_lite_update::download::PREFIX;
use avalio_lite_update::elevated::REPLACE_ARGUMENT;
use avalio_lite_update::target::RELEASE_TARGET_VARIABLE;
use avalio_lite_update::test_support::releases::{TARGET, asset_for};
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The program in a scratch folder, and a download of 99.0.0 beside its signature by `release_key`.
fn scratch() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let (exe, download) = (dir.path().join("app.exe"), dir.path().join(format!("{PREFIX}new")));
    fs::copy(env!("CARGO_BIN_EXE_avalio-lite"), &exe).unwrap();
    fs::write(&download, b"new version").unwrap();
    let signature = signed(&release_key(), "99.0.0", &asset_for(&version("99.0.0")), b"new version");
    fs::write(dir.path().join(format!("{PREFIX}new.minisig")), signature).unwrap();
    (dir, exe, download)
}

/// Runs `exe` as the helper, trusting the tests' key as a release build trusts the real ones.
fn helper(exe: &Path, arguments: &[&Path]) -> Option<i32> {
    Command::new(exe)
        .arg(REPLACE_ARGUMENT)
        .args(arguments)
        .env(KEY_VARIABLE, hex(&release_key().verifying_key().to_bytes()))
        .env(RELEASE_TARGET_VARIABLE, TARGET)
        .status()
        .unwrap()
        .code()
}

#[test]
fn the_helper_replaces_itself_with_a_signed_newer_version() {
    let (_dir, exe, download) = scratch();
    // this computer's all-users entry, if any, is for another folder, so there is none to bring up to date
    assert_eq!(helper(&exe, &[&download]), Some(0));
    assert_eq!(fs::read(&exe).unwrap(), b"new version");
}

#[test]
fn the_helper_refuses_a_changed_download_or_wrong_arguments() {
    let (_dir, exe, download) = scratch();
    fs::write(&download, b"something else").unwrap();
    assert_eq!(helper(&exe, &[&download]), Some(1));
    assert_eq!(helper(&exe, &[]), Some(1), "no download");
    assert_eq!(helper(&exe, &[&exe, &download]), Some(1), "it takes no program to replace: it is that itself");
    assert_eq!(fs::read(&exe).unwrap(), fs::read(env!("CARGO_BIN_EXE_avalio-lite")).unwrap());
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 22:15:10.391667
+ Revised: 	2026/12/21 00:42:29.683737
*/

//! The updater's helper with administrator rights, for a copy installed for all users. Run here
//! without those rights, on scratch files, so nothing asks Windows' question: what it is tested for
//! is the swap and its check against the hash the app verified.

use avalio_lite_signature::hashes;
use avalio_lite_update::download::Verified;
use avalio_lite_update::elevated::{
    DONE, ENTRY_NOT_UPDATED, FAILED, helper_outcome, launch_error, replace_elevated, replace_helper, version_in,
};
use avalio_lite_update::install::replace_checked;
use std::fs;
use std::io;
use std::path::Path;

/// A scratch program and a download beside it.
fn scratch() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let (exe, new) = (dir.path().join("app.exe"), dir.path().join("download"));
    fs::write(&exe, b"old version").unwrap();
    fs::write(&new, b"new version").unwrap();
    (dir, exe, new)
}

fn blake3(path: &Path) -> String {
    hashes::of_file(path).unwrap().blake3
}

#[test]
fn the_checked_swap_puts_the_verified_file_in_place_and_keeps_the_old_one_aside() {
    let (dir, exe, new) = scratch();
    replace_checked(&exe, &new, &blake3(&new)).unwrap();
    assert_eq!(fs::read(&exe).unwrap(), b"new version");
    assert_eq!(fs::read(dir.path().join("app.exe.old")).unwrap(), b"old version", "the next update replaces it");
    assert!(!dir.path().join("app.exe.new").exists());
}

#[test]
fn regression_a_download_changed_after_it_was_verified_is_refused() {
    let (dir, exe, new) = scratch();
    let error = replace_checked(&exe, &new, &hashes::of_bytes(b"what was verified").blake3).unwrap_err();
    assert!(error.to_string().contains("changed after it was verified"), "{error}");
    assert_eq!(fs::read(&exe).unwrap(), b"old version");
    assert!(!dir.path().join("app.exe.new").exists(), "the staged copy is removed");
    assert!(!dir.path().join("app.exe.old").exists());
}

fn strings(arguments: &[&Path]) -> Vec<String> {
    arguments.iter().map(|path| path.display().to_string()).collect()
}

#[test]
fn the_helper_in_process_refuses_wrong_arguments_and_a_changed_download() {
    let (_dir, exe, new) = scratch();
    assert_eq!(replace_helper(&[]), FAILED);
    assert_eq!(replace_helper(&strings(&[&exe])), FAILED);
    let mut arguments = strings(&[&exe, &new]);
    arguments.push("not-the-hash".into());
    assert_eq!(replace_helper(&arguments), FAILED);
    assert_eq!(fs::read(&exe).unwrap(), b"old version");
}

#[test]
fn the_helpers_exit_code_decides_the_update() {
    assert!(helper_outcome(Some(u32::from(DONE))).is_ok());
    assert!(helper_outcome(Some(u32::from(ENTRY_NOT_UPDATED))).is_ok(), "the program is replaced all the same");
    let failed = helper_outcome(Some(u32::from(FAILED))).unwrap_err();
    assert!(failed.to_string().contains("exit code 1"), "{failed}");
    let huge = helper_outcome(Some(70_000)).unwrap_err();
    assert!(huge.to_string().contains("exit code 70000"), "{huge}");
    assert!(helper_outcome(None).unwrap_err().to_string().contains("no exit code"));
}

#[test]
fn saying_no_to_windows_is_no_permission_and_other_failures_stay_as_they_are() {
    assert_eq!(launch_error(io::Error::from_raw_os_error(1223)).kind(), io::ErrorKind::PermissionDenied);
    assert_eq!(launch_error(io::Error::from_raw_os_error(2)).raw_os_error(), Some(2), "file not found");
}

#[test]
fn the_version_is_the_last_word_printed() {
    assert_eq!(
        version_in(
            "avalio-lite 0.13.1
"
        ),
        Some(semver::Version::new(0, 13, 1))
    );
    assert_eq!(version_in(""), None);
    assert_eq!(version_in("avalio-lite unknown"), None);
}

#[test]
fn a_download_that_is_gone_is_refused_before_anything_moves() {
    let (dir, exe, _new) = scratch();
    let error = replace_checked(&exe, &dir.path().join("gone"), "any").unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
    assert_eq!(fs::read(&exe).unwrap(), b"old version");
}

/// A program that isn't there can't be started with administrator rights: Windows says so to the
/// app, with no message box of its own and no question.
#[test]
fn the_elevated_update_of_a_missing_program_fails_without_asking() {
    let (dir, _exe, new) = scratch();
    let verified = Verified { blake3: blake3(&new), file: new };
    let error = replace_elevated(&dir.path().join("missing.exe"), &verified).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:36.138895
+ Revised: 	2026/12/24 13:14:55.722832
*/

//! The updater's helper with administrator rights, for a copy installed for all users. Run here
//! without those rights, on scratch files, so nothing asks Windows' question: what it is tested for
//! is the swap and its check against the hash the app verified.

use avalio_lite_signature::hashes;
use avalio_lite_update::elevated::{DONE, ENTRY_NOT_UPDATED, REPLACE_ARGUMENT, replace_helper};
use std::fs;
use std::path::Path;
use std::process::Command;

/// A scratch program and a download beside it.
fn scratch() -> (tempfile::TempDir, std::path::PathBuf, std::path::PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let (exe, new) = (dir.path().join("app.exe"), dir.path().join("download"));
    fs::write(&exe, b"old version").unwrap();
    fs::write(&new, b"new version").unwrap();
    (dir, exe, new)
}

fn helper(arguments: &[&str]) -> Option<i32> {
    Command::new(env!("CARGO_BIN_EXE_avalio-lite")).arg(REPLACE_ARGUMENT).args(arguments).status().unwrap().code()
}

fn blake3(path: &Path) -> String {
    hashes::of_file(path).unwrap().blake3
}

#[test]
fn the_helper_swaps_and_says_when_the_uninstall_entry_was_not_updated() {
    let (_dir, exe, new) = scratch();
    let (exe_text, new_text) = (exe.display().to_string(), new.display().to_string());
    // the scratch "program" has no --version to read, so the entry can't be brought up to date: 2
    assert_eq!(helper(&[&exe_text, &new_text, &blake3(&new)]), Some(2));
    assert_eq!(fs::read(&exe).unwrap(), b"new version");
}

#[test]
fn the_helper_refuses_a_changed_download_or_wrong_arguments() {
    let (_dir, exe, new) = scratch();
    let (exe_text, new_text) = (exe.display().to_string(), new.display().to_string());
    assert_eq!(helper(&[&exe_text, &new_text, "not-the-hash"]), Some(1));
    assert_eq!(fs::read(&exe).unwrap(), b"old version");
    assert_eq!(helper(&[&exe_text]), Some(1), "too few arguments");
    assert_eq!(helper(&[]), Some(1));
}

fn strings(arguments: &[&Path]) -> Vec<String> {
    arguments.iter().map(|path| path.display().to_string()).collect()
}

#[test]
fn the_helper_in_process_swaps_and_reads_the_new_version() {
    let (dir, exe, new) = scratch();
    let mut arguments = strings(&[&exe, &new]);
    arguments.push(blake3(&new));
    // a scratch "program" prints no version, so the entry isn't brought up to date
    assert_eq!(replace_helper(&arguments), ENTRY_NOT_UPDATED);
    assert_eq!(fs::read(&exe).unwrap(), b"new version");
    // the real program prints its version; this machine's all-users entry, if any, is for another
    // folder, so it is left alone and the helper is done
    let real = dir.path().join("real.exe");
    let download = dir.path().join("real-download");
    fs::copy(env!("CARGO_BIN_EXE_avalio-lite"), &real).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_avalio-lite"), &download).unwrap();
    let mut arguments = strings(&[&real, &download]);
    arguments.push(blake3(&download));
    assert_eq!(replace_helper(&arguments), DONE);
}

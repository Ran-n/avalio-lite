/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 22:15:10.391667
+ Revised: 	2026/12/24 23:02:27.410763
*/

//! The updater's helper with administrator rights, for a copy installed for all users. Run here
//! without those rights, on scratch files, so nothing asks Windows' question: what it is tested for
//! is what it refuses, since any program can start it, and the swap.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use avalio_lite_signature::test_support::{keys, release_key, signed, stranger, version};
use avalio_lite_update::download::{PREFIX, Verified};
use avalio_lite_update::elevated::{
    DONE, ENTRY_NOT_UPDATED, FAILED, Trusted, helper_outcome, launch_error, replace_elevated, replace_helper,
    replace_signed,
};
use avalio_lite_update::install::replace_checked;
use avalio_lite_update::target::{Form, asset_name};
use avalio_lite_update::test_support::releases::asset_for;

use crate::support::{BUILD, files_in};

const NEW: &[u8] = b"new version";

/// A program at 1.0.0 in one folder, and in another a download with its signature beside it.
struct Scratch {
    _dir: tempfile::TempDir,
    trusted: Trusted,
    download: PathBuf,
}

impl Scratch {
    /// The download of 1.1.0, as the app leaves it for the helper.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let (program, downloads) = (dir.path().join("program"), dir.path().join("downloads"));
        fs::create_dir(&program).unwrap();
        fs::create_dir(&downloads).unwrap();
        let exe = program.join("app.exe");
        fs::write(&exe, b"old version").unwrap();
        let download = downloads.join(format!("{PREFIX}abc"));
        fs::write(&download, NEW).unwrap();
        let trusted = Trusted { exe, build: BUILD, current: version("1.0.0"), keys: keys() };
        let scratch = Self { _dir: dir, trusted, download };
        scratch.sign(&signed(&release_key(), "1.1.0", &asset_for(&version("1.1.0")), NEW));
        scratch
    }

    /// Puts `signature` beside the download.
    fn sign(&self, signature: &str) {
        fs::write(format!("{}.minisig", self.download.display()), signature).unwrap();
    }

    fn refuses(&self, download: &Path) -> String {
        let error = replace_signed(&self.trusted, download).unwrap_err().to_string();
        assert_eq!(fs::read(&self.trusted.exe).unwrap(), b"old version", "{error}");
        assert_eq!(files_in(self.trusted.exe.parent().unwrap()), ["app.exe"], "nothing is left beside it: {error}");
        error
    }
}

#[test]
fn a_newer_version_with_a_good_signature_goes_in_and_the_old_one_stays_aside() {
    let scratch = Scratch::new();
    assert_eq!(replace_signed(&scratch.trusted, &scratch.download).unwrap(), version("1.1.0"));
    assert_eq!(fs::read(&scratch.trusted.exe).unwrap(), NEW);
    let mut files = files_in(scratch.trusted.exe.parent().unwrap());
    files.sort();
    assert_eq!(files, ["app.exe", "app.exe.old"], "the next update replaces the old one");
}

/// Anyone could run the helper on a file of their own: it took the hash to check from its arguments.
#[test]
fn regression_the_helper_puts_in_only_what_a_release_key_signed() {
    let scratch = Scratch::new();
    let asset = asset_for(&version("1.1.0"));
    let setup = asset_name(&version("1.1.0"), "windows-x86_64", Form::Setup);
    let cases = [
        ("a stranger's key", signed(&stranger(), "1.1.0", &asset, NEW)),
        ("another file's hash", signed(&release_key(), "1.1.0", &asset, b"something else")),
        ("this very version", signed(&release_key(), "1.0.0", &asset_for(&version("1.0.0")), NEW)),
        ("an older version", signed(&release_key(), "0.9.0", &asset_for(&version("0.9.0")), NEW)),
        ("another of the release's files", signed(&release_key(), "1.1.0", &setup, NEW)),
        ("no signature at all", "nonsense".to_owned()),
    ];
    for (what, signature) in cases {
        scratch.sign(&signature);
        println!("{what}: {}", scratch.refuses(&scratch.download));
    }
    fs::remove_file(format!("{}.minisig", scratch.download.display())).unwrap();
    scratch.refuses(&scratch.download);
}

#[test]
fn a_download_changed_after_it_was_signed_is_refused() {
    let scratch = Scratch::new();
    fs::write(&scratch.download, b"changed since").unwrap();
    assert!(scratch.refuses(&scratch.download).contains("not the signed file"));
}

#[test]
fn only_a_plain_file_named_as_a_download_is_taken() {
    let scratch = Scratch::new();
    let folder = scratch.download.parent().unwrap();
    let other = folder.join("other.exe");
    fs::copy(&scratch.download, &other).unwrap();
    fs::copy(format!("{}.minisig", scratch.download.display()), folder.join("other.exe.minisig")).unwrap();
    assert!(scratch.refuses(&other).contains("not a download"));
    scratch.refuses(&folder.join(format!("{PREFIX}missing")));
    let as_folder = folder.join(format!("{PREFIX}folder"));
    fs::create_dir(&as_folder).unwrap();
    assert!(scratch.refuses(&as_folder).contains("not a download"));
}

/// A junction, which a user can make without any right: an administrator would follow it anywhere.
#[test]
fn a_download_behind_a_linked_folder_is_refused() {
    let scratch = Scratch::new();
    let real = scratch.download.parent().unwrap();
    let link = real.with_file_name("link");
    let made = std::process::Command::new("cmd").args(["/c", "mklink", "/J"]).arg(&link).arg(real).output().unwrap();
    assert!(made.status.success(), "{}", String::from_utf8_lossy(&made.stderr));
    assert!(scratch.refuses(&link.join(scratch.download.file_name().unwrap())).contains("a link"));
}

#[test]
fn the_helper_takes_one_argument_and_answers_with_its_exit_code() {
    let scratch = Scratch::new();
    let download = scratch.download.display().to_string();
    assert_eq!(replace_helper(&scratch.trusted, &[]), FAILED);
    assert_eq!(replace_helper(&scratch.trusted, &[download.clone(), "more".into()]), FAILED);
    assert_eq!(fs::read(&scratch.trusted.exe).unwrap(), b"old version");
    // this computer's all-users entry, if any, is for another folder, so it is left alone
    assert_eq!(replace_helper(&scratch.trusted, &[download]), DONE);
    assert_eq!(fs::read(&scratch.trusted.exe).unwrap(), NEW);
}

#[test]
fn the_helpers_exit_code_decides_the_update() {
    assert!(helper_outcome(Some(u32::from(DONE))).is_ok());
    assert!(helper_outcome(Some(u32::from(ENTRY_NOT_UPDATED))).is_ok(), "the program is replaced all the same");
    assert_eq!((DONE, FAILED, ENTRY_NOT_UPDATED), (0, 1, 3), "2 is what programs give for wrong arguments");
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
fn a_file_that_is_gone_is_refused_before_anything_moves() {
    let scratch = Scratch::new();
    let error =
        replace_checked(&scratch.trusted.exe, &scratch.download.with_file_name("gone"), |_| Ok(())).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
    assert_eq!(fs::read(&scratch.trusted.exe).unwrap(), b"old version");
}

/// A program that isn't there can't be started with administrator rights: Windows says so to the
/// app, with no message box of its own and no question.
#[test]
fn the_elevated_update_of_a_missing_program_fails_without_asking() {
    let scratch = Scratch::new();
    let verified = Verified { file: scratch.download.clone(), signature: "kept for the helper".into() };
    let error = replace_elevated(&scratch.trusted.exe.with_file_name("missing.exe"), &verified).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound, "{error}");
    let downloads = files_in(scratch.download.parent().unwrap());
    assert_eq!(downloads, [format!("{PREFIX}abc")], "the signature written for the helper is removed");
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:35.852622
+ Revised: 	2026/12/24 23:02:16.147655
*/

//! Installing: replacing the running program, relaunching it, leftover cleanup and the uninstall entry.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{Duration, Instant};

// ---------------------------------------------------------------------------------------------
// Installing: replacing the program, relaunching, leftovers

/// The example program next to the test binaries (cargo builds examples for the tests).
fn example(name: &str) -> PathBuf {
    let deps = std::env::current_exe().unwrap();
    let program = deps.parent().unwrap().parent().unwrap().join("examples").join(format!("{name}.exe"));
    let how = "cargo builds it with the whole test run, not with `--test update` alone";
    assert!(program.is_file(), "{} isn't built: {how}; run `cargo build --example {name}` first", program.display());
    program
}

#[test]
fn a_running_program_really_replaces_its_own_binary() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.exe");
    fs::copy(example("replace_self"), &app).unwrap();
    // an old program an earlier update couldn't delete makes way for this one
    fs::write(dir.path().join("app.exe.old"), b"older version").unwrap();
    let new = dir.path().join("new.exe");
    fs::copy(env!("CARGO_BIN_EXE_avalio-lite"), &new).unwrap();
    let status = Command::new(&app).arg(&new).status().unwrap();
    assert!(status.success());
    // the replaced copy is deleted after the old process exits; give it a moment
    let deadline = Instant::now() + Duration::from_secs(10);
    while fs::read(&app).ok() != fs::read(env!("CARGO_BIN_EXE_avalio-lite")).ok() && Instant::now() < deadline {
        std::thread::sleep(Duration::from_millis(100));
    }
    assert_eq!(
        fs::read(&app).unwrap(),
        fs::read(env!("CARGO_BIN_EXE_avalio-lite")).unwrap(),
        "app.exe is now the new program"
    );
    assert!(!new.exists(), "the download is removed");
    let output = Command::new(&app).arg("--version").output().unwrap();
    assert!(String::from_utf8_lossy(&output.stdout).contains("avalio lite"), "and it runs");
}

/// Runs a scratch copy of the program that replaces itself with `new`, and returns what it printed.
fn fails_to_replace_itself(app: &Path, new: &Path) -> String {
    fs::copy(example("replace_self"), app).unwrap();
    let output = Command::new(app).arg(new).output().unwrap();
    assert!(!output.status.success());
    String::from_utf8_lossy(&output.stderr).into_owned()
}

/// A failed copy (a full disk) must not cost the user the program: it stays where it was.
#[test]
fn regression_a_program_that_cannot_be_replaced_stays_in_place() {
    let dir = tempfile::tempdir().unwrap();
    let app = dir.path().join("app.exe");
    // copying a folder as a file fails, and so does deleting it as one
    let not_a_file = dir.path().join("download");
    fs::create_dir(&not_a_file).unwrap();
    for new in [not_a_file, dir.path().join("missing.exe")] {
        let said = fails_to_replace_itself(&app, &new);
        assert!(said.contains("app.exe"), "{said}");
        // a deletion planned for the program's exit would have happened by now
        std::thread::sleep(Duration::from_secs(1));
        assert!(fs::read(&app).ok() == fs::read(example("replace_self")).ok(), "the program is gone or changed");
        let mut left = fs::read_dir(dir.path())
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect::<Vec<_>>();
        left.sort();
        assert_eq!(left, ["app.exe", "download"], "nothing half-made is left beside it");
    }
}

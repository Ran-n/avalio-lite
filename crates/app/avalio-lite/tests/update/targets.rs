/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:35.979018
+ Revised: 	2026/12/24 12:37:35.979018
*/

//! Asset and file names per version and target, and which builds can update themselves.

use avalio_lite_signature::test_support::version;
use avalio_lite_update::target::{
    Form, RELEASE_TARGET_VARIABLE, VERSION_VARIABLE, asset_name, bridge_asset_name, current_version,
};
use avalio_lite_update::test_support::releases::TARGET;
use std::process::Command;

/// The desktop tests pin the version a debug build shows; a value that isn't a version is ignored.
#[test]
fn a_debug_build_takes_its_version_from_the_variable() {
    let asset_with = |value: &str| {
        let output = Command::new(env!("CARGO_BIN_EXE_avalio-lite-asset-name"))
            .args([TARGET])
            .env(VERSION_VARIABLE, value)
            .output()
            .unwrap();
        assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
        String::from_utf8_lossy(&output.stdout).trim().to_owned()
    };
    assert_eq!(asset_with("1.2.3"), asset_name(&version("1.2.3"), TARGET, Form::Portable));
    assert_eq!(asset_with("not a version"), asset_name(&current_version(), TARGET, Form::Portable));
}

/// The release workflow asks this program for the names, so it can't spell them differently.
#[test]
fn the_asset_name_tool_prints_the_names_the_updater_uses() {
    let run = |args: &[&str], target: Option<&str>| {
        let mut command = Command::new(env!("CARGO_BIN_EXE_avalio-lite-asset-name"));
        command.args(args).env_remove(RELEASE_TARGET_VARIABLE);
        if let Some(target) = target {
            command.env(RELEASE_TARGET_VARIABLE, target);
        }
        let output = command.output().unwrap();
        (
            output.status.success(),
            String::from_utf8_lossy(&output.stdout).trim().to_owned(),
            String::from_utf8_lossy(&output.stderr).into_owned(),
        )
    };
    let version = current_version();
    let portable = asset_name(&version, TARGET, Form::Portable);
    assert_eq!(run(&[], Some(TARGET)).1, portable, "a release build prints its own asset name");
    let (ok, _, error) = run(&[], None);
    assert!(!ok && error.contains("from source"), "{error}");
    assert_eq!(run(&[TARGET, "setup"], None).1, asset_name(&version, TARGET, Form::Setup));
    assert_eq!(run(&[TARGET], None).1, portable, "portable unless another form is named");
    assert_eq!(run(&[TARGET, "--bridge"], None).1, bridge_asset_name(&version, Form::Portable));
    assert_eq!(run(&[TARGET, "portable", "--bridge"], None).1, bridge_asset_name(&version, Form::Portable));
    assert_eq!(run(&[TARGET, "setup", "--bridge"], None).1, bridge_asset_name(&version, Form::Setup));
    let (ok, _, error) = run(&["macos-m68k"], None);
    assert!(!ok && error.contains("isn't a release target"), "{error}");
    for args in [&[TARGET, "portable", "--bridge", "more"][..], &[TARGET, "zip"]] {
        let (ok, _, error) = run(args, None);
        assert!(!ok && error.contains("usage"), "{args:?}: {error}");
    }
}

#[test]
fn the_app_answers_version() {
    let output = Command::new(env!("CARGO_BIN_EXE_avalio-lite")).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), format!("avalio lite {}", env!("CARGO_PKG_VERSION")));
}

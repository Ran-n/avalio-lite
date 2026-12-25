/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 15:53:07.228225
+ Revised: 	2026/12/25 03:49:53.496848
*/

//! The version lives in one place, `Cargo.toml`; everything that shows or ships it must follow.

use std::fs;
use std::path::PathBuf;

/// A file in the repository, by its path from the root.
fn read(relative: &str) -> String {
    fs::read_to_string(PathBuf::from(env!("AVALIO_LITE_REPO")).join(relative)).unwrap()
}

/// The version every crate takes from the workspace's root Cargo.toml.
fn manifest_version() -> String {
    let manifest: toml::Table = toml::from_str(&read("Cargo.toml")).unwrap();
    manifest["workspace"]["package"]["version"].as_str().unwrap().to_owned()
}

#[test]
fn the_app_reports_the_manifest_version() {
    // what the app logs at startup
    assert_eq!(env!("CARGO_PKG_VERSION"), manifest_version());
}

#[test]
fn the_lock_file_agrees_with_the_manifest() {
    let lock: toml::Table = toml::from_str(&read("Cargo.lock")).unwrap();
    let ours =
        lock["package"].as_array().unwrap().iter().find(|package| package["name"].as_str() == Some("avalio-lite"));
    assert_eq!(ours.unwrap()["version"].as_str(), Some(manifest_version().as_str()));
}

#[test]
fn releases_take_the_version_from_the_manifest_only() {
    // the shared helper reads the version with cargo metadata and every asset name from the helper program
    let common = read("scripts/release-common.ps1");
    assert!(common.contains("cargo metadata --no-deps --format-version 1"), "the version comes from Cargo.toml");
    assert!(common.contains("avalio-lite-asset-name"), "the asset names come from the helper program");

    let build = read("packaging/windows/build-installer.ps1");
    assert!(build.contains("release-common.ps1"), "the installer build uses the shared helper");
    assert!(build.contains("Get-AppVersion") && build.contains("Get-AssetName -Form setup"));
    assert!(
        build.contains("/DAppVersion=$version") && build.contains("/DOutputName=$outputName"),
        "the installer gets both"
    );

    let release = read("scripts/release.ps1");
    assert!(
        release.contains("Get-AppVersion") && release.contains("Get-AssetName"),
        "the release reads both from the manifest and the helper"
    );

    let installer = read("packaging/windows/avalio-lite.iss");
    assert!(installer.contains("#error AppVersion must be defined"), "the installer has no version of its own");
    assert!(installer.contains("#error OutputName must be defined"), "the installer has no output name of its own");
    assert!(installer.contains("OutputBaseFilename={#OutputName}"), "the output name is the one passed in");
}

#[test]
fn the_installer_is_for_all_users_and_keeps_the_mode_of_an_earlier_one() {
    let installer = read("packaging/windows/avalio-lite.iss");
    let has_line = |line: &str| installer.lines().any(|candidate| candidate == line);
    assert!(has_line("PrivilegesRequired=admin"), "for all users unless told otherwise");
    // Inno ignores UsePreviousPrivileges unless the install-mode dialog is allowed; without both, a
    // silent update of a copy in the other mode leaves it behind and adds a second one
    assert!(has_line("PrivilegesRequiredOverridesAllowed=dialog"), "the mode can be asked, so it can be kept");
    assert!(has_line("UsePreviousPrivileges=yes"), "an earlier install is upgraded in its own mode and folder");
    // a user's own folder or registry in a setup run by an administrator would be the administrator's
    let script = installer.lines().filter(|line| !line.starts_with(';')).collect::<Vec<_>>().join("\n");
    for own in ["{user", "{localappdata}", "HKCU", "HKEY_CURRENT_USER"] {
        assert!(!script.contains(own), "{own} is one user's: use the auto forms and HKA");
    }
    assert!(has_line("UsePreviousGroup=no"), "the shortcut's folder is always today's");
    assert!(has_line("UninstallDisplayName=avalio lite"), "the uninstall entry keeps the plain name after an update");
    let desktop_task =
        installer.lines().find(|line| line.starts_with("Name: \"desktopicon\"")).expect("a desktop task");
    assert!(desktop_task.contains("Flags: unchecked"), "the desktop icon is opt-in");
    assert!(installer.contains("MinVersion=10.0.17763"), "Windows 10 1809 or later");
    assert!(has_line("AppPublisher=Breren"), "Breren publishes every app");
    assert!(has_line("AppPublisherURL=https://breren.com"));
}

#[test]
fn the_workflow_refuses_a_tag_that_is_not_the_manifest_version() {
    let workflow = read(".github/workflows/release.yml");
    assert!(workflow.contains("cargo metadata --no-deps --format-version 1"), "the version comes from Cargo.toml");
    assert!(workflow.contains("tag=\"${GITHUB_REF_NAME#v}\""), "the tag is compared without its v");
    assert!(workflow.contains("if [ \"$tag\" != \"$version\" ]"), "a mismatch stops the workflow");
    assert!(workflow.contains("verify:") && workflow.contains("needs: verify"), "every build waits for the check");
}

#[test]
fn the_installer_tests_look_under_the_app_id_the_app_reads() {
    // the installer's own AppId is checked beside the app's (avalio-lite-update, the_entry_is_the_installers_app_id)
    for script in ["test-installer.ps1", "test-upgrades.ps1"] {
        let text = read(&format!("packaging/windows/{script}"));
        assert!(text.contains(avalio_lite_update::registration::APP_ID), "{script}");
    }
}

#[test]
fn the_installer_speaks_the_apps_languages() {
    let installer = read("packaging/windows/avalio-lite.iss");
    let own = [("en", "compiler:Default.isl"), ("gl", "Galician.isl")].map(|(name, file)| (name, file.to_owned()));
    let shipped = [
        ("ca", "Catalan"),
        ("de", "German"),
        ("es", "Spanish"),
        ("fr", "French"),
        ("it", "Italian"),
        ("pt", "Portuguese"),
        ("ru", "Russian"),
    ];
    let shipped = shipped.map(|(name, language)| (name, format!("compiler:Languages\\{language}.isl")));
    for (name, file) in own.into_iter().chain(shipped) {
        assert!(installer.contains(&format!("Name: \"{name}\"; MessagesFile: \"{file}\"")), "{name}");
    }
    let galician = read("packaging/windows/Galician.isl");
    assert!(galician.starts_with('\u{feff}'), "Inno Setup reads it as UTF-8 only with its mark");
    assert!(galician.contains("MODIFIED copy") && galician.contains("Jordan Russell"), "its licence asks for both");
}

#[test]
fn the_newest_release_in_the_changelog_is_the_current_version() {
    let changelog = read("CHANGELOG.md");
    let newest = changelog
        .lines()
        .filter_map(|line| line.strip_prefix("## [")?.split_once(']'))
        .map(|(version, _)| version)
        .find(|version| *version != "Unreleased");
    assert_eq!(newest, Some(manifest_version().as_str()), "a bump gives the version its section");
}

#[test]
fn the_app_answers_version() {
    let output = std::process::Command::new(env!("CARGO_BIN_EXE_avalio-lite")).arg("--version").output().unwrap();
    assert!(output.status.success());
    assert_eq!(String::from_utf8_lossy(&output.stdout).trim(), format!("avalio lite {}", env!("CARGO_PKG_VERSION")));
}

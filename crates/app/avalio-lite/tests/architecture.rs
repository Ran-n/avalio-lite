/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 12:31:54.388040
+ Revised: 	2026/12/24 13:29:07.727320
*/

//! The layers of decision D15 (docs/design-decisions.md), read from the crates' real dependencies: a crate
//! uses only what its layer may use, whatever Cargo would let it do. Also what every source file must have.

mod architecture_support;

use std::collections::{BTreeMap, BTreeSet};

use architecture_support::workspace_rust_files;
use serde_json::{Value, json};

/// The platform crates in layers, bottom first: each may use only the ones in the layers below it, so the
/// layers build side by side and none reaches up.
const PLATFORM_LAYERS: [&[&str]; 3] = [
    &["avalio-lite-error", "avalio-lite-windows"],
    &["avalio-lite-storage"],
    &["avalio-lite-config", "avalio-lite-db", "avalio-lite-logging"],
];

/// The UI crates the features share; every other crate in `crates/ui/` is a feature.
const SHARED_UI: [&str; 3] = ["shared", "texts", "workspace"];

/// One crate of the workspace: where it is (`crates/<layer>/<folder>`) and the crates of ours it uses
/// outside its tests.
struct Member {
    layer: String,
    folder: String,
    uses: BTreeSet<String>,
}

/// The workspace's crates by name, from what `cargo metadata` answers.
fn members(metadata: &Value) -> BTreeMap<String, Member> {
    let packages = metadata["packages"].as_array().expect("a package list");
    packages
        .iter()
        .map(|package| {
            let manifest = package["manifest_path"].as_str().unwrap_or_default().replace('\\', "/");
            let mut folders = manifest.rsplit('/').skip(1);
            let folder = folders.next().unwrap_or_default().to_owned();
            let layer = folders.next().unwrap_or_default().to_owned();
            (package["name"].as_str().unwrap_or_default().to_owned(), Member { layer, folder, uses: own_uses(package) })
        })
        .collect()
}

fn own_uses(package: &Value) -> BTreeSet<String> {
    let dependencies = package["dependencies"].as_array().into_iter().flatten();
    dependencies
        .filter(|dependency| dependency["kind"].as_str() != Some("dev"))
        .filter_map(|dependency| dependency["name"].as_str())
        .filter(|name| name.starts_with("avalio-lite"))
        .map(str::to_owned)
        .collect()
}

fn platform_level(name: &str) -> Option<usize> {
    PLATFORM_LAYERS.iter().position(|layer| layer.contains(&name))
}

/// Whether D15 lets `from` use `to`, which is called `name`.
fn may_use((from_name, from): (&str, &Member), (name, to): (&str, &Member)) -> bool {
    let shared = |folder: &str| to.layer == "ui" && to.folder == folder;
    let (model, platform) = (to.layer == "model", to.layer == "platform");
    match (from.layer.as_str(), from.folder.as_str()) {
        ("app", _) => true,
        ("ui", "shared") => platform,
        ("ui", "texts") => model || platform,
        ("ui", "workspace") => shared("shared") || shared("texts") || model || platform,
        ("ui", _) => SHARED_UI.iter().any(|folder| shared(folder)) || model || platform,
        ("model", _) => model || platform,
        ("platform", _) => platform && platform_level(name) < platform_level(from_name),
        ("tools", _) => model,
        _ => false,
    }
}

/// Every dependency D15 doesn't allow, as `crate → crate`, and every platform crate in no layer.
fn violations(metadata: &Value) -> Vec<String> {
    let crates = members(metadata);
    let mut found = Vec::new();
    for (name, member) in &crates {
        if member.layer == "platform" && platform_level(name).is_none() {
            found.push(format!("{name} is in crates/platform/ but in no layer of PLATFORM_LAYERS"));
        }
        let wrong = member
            .uses
            .iter()
            .filter(|used| !crates.get(*used).is_some_and(|to| may_use((name.as_str(), member), (used.as_str(), to))));
        found.extend(wrong.map(|used| format!("{name} → {used}")));
    }
    found
}

#[test]
fn every_crate_depends_only_on_allowed_layers() {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_owned());
    let output = std::process::Command::new(cargo)
        .args(["metadata", "--format-version", "1", "--no-deps", "--locked"])
        .current_dir(env!("AVALIO_LITE_REPO"))
        .output()
        .expect("cargo metadata runs");
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let metadata: Value = serde_json::from_slice(&output.stdout).expect("cargo metadata answers JSON");
    assert!(members(&metadata).len() > 10, "the workspace's crates are listed");
    let found = violations(&metadata);
    assert!(found.is_empty(), "D15 in docs/design-decisions.md doesn't allow:\n{}", found.join("\n"));
}

/// A made-up crate: its name, its folder under `crates/`, and what it uses (each name with its kind).
type MadeUp<'a> = (&'a str, &'a str, &'a [(&'a str, Option<&'a str>)]);

/// Made-up `cargo metadata` output for `crates`.
fn made_up(crates: &[MadeUp]) -> Value {
    let packages: Vec<Value> = crates
        .iter()
        .map(|(name, folder, uses)| {
            let dependencies: Vec<Value> =
                uses.iter().map(|(name, kind)| json!({ "name": name, "kind": kind })).collect();
            let manifest = format!("C:\\repo\\crates\\{}\\Cargo.toml", folder.replace('/', "\\"));
            json!({ "name": name, "manifest_path": manifest, "dependencies": dependencies })
        })
        .collect();
    json!({ "packages": packages })
}

#[test]
fn a_model_crate_that_uses_a_ui_crate_is_reported() {
    let metadata = made_up(&[
        ("avalio-lite-gradebook", "model/avalio-lite-gradebook", &[("avalio-lite-ui-gradebook", None)]),
        ("avalio-lite-ui-gradebook", "ui/gradebook", &[("avalio-lite-gradebook", None)]),
    ]);
    assert_eq!(violations(&metadata), ["avalio-lite-gradebook → avalio-lite-ui-gradebook"]);
}

#[test]
fn features_do_not_use_each_other_and_platform_crates_only_use_the_layers_below() {
    let metadata = made_up(&[
        ("avalio-lite-ui-lock", "ui/lock", &[("avalio-lite-ui-backup", None), ("avalio-lite-ui-texts", None)]),
        ("avalio-lite-ui-backup", "ui/backup", &[]),
        ("avalio-lite-ui-texts", "ui/texts", &[]),
        (
            "avalio-lite-config",
            "platform/avalio-lite-config",
            &[("avalio-lite-db", None), ("avalio-lite-storage", None)],
        ),
        ("avalio-lite-db", "platform/avalio-lite-db", &[]),
        ("avalio-lite-storage", "platform/avalio-lite-storage", &[]),
        ("avalio-lite-new", "platform/avalio-lite-new", &[]),
    ]);
    assert_eq!(
        violations(&metadata),
        [
            "avalio-lite-config → avalio-lite-db",
            "avalio-lite-new is in crates/platform/ but in no layer of PLATFORM_LAYERS",
            "avalio-lite-ui-lock → avalio-lite-ui-backup",
        ]
    );
}

#[test]
fn a_test_may_use_any_crate() {
    let metadata = made_up(&[
        ("avalio-lite-gradebook", "model/avalio-lite-gradebook", &[("avalio-lite-ui-texts", Some("dev"))]),
        ("avalio-lite-ui-texts", "ui/texts", &[("avalio-lite-gradebook", None)]),
    ]);
    assert_eq!(violations(&metadata), Vec::<String>::new());
}

/// chrono is unmaintained (RUSTSEC-2026-0543): the app works in jiff, and only the licence module
/// turns the licence client's chrono times into jiff's, until Clavren moves too (TODO 73). Checked in
/// every crate's `src/` (comments left out); tests build the licence client's times in chrono.
#[test]
fn only_the_licence_module_names_chrono() {
    let found: Vec<String> = workspace_rust_files()
        .iter()
        .filter(|(path, _)| path.contains("/src/") && !path.starts_with("crates/model/avalio-lite-licence/"))
        .flat_map(|(path, text)| {
            text.lines()
                .enumerate()
                .filter(|(_, line)| !line.trim_start().starts_with("//") && line.contains("chrono"))
                .map(move |(index, line)| format!("{path}:{}: {}", index + 1, line.trim()))
        })
        .collect();
    assert!(
        found.is_empty(),
        "dates and times are jiff's; chrono stays at the licence client's edge:\n{}",
        found.join("\n")
    );
}

#[test]
fn every_source_file_says_what_it_is_for() {
    let without: Vec<String> = workspace_rust_files()
        .into_iter()
        .filter(|(_, text)| !text.lines().any(|line| line.starts_with("//! ")))
        .map(|(path, _)| path)
        .collect();
    assert!(without.is_empty(), "a //! summary comes after the file header, in:\n{}", without.join("\n"));
}

#[test]
fn every_source_file_has_one_header() {
    let wrong: Vec<String> = workspace_rust_files()
        .into_iter()
        // the header opens the file, as `metadata` writes it: `/*`, then `+ Authors:` and its dates
        .filter(|(_, text)| {
            !text.starts_with("/*") || text.lines().filter(|line| line.starts_with("+ Authors:")).count() != 1
        })
        .map(|(path, _)| path)
        .collect();
    assert!(wrong.is_empty(), "one `metadata` header, no more and no fewer, in:\n{}", wrong.join("\n"));
}

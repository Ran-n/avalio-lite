/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:34.258250
+ Revised: 	2026/12/24 13:15:02.164586
*/

//! Asset and file names per version and target, and which builds can update themselves.

use crate::support::BUILD;
use avalio_lite_signature::test_support::version;
use avalio_lite_update::target::{
    Build, Form, TARGETS, asset_name, bridge_asset_name, bridge_signature_name, build_for, checksum_name,
    current_version, signature_name,
};
use avalio_lite_update::test_support::releases::TARGET;

// ---------------------------------------------------------------------------------------------
// Targets and names

#[test]
fn assets_are_named_by_version_target_and_form() {
    let version = version("1.2.3-beta.1");
    assert_eq!(asset_name(&version, TARGET, Form::Portable), "avalio-lite-1.2.3-beta.1-windows-x86_64-portable.exe");
    assert_eq!(asset_name(&version, TARGET, Form::Setup), "avalio-lite-1.2.3-beta.1-windows-x86_64-setup.exe");
    assert_eq!(
        asset_name(&version, "linux-x86_64", Form::Portable),
        "avalio-lite-1.2.3-beta.1-linux-x86_64-portable",
        "only Windows programs end in .exe"
    );
    assert_eq!(checksum_name("a.exe"), "a.exe.b3");
    assert_eq!(signature_name("a.exe"), "a.exe.minisig");
    assert_eq!(bridge_signature_name("a.exe"), "a.exe.sig");
    assert_eq!(TARGETS, &["windows-x86_64"]);
}

#[test]
fn the_bridge_names_are_the_ones_0_10_0_looks_for() {
    let version = version("0.11.0");
    // 0.10.0's own code: format!("avalio-lite-{}-{kind}.exe", release.version)
    assert_eq!(bridge_asset_name(&version, Form::Portable), "avalio-lite-0.11.0-portable.exe");
    assert_eq!(bridge_asset_name(&version, Form::Setup), "avalio-lite-0.11.0-setup.exe");
}

#[test]
fn only_a_known_target_makes_a_release_build() {
    assert_eq!(build_for(Some(TARGET), None), BUILD);
    assert_eq!(build_for(None, None), Build::Source);
    assert_eq!(build_for(Some(""), None), Build::Source);
    assert_eq!(build_for(Some("linux-riscv"), None), Build::Source, "an unknown target is a build from source");
    assert_eq!(build_for(None, Some(TARGET.into())), BUILD, "a debug build's run-time value");
    assert_eq!(build_for(Some("linux-riscv"), Some(TARGET.into())), BUILD, "which wins over the compiled one");
}

#[test]
fn a_release_build_updates_from_its_portable_file_and_a_source_build_from_nothing() {
    let version = version("2.0.0");
    assert_eq!(BUILD.asset_name(&version), Some(asset_name(&version, TARGET, Form::Portable)));
    assert_eq!(Build::Source.asset_name(&version), None);
}

#[test]
fn this_build_knows_its_version() {
    assert_eq!(current_version().to_string(), env!("CARGO_PKG_VERSION"));
}

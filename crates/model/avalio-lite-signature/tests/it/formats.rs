/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:08:10.330564
+ Revised: 	2026/12/24 13:14:59.409624
*/

//! Release signatures: files signed by shipped versions keep verifying.

use std::fs;
use std::path::{Path, PathBuf};

fn golden(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/it/golden").join(name)
}

/// `AVALIO_UPDATE_GOLDEN=1` rewrites the sample of the current format after a deliberate change.
fn updating() -> bool {
    std::env::var_os("AVALIO_UPDATE_GOLDEN").is_some_and(|value| value == "1")
}

/// A `.minisig` file made with a fixed test key: Ed25519 signatures are deterministic, so it only
/// changes with the format. Signatures already shipped must keep verifying in every later version.
#[test]
fn the_release_signature_format_is_stable() {
    use avalio_lite_signature::{hashes, minisign};
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let version = semver::Version::new(9, 9, 9);
    let name = "avalio-lite-9.9.9-windows-x86_64-portable.exe";
    let hashes = hashes::of_bytes(b"avalio-lite");
    let text = minisign::sign(&key, &version, name, &hashes).unwrap();
    if updating() {
        fs::write(golden("release.minisig"), &text).unwrap();
    }
    let expected = fs::read_to_string(golden("release.minisig")).unwrap();
    assert_eq!(text, expected, "the signature format changed; see the module docs");
    assert_eq!(minisign::verify(&[key.verifying_key()], &expected, (&version, name), &hashes), Ok(()));
}

/// The format 0.6.0 to 0.10.0 check, which the release tooling still writes for the bridge files:
/// what was shipped then must come out the same now.
#[test]
fn the_bridge_signature_format_is_the_one_shipped() {
    use avalio_lite_signature::bridge;
    let key = ed25519_dalek::SigningKey::from_bytes(&[7; 32]);
    let (name, hash) = ("avalio-lite-9.9.9-setup.exe", blake3::hash(b"avalio-lite").to_hex().to_string());
    let text = bridge::signature_text(&bridge::sign(&key, name, &hash), name);
    let expected = fs::read_to_string(golden("release-v1.sig")).unwrap();
    assert_eq!(text, expected, "the bridge format must not change: copies already out there read it");
    assert_eq!(bridge::verify(&key.verifying_key(), name, &hash, &expected), Ok(()));
}

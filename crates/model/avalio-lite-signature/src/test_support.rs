/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:34.168052
+ Revised: 	2026/12/24 12:37:34.168052
*/

//! Helpers for the tests that sign and check releases (the `test-support` feature): the tests' keys, short
//! ways to sign, and the check 0.10.0 ran.

use ed25519_dalek::{SigningKey, VerifyingKey};

use crate::hashes::{self, Hashes};
use crate::minisign;

/// The key the tests sign releases with, in place of the real release key.
pub fn release_key() -> SigningKey {
    SigningKey::from_bytes(&[7; 32])
}

/// A key no test trusts.
pub fn stranger() -> SigningKey {
    SigningKey::from_bytes(&[9; 32])
}

pub fn keys() -> Vec<VerifyingKey> {
    vec![release_key().verifying_key()]
}

pub fn version(text: &str) -> semver::Version {
    semver::Version::parse(text).unwrap()
}

pub fn hash_of(content: &[u8]) -> String {
    blake3::hash(content).to_hex().to_string()
}

pub fn hashes_of(content: &[u8]) -> Hashes {
    hashes::of_bytes(content)
}

pub fn signed(key: &SigningKey, version_text: &str, name: &str, content: &[u8]) -> String {
    minisign::sign(key, &version(version_text), name, &hashes_of(content)).unwrap()
}

/// 0.10.0's own check (`src/update/signature.rs` then), copied word for word apart from names: the
/// bridge files must pass it as those copies run it.
pub mod as_0_10_0 {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;
    use ed25519_dalek::{SIGNATURE_LENGTH, Signature, VerifyingKey};

    pub const PUBLIC_KEY: &str = "8b8n9Uqg_5-ReHLUbp5xyfL6HwdVgYNXiJQdP0Uex5o";

    pub fn public_key(text: &str) -> VerifyingKey {
        let bytes: [u8; 32] = URL_SAFE_NO_PAD.decode(text.trim()).unwrap().try_into().unwrap();
        VerifyingKey::from_bytes(&bytes).unwrap()
    }

    fn message(file_name: &str, blake3_hex: &str) -> String {
        format!("avalio-lite-release-v1\n{file_name}\n{blake3_hex}")
    }

    pub fn verify(public_key: &VerifyingKey, file_name: &str, blake3_hex: &str, sig_line: &str) -> bool {
        let Some((encoded, signed_name)) = sig_line.trim_end().split_once("  ") else { return false };
        let Ok(bytes) = URL_SAFE_NO_PAD.decode(encoded) else { return false };
        let Ok(bytes) = <[u8; SIGNATURE_LENGTH]>::try_from(bytes) else { return false };
        if signed_name != file_name {
            return false;
        }
        use ed25519_dalek::Verifier;
        public_key.verify(message(file_name, blake3_hex).as_bytes(), &Signature::from_bytes(&bytes)).is_ok()
    }

    /// The file 0.10.0 asks for: format!("avalio-lite-{}-{kind}.exe", release.version).
    pub fn asset_name(version: &semver::Version, kind: &str) -> String {
        format!("avalio-lite-{version}-{kind}.exe")
    }
}

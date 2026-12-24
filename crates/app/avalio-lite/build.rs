/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/01 20:52:43.232212
+ Revised: 	2026/12/10 09:11:28.157649
*/

//! Gives the Windows exe its icon, and keeps OpenSSL's missing debug file out of the linker's output.

/// The repository's assets/ folder holds it (AVALIO_LITE_REPO is set in .cargo/config.toml).
const ICON: &str = concat!(env!("AVALIO_LITE_REPO"), "/assets/logo.ico");

/// The linker's "PDB was not found; linking object as if no debug info".
const MISSING_PDB_WARNING: &str = "4099";

fn main() {
    embed_icon();
    ignore_missing_openssl_pdb();
}

/// The exe's own icon, shown by Explorer, the Start menu and the uninstall entry. A build without
/// it is broken, so a failure stops the build.
fn embed_icon() {
    println!("cargo:rerun-if-changed={ICON}");
    if target_is("CARGO_CFG_TARGET_OS", "windows") {
        winresource::WindowsResource::new()
            .set_icon(ICON)
            .compile()
            .unwrap_or_else(|error| panic!("could not embed {ICON} in the exe: {error}"));
    }
}

/// OpenSSL's MSVC build always writes its debug info to a separate `ossl_static.pdb`, which Rust's
/// libraries don't carry, so a debug build would warn once for each of its hundreds of objects. Only
/// stepping into OpenSSL's C code would need that file. Every other linker warning still shows.
fn ignore_missing_openssl_pdb() {
    if target_is("CARGO_CFG_TARGET_ENV", "msvc") {
        println!("cargo:rustc-link-arg=/IGNORE:{MISSING_PDB_WARNING}");
    }
}

fn target_is(variable: &str, expected: &str) -> bool {
    std::env::var(variable).is_ok_and(|value| value == expected)
}

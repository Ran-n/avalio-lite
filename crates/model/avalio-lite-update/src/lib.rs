/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/07 20:25:34.678835
+ Revised: 	2026/11/30 22:19:15.880083
*/

//! Updating the app from its releases, to the standard every one of the author's apps follows:
//! GitHub and GitLab asked together (`source`, `check`), the BLAKE3 checksum and Ed25519 signature
//! checked before the download is fetched (`signature`, `download`), the running program replaced
//! and restarted (`install`), and an installed copy's uninstall entry kept at its version
//! (`registration`). Asset names and which build this is are in `target`. Only `ui` knows the
//! window. docs/design-decisions.md, "In-app updates", has the reasons.

pub mod check;
pub mod download;
#[cfg(windows)]
pub mod elevated;
pub mod install;
pub mod registration;
pub mod release;
pub mod source;
pub mod target;
#[cfg(feature = "test-support")]
pub mod test_support;
#[cfg(windows)]
pub mod windows;

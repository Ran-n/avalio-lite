/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:06.427040
+ Revised: 	2026/12/24 12:37:06.427040
*/

//! Helpers the updater's tests share.

use std::fs;
use std::path::Path;

use avalio_lite_signature::test_support::version;
use avalio_lite_update::release::{Asset, Release};
use avalio_lite_update::target::Build;
use avalio_lite_update::test_support::releases::TARGET;

pub(crate) const BUILD: Build = Build::Release(TARGET);

pub(crate) fn release(text: &str, names: &[String]) -> Release {
    let assets =
        names.iter().map(|name| Asset { name: name.clone(), url: format!("https://example.org/{name}") }).collect();
    Release { version: version(text), page: "https://example.org/page".into(), assets }
}

pub(crate) fn files_in(folder: &Path) -> Vec<String> {
    fs::read_dir(folder).map_or_else(
        |_| Vec::new(),
        |entries| entries.map(|entry| entry.unwrap().file_name().to_string_lossy().into_owned()).collect(),
    )
}

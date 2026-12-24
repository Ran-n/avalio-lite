/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 16:34:45.999177
+ Revised: 	2026/12/10 11:31:52.568968
*/

//! Reads the workspace's source files for `tests/architecture.rs`.

use std::fs;
use std::path::{Path, PathBuf};

/// Every `.rs` file of every crate in the workspace (`crates/`), as its path from the repository root
/// and its text.
pub fn workspace_rust_files() -> Vec<(String, String)> {
    let root = PathBuf::from(env!("AVALIO_LITE_REPO"));
    let mut files = Vec::new();
    collect(&root, &root.join("crates"), &mut files);
    files
}

fn collect(root: &Path, path: &Path, files: &mut Vec<(String, String)>) {
    // a crate built on its own keeps a target/ folder of generated code
    if path.file_name().is_some_and(|name| name == "target") {
        return;
    }
    if path.is_dir() {
        for entry in fs::read_dir(path).unwrap() {
            collect(root, &entry.unwrap().path(), files);
        }
    } else if path.extension().is_some_and(|e| e == "rs") {
        let relative = path.strip_prefix(root).unwrap().to_string_lossy().replace('\\', "/");
        files.push((relative, fs::read_to_string(path).unwrap()));
    }
}

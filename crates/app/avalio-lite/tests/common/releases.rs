/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:37:34.528811
+ Revised: 	2026/12/24 23:02:11.434937
*/

//! The updater's ports for a test of the window, on releases published by the update crate's `test_support`.

use std::path::PathBuf;

use avalio_lite_signature::test_support::release_key;
use avalio_lite_ui_update::Updates;
use avalio_lite_update::download::Limits;
use avalio_lite_update::source::SharedSource;
use avalio_lite_update::target::Build;
use avalio_lite_update::test_support::releases::{http, replace_scratch};

/// The updater's ports for a test: `sources`, the tests' key, a release build for `TARGET` unless
/// `running` says otherwise, its scratch exe, downloads into `downloads`, the work done at once.
pub fn updates(sources: Vec<SharedSource>, running: Running, downloads: PathBuf) -> Updates {
    updates_on(sources, running, downloads, std::rc::Rc::new(avalio_lite_ui_workspace::worker::InlineWorker))
}

/// Which build the app under test is, the exe it would replace, and whether it checks by itself.
pub struct Running {
    pub build: Build,
    pub exe: Option<PathBuf>,
    pub automatic: bool,
}

/// `updates` with the work on `worker` (the desktop driver's real threads).
pub fn updates_on(
    sources: Vec<SharedSource>,
    running: Running,
    downloads: PathBuf,
    worker: avalio_lite_ui_workspace::worker::SharedWorker,
) -> Updates {
    let Running { build, exe, automatic } = running;
    let bridge = downloads.join("bridge");
    Updates {
        sources,
        http: http(),
        keys: vec![release_key().verifying_key()],
        build,
        exe,
        downloads,
        bridge,
        limits: Limits::default(),
        automatic,
        worker,
        replace: replace_scratch,
    }
}

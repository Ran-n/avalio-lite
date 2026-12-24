/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 00:26:07.486606
+ Revised: 	2026/12/24 23:02:49.436944
*/

//! The update topic of `Message`. Its texts are in `english/update.rs` and `galician/update.rs`.

use avalio_lite_update::download::Progress;
use avalio_lite_update::release::{CheckError, UpdateError};

/// The update texts: the Settings status lines, the banner, and the notes after an update. The
/// variants are named without their `Update` prefix, which the enum's name already gives.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UpdateMessage<'a> {
    /// Settings › Updates: the running version; `target` is the release build's, `None` a build
    /// from source
    Version {
        version: &'a str,
        target: Option<&'a str>,
    },
    /// Settings › Updates on a build from source, which has no update controls
    SourceBuild,
    /// Settings › Updates before the first check of this run
    NotChecked,
    /// the status lines; `time` is when the check ended (14:02)
    UpToDate {
        time: &'a str,
    },
    Available {
        version: &'a str,
        time: &'a str,
    },
    /// newer, but this system's file or its proof is missing from the release
    NoBuild {
        version: &'a str,
    },
    Skipped {
        version: &'a str,
        time: &'a str,
    },
    /// every source failed: each one's name and reason, in order
    CheckFailed {
        reasons: &'a [(String, CheckError)],
    },
    /// the banner: a newer version is out
    Offer {
        version: &'a str,
    },
    /// the banner while the update downloads
    Downloading {
        version: &'a str,
        progress: Option<Progress>,
    },
    /// the banner while the verified download is put in place; for a copy installed for all users
    /// Windows asks for permission meanwhile
    Installing {
        version: &'a str,
    },
    /// a download or install failed; `page` is the release page to download it from by hand
    Failed {
        version: &'a str,
        error: &'a UpdateError,
        page: &'a str,
    },
    /// shown once, after the app was updated
    Updated {
        version: &'a str,
    },
    /// the new version was put in place but couldn't be started as the app closed
    NotRestarted,
    /// the banner: a copy installed for all users, in `location`, was left behind by an update and
    /// its icons still open that old version
    OldCopy {
        location: &'a str,
    },
    /// Remove the old copy couldn't start its uninstaller (or the user said no to Windows)
    OldCopyNotRemoved {
        reason: &'a str,
    },
}

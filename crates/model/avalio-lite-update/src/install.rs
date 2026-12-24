/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/07 20:25:34.606999
+ Revised: 	2026/12/24 23:02:25.404792
*/

//! Putting a verified download in place of the running program, starting the new one, and
//! cleaning up what earlier updates left. Installed and portable copies are the same binary and
//! update the same way; an installed copy then fixes its uninstall entry (`registration`).

use std::fs;
use std::io;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use super::download::{PREFIX, Verified};
use super::release::UpdateError;
use avalio_lite_config::{config_dir_override, debug_override};
use avalio_lite_signature::hashes::{self, Hashes};
use avalio_lite_storage::with_suffix;

/// Debug builds only: the download folder, so tests never write to the real cache.
pub const DIR_VARIABLE: &str = "AVALIO_LITE_UPDATE_DIR";

/// A download file younger than this may be another window's live download: the download limit
/// (30 minutes) plus 10.
pub const LEFTOVER_AGE: Duration = Duration::from_secs(40 * 60);

/// Where downloads go: `<cache dir>\Breren\avalio-lite\updates` (`%LOCALAPPDATA%` on Windows), the
/// debug override, or `updates` in the settings folder of a scratch run, which must leave the real
/// app's downloads alone.
pub fn download_folder() -> PathBuf {
    if let Some(folder) = debug_override(DIR_VARIABLE) {
        return PathBuf::from(folder);
    }
    if let Some(folder) = config_dir_override() {
        return folder.join("updates");
    }
    dirs::cache_dir().unwrap_or_else(std::env::temp_dir).join("Breren").join("avalio-lite").join("updates")
}

/// The folder the updater of 0.6.0 to 0.10.0 left in the temp directory; a scratch run looks for it in
/// its own settings folder instead.
pub fn bridge_folder() -> PathBuf {
    config_dir_override().unwrap_or_else(std::env::temp_dir).join("avalio-lite-update")
}

/// Puts the `verified` download in place of the program at `exe` (read before the swap: once it
/// is replaced, asking Windows where the program is gives the old file's new place). On a failure
/// the program is left as it was, except when the helper with administrator rights hasn't answered in
/// time: then nobody knows, and the download stays, since the helper may be reading it. Waits for
/// Windows' question to be answered, so it never runs on the UI thread.
pub fn replace(exe: &Path, verified: &Verified) -> Result<(), UpdateError> {
    let new = verified.file.as_path();
    // a copy installed for all users: its folder takes administrator rights, which Windows asks for
    #[cfg(windows)]
    let replaced =
        if folder_is_writable(exe) { swap(exe, new) } else { super::elevated::replace_elevated(exe, verified) };
    #[cfg(not(windows))]
    let replaced = swap(exe, new);
    if let Err(error) = &replaced
        && error.kind() == io::ErrorKind::TimedOut
    {
        log::error!("no answer about replacing {}: {error}", exe.display());
        return Err(UpdateError::ReplaceUnknown { path: exe.display().to_string() });
    }
    // the download is no longer needed either way
    if let Err(error) = fs::remove_file(new)
        && error.kind() != io::ErrorKind::NotFound
    {
        log::warn!("couldn't remove {}: {error}", new.display());
    }
    replaced.map_err(|error| {
        log::error!("couldn't replace {}: {error}", exe.display());
        UpdateError::Replace {
            path: exe.display().to_string(),
            denied: error.kind() == io::ErrorKind::PermissionDenied,
        }
    })
}

/// Whether this user can write beside `exe`: a file is made there and deleted. Only "access
/// denied" counts as no; any other failure is left to the swap, which reports it.
#[cfg(windows)]
fn folder_is_writable(exe: &Path) -> bool {
    let probe = with_suffix(exe, ".probe");
    match fs::File::create(&probe) {
        Ok(file) => {
            drop(file);
            if let Err(error) = fs::remove_file(&probe) {
                log::warn!("couldn't remove {}: {error}", probe.display());
            }
            true
        }
        Err(error) => error.kind() != io::ErrorKind::PermissionDenied,
    }
}

/// Windows can't overwrite a running exe, but lets it be renamed: the new program is copied whole
/// beside the old one, the old one moves aside, the new one takes its name, and the old one is
/// deleted after exit. `self_replace::self_replace` isn't used for the swap: it moves the program
/// away and plans its deletion before copying, so a full disk would leave no program at all.
fn swap(exe: &Path, new: &Path) -> io::Result<()> {
    let (staged, aside) = (with_suffix(exe, ".new"), with_suffix(exe, ".old"));
    if let Err(error) = stage(new, &staged).and_then(|()| take_place(exe, &staged, &aside)) {
        if staged.exists() {
            remove(&staged);
        }
        return Err(error);
    }
    // what this can't delete, `clean_leftovers` does at the next start
    if let Err(error) = self_replace::self_delete_at(&aside) {
        log::warn!("{} can't be deleted yet: {error}", aside.display());
    }
    Ok(())
}

/// The helper's swap, run with administrator rights: `new` is copied beside `exe`, the copy is put to
/// `check` (the download folder is the user's to write, so the file there could change at any time),
/// then takes its place. The old program, still running, stays as `<exe>.old` until the next update
/// replaces it: only administrator rights can delete it.
pub fn replace_checked(exe: &Path, new: &Path, check: impl FnOnce(&Hashes) -> io::Result<()>) -> io::Result<()> {
    let (staged, aside) = (with_suffix(exe, ".new"), with_suffix(exe, ".old"));
    // a copy that fails halfway is removed below like a changed one
    let checked = stage(new, &staged).and_then(|()| hashes::of_file(&staged)).and_then(|hashes| check(&hashes));
    if let Err(error) = checked.and_then(|()| take_place(exe, &staged, &aside)) {
        if staged.exists() {
            remove(&staged);
        }
        return Err(error);
    }
    Ok(())
}

/// Copies `new` to `staged`, whole and on the disk.
fn stage(new: &Path, staged: &Path) -> io::Result<()> {
    fs::copy(new, staged)?;
    fs::File::options().write(true).open(staged)?.sync_all()
}

/// Moves the program at `exe` to `aside` and `staged` to `exe`; when the second fails, the program
/// goes back.
fn take_place(exe: &Path, staged: &Path, aside: &Path) -> io::Result<()> {
    fs::rename(exe, aside)?;
    fs::rename(staged, exe).inspect_err(|_| {
        if let Err(error) = fs::rename(aside, exe) {
            log::error!("couldn't put {} back: {error}", exe.display());
        }
    })
}

/// Starts `program` with `arguments` detached from this process (no inherited input or output; on
/// Windows its own process group), so it outlives this one, which is about to exit.
pub fn relaunch(program: &Path, arguments: &[String]) -> io::Result<()> {
    use std::process::{Command, Stdio};
    let mut command = Command::new(program);
    command.args(arguments).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const DETACHED_PROCESS: u32 = 0x0000_0008;
        const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
        command.creation_flags(DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP);
    }
    command.spawn().map(drop)
}

/// Where an earlier update may have left files.
pub struct Leftovers<'a> {
    /// `download_folder`
    pub downloads: &'a Path,
    /// the running program, which `.old` and `.new` files may be next to
    pub exe: Option<&'a Path>,
    /// `bridge_folder`
    pub bridge: &'a Path,
}

/// At start: deletes download files (named with the prefix) in the download folder older than
/// `LEFTOVER_AGE`; other files and folders are left, and one that can't be deleted is logged and
/// skipped. Also `<exe>.old` and `<exe>.new` next to the program, left by a `replace` that couldn't
/// delete them or by the updater of 0.6.0 to 0.10.0, and that updater's folder.
pub fn clean_leftovers(left: &Leftovers, now: SystemTime) {
    if let Ok(entries) = fs::read_dir(left.downloads) {
        for entry in entries.flatten() {
            let path = entry.path();
            let ours = entry.file_name().to_string_lossy().starts_with(PREFIX);
            let old = entry
                .metadata()
                .ok()
                .filter(std::fs::Metadata::is_file)
                .and_then(|metadata| metadata.modified().ok())
                .is_some_and(|modified| now.duration_since(modified).is_ok_and(|age| age > LEFTOVER_AGE));
            if ours && old {
                remove(&path);
            }
        }
    }
    if let Some(exe) = left.exe {
        for file in [with_suffix(exe, ".old"), with_suffix(exe, ".new")] {
            if file.is_file() {
                remove(&file);
            }
        }
    }
    if left.bridge.is_dir()
        && let Err(error) = fs::remove_dir_all(left.bridge)
    {
        log::warn!("couldn't remove {} left by an earlier update: {error}", left.bridge.display());
    }
}

fn remove(path: &Path) {
    match fs::remove_file(path) {
        Ok(()) => log::info!("removed {} left by an earlier update", path.display()),
        // a copy installed for all users: the next update, with administrator rights, replaces it
        Err(error) if error.kind() == io::ErrorKind::PermissionDenied => {
            log::info!("{} stays until the next update: {error}", path.display());
        }
        Err(error) => log::warn!("couldn't remove {}: {error}", path.display()),
    }
}

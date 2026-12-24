/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 22:32:30.812932
+ Revised: 	2026/12/24 23:02:29.421968
*/

//! Moving files safely: copied, checked and only then removed, never over an existing one, and the path
//! helpers the other platform crates share (`with_suffix`, `ensure_parent`); `instance` keeps two copies of the app off the same settings. Which files move is decided in
//! the app state's `locations`. With the `test-support` feature (tests and the desktop test driver only):
//! `personal`, the guard against personal data on screen, and `test_support`, the tests' file helpers.

pub mod instance;
#[cfg(feature = "test-support")]
pub mod personal;
#[cfg(feature = "test-support")]
pub mod test_support;

use std::fs;
use std::path::{Path, PathBuf};

use avalio_lite_error::{AppError, Result, io_at};

/// Moves a file, also across drives: copy, check the copy, then delete the original. When any
/// step fails the copy is removed again, so `destination` is left as it was, and the original is
/// only deleted once a complete copy exists.
pub fn move_file(source: &Path, destination: &Path) -> Result<()> {
    if !source.is_file() {
        return Err(AppError::NotFound(source.to_path_buf()));
    }
    if destination.exists() {
        return Err(AppError::AlreadyExists(destination.to_path_buf()));
    }
    ensure_parent(destination)?;
    // `destination` did not exist a moment ago, so whatever is there after a failure is this
    // copy: a partial one, or a complete one of an original that couldn't be deleted. Either way
    // it goes, so the move failed as a whole and can simply be tried again.
    let moved = copy_complete(source, destination).and_then(|()| fs::remove_file(source).map_err(io_at(source)));
    if moved.is_err()
        && let Err(removal) = fs::remove_file(destination)
        && removal.kind() != std::io::ErrorKind::NotFound
    {
        log::error!("could not remove the copy {}: {removal}", destination.display());
    }
    moved
}

/// Copies `source` to `destination` and checks the copy is whole and on the disk, since the caller
/// deletes the original next.
fn copy_complete(source: &Path, destination: &Path) -> Result<()> {
    let expected = fs::metadata(source).map_err(io_at(source))?.len();
    fs::copy(source, destination).map_err(io_at(destination))?;
    fs::File::options().write(true).open(destination).and_then(|copy| copy.sync_all()).map_err(io_at(destination))?;
    let copied = fs::metadata(destination).map_err(io_at(destination))?.len();
    if copied != expected {
        let reason = format!("the copy has {copied} bytes, the original {expected}");
        return Err(io_at(destination)(std::io::Error::other(reason)));
    }
    Ok(())
}

/// Creates the folder a file at `path` goes in, unless it has none (a drive root, an empty path).
pub fn ensure_parent(path: &Path) -> Result<()> {
    match path.parent() {
        Some(dir) => fs::create_dir_all(dir).map_err(io_at(dir)),
        None => Ok(()),
    }
}

/// True when both paths name the same location, even if spelled differently.
pub fn same_location(first: &Path, second: &Path) -> bool {
    match (fs::canonicalize(first), fs::canonicalize(second)) {
        (Ok(first), Ok(second)) => first == second,
        _ => first == second,
    }
}

/// Writes `bytes` to a new `path` and waits until they are on the disk, so a power cut after it is moved
/// into place can't leave an empty file there.
pub fn write_flushed(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let mut file = fs::File::create(path)?;
    std::io::Write::write_all(&mut file, bytes)?;
    file.sync_all()
}

/// Lets a file be written to. A copy of a read-only file is read-only too on Windows.
pub fn make_writable(path: &Path) -> std::io::Result<()> {
    let mut permissions = fs::metadata(path)?.permissions();
    if !permissions.readonly() {
        return Ok(());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        permissions.set_mode(permissions.mode() | 0o200);
    }
    #[cfg(not(unix))]
    #[expect(clippy::permissions_set_readonly_false, reason = "it opens the file to everyone only on Unix")]
    permissions.set_readonly(false);
    fs::set_permissions(path, permissions)
}

/// Added to a file's name while it is being written, before it takes its place.
const PARTIAL_SUFFIX: &str = ".partial";

/// Where a file is written before it is moved over `path`, so a failure never leaves half a
/// file there: `1A.xlsx` gives `1A.xlsx.partial`.
pub fn partial_path(path: &Path) -> PathBuf {
    with_suffix(path, PARTIAL_SUFFIX)
}

/// `path` with `suffix` added to its file name: `a.db` and `.partial` give `a.db.partial`.
pub fn with_suffix(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

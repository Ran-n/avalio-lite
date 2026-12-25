/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 22:03:30.230376
+ Revised: 	2026/12/25 03:49:58.741952
*/

//! What needs administrator rights, for a copy installed for all users (`C:\Program Files\...`),
//! whose folder this user can't write to: putting an update in place, and running an old copy's
//! uninstaller. Windows asks first (UAC). The update is put in place by this program itself, run
//! again with `REPLACE_ARGUMENT`. Any program can start it so, and the user then sees avalio lite's
//! own name in Windows' question, so the helper trusts nothing it is given: it replaces only itself,
//! and only with a newer version signed by a release key.

use std::fs;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::process::ExitCode;
use std::time::Duration;

use ed25519_dalek::VerifyingKey;

use avalio_lite_signature::minisign::{self, Parsed};
use avalio_lite_signature::{CONTEXT, trusted_keys};
use avalio_lite_storage::{self as storage, with_suffix};
use avalio_lite_windows::elevation::{ERROR_CANCELLED, run_as_administrator};

use super::download::{PREFIX, Verified};
use super::install::replace_checked;
use super::registration::{self, Record};
use super::source::PROOF_LIMIT;
use super::target::{Build, current_version, this_build};
use super::windows::UninstallEntry;

/// The first argument that makes the program the helper with administrator rights:
/// `--replace-installed <download>`, with the download's signature in `<download>.minisig`.
pub const REPLACE_ARGUMENT: &str = "--replace-installed";

/// How long the app waits for the helper, Windows' question included.
const HELPER_WAIT: Duration = Duration::from_secs(5 * 60);

/// The helper's exit codes: done; nothing replaced; replaced, but the uninstall entry wasn't updated.
/// Never 2, which programs give for arguments they can't read.
pub const DONE: u8 = 0;
pub const FAILED: u8 = 1;
pub const ENTRY_NOT_UPDATED: u8 = 3;
/// Nothing to do: the program there is as new as the update, or newer. Another user of this computer
/// updated the copy they share while this one had it open.
pub const ALREADY_THERE: u8 = 4;

/// Starts `file` with `parameters` and administrator rights. With `wait`, waits for it and gives
/// its exit code; Windows' question answered no is `PermissionDenied`.
fn run_elevated(file: &Path, parameters: &str, wait: Option<Duration>) -> io::Result<Option<u32>> {
    run_as_administrator(file, parameters, wait).map_err(launch_error)
}

/// Puts the `verified` download in place of `exe` through the helper with administrator rights, which
/// checks the signature written beside it for itself. `TimedOut` when the helper hasn't ended in
/// `HELPER_WAIT`: it may still be at work, so its files stay.
pub fn replace_elevated(exe: &Path, verified: &Verified) -> io::Result<()> {
    let signature = signature_beside(&verified.file);
    fs::write(&signature, &verified.signature)?;
    let parameters = format!("{REPLACE_ARGUMENT} \"{}\"", verified.file.display());
    log::info!("{} can't be written to; asking for administrator rights", exe.display());
    let outcome = run_elevated(exe, &parameters, Some(HELPER_WAIT)).and_then(helper_outcome);
    let unfinished = outcome.as_ref().is_err_and(|error| error.kind() == io::ErrorKind::TimedOut);
    if !unfinished && let Err(error) = fs::remove_file(&signature) {
        log::warn!("couldn't remove {}: {error}", signature.display());
    }
    outcome
}

/// Where the helper looks for a download's signature.
fn signature_beside(download: &Path) -> PathBuf {
    with_suffix(download, ".minisig")
}

/// What starting a program with administrator rights failing means: the user saying no to
/// Windows' question is `PermissionDenied` (the updater's "no permission"); anything else is as is.
pub fn launch_error(error: io::Error) -> io::Error {
    if error.raw_os_error() == Some(ERROR_CANCELLED) { io::Error::from(io::ErrorKind::PermissionDenied) } else { error }
}

/// What the helper's exit code (`None`: none could be read) means for the update.
pub fn helper_outcome(code: Option<u32>) -> io::Result<()> {
    match code.map(u8::try_from) {
        Some(Ok(DONE)) => Ok(()),
        Some(Ok(ENTRY_NOT_UPDATED)) => {
            log::warn!("replaced, but the all-users uninstall entry wasn't updated");
            Ok(())
        }
        Some(Ok(ALREADY_THERE)) => {
            log::info!("the program there is as new already");
            Ok(())
        }
        Some(_) => Err(io::Error::other(format!(
            "the helper with administrator rights failed (exit code {})",
            code.unwrap_or_default()
        ))),
        None => Err(io::Error::other("the helper with administrator rights gave no exit code")),
    }
}

/// The helper as `main` runs it, from its arguments after `REPLACE_ARGUMENT`.
pub fn run_replace_helper(arguments: &[String]) -> ExitCode {
    ExitCode::from(Trusted::this_program().map_or(FAILED, |trusted| replace_helper(&trusted, arguments)))
}

/// What the helper goes by, none of it from its arguments: the program it is, and the keys built in.
pub struct Trusted {
    /// the program to replace: the helper itself
    pub exe: PathBuf,
    pub build: Build,
    /// only a newer version than this one goes in
    pub current: semver::Version,
    pub keys: Vec<VerifyingKey>,
}

impl Trusted {
    fn this_program() -> io::Result<Self> {
        let keys = trusted_keys().map_err(io::Error::other)?;
        Ok(Self { exe: std::env::current_exe()?, build: this_build(), current: current_version(), keys })
    }
}

/// The helper's work: `DONE`, `FAILED`, `ENTRY_NOT_UPDATED` or `ALREADY_THERE`. It has no window and no log: what
/// went wrong is its exit code, which the app logs.
pub fn replace_helper(trusted: &Trusted, arguments: &[String]) -> u8 {
    let download = match arguments {
        [download] => Path::new(download),
        // 0.13.1 to 0.17.0 say which program to replace, the download and its hash. This newer helper is that
        // program already, and `DONE` is the answer they know: they start it, and that is the update.
        [program, _, _] if storage::same_location(Path::new(program), &trusted.exe) => return DONE,
        _ => return FAILED,
    };
    let version = match replace_signed(trusted, download) {
        Ok(version) => version,
        Err(error) if error.kind() == io::ErrorKind::AlreadyExists => return ALREADY_THERE,
        Err(_) => return FAILED,
    };
    if update_all_users_entry(&trusted.exe, &version).is_ok() { DONE } else { ENTRY_NOT_UPDATED }
}

/// Puts `download` in place of the trusted program and returns its version, once everything about it
/// holds: a plain file named as a download, a signature beside it by a trusted key, whose statement
/// names this build's file and a newer version, and the bytes that go in matching both the signed hash and
/// the signature.
pub fn replace_signed(trusted: &Trusted, download: &Path) -> io::Result<semver::Version> {
    refuse_unless_plain_download(download)?;
    let signature = read_signature(&signature_beside(download))?;
    let statement = Statement::read(&signature.trusted_comment).ok_or_else(|| refused("no release statement"))?;
    if statement.version <= trusted.current {
        return Err(io::Error::new(io::ErrorKind::AlreadyExists, "refused: not a newer version"));
    }
    if trusted.build.asset_name(&statement.version).as_deref() != Some(statement.file.as_str()) {
        return Err(refused("not this build's file"));
    }
    let key = minisign::accept(&trusted.keys, &signature, &signature.trusted_comment).map_err(io::Error::other)?;
    replace_checked(&trusted.exe, download, |copy| {
        if copy.blake3 != statement.blake3 {
            return Err(refused("not the signed file"));
        }
        minisign::check_file(&key, &signature, &copy.blake2b).map_err(io::Error::other)
    })?;
    Ok(statement.version)
}

fn refused(why: &str) -> io::Error {
    io::Error::other(format!("refused: {why}"))
}

/// Refuses a download that isn't a file of the updater's name, directly in a real folder: a link could
/// have an administrator read or copy something else.
fn refuse_unless_plain_download(download: &Path) -> io::Result<()> {
    let named = download.file_name().is_some_and(|name| name.to_string_lossy().starts_with(PREFIX));
    let folder = download.parent().ok_or_else(|| refused("no folder"))?;
    if named && plain(download)?.is_file() && plain(folder)?.is_dir() {
        Ok(())
    } else {
        Err(refused("not a download of the updater"))
    }
}

/// What is at `path` itself, refused when it is a link of any kind (a reparse point).
fn plain(path: &Path) -> io::Result<fs::Metadata> {
    use std::os::windows::fs::MetadataExt;
    const REPARSE_POINT: u32 = 0x400;
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_attributes() & REPARSE_POINT == 0 { Ok(metadata) } else { Err(refused("a link")) }
}

fn read_signature(path: &Path) -> io::Result<Parsed> {
    plain(path)?;
    let mut text = String::new();
    fs::File::open(path)?.take(PROOF_LIMIT).read_to_string(&mut text)?;
    minisign::parse(&text).map_err(io::Error::other)
}

/// What a release file's signature states (`minisign::trusted_comment`).
struct Statement {
    version: semver::Version,
    file: String,
    blake3: String,
}

impl Statement {
    /// `None` when `comment` isn't exactly a statement as the release tool writes it.
    fn read(comment: &str) -> Option<Self> {
        let rest = comment.strip_prefix(CONTEXT)?.strip_prefix(" version:")?;
        let (version, rest) = rest.split_once(" file:")?;
        let (file, blake3) = rest.split_once(" blake3:")?;
        let version = semver::Version::parse(version).ok()?;
        let same = minisign::trusted_comment(&version, file, blake3) == comment;
        same.then(|| Self { version, file: file.to_owned(), blake3: blake3.to_owned() })
    }
}

/// Brings the all-users uninstall entry to `version`, now at `exe`. The version is the signed one: the
/// new program is never run with administrator rights to ask it.
fn update_all_users_entry(exe: &Path, version: &semver::Version) -> io::Result<()> {
    let folder = exe.parent().ok_or_else(|| io::Error::other("the program has no folder"))?;
    let mut entry = UninstallEntry::all_users();
    if entry.text("InstallLocation").is_none() {
        return Ok(());
    }
    registration::bring_up_to_date(&mut entry, folder, version).map(drop)
}

/// Starts `uninstaller` (an old all-users copy's) with administrator rights, silently but with its
/// progress window. It leaves the user's data, which is never in the program's folder. `Err` when
/// it couldn't be started or the user said no.
pub fn run_elevated_uninstaller(uninstaller: &Path) -> io::Result<()> {
    run_elevated(uninstaller, "/SILENT /SUPPRESSMSGBOXES /NORESTART", None).map(drop)
}

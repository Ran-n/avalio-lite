/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 22:03:30.230376
+ Revised: 	2026/12/01 15:41:37.765255
*/

//! What needs administrator rights, for a copy installed for all users (`C:\Program Files\...`),
//! whose folder this user can't write to: putting an update in place, and running an old copy's
//! uninstaller. Windows asks first (UAC). The update is put in place by this program itself, run
//! again with `REPLACE_ARGUMENT`: it checks the download against the hash the app verified, swaps
//! it in, and brings the all-users uninstall entry to the new version.

use std::io;
use std::path::Path;
use std::process::ExitCode;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

use super::install::replace_checked;
use super::registration::{self, Record};
use super::signature::hashes;
use super::windows::UninstallEntry;

/// The first argument that makes the program the helper with administrator rights:
/// `--replace-installed <exe> <download> <blake3>`.
pub const REPLACE_ARGUMENT: &str = "--replace-installed";

/// How long the app waits for the helper, Windows' question included.
const HELPER_WAIT: Duration = Duration::from_secs(5 * 60);

/// The helper's exit codes: done; nothing replaced; replaced, but the uninstall entry wasn't updated.
pub const DONE: u8 = 0;
pub const FAILED: u8 = 1;
pub const ENTRY_NOT_UPDATED: u8 = 2;

/// Windows' `ERROR_CANCELLED`: the user said no to its question.
const ERROR_CANCELLED: i32 = 1223;

fn wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(Some(0)).collect()
}

/// Starts `file` with `parameters` and administrator rights. With `wait`, waits for it and gives
/// its exit code; Windows' question answered no is `PermissionDenied`.
fn run_elevated(file: &Path, parameters: &str, wait: Option<Duration>) -> io::Result<Option<u32>> {
    let (verb, file, parameters) = (wide("runas"), wide(&file.to_string_lossy()), wide(parameters));
    // FLAG_NO_UI: a failure is the app's to report, never a Windows message box (the UAC question still shows)
    let mask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI | if wait.is_some() { SEE_MASK_NOCLOSEPROCESS } else { 0 };
    // SAFETY: a zeroed structure is valid for every field: null pointers and zero numbers.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
    info.fMask = mask;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ptr();
    info.nShow = if wait.is_some() { SW_HIDE } else { SW_SHOWNORMAL };
    // SAFETY: the structure is filled in above and the strings it points to outlive the call.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        return Err(launch_error(io::Error::last_os_error()));
    }
    let Some(wait) = wait else { return Ok(None) };
    let process = info.hProcess;
    let millis = u32::try_from(wait.as_millis()).unwrap_or(u32::MAX);
    // SAFETY: the process handle asked for with SEE_MASK_NOCLOSEPROCESS, closed below.
    let waited = unsafe { WaitForSingleObject(process, millis) };
    let mut code = 0u32;
    // SAFETY: the same handle, and a number to write the exit code to.
    let read = waited == WAIT_OBJECT_0 && unsafe { GetExitCodeProcess(process, &mut code) } != 0;
    // SAFETY: the handle is ours to close.
    unsafe { CloseHandle(process) };
    if read { Ok(Some(code)) } else { Err(io::Error::new(io::ErrorKind::TimedOut, "the helper didn't finish")) }
}

/// Puts the verified `new` in place of `exe` through the helper with administrator rights.
pub fn replace_elevated(exe: &Path, new: &Path) -> io::Result<()> {
    let hash = hashes::of_file(new)?.blake3;
    let parameters = format!("{REPLACE_ARGUMENT} \"{}\" \"{}\" {hash}", exe.display(), new.display());
    log::info!(target: "avalio_lite::update", "{} can't be written to; asking for administrator rights", exe.display());
    helper_outcome(run_elevated(exe, &parameters, Some(HELPER_WAIT))?)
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
            log::warn!(target: "avalio_lite::update", "replaced, but the all-users uninstall entry wasn't updated");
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
    ExitCode::from(replace_helper(arguments))
}

/// The helper's work: `DONE`, `FAILED` or `ENTRY_NOT_UPDATED`. It has no window and no log: what
/// went wrong is its exit code, which the app logs.
pub fn replace_helper(arguments: &[String]) -> u8 {
    let [exe, new, hash] = arguments else { return FAILED };
    let exe = Path::new(exe);
    if replace_checked(exe, Path::new(new), hash).is_err() {
        return FAILED;
    }
    if update_all_users_entry(exe).is_ok() { DONE } else { ENTRY_NOT_UPDATED }
}

/// The version a program's `--version` printed: its last word (`avalio-lite 0.13.1`).
pub fn version_in(printed: &str) -> Option<semver::Version> {
    printed.split_whitespace().last().and_then(|word| semver::Version::parse(word).ok())
}

/// Brings the all-users uninstall entry to the version now at `exe`, read from its `--version`.
fn update_all_users_entry(exe: &Path) -> io::Result<()> {
    let output = std::process::Command::new(exe).arg("--version").output()?;
    let printed = String::from_utf8_lossy(&output.stdout);
    let version = version_in(&printed).ok_or_else(|| io::Error::other(format!("no version in {printed:?}")))?;
    let folder = exe.parent().ok_or_else(|| io::Error::other("the program has no folder"))?;
    let mut entry = UninstallEntry::all_users();
    if entry.text("InstallLocation").is_none() {
        return Ok(());
    }
    registration::bring_up_to_date(&mut entry, folder, &version).map(drop)
}

/// Starts `uninstaller` (an old all-users copy's) with administrator rights, silently but with its
/// progress window. It leaves the user's data, which is never in the program's folder. `Err` when
/// it couldn't be started or the user said no.
pub fn run_elevated_uninstaller(uninstaller: &Path) -> io::Result<()> {
    run_elevated(uninstaller, "/SILENT /SUPPRESSMSGBOXES /NORESTART", None).map(drop)
}

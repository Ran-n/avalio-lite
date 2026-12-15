/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.408626
+ Revised: 	2026/12/10 11:31:38.408626
*/

//! Starting a program with administrator rights: Windows asks the user first (UAC).

use std::io;
use std::path::Path;
use std::time::Duration;

use windows_sys::Win32::Foundation::{CloseHandle, WAIT_OBJECT_0};
use windows_sys::Win32::System::Threading::{GetExitCodeProcess, WaitForSingleObject};
use windows_sys::Win32::UI::Shell::{
    SEE_MASK_FLAG_NO_UI, SEE_MASK_NOASYNC, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW, ShellExecuteExW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{SW_HIDE, SW_SHOWNORMAL};

use crate::wide;

/// Windows' `ERROR_CANCELLED`, the error of [`run_as_administrator`] when the user said no to its
/// question.
pub const ERROR_CANCELLED: i32 = 1223;

/// Starts `file` with `parameters` and administrator rights. With `wait`, it runs hidden and this
/// waits for it, at most that long, and gives its exit code; without, it shows normally and this
/// returns at once. A failure to start is Windows' own error (`ERROR_CANCELLED` when the user said
/// no); a wait that ran out, or an exit code that can't be read, is `TimedOut`.
pub fn run_as_administrator(file: &Path, parameters: &str, wait: Option<Duration>) -> io::Result<Option<u32>> {
    let (verb, file, parameters) = (wide("runas"), wide(&file.to_string_lossy()), wide(parameters));
    // FLAG_NO_UI: a failure is the app's to report, never a Windows message box (the UAC question still shows)
    let mask = SEE_MASK_NOASYNC | SEE_MASK_FLAG_NO_UI | if wait.is_some() { SEE_MASK_NOCLOSEPROCESS } else { 0 };
    // SAFETY: a zeroed structure is valid for every field: null pointers and zero numbers.
    let mut info: SHELLEXECUTEINFOW = unsafe { std::mem::zeroed() };
    info.cbSize = u32::try_from(std::mem::size_of::<SHELLEXECUTEINFOW>()).unwrap_or(u32::MAX);
    info.fMask = mask;
    info.lpVerb = verb.as_ptr();
    info.lpFile = file.as_ptr();
    info.lpParameters = parameters.as_ptr();
    info.nShow = if wait.is_some() { SW_HIDE } else { SW_SHOWNORMAL };
    // SAFETY: the structure is filled in above and the strings it points to outlive the call.
    if unsafe { ShellExecuteExW(&mut info) } == 0 {
        return Err(io::Error::last_os_error());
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
    if read { Ok(Some(code)) } else { Err(io::Error::new(io::ErrorKind::TimedOut, "the program didn't finish")) }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/10 11:31:38.685891
+ Revised: 	2026/12/10 11:31:38.685891
*/

//! Opening a file or link with its default program, and reaching the terminal a windowed program was
//! started from.

use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole, GetStdHandle, STD_OUTPUT_HANDLE};
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::wide;

/// Asks Windows to open `target` (a file, a folder or a link) with its default program. `Err` holds
/// ShellExecuteW's own answer, a code of 32 or less.
pub fn open_with_default_program(target: &str) -> Result<(), isize> {
    let (verb, target) = (wide("open"), wide(target));
    let (none, null) = (std::ptr::null_mut(), std::ptr::null());
    // SAFETY: two NUL-terminated UTF-16 strings that outlive the call; no owner window.
    let code = unsafe { ShellExecuteW(none, verb.as_ptr(), target.as_ptr(), null, null, SW_SHOWNORMAL) } as isize;
    shell_outcome(code)
}

/// ShellExecuteW reports success with a value above 32, and an error code otherwise.
pub fn shell_outcome(code: isize) -> Result<(), isize> {
    if code > 32 { Ok(()) } else { Err(code) }
}

/// When this process has no output to write to (a windowed program started from a terminal, not
/// piped), attaches it to the terminal of the process that started it. Nothing happens when there is
/// none.
pub fn attach_to_parent_terminal() {
    // SAFETY: plain calls with constants; a failed attach only means there is no terminal.
    unsafe {
        if GetStdHandle(STD_OUTPUT_HANDLE).is_null() {
            AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::shell_outcome;

    #[test]
    fn only_an_answer_above_32_means_the_target_opened() {
        assert_eq!(shell_outcome(33), Ok(()));
        assert_eq!(shell_outcome(32), Err(32));
        assert_eq!(shell_outcome(2), Err(2));
    }
}

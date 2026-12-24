/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 17:41:58.862962
+ Revised: 	2026/12/24 23:02:10.643104
*/

//! For tests/update/: replaces its own binary with the file named by its first argument, as the
//! updater does, and exits. The test runs a scratch copy of it, never anything it can't lose.

fn main() -> std::process::ExitCode {
    let Some(new) = std::env::args().nth(1) else { return std::process::ExitCode::FAILURE };
    let exe = std::env::current_exe().expect("the program knows where it is");
    let file = std::path::PathBuf::from(new);
    // the plain swap has no use for the signature, which is for the helper with administrator rights
    let verified = avalio_lite_update::download::Verified { file, signature: String::new() };
    match avalio_lite_update::install::replace(&exe, &verified) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

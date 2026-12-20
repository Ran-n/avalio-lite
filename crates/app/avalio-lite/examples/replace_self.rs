/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/15 17:41:58.862962
+ Revised: 	2026/12/21 00:42:18.320666
*/

//! For tests/update/: replaces its own binary with the file named by its first argument, as the
//! updater does, and exits. The test runs a scratch copy of it, never anything it can't lose.

fn main() -> std::process::ExitCode {
    let Some(new) = std::env::args().nth(1) else { return std::process::ExitCode::FAILURE };
    let exe = std::env::current_exe().expect("the program knows where it is");
    let file = std::path::PathBuf::from(new);
    // the plain swap checks no hash; one the tests make unreadable must still reach the swap, which reports it
    let blake3 = avalio_lite::update::signature::hashes::of_file(&file).map(|hashes| hashes.blake3).unwrap_or_default();
    match avalio_lite::update::install::replace(&exe, &avalio_lite::update::download::Verified { file, blake3 }) {
        Ok(()) => std::process::ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{error}");
            std::process::ExitCode::FAILURE
        }
    }
}

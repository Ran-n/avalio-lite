/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:09:12.379287
+ Revised: 	2026/12/25 17:08:46.526122
*/

//! One running app per settings folder. Each running copy keeps the settings in memory and writes the whole
//! file, so with two open, one could point the settings back at a database the other had moved. The first
//! holds a lock file for as long as it runs, which the system frees however it ends; a file beside it says
//! which process that is, for the second to bring its window forward.

use std::fs::{File, OpenOptions, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

const LOCK_FILE_NAME: &str = "avalio-lite.lock";
const PROCESS_FILE_NAME: &str = "avalio-lite.pid";

/// What came of asking to be the one running app of a settings folder.
#[derive(Debug)]
pub enum Claim {
    First(Held),
    /// another process is, this one when it could be told
    Taken(Option<u32>),
}

/// The settings folder is this process's until this is dropped.
#[derive(Debug)]
pub struct Held {
    process_file: PathBuf,
    /// closed, and so freed, after the process file is gone
    _lock: File,
}

/// Claims the settings folder `dir`, making it if needed. An error means locks don't work there (some network
/// folders), so nothing is known about other copies.
pub fn claim(dir: &Path) -> io::Result<Claim> {
    std::fs::create_dir_all(dir)?;
    let process_file = dir.join(PROCESS_FILE_NAME);
    let lock = OpenOptions::new().create(true).truncate(false).write(true).open(dir.join(LOCK_FILE_NAME))?;
    match lock.try_lock() {
        Ok(()) => {
            // the lock is what counts: without this file a second copy only can't find the window
            if let Err(error) = std::fs::write(&process_file, std::process::id().to_string()) {
                log::warn!("could not write {}: {error}", process_file.display());
            }
            Ok(Claim::First(Held { process_file, _lock: lock }))
        }
        Err(TryLockError::WouldBlock) => {
            let process = std::fs::read_to_string(&process_file).ok();
            Ok(Claim::Taken(process.and_then(|text| text.trim().parse().ok())))
        }
        Err(TryLockError::Error(error)) => Err(error),
    }
}

impl Drop for Held {
    fn drop(&mut self) {
        if let Err(error) = std::fs::remove_file(&self.process_file)
            && error.kind() != io::ErrorKind::NotFound
        {
            log::warn!("could not remove {}: {error}", self.process_file.display());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{Claim, claim};

    #[test]
    fn a_folder_is_one_copys_until_it_ends() {
        let dir = tempfile::tempdir().unwrap();
        let settings = dir.path().join("settings");
        let first = claim(&settings).unwrap();
        assert!(matches!(first, Claim::First(_)));
        let own = std::process::id();
        assert!(matches!(claim(&settings).unwrap(), Claim::Taken(Some(process)) if process == own));
        assert!(matches!(claim(&dir.path().join("other")).unwrap(), Claim::First(_)), "another folder is free");
        drop(first);
        assert!(!settings.join(super::PROCESS_FILE_NAME).exists());
        assert!(matches!(claim(&settings).unwrap(), Claim::First(_)), "free again");
    }

    #[test]
    fn a_process_file_that_cannot_be_written_still_leaves_the_folder_claimed() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join(super::PROCESS_FILE_NAME)).unwrap();
        let first = claim(dir.path()).unwrap();
        assert!(matches!(first, Claim::First(_)));
        assert!(matches!(claim(dir.path()).unwrap(), Claim::Taken(None)));
    }

    #[test]
    fn a_process_file_that_says_nothing_still_means_taken() {
        let dir = tempfile::tempdir().unwrap();
        let _first = claim(dir.path()).unwrap();
        std::fs::write(dir.path().join(super::PROCESS_FILE_NAME), "?").unwrap();
        assert!(matches!(claim(dir.path()).unwrap(), Claim::Taken(None)));
    }

    #[test]
    fn a_folder_is_free_again_though_its_process_file_went_first() {
        let dir = tempfile::tempdir().unwrap();
        let Claim::First(held) = claim(dir.path()).unwrap() else { panic!("nobody else has it") };
        std::fs::remove_file(&held.process_file).unwrap();
        drop(held);
        assert!(matches!(claim(dir.path()).unwrap(), Claim::First(_)));
    }
}

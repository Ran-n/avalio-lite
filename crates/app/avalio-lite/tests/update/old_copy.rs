/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 21:43:28.007065
+ Revised: 	2026/11/30 21:43:28.007065
*/

//! An all-users copy left behind: the installers of 0.11.0 to 0.13.0 couldn't upgrade one (Inno
//! ignored UsePreviousPrivileges without the install-mode dialog), so they put a per-user copy
//! beside it, whose icons kept opening the old version. This user's installed copy finds it;
//! nothing else does.

use crate::install::{FakeRecord, installed_at};
use avalio_lite::update::registration::{OldCopy, Value, old_all_users_copy};
use std::path::{Path, PathBuf};

const PER_USER: &str = r"C:\Users\a\AppData\Local\Programs\avalio-lite";
const ALL_USERS: &str = r"C:\Program Files\avalio-lite";

/// The all-users record as the installer of 0.9.1 left it: its folder and its quoted uninstaller.
fn all_users_at(folder: &str) -> FakeRecord {
    let mut record = installed_at(folder);
    record.values.insert("UninstallString".into(), Value::Text(format!("\"{folder}\\unins000.exe\"")));
    record
}

#[test]
fn regression_the_per_user_copy_finds_the_all_users_copy_it_left_behind() {
    let found = old_all_users_copy(&installed_at(PER_USER), &all_users_at(ALL_USERS), Path::new(PER_USER));
    assert_eq!(
        found,
        Some(OldCopy {
            location: PathBuf::from(ALL_USERS),
            uninstaller: PathBuf::from(format!(r"{ALL_USERS}\unins000.exe")),
        }),
        "the folder without its trailing \\, the uninstaller without its quotes"
    );
}

#[test]
fn a_portable_copy_or_the_all_users_copy_itself_finds_none() {
    let all_users = all_users_at(ALL_USERS);
    // a portable copy: this user's record is another folder's
    assert_eq!(old_all_users_copy(&installed_at(PER_USER), &all_users, Path::new(r"D:\USB")), None);
    // the all-users copy running, with or without a per-user copy elsewhere
    assert_eq!(old_all_users_copy(&FakeRecord::default(), &all_users, Path::new(ALL_USERS)), None);
    assert_eq!(old_all_users_copy(&installed_at(PER_USER), &all_users, Path::new(ALL_USERS)), None);
}

#[test]
fn no_all_users_record_or_one_for_this_folder_or_without_an_uninstaller_finds_none() {
    let own = installed_at(PER_USER);
    let here = Path::new(PER_USER);
    assert_eq!(old_all_users_copy(&own, &FakeRecord::default(), here), None, "nothing installed for all users");
    assert_eq!(old_all_users_copy(&own, &all_users_at(&PER_USER.to_uppercase()), here), None, "the same folder");
    assert_eq!(old_all_users_copy(&own, &installed_at(ALL_USERS), here), None, "no uninstaller to run");
    let mut blank = all_users_at(ALL_USERS);
    blank.values.insert("UninstallString".into(), Value::Text("\"\"".into()));
    assert_eq!(old_all_users_copy(&own, &blank, here), None, "an empty uninstaller");
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 21:43:28.007065
+ Revised: 	2026/12/24 23:02:27.673626
*/

//! An all-users copy left behind: the installers of 0.11.0 to 0.13.0 couldn't upgrade one (Inno
//! ignored UsePreviousPrivileges without the install-mode dialog), so they put a per-user copy
//! beside it, whose icons kept opening the old version. This user's installed copy finds it;
//! nothing else does.

use crate::install::{FakeRecord, installed_at};
use avalio_lite_signature::test_support::version;
use avalio_lite_update::registration::{OldCopy, Value, old_all_users_copy};
use std::path::{Path, PathBuf};

const PER_USER: &str = r"C:\Users\a\AppData\Local\Programs\avalio-lite";
const ALL_USERS: &str = r"C:\Program Files\avalio-lite";

/// The all-users record as the installer of 0.9.1 left it: its folder and its quoted uninstaller.
fn all_users_at(folder: &str) -> FakeRecord {
    let mut record = installed_at(folder);
    record.values.insert("UninstallString".into(), Value::Text(format!("\"{folder}\\unins000.exe\"")));
    record
}

/// What this version, running in `folder`, finds.
fn left_behind(own: &FakeRecord, all_users: &FakeRecord, folder: &Path) -> Option<OldCopy> {
    old_all_users_copy(own, all_users, (folder, &version("0.18.0")))
}

#[test]
fn regression_the_per_user_copy_finds_the_all_users_copy_it_left_behind() {
    let found = left_behind(&installed_at(PER_USER), &all_users_at(ALL_USERS), Path::new(PER_USER));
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
    assert_eq!(left_behind(&installed_at(PER_USER), &all_users, Path::new(r"D:\USB")), None);
    // the all-users copy running, with or without a per-user copy elsewhere
    assert_eq!(left_behind(&FakeRecord::default(), &all_users, Path::new(ALL_USERS)), None);
    assert_eq!(left_behind(&installed_at(PER_USER), &all_users, Path::new(ALL_USERS)), None);
}

#[test]
fn no_all_users_record_or_one_for_this_folder_or_without_an_uninstaller_finds_none() {
    let own = installed_at(PER_USER);
    let here = Path::new(PER_USER);
    assert_eq!(left_behind(&own, &FakeRecord::default(), here), None, "nothing installed for all users");
    assert_eq!(left_behind(&own, &all_users_at(&PER_USER.to_uppercase()), here), None, "the same folder");
    assert_eq!(left_behind(&own, &installed_at(ALL_USERS), here), None, "no uninstaller to run");
    let mut blank = all_users_at(ALL_USERS);
    blank.values.insert("UninstallString".into(), Value::Text("\"\"".into()));
    assert_eq!(left_behind(&own, &blank, here), None, "an empty uninstaller");
}

/// The setup installs for all users by default: that copy, made for everybody since, is no leftover.
#[test]
fn an_all_users_copy_as_new_as_this_one_is_left_alone() {
    let own = installed_at(PER_USER);
    for (theirs, found) in [("0.17.0", true), ("0.18.0", false), ("0.19.0", false)] {
        let mut record = all_users_at(ALL_USERS);
        record.values.insert("DisplayVersion".into(), Value::Text(theirs.into()));
        assert_eq!(left_behind(&own, &record, Path::new(PER_USER)).is_some(), found, "{theirs}");
    }
}

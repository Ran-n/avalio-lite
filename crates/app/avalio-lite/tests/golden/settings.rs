/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:08:10.272016
+ Revised: 	2026/12/25 10:33:02.683389
*/

//! The settings file: the current one is written byte for byte as its sample, and every older one
//! still loads with what it held.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use avalio_lite_config::{AppConfig, ConfigStore, Preferences, PupilViewPin, SheetFilter, ThemeChoice, WindowPlace};
use avalio_lite_ui_texts::Language;

use crate::{golden, updating};

fn current_config() -> AppConfig {
    AppConfig {
        database_path: PathBuf::from(r"D:\Marks\avalio-lite.db"),
        log_dir: PathBuf::from(r"D:\Marks\logs"),
        preferences: Preferences {
            show_column_settings: false,
            language: Some(Language::Galician),
            theme: Some(ThemeChoice::Dark),
            sidebar_collapsed: true,
            pupil_view_pin: PupilViewPin::EachPupil,
            sheet_filter: SheetFilter::Passing,
            check_automatically: false,
            last_check: Some(1_800_000_000),
            skipped_version: Some("0.6.0".to_owned()),
            last_run_version: Some("0.5.0".to_owned()),
            update_failed: Some("the installer couldn't start".to_owned()),
            window: Some(WindowPlace { x: -1500, y: 40, width: 1180, height: 720, maximized: true }),
        },
        shortcuts: [("lock".to_owned(), "Ctrl+K".to_owned())].into(),
        last_class: Some(3),
        open_evaluations: BTreeMap::from([("3".to_owned(), 5)]),
        unfinished_move: None,
        moved_from: None,
    }
}

#[test]
fn the_settings_file_is_written_exactly_as_the_golden_sample() {
    let dir = tempfile::tempdir().unwrap();
    let store = ConfigStore::in_dir(dir.path());
    store.save(&current_config()).unwrap();
    let written = fs::read_to_string(store.path()).unwrap();
    if updating() {
        fs::write(golden("config-current.toml"), &written).unwrap();
    }
    let expected = fs::read_to_string(golden("config-current.toml")).unwrap();
    assert_eq!(written, expected, "the settings format changed; see the module docs");
}

#[test]
fn the_golden_settings_file_loads() {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(golden("config-current.toml"), dir.path().join("config.toml")).unwrap();
    assert_eq!(ConfigStore::in_dir(dir.path()).load().unwrap(), Some(current_config()));
}

#[test]
fn a_settings_file_from_before_updates_looks_for_them_by_itself() {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(golden("config-v2.toml"), dir.path().join("config.toml")).unwrap();
    let preferences = ConfigStore::in_dir(dir.path()).load().unwrap().unwrap().preferences;
    assert_eq!(preferences.language, Some(Language::Galician), "what it had is kept");
    assert!(preferences.check_automatically);
    assert_eq!((preferences.last_check, preferences.skipped_version), (None, None));
}

/// 0.6.0 to 0.10.0 wrote the update settings under other names, the last check as a date and time.
#[test]
fn a_settings_file_from_before_the_update_standard_keeps_its_update_settings() {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(golden("config-v3.toml"), dir.path().join("config.toml")).unwrap();
    let config = ConfigStore::in_dir(dir.path()).load().unwrap().unwrap();
    let mut expected = current_config();
    // the window's place was first kept by 0.11.0, the sheet's filter by 0.16.0, the open evaluations by 0.17.0
    expected.preferences.window = None;
    expected.preferences.sheet_filter = SheetFilter::All;
    expected.open_evaluations.clear();
    assert_eq!(config, expected, "every setting reads as the current names hold it");
}

#[test]
fn a_settings_file_from_before_preferences_loads_with_the_defaults() {
    let dir = tempfile::tempdir().unwrap();
    fs::copy(golden("config-v1.toml"), dir.path().join("config.toml")).unwrap();
    let config = ConfigStore::in_dir(dir.path()).load().unwrap().unwrap();
    assert_eq!(config.database_path, Path::new(r"D:\Marks\avalio-lite.db"));
    assert_eq!(config.preferences, Preferences::default());
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:37.339413
+ Revised: 	2026/12/27 13:26:50.161222
*/

//! Setup and the remembered preferences: folders, columns, the sidebar, language and theme.

use avalio_lite_config::{AppConfig, DATABASE_FILE_NAME, Preferences, ThemeChoice, WindowPlace};
use avalio_lite_error::{AppError, Folder};
use avalio_lite_logging::LOG_FILE_NAME;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_state::{SetupReason, Startup};
use avalio_lite_ui_texts::Language;
use std::collections::BTreeMap;
use std::path::Path;

#[test]
fn first_run_asks_for_setup() {
    let fixture = Fixture::new();
    assert!(matches!(fixture.state().start(), Startup::NeedsSetup(SetupReason::FirstRun)));
}

#[test]
fn create_database_saves_choice_and_next_start_is_ready() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let expected = AppConfig {
        database_path: fixture.path("data").join(DATABASE_FILE_NAME),
        log_dir: fixture.path("logs"),
        preferences: Preferences::default(),
        shortcuts: Default::default(),
        last_class: None,
        open_evaluations: BTreeMap::new(),
        unfinished_move: None,
        moved_from: None,
    };
    assert_eq!(state.config(), Some(&expected));
    assert_eq!(fixture.store().load().unwrap(), Some(expected));
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert!(fixture.path("logs").join(LOG_FILE_NAME).is_file());
    restarted.shutdown();
}

#[test]
fn hiding_column_settings_is_remembered_across_restarts_and_database_switches() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    assert!(state.preferences().show_column_settings);
    state.set_show_column_settings(false).unwrap();
    assert!(!fixture.store().load().unwrap().unwrap().preferences.show_column_settings);

    let other = fixture.path("other.db");
    avalio_lite_db::close(avalio_lite_db::open(&other, None).unwrap()).unwrap();
    state.open_existing(&other, &fixture.path("logs")).unwrap();
    assert!(!state.preferences().show_column_settings, "switching database keeps the preference");
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert!(!restarted.preferences().show_column_settings);
    restarted.shutdown();
}

#[test]
fn folding_the_sidebar_is_remembered_across_restarts_and_database_switches() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    assert!(!state.preferences().sidebar_collapsed, "the sidebar starts expanded");
    state.set_sidebar_collapsed(true).unwrap();
    assert!(fixture.store().load().unwrap().unwrap().preferences.sidebar_collapsed);

    let other = fixture.path("other.db");
    avalio_lite_db::close(avalio_lite_db::open(&other, None).unwrap()).unwrap();
    state.open_existing(&other, &fixture.path("logs")).unwrap();
    assert!(state.preferences().sidebar_collapsed, "switching database keeps the preference");
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert!(restarted.preferences().sidebar_collapsed);
    restarted.shutdown();
}

#[test]
fn chosen_language_is_remembered_across_restarts() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    assert_eq!(state.preferences().language, None, "follows Windows until the user picks one");
    state.set_language(Language::Galician).unwrap();
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert_eq!(restarted.preferences().language, Some(Language::Galician));
    restarted.shutdown();
}

#[test]
fn the_update_choices_are_remembered_across_restarts() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let (checked_at, skipped) = (jiff::Timestamp::now(), semver::Version::new(9, 8, 7));
    assert!(state.preferences().check_automatically, "on until the user turns it off");
    state.set_check_automatically(false).unwrap();
    state.set_last_check(checked_at).unwrap();
    state.set_skipped_version(Some(&skipped)).unwrap();
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    let kept = restarted.preferences();
    assert!(!kept.check_automatically);
    assert_eq!(kept.last_check, Some(checked_at.as_second()));
    assert_eq!(kept.skipped_version.as_deref(), Some("9.8.7"));
    restarted.set_skipped_version(None).unwrap();
    assert_eq!(restarted.preferences().skipped_version, None, "nothing is skipped any more");
    restarted.shutdown();
}

#[test]
fn a_language_picked_before_a_database_is_chosen_is_saved_with_it() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    state.set_language(Language::Galician).unwrap();
    assert_eq!(state.preferences().language, Some(Language::Galician));
    assert_eq!(fixture.store().load().unwrap(), None, "no settings file is written yet");
    state.create_database(&fixture.path("data"), &fixture.path("logs")).unwrap();
    assert_eq!(fixture.store().load().unwrap().unwrap().preferences.language, Some(Language::Galician));
    state.set_language(Language::Spanish).unwrap();
    assert_eq!(state.preferences().language, Some(Language::Spanish), "the first choice doesn't stay on top");
    state.shutdown();
}

/// The settings file names a database that is gone: the language is kept there, and nothing else changes.
#[test]
fn a_language_picked_while_the_database_is_missing_is_remembered() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let before = fixture.store().load().unwrap().unwrap();
    std::fs::remove_file(fixture.database()).unwrap();
    let mut state = fixture.state();
    assert!(matches!(state.start(), Startup::NeedsSetup(_)));
    state.set_language(Language::Galician).unwrap();
    assert_eq!(state.preferences().language, Some(Language::Galician));
    let mut kept = fixture.store().load().unwrap().unwrap();
    assert_eq!(kept.preferences.language.take(), Some(Language::Galician));
    assert_eq!(kept, before);
    state.shutdown();
}

/// On the first-run screen there are no settings to save it in, which was refused as an error.
#[test]
fn a_version_skipped_before_a_database_is_chosen_is_saved_with_it() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    let skipped = semver::Version::new(9, 8, 7);
    state.set_skipped_version(Some(&skipped)).unwrap();
    assert_eq!(state.preferences().skipped_version.as_deref(), Some("9.8.7"), "a check on that screen heeds it");
    assert_eq!(fixture.store().load().unwrap(), None, "nothing is saved yet");
    state.create_database(&fixture.path("data"), &fixture.path("logs")).unwrap();
    assert_eq!(fixture.store().load().unwrap().unwrap().preferences.skipped_version.as_deref(), Some("9.8.7"));
    state.set_skipped_version(None).unwrap();
    assert_eq!(state.preferences().skipped_version, None, "from then on the settings decide");
    state.shutdown();
}

#[test]
fn a_skip_taken_back_before_a_database_is_chosen_leaves_nothing() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    let other = Fixture::new();
    let mut state = other.state();
    state.set_skipped_version(Some(&semver::Version::new(9, 8, 7))).unwrap();
    state.set_skipped_version(None).unwrap();
    state.open_existing(&fixture.database(), &other.path("logs")).unwrap();
    assert_eq!(other.store().load().unwrap().unwrap().preferences.skipped_version, None);
    state.shutdown();
}

/// The settings of a database that went missing are kept for the next one, but not a skip taken back.
#[test]
fn a_skip_taken_back_while_the_database_is_missing_stays_taken_back() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_skipped_version(Some(&semver::Version::new(9, 8, 7))).unwrap();
    state.shutdown();
    std::fs::remove_file(fixture.database()).unwrap();
    let mut state = fixture.state();
    assert!(matches!(state.start(), Startup::NeedsSetup(_)));
    assert_eq!(state.preferences().skipped_version.as_deref(), Some("9.8.7"));
    state.set_skipped_version(None).unwrap();
    assert_eq!(state.preferences().skipped_version, None);
    state.create_database(&fixture.path("data"), &fixture.path("logs")).unwrap();
    assert_eq!(state.preferences().skipped_version, None);
    state.shutdown();
}

#[test]
fn the_window_place_is_remembered_across_restarts() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    let first = WindowPlace { x: 10, y: 20, width: 1100, height: 700, maximized: false };
    let moved = WindowPlace { x: 11, ..first };
    for place in [first, moved] {
        state.set_window_place(place).unwrap();
        assert_eq!(fixture.store().load().unwrap().unwrap().preferences.window, Some(place));
    }
    state.shutdown();

    let mut restarted = fixture.state();
    assert!(matches!(restarted.start(), Startup::Ready));
    assert_eq!(restarted.preferences().window, Some(moved));
    restarted.shutdown();
}

#[test]
fn preferences_cannot_be_saved_before_setup() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    assert!(matches!(state.set_show_column_settings(false), Err(AppError::NoDatabaseOpen)));
    assert!(matches!(state.set_sidebar_collapsed(true), Err(AppError::NoDatabaseOpen)));
    assert_eq!(fixture.store().load().unwrap(), None);
}

#[test]
fn empty_folder_is_rejected_and_nothing_is_saved() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    let result = state.create_database(Path::new(""), &fixture.path("logs"));
    assert!(matches!(result, Err(AppError::EmptyPath(Folder::Database))));
    assert_eq!(fixture.store().load().unwrap(), None);
    assert!(state.config().is_none());
}

/// A folder typed without its drive would put the database wherever the app was started from.
#[test]
fn a_relative_folder_is_rejected_and_nothing_is_saved() {
    let fixture = Fixture::new();
    let mut state = fixture.state();
    let result = state.create_database(Path::new("Marks"), &fixture.path("logs"));
    assert!(matches!(result, Err(AppError::RelativePath(Folder::Database))), "{result:?}");
    let result = state.create_database(&fixture.path("data"), Path::new(r"logs\here"));
    assert!(matches!(result, Err(AppError::RelativePath(Folder::Logs))), "{result:?}");
    assert_eq!(fixture.store().load().unwrap(), None);
    assert!(!Path::new("Marks").exists(), "nothing was made in the current folder");
}

#[test]
fn the_theme_choice_is_saved() {
    let fixture = Fixture::new();
    let mut state = fixture.set_up();
    state.set_theme(ThemeChoice::Dark).unwrap();
    assert_eq!(fixture.store().load().unwrap().unwrap().preferences.theme, Some(ThemeChoice::Dark));
}

#[test]
fn a_theme_before_setup_is_refused() {
    let fixture = Fixture::new();
    assert!(matches!(fixture.state().set_theme(ThemeChoice::Dark), Err(AppError::NoDatabaseOpen)));
}

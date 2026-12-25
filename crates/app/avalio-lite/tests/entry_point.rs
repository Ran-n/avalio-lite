/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 15:53:06.842742
+ Revised: 	2026/12/25 03:49:50.251164
*/

//! `app::run_with`, the whole app as `main` starts it: on Slint's headless backend with a real
//! event loop, pointed at a scratch settings folder. One test per file, since that backend can
//! only be set up once per process.

mod common;

use std::fs;
use std::path::PathBuf;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::{Duration, SystemTime};

use avalio_lite::app;
use avalio_lite_config::{self as config, CONFIG_DIR_ENV};
use avalio_lite_logging::LOG_FILE_NAME;
use avalio_lite_state::test_support::Fixture;
use avalio_lite_storage::instance::{Claim, claim};
use avalio_lite_ui_texts::{self as i18n, AppMessage, Message};
use avalio_lite_update::download::PREFIX;
use avalio_lite_update::install::{bridge_folder, download_folder};
use common::FakeDialogs;

/// What earlier updates left, an old download and the bridge's folder: the start cleans them from the
/// scratch run's own folders, never the real app's.
fn leftovers_of_earlier_updates(fixture: &Fixture) -> (PathBuf, PathBuf) {
    let (downloads, bridge) = (fixture.path("config/updates"), fixture.path("config/avalio-lite-update"));
    assert_eq!((download_folder(), bridge_folder()), (downloads.clone(), bridge.clone()));
    let old_download = downloads.join(format!("{PREFIX}old"));
    fs::create_dir_all(&downloads).unwrap();
    fs::create_dir_all(&bridge).unwrap();
    fs::write(&old_download, b"x").unwrap();
    let hours_ago = SystemTime::now() - Duration::from_secs(3 * 60 * 60);
    fs::File::options().write(true).open(&old_download).unwrap().set_modified(hours_ago).unwrap();
    (old_download, bridge)
}

#[test]
fn the_app_starts_on_the_saved_database_and_quits_cleanly() {
    let fixture = Fixture::new();
    fixture.set_up().shutdown();
    fixture.without_update_checks();
    // SAFETY: the only test in this process, and it sets the variable before starting any thread.
    unsafe { std::env::set_var(CONFIG_DIR_ENV, fixture.path("config")) };
    assert_eq!(config::default_data_dir(), fixture.path("config"), "a scratch run suggests the scratch folder");
    let (old_download, bridge) = leftovers_of_earlier_updates(&fixture);
    avalio_lite_ui_shared::testing::init_integration_test_with_system_time();
    // closing the window is what ends the event loop in normal use
    let quit = slint::Timer::default();
    quit.start(slint::TimerMode::SingleShot, Duration::from_millis(300), || slint::quit_event_loop().unwrap());

    // a release build has no console: a panic anywhere while the app runs must reach the log,
    // whatever it carries
    let panics = slint::Timer::default();
    panics.start(slint::TimerMode::SingleShot, Duration::from_millis(100), || {
        let broken: [fn(); 3] =
            [|| panic!("a fixed message"), || panic!("a built {}", "message"), || std::panic::panic_any(7)];
        for work in broken {
            assert!(std::thread::spawn(work).join().is_err());
        }
    });

    // while the app runs its settings are its own: a second copy would write over them
    let claimed = Rc::new(std::cell::Cell::new(false));
    let second = slint::Timer::default();
    second.start(slint::TimerMode::SingleShot, Duration::from_millis(200), {
        let (claimed, settings) = (claimed.clone(), fixture.path("config"));
        move || claimed.set(matches!(claim(&settings), Ok(Claim::Taken(Some(_)))))
    });

    let dialogs = Rc::new(FakeDialogs::default());
    let exit = app::run_with(dialogs.clone());

    assert_eq!(exit, ExitCode::SUCCESS);
    assert!(claimed.get(), "the running app holds its settings");
    assert!(matches!(claim(&fixture.path("config")), Ok(Claim::First(_))), "and lets go of them as it ends");
    assert!(dialogs.fatal.borrow().is_empty());
    let log = fs::read_to_string(fixture.path("logs").join(LOG_FILE_NAME)).unwrap();
    assert!(log.trim_end().ends_with("shut down"), "the last thing logged is the shutdown:\n{log}");
    for said in ["a fixed message", "a built message", "no message"] {
        let line = log.lines().find(|line| line.contains("panicked at") && line.ends_with(said));
        let line = line.unwrap_or_else(|| panic!("the panic with {said:?} is in the log:\n{log}"));
        assert!(line.contains("entry_point.rs"), "with where it happened: {line}");
    }
    assert!(fixture.path("config/licence.lock").exists(), "a scratch run reads its own licence, not the real one");
    assert!(!old_download.exists() && !bridge.exists(), "the start cleaned up in the scratch folder");
    // the quit path released the database: Windows refuses to delete a file that is still open
    fs::remove_file(fixture.database()).expect("the database is closed after quitting");
    a_start_with_the_settings_taken_ends_and_says_why(&fixture);
}

/// A copy that holds the settings and never shows a window to bring forward: the new one waits for it a while,
/// then says so and opens nothing. Called by the one test here, since the app starts from the environment.
fn a_start_with_the_settings_taken_ends_and_says_why(fixture: &Fixture) {
    let _held = claim(&fixture.path("config")).unwrap();
    let dialogs = Rc::new(FakeDialogs::default());
    assert_eq!(app::run_with(dialogs.clone()), ExitCode::SUCCESS);
    let said = i18n::text(i18n::current(), &Message::App(AppMessage::AlreadyOpen));
    assert_eq!(*dialogs.fatal.borrow(), [said]);
    assert!(!fixture.database().exists(), "it never got as far as the database");
}

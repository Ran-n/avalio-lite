/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 13:00:30.825633
+ Revised: 	2026/12/10 11:31:56.147047
*/

//! Settings › backup: saving a backup and where the next one goes.

use crate::driver::{click, english};
use crate::fixtures::seeded;
use crate::screens::open_backup_settings;
use avalio_lite::window::dialogs::FileKind;
use avalio_lite_backup as backup;
use avalio_lite_db as db;
use avalio_lite_gradebook::classes;
use avalio_lite_ui_texts::{DataMessage, Language, Message};
use std::fs;

#[test]
fn export_everything_saves_a_backup_and_says_where() {
    let ui = seeded();
    open_backup_settings(&ui);
    let destination = ui.fixture.path("backups").join("mine.avalio");
    fs::create_dir_all(destination.parent().unwrap()).unwrap();
    ui.dialogs.save_file_next(Some(&destination));
    click(&ui, "Export everything…");

    let copy = db::open_existing(&destination, None).unwrap();
    assert_eq!(classes::list_classes(&copy).unwrap().len(), 1);
    let path = destination.display().to_string();
    assert_eq!(
        ui.session.window.get_status_message(),
        english(&Message::Data(DataMessage::BackupExported { path: &path }))
    );
    let requests = ui.dialogs.save_requests.borrow();
    let (kind, _, name) = &requests[0];
    assert_eq!(*kind, FileKind::Backup);
    assert_eq!(
        *name,
        backup::default_file_name(avalio_lite_licence::test_support::jiff_date(chrono::Local::now().date_naive()))
    );
}

#[test]
fn the_next_backup_opens_where_the_last_one_went() {
    let ui = seeded();
    open_backup_settings(&ui);
    let folder = ui.fixture.path("backups");
    fs::create_dir_all(&folder).unwrap();
    ui.dialogs.save_file_next(Some(&folder.join("first.avalio")));
    click(&ui, "Export everything…");
    ui.dialogs.save_file_next(None);
    click(&ui, "Export everything…");
    assert_eq!(ui.dialogs.save_requests.borrow()[1].1, folder);
}

#[test]
fn a_cancelled_backup_does_nothing() {
    let ui = seeded();
    open_backup_settings(&ui);
    ui.dialogs.save_file_next(None);
    click(&ui, "Export everything…");
    assert!(ui.session.window.get_status_message().is_empty());
    assert!(ui.session.window.get_error_message().is_empty());
    assert_eq!(fs::read_dir(ui.fixture.root.path()).unwrap().count(), 3, "only config, data and logs");
}

#[test]
fn a_failed_backup_shows_the_error() {
    let ui = seeded();
    open_backup_settings(&ui);
    // a folder already has the chosen name, so the backup can't be put there
    let taken = ui.fixture.path("taken.avalio");
    fs::create_dir_all(&taken).unwrap();
    ui.dialogs.save_file_next(Some(&taken));
    click(&ui, "Export everything…");
    assert!(ui.session.window.get_error_message().contains("taken.avalio"));
    assert!(ui.session.window.get_status_message().is_empty());
    assert!(taken.is_dir());
}

#[test]
fn file_kinds_filter_their_extensions_and_name_them() {
    // a backup can also be a plain database file, such as a copied avalio-lite.db: the same format
    assert_eq!(FileKind::Backup.open_extensions(), [backup::EXTENSION, "db"]);
    assert_eq!(FileKind::Backup.save_extensions(), [backup::EXTENSION]);
    assert_eq!(FileKind::Database.open_extensions(), ["db"]);
    assert_eq!(FileKind::Database.save_extensions(), ["db"]);
    assert_eq!(FileKind::Backup.filter_name(Language::English), "avalio lite backup");
    assert_eq!(FileKind::Backup.filter_name(Language::Galician), "Copia de seguranza de avalio lite");
    assert_eq!(FileKind::Database.filter_name(Language::English), "avalio lite database");
    assert_eq!(FileKind::Database.filter_name(Language::Galician), "Base de datos de avalio lite");
}

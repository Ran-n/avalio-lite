/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:56:27.514095
+ Revised: 	2026/12/24 12:56:27.514095
*/

//! What the window kit takes from the texts: the kinds of file its dialogs offer, and the flags of the language picker.

use avalio_lite_backup as backup;
use avalio_lite_ui_texts::{LANGUAGES, Language, LanguageDetails};
use avalio_lite_ui_workspace::dialogs::FileKind;

/// The file dialogs filter by kind: a spreadsheet opens from any program, but is saved as .xlsx.
#[test]
fn file_kinds_have_extensions_and_translated_filters() {
    assert_eq!(FileKind::Spreadsheet.open_extensions(), ["xlsx", "xls", "ods"]);
    assert_eq!(FileKind::Spreadsheet.save_extensions(), ["xlsx"]);
    assert_eq!(FileKind::Database.open_extensions(), ["db"]);
    assert_eq!(FileKind::Backup.save_extensions(), ["avalio"]);
    for kind in [FileKind::Database, FileKind::Spreadsheet, FileKind::Backup] {
        let english = kind.filter_name(Language::English);
        for language in LANGUAGES.into_iter().filter(|language| *language != Language::English) {
            let translated = kind.filter_name(language);
            assert!(!english.is_empty() && english != translated, "{kind:?} in {language:?}: {translated}");
        }
    }
    assert_eq!(FileKind::Spreadsheet.filter_name(Language::Galician), "Libro de Excel");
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

/// Every language has a flag the picker can draw, each its own.
#[test]
fn every_language_has_a_flag_that_draws() {
    let mut drawings: Vec<&[u8]> = Vec::new();
    for language in LANGUAGES {
        let flag = slint::Image::load_from_svg_data(language.flag_svg()).unwrap();
        assert!(flag.size().width > 0, "{language:?}'s flag draws");
        assert!(!drawings.contains(&language.flag_svg()), "{language:?} has a flag of its own");
        drawings.push(language.flag_svg());
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 09:31:18.136173
+ Revised: 	2026/12/10 11:31:55.370282
*/

//! Translations. Every message and error is checked in every language, and every copy of a text is
//! compared with its golden file in `tests/golden/`. The fixtures and the tests of each topic live
//! in `tests/i18n/`.

mod app;
mod data;
mod errors;
mod language;
mod licence;
mod po;
mod sheet;
mod shortcuts;
mod spreadsheet;
mod update;

use std::fs;
use std::path::PathBuf;

use avalio_lite_error::AppError;
use avalio_lite_ui_texts::{LANGUAGES, Language, Message, error_message, shortcut_error_message, text};

/// The details a message keeps in every language: names, paths and the value it was given.
const MESSAGE_DETAILS: [&str; 6] = ["1A", "Ana", "Exam", "D:\\x", "D:\\y", "boom"];

/// The details an error keeps in every language.
const ERROR_DETAILS: [&str; 5] = ["1A", "D:\\x", "denied", "\"x\"", "3"];

fn manifest_path(relative: &str) -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join(relative)
}

/// Every language but English, the source the others are translated from.
fn translations() -> impl Iterator<Item = Language> {
    LANGUAGES.into_iter().filter(|language| *language != Language::English)
}

/// Every message is translated in every language and keeps the details it was given.
fn assert_messages_translated(messages: &[Message<'static>]) {
    for message in messages {
        let english = text(Language::English, message);
        for language in translations() {
            let translated = text(language, message);
            // one word may be the same in both ("Permanent" in Catalan); a sentence never is
            assert!(english != translated || !english.contains(' '), "untranslated in {language:?}: {message:?}");
            for detail in MESSAGE_DETAILS {
                assert_eq!(english.contains(detail), translated.contains(detail), "{detail} lost in {translated}");
            }
        }
    }
}

/// Every error is translated in every language and keeps the details it was given. A quoted detail
/// may change its quotes ("x" is «x» in Galician, „x“ in German), never what is inside them.
fn assert_errors_translated(errors: &[AppError]) {
    assert_translated(errors, error_message);
}

/// [`assert_errors_translated`] for errors of any type, worded by `render`.
fn assert_translated<E: std::fmt::Debug>(errors: &[E], render: impl Fn(Language, &E) -> String) {
    for error in errors {
        let english = render(Language::English, error);
        for language in translations() {
            let translated = render(language, error);
            assert_ne!(english, translated, "untranslated in {language:?}: {error:?}");
            for detail in ERROR_DETAILS {
                assert_eq!(english.contains(detail), keeps(&translated, detail), "{detail} lost in {translated}");
            }
        }
    }
}

/// The quotes languages put around a name: " " « » „ “ ” ‘ ’ 「 」.
const QUOTES: [char; 10] = ['"', '«', '»', '„', '“', '”', '‘', '’', '「', '」'];

/// Whether `translated` has `detail`; a quoted detail (`"x"`) may be in any language's quotes, with
/// French spaces inside them (« x »).
fn keeps(translated: &str, detail: &str) -> bool {
    let Some(inner) = detail.strip_prefix('"').and_then(|rest| rest.strip_suffix('"')) else {
        return translated.contains(detail);
    };
    translated.match_indices(inner).any(|(at, _)| {
        let before = translated[..at].trim_end().chars().next_back();
        let after = translated[at + inner.len()..].trim_start().chars().next();
        before.is_some_and(|quote| QUOTES.contains(&quote)) && after.is_some_and(|quote| QUOTES.contains(&quote))
    })
}

/// One of each message, from every topic.
fn every_message() -> Vec<Message<'static>> {
    [
        sheet::every_sheet_message(),
        data::every_data_message(),
        spreadsheet::every_spreadsheet_message(),
        shortcuts::every_shortcuts_message(),
        licence::every_licence_message(),
        update::every_update_message(),
        app::every_app_message(),
    ]
    .concat()
}

/// One of each error, from every group.
fn every_error() -> Vec<AppError> {
    [errors::every_database_error(), errors::every_file_error(), errors::every_field_error()]
        .into_iter()
        .flatten()
        .collect()
}

/// Every message and error in `language`, one quoted line each, sorted so the order of the
/// fixtures doesn't matter. `{:?}` quoting shows a line break as `\n`.
fn rendered_texts(language: Language) -> String {
    let mut messages: Vec<String> =
        every_message().iter().map(|message| format!("{:?}", text(language, message))).collect();
    messages.sort();
    let shortcut_errors = errors::every_shortcut_error();
    let mut errors: Vec<String> = every_error()
        .iter()
        .map(|error| error_message(language, error))
        .chain(shortcut_errors.iter().map(|error| shortcut_error_message(language, error)))
        .map(|text| format!("{text:?}"))
        .collect();
    errors.sort();
    messages.iter().chain(&errors).map(|line| format!("{line}\n")).collect()
}

/// Every message and error is checked against a copy kept in `tests/golden/`, so a refactor can't
/// change a word. `AVALIO_UPDATE_GOLDEN=1` rewrites the copies after a deliberate change to a text.
#[test]
fn every_message_and_error_matches_its_golden_copy() {
    let update = std::env::var_os("AVALIO_UPDATE_GOLDEN").is_some();
    for language in LANGUAGES {
        let file = format!("messages-{}.txt", language.code());
        let path = manifest_path(&format!("tests/golden/{file}"));
        let actual = rendered_texts(language);
        if update {
            fs::write(&path, &actual).unwrap();
        }
        let expected = fs::read_to_string(&path).unwrap_or_else(|error| panic!("missing {file}: {error}"));
        assert_eq!(actual.lines().collect::<Vec<_>>(), expected.lines().collect::<Vec<_>>(), "{file} differs");
    }
}

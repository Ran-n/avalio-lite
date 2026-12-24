/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 11:49:16.375284
+ Revised: 	2026/12/24 23:02:19.663256
*/

//! How names are cleaned, matched and sorted: the same name in any alphabet, ignoring case and the
//! spaces at either end, with accents kept (and accents typed as marks of their own joined), and a
//! whole name written surname first split at its comma.

use avalio_lite_error::{AppError, Result};
use unicode_normalization::UnicodeNormalization;
use unicode_normalization::char::is_combining_mark;

pub fn clean_name(text: &str) -> Result<String> {
    let name = text.trim();
    if name.is_empty() {
        return Err(AppError::EmptyName);
    }
    Ok(name.to_owned())
}

/// The first name and surname as one string, how pupils are matched by name: "Ana Pérez López",
/// or just "Ana" with no surname.
pub fn full_name(first_name: &str, surname: &str) -> String {
    if surname.is_empty() { first_name.to_owned() } else { format!("{first_name} {surname}") }
}

/// A whole name written surname first, as school lists and the app's own menus write it:
/// "Pérez López, Ana" gives `("Ana", "Pérez López")`, with or without a space after the comma.
/// `None` unless there is exactly one comma with text on both sides, since anything else would be
/// a guess. The same rule as migration 008, which split the names typed before surnames existed.
pub fn split_listed_name(text: &str) -> Option<(String, String)> {
    // the characters migration 008 trims, so a name splits the same in both
    const AROUND: &[char] = &[' ', '\t', '\n', '\r', '\u{a0}'];
    let (surname, first_name) = text.split_once(',')?;
    let (surname, first_name) = (surname.trim_matches(AROUND), first_name.trim_matches(AROUND));
    if first_name.contains(',') || surname.is_empty() || first_name.is_empty() {
        return None;
    }
    Some((first_name.to_owned(), surname.to_owned()))
}

/// A surname as stored: trimmed, and unlike a first name it may be empty.
pub fn clean_surname(text: &str) -> String {
    text.trim().to_owned()
}

/// Names (and titles) are the same name ignoring case, spaces at either end and how many there are
/// between words, in any alphabet: "ÁLVARO " is "álvaro". Accents still count: "Alvaro" is someone else.
/// An accent typed as a mark of its own (a + U+0301, as some spreadsheets store it) is the same letter as
/// "á" (Unicode's composed form).
pub fn name_match_key(name: &str) -> String {
    single_spaced(name).chars().flat_map(char::to_lowercase).nfc().collect()
}

/// The order names are listed in: ignoring case, accents and extra spaces, so "Álvaro" sorts with the A's
/// rather than after Z, with ñ as its own letter after n, as Galician and Spanish sort it, and й after и,
/// as Russian does.
pub fn name_sort_key(name: &str) -> String {
    const TILDE: char = '\u{303}';
    const BREVE: char = '\u{306}';
    /// sorts after every letter
    const AFTER: char = char::MAX;
    let mut key = String::with_capacity(name.len());
    for character in single_spaced(name).chars().flat_map(char::to_lowercase).nfd() {
        match (character, key.chars().last()) {
            (TILDE, Some('n')) | (BREVE, Some('и')) => key.push(AFTER),
            (mark, _) if is_combining_mark(mark) => {}
            (letter, _) => key.push(letter),
        }
    }
    key
}

fn single_spaced(name: &str) -> String {
    name.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::{clean_surname, split_listed_name};

    #[test]
    fn a_name_written_surname_first_splits_at_its_one_comma() {
        let split = |text: &str| split_listed_name(text);
        let pair = |first: &str, surname: &str| Some((first.to_owned(), surname.to_owned()));
        assert_eq!(split("Pérez López, Ana"), pair("Ana", "Pérez López"));
        assert_eq!(split("Pérez López,Ana"), pair("Ana", "Pérez López"));
        assert_eq!(split(" de la Fuente ,\u{a0}Xoán Carlos\t"), pair("Xoán Carlos", "de la Fuente"));
        for unsplit in ["Xoán Carlos Pérez", "Pérez, Ana, B", ", Ana", "Pérez,", ",", " , "] {
            assert_eq!(split(unsplit), None, "{unsplit:?}");
        }
    }

    #[test]
    fn a_surname_is_trimmed_and_may_be_empty() {
        assert_eq!(clean_surname("  Pérez "), "Pérez");
        assert_eq!(clean_surname("   "), "");
    }
}

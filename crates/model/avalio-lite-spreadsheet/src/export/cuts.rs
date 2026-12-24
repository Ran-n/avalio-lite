/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 11:48:35.338316
+ Revised: 	2026/12/24 12:10:50.891816
*/

//! What an export had to shorten: Excel's cells hold a limited length of text, the app's don't.

use std::borrow::Cow;

use super::names::cut_to_utf16;
use avalio_lite_gradebook::model::Pupil;

/// The most text one Excel cell holds, in UTF-16 units, as Excel counts it.
const CELL_LIMIT: usize = 32_767;

/// The most characters of a name or a title given in a message: one of them may be the text that was
/// too long.
const NAMED_LENGTH: usize = 40;

const ELLIPSIS: char = '…';

/// The texts an export cut: how many, and where the first one is.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct CutCells {
    count: usize,
    first: Option<String>,
}

impl CutCells {
    pub fn count(&self) -> usize {
        self.count
    }

    /// Where the first one is, as the sheet labels it: "Ana Pérez, Notes", or a column's title alone
    /// when the title itself was cut.
    pub fn first(&self) -> Option<&str> {
        self.first.as_deref()
    }

    /// Notes a text cut in the column titled `column`: a cell of `pupil`, or the title.
    pub(super) fn add(&mut self, pupil: Option<&Pupil>, column: &str) {
        self.count += 1;
        self.first.get_or_insert_with(|| {
            let names = pupil.map(Pupil::full_name);
            names.as_deref().into_iter().chain([column]).map(shortened).collect::<Vec<_>>().join(", ")
        });
    }
}

/// `text` as an Excel cell can hold it: whole up to the limit, else cut to it with "…" at the end.
pub(super) fn fitting(text: &str) -> Cow<'_, str> {
    // a character is never more UTF-16 units than bytes, so a short text needs no counting
    if text.len() <= CELL_LIMIT || text.encode_utf16().count() <= CELL_LIMIT {
        return Cow::Borrowed(text);
    }
    let mut cut = cut_to_utf16(text, CELL_LIMIT - ELLIPSIS.len_utf16());
    cut.push(ELLIPSIS);
    Cow::Owned(cut)
}

fn shortened(text: &str) -> String {
    if text.chars().count() <= NAMED_LENGTH {
        return text.to_owned();
    }
    text.chars().take(NAMED_LENGTH).chain([ELLIPSIS]).collect()
}

#[cfg(test)]
mod tests {
    use super::{CELL_LIMIT, CutCells, fitting, shortened};

    #[test]
    fn a_text_at_the_limit_is_whole_and_one_over_it_is_cut() {
        let whole = "x".repeat(CELL_LIMIT);
        assert_eq!(fitting(&whole), whole);
        let cut = fitting(&"x".repeat(CELL_LIMIT + 1)).into_owned();
        assert_eq!(cut, format!("{}…", "x".repeat(CELL_LIMIT - 1)));
    }

    #[test]
    fn accents_count_once_and_an_emoji_twice_as_excel_does() {
        let accents = "é".repeat(CELL_LIMIT);
        assert_eq!(fitting(&accents), accents, "twice the bytes, but not too long");
        // the emoji's two units are the last one that fits and the one after: it goes whole
        let split = format!("{}😀😀", "x".repeat(CELL_LIMIT - 2));
        let cut = fitting(&split).into_owned();
        assert_eq!(cut, format!("{}…", "x".repeat(CELL_LIMIT - 2)));
        assert!(cut.encode_utf16().count() <= CELL_LIMIT);
    }

    #[test]
    fn only_the_first_place_is_kept_and_a_long_name_is_shortened() {
        let mut cuts = CutCells::default();
        assert_eq!((cuts.count(), cuts.first()), (0, None));
        cuts.add(None, "Notes");
        cuts.add(None, "Phone");
        assert_eq!((cuts.count(), cuts.first()), (2, Some("Notes")));
        assert_eq!(shortened(&"é".repeat(40)), "é".repeat(40));
        assert_eq!(shortened(&"é".repeat(41)), format!("{}…", "é".repeat(40)));
    }
}

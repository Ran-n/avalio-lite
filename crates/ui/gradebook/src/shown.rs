/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/30 08:20:58.669441
+ Revised: 	2026/12/02 02:58:28.705809
*/

//! Which columns the sheet shows: all but the parts of a group that has them hidden. The window
//! only knows the shown columns, so its places (a column's index, where a header is dropped) are
//! turned into places among all of them here.

use avalio_lite_gradebook::model::{Column, ColumnKind};

/// The indexes of the columns the sheet shows, in order.
pub fn shown_indexes(columns: &[Column]) -> Vec<usize> {
    (0..columns.len()).filter(|index| is_shown(&columns[*index], columns)).collect()
}

/// The columns the sheet shows, in order.
pub fn shown_columns(columns: &[Column]) -> Vec<&Column> {
    shown_indexes(columns).into_iter().map(|index| &columns[index]).collect()
}

/// A part is hidden while its group hides its parts; every other column shows.
fn is_shown(column: &Column, columns: &[Column]) -> bool {
    let ColumnKind::Part { group: Some(group), .. } = column.kind else { return true };
    !columns.iter().any(|candidate| {
        candidate.id == group && matches!(candidate.kind, ColumnKind::Group { parts_hidden: true, .. })
    })
}

/// Where column `moving` goes among all the columns (taken out first, as `move_column_to` counts)
/// when the sheet puts it at `place` among the shown ones (taken out too): before the shown column
/// now at `place`, or right after the last shown one past the end. A group whose parts are hidden
/// stands for its whole block, so a drop before it is a drop before its hidden parts. `None` when
/// `moving` isn't among the columns.
pub fn full_place(columns: &[Column], moving: i64, place: usize) -> Option<usize> {
    columns.iter().position(|column| column.id == moving)?;
    let rest: Vec<&Column> = columns.iter().filter(|column| column.id != moving).collect();
    let shown: Vec<usize> = (0..rest.len()).filter(|index| is_shown(rest[*index], columns)).collect();
    match (shown.get(place), shown.last()) {
        (Some(before), _) => Some(block_start(&rest, *before)),
        (None, Some(last)) => Some(last + 1),
        (None, None) => Some(0),
    }
}

/// The first of the hidden parts right before `rest[index]` when that is a group hiding its
/// parts; else `index` itself.
fn block_start(rest: &[&Column], index: usize) -> usize {
    let group = rest[index].id;
    if !matches!(rest[index].kind, ColumnKind::Group { parts_hidden: true, .. }) {
        return index;
    }
    let hidden_before = rest[..index]
        .iter()
        .rev()
        .take_while(|column| matches!(column.kind, ColumnKind::Part { group: Some(owner), .. } if owner == group))
        .count();
    index - hidden_before
}

#[cfg(test)]
mod tests {
    use super::{full_place, shown_indexes};
    use avalio_lite_gradebook::model::{Column, ColumnKind};

    fn column(id: i64, kind: ColumnKind) -> Column {
        Column { id, title: String::new(), kind, width: None }
    }

    /// Whether a test group shows its parts.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Parts {
        Shown,
        Hidden,
    }
    use Parts::{Hidden, Shown};

    fn group(id: i64, parts: Parts) -> Column {
        column(id, ColumnKind::Group { weight: 50.0, max_score: 10.0, bonus: false, parts_hidden: parts == Hidden })
    }

    fn part(id: i64, group: i64) -> Column {
        column(id, ColumnKind::Part { max_score: 10.0, group: Some(group) })
    }

    /// Names, then parts 3 and 4 of group 5, a test, and part 7 of group 8.
    fn sheet(first: Parts, second: Parts) -> Vec<Column> {
        vec![
            column(1, ColumnKind::FirstName),
            column(2, ColumnKind::Surname),
            part(3, 5),
            part(4, 5),
            group(5, first),
            column(6, ColumnKind::Test { weight: 50.0, max_score: 10.0, bonus: false }),
            part(7, 8),
            group(8, second),
        ]
    }

    #[test]
    fn a_group_hides_only_its_own_parts() {
        assert_eq!(shown_indexes(&sheet(Shown, Shown)), [0, 1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(shown_indexes(&sheet(Hidden, Shown)), [0, 1, 4, 5, 6, 7]);
        assert_eq!(shown_indexes(&sheet(Hidden, Hidden)), [0, 1, 4, 5, 7]);
    }

    #[test]
    fn a_part_without_a_group_always_shows() {
        let columns = vec![column(1, ColumnKind::Part { max_score: 10.0, group: None }), group(2, Hidden)];
        assert_eq!(shown_indexes(&columns), [0, 1]);
    }

    #[test]
    fn the_only_column_goes_first() {
        assert_eq!(full_place(&[column(1, ColumnKind::Info)], 1, 0), Some(0));
        assert_eq!(full_place(&[column(1, ColumnKind::Info)], 2, 0), None, "not among the columns");
    }

    #[test]
    fn with_nothing_hidden_places_are_the_same() {
        let columns = sheet(Shown, Shown);
        for place in 0..7 {
            assert_eq!(full_place(&columns, 6, place), Some(place));
        }
    }

    #[test]
    fn a_place_among_the_shown_columns_skips_the_hidden_parts() {
        let columns = sheet(Hidden, Shown);
        // shown with the test taken out: F S G5 P7 G8
        assert_eq!(full_place(&columns, 6, 2), Some(2), "before group 5 is before its hidden parts too");
        assert_eq!(full_place(&columns, 6, 0), Some(0));
        assert_eq!(full_place(&columns, 6, 3), Some(5), "before part 7, whose group shows it");
        assert_eq!(full_place(&columns, 6, 4), Some(6), "before group 8, which shows its parts");
        assert_eq!(full_place(&columns, 6, 5), Some(7), "past the end: after the last shown column");
        assert_eq!(full_place(&columns, 6, 99), Some(7));
    }

    #[test]
    fn a_place_before_the_second_folded_group_is_before_its_parts() {
        let columns = sheet(Hidden, Hidden);
        // shown with the test taken out: F S G5 G8
        assert_eq!(full_place(&columns, 6, 3), Some(5), "before part 7, the hidden start of group 8's block");
    }

    #[test]
    fn a_column_that_isnt_there_has_no_place() {
        assert_eq!(full_place(&sheet(Hidden, Hidden), 99, 0), None);
    }
}

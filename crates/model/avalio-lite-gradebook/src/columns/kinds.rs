/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 11:49:16.449464
+ Revised: 	2026/12/24 23:02:18.807963
*/

//! Each column kind's storage and defaults: a column's fields in the database and back, and the
//! settings and title a new column of a type starts with (a part's title is its group's, numbered:
//! `part_title`).

use rusqlite::Row;
use rusqlite::types::Type;

use super::{DEFAULT_MAX_SCORE, DEFAULT_ROUND_UP_FROM};
use crate::compute::{FULL_WEIGHT, weight_total};
use crate::model::{Column, ColumnKind, ColumnTitles, ColumnType, name_match_key};

pub(super) fn default_kind(column_type: ColumnType, existing: &[Column]) -> ColumnKind {
    match column_type {
        ColumnType::FirstName => ColumnKind::FirstName,
        ColumnType::Surname => ColumnKind::Surname,
        ColumnType::Info => ColumnKind::Info,
        ColumnType::Test => ColumnKind::Test {
            weight: (FULL_WEIGHT - weight_total(existing)).max(0.0),
            max_score: DEFAULT_MAX_SCORE,
            bonus: false,
        },
        ColumnType::Group => ColumnKind::Group {
            weight: (FULL_WEIGHT - weight_total(existing)).max(0.0),
            max_score: DEFAULT_MAX_SCORE,
            bonus: false,
            parts_hidden: false,
        },
        // linked to its group once it is added (`add_part`)
        ColumnType::Part => ColumnKind::Part { max_score: DEFAULT_MAX_SCORE, group: None },
        ColumnType::Weighted => ColumnKind::Weighted { max_score: DEFAULT_MAX_SCORE },
        ColumnType::Average => ColumnKind::Average { max_score: DEFAULT_MAX_SCORE },
        ColumnType::Round => ColumnKind::Round {
            source: existing.iter().rev().find(|column| column.kind.can_be_rounded()).map(|column| column.id),
            decimals: 0,
            up_from: DEFAULT_ROUND_UP_FROM,
        },
    }
}

/// A title no other column of the class has, so the rounded column's source list, the import and
/// the export's settings tab can tell columns apart: tests are numbered on from how many there are,
/// skipping a title in use ("Test 2" after "Test 1" was deleted); another kind's title gets a
/// number only once its plain one is taken ("Final grade", then "Final grade 2").
pub(super) fn default_title(column_type: ColumnType, existing: &[Column], titles: &impl ColumnTitles) -> String {
    let taken = |title: &str| existing.iter().any(|column| name_match_key(&column.title) == name_match_key(title));
    if column_type == ColumnType::Test {
        let tests = existing.iter().filter(|column| column.kind.column_type() == column_type).count();
        return (tests + 1..)
            .map(|number| titles.default_title(column_type, number))
            .find(|title| !taken(title))
            .unwrap_or_default();
    }
    let plain = titles.default_title(column_type, 1);
    (1..)
        .map(|number| if number == 1 { plain.clone() } else { format!("{plain} {number}") })
        .find(|title| !taken(title))
        .unwrap_or_default()
}

/// A new part's title: its group's, numbered on from how many parts the group has, skipping a
/// title in use ("Projects 3" after "Projects 2"). Numbers and the group's own words read the same
/// in every language, so the interface language plays no part.
pub(super) fn part_title(group_title: &str, parts: usize, existing: &[Column]) -> String {
    let taken = |title: &str| existing.iter().any(|column| name_match_key(&column.title) == name_match_key(title));
    (parts + 1..).map(|number| format!("{group_title} {number}")).find(|title| !taken(title)).unwrap_or_default()
}

/// The fields `sheet_columns` stores for a kind: weight, maximum score and decimals. The flags are
/// in `kind_flags`. A rounded column's source and a part's group are not among them: they are
/// stored in `round_sources` (`round_source`) and `group_parts` (`part_group`).
pub(super) fn kind_fields(kind: ColumnKind) -> (Option<f64>, Option<f64>, Option<u8>) {
    match kind {
        ColumnKind::FirstName | ColumnKind::Surname | ColumnKind::Info => (None, None, None),
        ColumnKind::Test { weight, max_score, .. } | ColumnKind::Group { weight, max_score, .. } => {
            (Some(weight), Some(max_score), None)
        }
        ColumnKind::Part { max_score, .. } | ColumnKind::Weighted { max_score } | ColumnKind::Average { max_score } => {
            (None, Some(max_score), None)
        }
        ColumnKind::Round { decimals, .. } => (None, None, Some(decimals)),
    }
}

/// The yes / no settings `sheet_columns` stores for a kind: whether it is a bonus, and whether its
/// parts are hidden.
pub(super) fn kind_flags(kind: ColumnKind) -> (bool, bool) {
    match kind {
        ColumnKind::Test { bonus, .. } => (bonus, false),
        ColumnKind::Group { bonus, parts_hidden, .. } => (bonus, parts_hidden),
        _ => (false, false),
    }
}

/// Where a rounded column rounds up from, in hundredths of its last place; `None` for other kinds.
pub(super) fn round_up_from(kind: ColumnKind) -> Option<u8> {
    match kind {
        ColumnKind::Round { up_from, .. } => Some(up_from),
        _ => None,
    }
}

/// The group a kind names for a part, which is linked in `group_parts`.
pub(super) fn part_group(kind: ColumnKind) -> Option<i64> {
    match kind {
        ColumnKind::Part { group, .. } => group,
        _ => None,
    }
}

/// The source a kind names for a rounded column, which is linked in `round_sources`.
pub(super) fn round_source(kind: ColumnKind) -> Option<i64> {
    match kind {
        ColumnKind::Round { source, .. } => source,
        _ => None,
    }
}

pub(super) fn column_from_row(row: &Row) -> rusqlite::Result<Column> {
    let code: String = row.get(2)?;
    let unknown = || {
        let reason = format!("unknown column kind \"{code}\"");
        rusqlite::Error::FromSqlConversionFailure(2, Type::Text, reason.into())
    };
    let kind = match ColumnType::from_code(&code).ok_or_else(unknown)? {
        ColumnType::FirstName => ColumnKind::FirstName,
        ColumnType::Surname => ColumnKind::Surname,
        ColumnType::Info => ColumnKind::Info,
        ColumnType::Test => ColumnKind::Test { weight: row.get(3)?, max_score: row.get(4)?, bonus: row.get(7)? },
        ColumnType::Group => ColumnKind::Group {
            weight: row.get(3)?,
            max_score: row.get(4)?,
            bonus: row.get(7)?,
            parts_hidden: row.get(9)?,
        },
        ColumnType::Part => ColumnKind::Part { max_score: row.get(4)?, group: row.get(10)? },
        ColumnType::Weighted => ColumnKind::Weighted { max_score: row.get(4)? },
        ColumnType::Average => ColumnKind::Average { max_score: row.get(4)? },
        ColumnType::Round => ColumnKind::Round { source: row.get(5)?, decimals: row.get(6)?, up_from: row.get(11)? },
    };
    Ok(Column { id: row.get(0)?, title: row.get(1)?, kind, width: row.get(8)? })
}

#[cfg(test)]
mod tests {
    use super::{DEFAULT_MAX_SCORE, default_kind};
    use crate::model::{ColumnKind, ColumnType};

    #[test]
    fn a_new_part_has_no_group_until_it_is_added_to_one() {
        assert_eq!(default_kind(ColumnType::Part, &[]), ColumnKind::Part { max_score: DEFAULT_MAX_SCORE, group: None });
    }
}

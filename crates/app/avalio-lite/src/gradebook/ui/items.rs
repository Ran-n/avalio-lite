/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:13:31.148480
+ Revised: 	2026/12/23 17:18:59.832189
*/

//! Turns the gradebook's values into the structs the Slint sheet shows, and the sheet's choices back.

use slint::Image;

use super::avatars::initials;
use super::shown::shown_indexes;
use super::view::{ui_id, ui_width};
use crate::ui::{self, CellItem, ColumnItem, EvaluationItem, RowItem};
use crate::window::view::model;
use avalio_lite_gradebook::columns::{DEFAULT_ROUND_UP_FROM, Direction, can_step, parts_of};
use avalio_lite_gradebook::compute::{
    Tone, depends_on_weights, evaluate_row, format_number, own_round_up_from, weights_add_up,
};
use avalio_lite_gradebook::model::{Column, ColumnKind, ColumnType, DuplicateContents, Evaluation, SheetRow};
use avalio_lite_ui_texts as i18n;

const NO_SOURCE: i32 = -1;

/// Columns a rounded column may round, in sheet order; the round-source picker's indexes refer to this.
pub fn round_sources(columns: &[Column]) -> impl Iterator<Item = &Column> {
    columns.iter().filter(|column| column.kind.can_be_rounded())
}

/// Where a rounded column rounds up from, as a part of its last place in the interface's numbers
/// ("0.5", "0,6"); empty for other kinds.
fn round_up_from(kind: ColumnKind) -> String {
    match kind {
        ColumnKind::Round { up_from, .. } => from_hundredths(up_from),
        _ => String::new(),
    }
}

fn from_hundredths(up_from: u8) -> String {
    number(f64::from(up_from) / 100.0)
}

/// The pupil's own place to round up from, as the column's reads; empty when they have none.
fn own_rounding(kind: ColumnKind, value: &str) -> String {
    match kind {
        ColumnKind::Round { .. } => own_round_up_from(value).map(from_hundredths).unwrap_or_default(),
        _ => String::new(),
    }
}

pub fn column_item(column: &Column, columns: &[Column]) -> ColumnItem {
    let (weight, max_score, source_index, decimals) = match column.kind {
        ColumnKind::FirstName | ColumnKind::Surname | ColumnKind::Info => {
            (String::new(), String::new(), NO_SOURCE, String::new())
        }
        ColumnKind::Test { weight, max_score, .. } | ColumnKind::Group { weight, max_score, .. } => {
            (number(weight), number(max_score), NO_SOURCE, String::new())
        }
        ColumnKind::Part { max_score, .. } | ColumnKind::Weighted { max_score } | ColumnKind::Average { max_score } => {
            (String::new(), number(max_score), NO_SOURCE, String::new())
        }
        ColumnKind::Round { source, decimals, .. } => {
            let index = round_sources(columns).position(|candidate| Some(candidate.id) == source);
            (String::new(), String::new(), index.map_or(NO_SOURCE, |index| index as i32), decimals.to_string())
        }
    };
    ColumnItem {
        id: ui_id(column.id),
        kind: to_ui_type(column.kind.column_type()),
        title: column_title(column).into(),
        weight: weight.into(),
        max_score: max_score.into(),
        source_index,
        decimals: decimals.into(),
        round_up_from: round_up_from(column.kind).into(),
        rounds_half_up: matches!(column.kind, ColumnKind::Round { up_from: DEFAULT_ROUND_UP_FROM, .. }),
        bonus: matches!(column.kind, ColumnKind::Test { bonus: true, .. } | ColumnKind::Group { bonus: true, .. }),
        parts_hidden: matches!(column.kind, ColumnKind::Group { parts_hidden: true, .. }),
        part_count: i32::try_from(parts_of(columns, column.id).count()).unwrap_or(i32::MAX),
        group_title: group_title(column, columns).into(),
        width: ui_width(column.width),
        can_move_left: can_step(columns, column.id, Direction::Left),
        can_move_right: can_step(columns, column.id, Direction::Right),
    }
}

/// An evaluation's tab: its name, or its place in the interface language while it has none.
pub fn evaluation_item(evaluation: &Evaluation) -> EvaluationItem {
    EvaluationItem {
        id: ui_id(evaluation.id),
        name: i18n::evaluation_name(i18n::current(), evaluation).into(),
        title: evaluation.title.as_str().into(),
        default_name: i18n::default_evaluation_name(i18n::current(), evaluation.number).into(),
    }
}

/// The title of a part's group; empty for any other column, and for a part without a group.
fn group_title(column: &Column, columns: &[Column]) -> String {
    let ColumnKind::Part { group: Some(group), .. } = column.kind else { return String::new() };
    columns.iter().find(|candidate| candidate.id == group).map(|group| group.title.clone()).unwrap_or_default()
}

/// The headers of the columns the sheet shows (see `shown`).
pub fn column_items(columns: &[Column]) -> Vec<ColumnItem> {
    shown_indexes(columns).into_iter().map(|index| column_item(&columns[index], columns)).collect()
}

/// A column's title as the sheet shows it: a name column's follows the interface language.
pub fn column_title(column: &Column) -> String {
    i18n::name_column_title(i18n::current(), column.kind.column_type())
        .map_or_else(|| column.title.clone(), str::to_owned)
}

/// `avatar` is an empty image when the pupil has no picture.
pub fn row_item(row: &SheetRow, columns: &[Column], avatar: Image) -> RowItem {
    RowItem {
        pupil_id: ui_id(row.pupil.id),
        first_name: row.pupil.first_name.as_str().into(),
        surname: row.pupil.surname.as_str().into(),
        full_name: row.pupil.full_name().into(),
        initials: initials(&row.pupil).into(),
        avatar,
        cells: model(cell_items(row, columns)),
    }
}

/// The cells of the columns the sheet shows; they are worked out from every column, hidden parts
/// included.
pub fn cell_items(row: &SheetRow, columns: &[Column]) -> Vec<CellItem> {
    let language = i18n::current();
    let weights_ok = weights_add_up(columns);
    let evaluated = evaluate_row(columns, &row.values);
    shown_indexes(columns)
        .into_iter()
        .map(|index| (evaluated[index].clone(), &columns[index], &row.values[index]))
        .map(|(cell, column, value)| {
            // typed cells keep exactly what was typed; calculated ones use the language's decimal separator
            let text = if column.kind.is_computed() { i18n::localize_number(language, &cell.text) } else { cell.text };
            CellItem {
                text: text.into(),
                invalid: cell.is_invalid,
                tone: to_ui_tone(cell.tone),
                provisional: !weights_ok && depends_on_weights(columns, column),
                own_rounding: own_rounding(column.kind, value).into(),
            }
        })
        .collect()
}

/// A setting or total formatted for display in the current language.
pub fn number(value: f64) -> String {
    i18n::localize_number(i18n::current(), &format_number(value))
}

pub fn to_ui_tone(tone: Tone) -> ui::Tone {
    match tone {
        Tone::Neutral => ui::Tone::Neutral,
        Tone::Pass => ui::Tone::Pass,
        Tone::Fail => ui::Tone::Fail,
    }
}

pub fn to_ui_type(column_type: ColumnType) -> ui::ColumnType {
    match column_type {
        ColumnType::FirstName => ui::ColumnType::FirstName,
        ColumnType::Surname => ui::ColumnType::Surname,
        ColumnType::Info => ui::ColumnType::Info,
        ColumnType::Test => ui::ColumnType::Test,
        ColumnType::Group => ui::ColumnType::Group,
        ColumnType::Part => ui::ColumnType::Part,
        ColumnType::Weighted => ui::ColumnType::Weighted,
        ColumnType::Average => ui::ColumnType::Average,
        ColumnType::Round => ui::ColumnType::Round,
    }
}

/// What the folded sidebar shows of a class: its first 3 characters (not bytes: "º" is two),
/// trimmed, since class names here are short codes ("7A", "1º B") that stay recognisable so.
pub fn short_class_name(name: &str) -> String {
    name.trim().chars().take(3).collect::<String>().trim().to_owned()
}

pub fn from_ui_type(column_type: ui::ColumnType) -> ColumnType {
    match column_type {
        ui::ColumnType::FirstName => ColumnType::FirstName,
        ui::ColumnType::Surname => ColumnType::Surname,
        ui::ColumnType::Info => ColumnType::Info,
        ui::ColumnType::Test => ColumnType::Test,
        ui::ColumnType::Group => ColumnType::Group,
        ui::ColumnType::Part => ColumnType::Part,
        ui::ColumnType::Weighted => ColumnType::Weighted,
        ui::ColumnType::Average => ColumnType::Average,
        ui::ColumnType::Round => ColumnType::Round,
    }
}

pub fn from_ui_contents(contents: ui::DuplicateContents) -> DuplicateContents {
    match contents {
        ui::DuplicateContents::Columns => DuplicateContents::Columns,
        ui::DuplicateContents::ColumnsAndPupils => DuplicateContents::ColumnsAndPupils,
        ui::DuplicateContents::Everything => DuplicateContents::Everything,
    }
}

#[cfg(test)]
mod tests {
    use super::{from_ui_type, short_class_name, to_ui_type};
    use avalio_lite_gradebook::model::ColumnType;

    #[test]
    fn every_column_type_goes_to_the_interface_and_back() {
        for column_type in [
            ColumnType::FirstName,
            ColumnType::Surname,
            ColumnType::Info,
            ColumnType::Test,
            ColumnType::Group,
            ColumnType::Part,
            ColumnType::Weighted,
            ColumnType::Average,
            ColumnType::Round,
        ] {
            assert_eq!(from_ui_type(to_ui_type(column_type)), column_type);
        }
    }

    #[test]
    fn short_class_names_are_the_first_three_characters_trimmed() {
        assert_eq!(short_class_name("7A"), "7A");
        assert_eq!(short_class_name("1º ESO A"), "1º", "characters, not bytes, and the space is trimmed");
        assert_eq!(short_class_name("  Matemáticas"), "Mat");
        assert_eq!(short_class_name(""), "");
        assert_eq!(short_class_name("🍎🍐🍊🍋"), "🍎🍐🍊", "multi-byte characters don't panic");
    }
}

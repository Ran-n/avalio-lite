/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/01 23:20:28.174011
+ Revised: 	2026/12/02 02:58:29.300561
*/

//! A group and its parts are one block on the sheet: the parts side by side, the group's own mark
//! right after them, under one header. Nothing else ever comes between them. These pure functions
//! work out the order of a class's columns with that kept: gathered, one place left or right, or
//! dropped at a place. `order` saves what they decide.

use super::groups::parts_of;
use super::order::Direction;
use crate::gradebook::model::{Column, ColumnKind};

/// The column ids in sheet order with each group's parts gathered right before it, in their own
/// order; every other column keeps its place among the rest. A part whose group isn't among
/// `columns` stays where it is.
pub(super) fn grouped(columns: &[Column]) -> Vec<i64> {
    units(columns).concat()
}

/// The sheet as blocks: a group with its parts is one, every other column one of its own.
fn units(columns: &[Column]) -> Vec<Vec<i64>> {
    columns
        .iter()
        .filter(|column| group_of(columns, column).is_none())
        .map(|column| match column.kind {
            ColumnKind::Group { .. } => parts_of(columns, column.id).map(|part| part.id).chain([column.id]).collect(),
            _ => vec![column.id],
        })
        .collect()
}

/// The group a part is in, when that group is among `columns`.
fn group_of(columns: &[Column], column: &Column) -> Option<i64> {
    let ColumnKind::Part { group: Some(group), .. } = column.kind else { return None };
    columns.iter().any(|candidate| candidate.id == group).then_some(group)
}

/// The order after `moving` goes one place left or right: a part among its group's parts only, any
/// other column (a group with its parts) past the whole block beside it. `None` when `moving`
/// isn't among `columns`; the same order at either end.
pub(super) fn stepped(columns: &[Column], moving: i64, direction: Direction) -> Option<Vec<i64>> {
    let column = columns.iter().find(|column| column.id == moving)?;
    if let Some(group) = group_of(columns, column) {
        let mut parts = part_ids(columns, group);
        let at = parts.iter().position(|part| *part == moving)?;
        swap_beside(&mut parts, at, direction);
        return Some(with_parts(columns, group, parts));
    }
    let mut units = units(columns);
    let at = units.iter().position(|unit| unit.last() == Some(&moving))?;
    swap_beside(&mut units, at, direction);
    Some(units.concat())
}

/// Whether moving column `moving` one place in `direction` changes the order.
pub fn can_step(columns: &[Column], moving: i64, direction: Direction) -> bool {
    stepped(columns, moving, direction).is_some_and(|order| order != grouped(columns))
}

/// Swaps `items[at]` with the item beside it in `direction`; nothing at either end.
fn swap_beside<T>(items: &mut [T], at: usize, direction: Direction) {
    let other = match direction {
        Direction::Left => at.checked_sub(1),
        Direction::Right => Some(at + 1).filter(|next| *next < items.len()),
    };
    if let Some(other) = other {
        items.swap(at, other);
    }
}

/// The order after `moving` is dropped at `index`, counted among the columns in `grouped` order
/// with `moving` taken out (the place before the column now there; past the end means last). A
/// part stays among its group's parts, the nearest place to the drop; a group goes with its parts;
/// any other column dropped inside a block goes to the block's nearer edge. `None` when `moving`
/// isn't among `columns`.
pub(super) fn dropped(columns: &[Column], moving: i64, index: usize) -> Option<Vec<i64>> {
    let column = columns.iter().find(|column| column.id == moving)?;
    let rest: Vec<i64> = grouped(columns).into_iter().filter(|id| *id != moving).collect();
    let before = rest.get(index).copied();
    if let Some(group) = group_of(columns, column) {
        let mut parts: Vec<i64> = part_ids(columns, group).into_iter().filter(|id| *id != moving).collect();
        parts.insert(part_place(&parts, &rest, group, before), moving);
        return Some(with_parts(columns, group, parts));
    }
    let mut units = units(columns);
    let from = units.iter().position(|unit| unit.last() == Some(&moving))?;
    let unit = units.remove(from);
    if before.is_some_and(|id| unit.contains(&id)) {
        units.insert(from, unit);
        return Some(units.concat());
    }
    let to = before.map_or(units.len(), |id| unit_edge(&units, id));
    units.insert(to, unit);
    Some(units.concat())
}

/// The unit place for a drop before column `id`: before its unit when it starts one, else (inside
/// a block) the block's nearer edge.
fn unit_edge(units: &[Vec<i64>], id: i64) -> usize {
    let Some(at) = units.iter().position(|unit| unit.contains(&id)) else { return units.len() };
    let inside = units[at].iter().position(|member| *member == id).unwrap_or(0);
    if inside * 2 <= units[at].len() { at } else { at + 1 }
}

/// Where among its sibling `parts` a part dropped before `before` (the column now at the drop, in
/// `rest`) goes: before that sibling; at the end when it is the group itself or there is none;
/// else first or last, by the side of the block the drop is on.
fn part_place(parts: &[i64], rest: &[i64], group: i64, before: Option<i64>) -> usize {
    match before {
        Some(id) if id == group => parts.len(),
        Some(id) => parts.iter().position(|part| *part == id).unwrap_or_else(|| {
            let (drop, block) =
                (rest.iter().position(|other| *other == id), rest.iter().position(|other| *other == group));
            if drop < block { 0 } else { parts.len() }
        }),
        None => parts.len(),
    }
}

/// The parts of `group`, in sheet order.
fn part_ids(columns: &[Column], group: i64) -> Vec<i64> {
    parts_of(columns, group).map(|part| part.id).collect()
}

/// The `grouped` order with `group`'s parts in the order `parts`.
fn with_parts(columns: &[Column], group: i64, parts: Vec<i64>) -> Vec<i64> {
    let mut parts = Some(parts);
    units(columns)
        .into_iter()
        .flat_map(|unit| match unit.last() {
            Some(last) if *last == group => parts.take().unwrap_or_default().into_iter().chain([group]).collect(),
            _ => unit,
        })
        .collect()
}

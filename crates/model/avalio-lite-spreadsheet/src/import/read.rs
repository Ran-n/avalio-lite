/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:39:46.470617
+ Revised: 	2026/12/27 20:41:28.113538
*/

//! Reading the workbook's first tab into text cells, as the sheet would show them: the headers
//! of its first row, the names' columns among them, and one row per pupil below.

use std::collections::BTreeMap;
use std::io::{Read, Seek};
use std::panic::{self, AssertUnwindSafe};
use std::path::Path;

use calamine::{Data, Reader, Sheets, Style, open_workbook_auto};

use super::cell::cell_text;
use super::{ImportRow, ImportTable, NameHeaders};
use avalio_lite_error::{AppError, Result};
use avalio_lite_gradebook::model::{name_match_key, split_listed_name};

/// The first tab of the workbook at `path` (.xlsx, .xls or .ods), its name columns found by their
/// headers: the first-name and surname columns wherever their headers are, else the whole name in
/// column A.
pub fn read_table(path: &Path, names: &NameHeaders) -> Result<ImportTable> {
    // a malformed file could make the reader panic; that is a file it can't read, not a crash
    panic::catch_unwind(AssertUnwindSafe(|| read_first_tab(path, names))).unwrap_or_else(|_| {
        Err(AppError::SpreadsheetRead { path: path.to_path_buf(), reason: "the reader panicked".to_owned() })
    })
}

fn read_first_tab(path: &Path, names: &NameHeaders) -> Result<ImportTable> {
    let read_error = |reason: String| AppError::SpreadsheetRead { path: path.to_path_buf(), reason };
    let mut workbook = open_workbook_auto(path).map_err(|error| read_error(error.to_string()))?;
    let no_pupils = || AppError::NoPupilsInFile(path.to_path_buf());
    let first = workbook.sheet_names().into_iter().next().ok_or_else(no_pupils)?;
    let cells = read_cells(&mut workbook, &first).map_err(read_error)?;
    // the headers are the first row holding anything, which needn't be row 1, and the names' fallback
    // column the first column that does
    let span = Span::of(&cells).ok_or_else(no_pupils)?;
    let mut grid = Grid { cells: &cells, error_cells: 0 };
    let (found, header_columns, headers) = read_headers(&mut grid, span, names);
    let (rows, unnamed_rows) = read_pupils(&mut grid, span, found, &header_columns);
    if rows.is_empty() {
        return Err(no_pupils());
    }
    let header_columns = header_columns.into_iter().map(|column| column as usize).collect();
    Ok(ImportTable { header_columns, headers, rows, error_cells: grid.error_cells, unnamed_rows })
}

/// A tab's cells that hold something, by row and column.
type Cells = BTreeMap<(u32, u32), Data>;

/// The cells of the tab called `name`. An .xlsx is read cell by cell: a whole grid out to a stray value in
/// Excel's last row would take gigabytes. A percentage is the number it shows, 85 for 85 %, not the 0.85
/// stored, which would pass for a mark; the other formats don't say which cells are one.
fn read_cells<R: Read + Seek>(workbook: &mut Sheets<R>, name: &str) -> std::result::Result<Cells, String> {
    let mut cells = Cells::new();
    if let Sheets::Xlsx(workbook) = workbook {
        let mut reader = workbook.worksheet_cells_reader(name).map_err(|error| error.to_string())?;
        let percentages: Vec<bool> = reader.styles().iter().map(shows_percentages).collect();
        while let Some((cell, style)) = reader.next_cell_with_style_id().map_err(|error| error.to_string())? {
            let data = match Data::from(cell.get_value().clone()) {
                Data::Float(share) if percentages.get(style) == Some(&true) => Data::Float(share * 100.0),
                data => data,
            };
            cells.insert(cell.get_position(), data);
        }
    } else {
        let range = workbook.worksheet_range(name).map_err(|error| error.to_string())?;
        let (top, left) = range.start().unwrap_or_default();
        let absolute = |(row, column): (usize, usize)| (top + row as u32, left + column as u32);
        cells.extend(range.used_cells().map(|(row, column, data)| (absolute((row, column)), data.clone())));
    }
    // a space or a formula giving "" only looks blank, and is; an error stays, to be counted
    cells.retain(|_, data| matches!(data, Data::Error(_)) || cell_text(data).is_some());
    Ok(cells)
}

fn shows_percentages(style: &Style) -> bool {
    /// Excel's own `0%` and `0.00%`
    const BUILT_IN: [u32; 2] = [9, 10];
    style.number_format.as_ref().is_some_and(|format| {
        has_percent_sign(&format.format_code) || format.format_id.is_some_and(|id| BUILT_IN.contains(&id))
    })
}

/// Whether a number format multiplies by 100: only a bare `%` does. One in quotes, or after the marks that
/// make the next character plain text (`\`) or a space of its width or fill (`_`, `*`), is just shown.
fn has_percent_sign(format: &str) -> bool {
    let mut characters = format.chars();
    let mut is_quoted = false;
    while let Some(character) = characters.next() {
        match character {
            '"' => is_quoted = !is_quoted,
            '%' if !is_quoted => return true,
            '\\' | '_' | '*' if !is_quoted => drop(characters.next()),
            _ => {}
        }
    }
    false
}

/// The cells of the first tab, from its first row and column to its last column.
#[derive(Debug, Clone, Copy)]
struct Span {
    first_row: u32,
    first_column: u32,
    last_column: u32,
}

impl Span {
    /// `None` for a tab with nothing in it but errors, which read as empty and don't start a table.
    fn of(cells: &Cells) -> Option<Self> {
        let filled = || cells.iter().filter(|(_, data)| !matches!(data, Data::Error(_))).map(|(place, _)| *place);
        let columns = || filled().map(|(_, column)| column);
        Some(Self { first_row: filled().next()?.0, first_column: columns().min()?, last_column: columns().max()? })
    }
}

/// The tab's cells as text, counting the error cells read as empty.
struct Grid<'a> {
    cells: &'a Cells,
    /// cells holding an Excel error (`#DIV/0!`, `#N/A`), read as empty
    error_cells: usize,
}

impl Grid<'_> {
    /// The cell's text, or `None` when it is empty or an error.
    fn text(&mut self, row: u32, column: u32) -> Option<String> {
        let data = self.cells.get(&(row, column))?;
        if matches!(data, Data::Error(_)) {
            self.error_cells += 1;
        }
        cell_text(data)
    }

    /// Whether a row is the note this app's export puts under the marks while the weights don't add up to
    /// 100 %, in any language and from any version: a percentage alone in its row. With anything beside it,
    /// it may be a pupil's.
    fn is_weights_note(&self, row: u32) -> bool {
        let mut filled = self.cells.range((row, 0)..=(row, u32::MAX));
        let (Some((_, only)), None) = (filled.next(), filled.next()) else { return false };
        cell_text(only).is_some_and(|text| text.contains("100") && text.contains('%'))
    }
}

/// The first row's headers: where the names are, the columns of the other headers (as columns of
/// the sheet), and those headers' text.
fn read_headers(grid: &mut Grid, span: Span, names: &NameHeaders) -> (NameColumns, Vec<u32>, Vec<String>) {
    let columns = span.first_column..=span.last_column;
    let first_row: Vec<String> =
        columns.clone().map(|column| grid.text(span.first_row, column).unwrap_or_default()).collect();
    let found = NameColumns::find(&first_row, names).offset_by(span.first_column);
    let header_columns: Vec<u32> = columns.filter(|column| !found.holds(*column)).collect();
    let headers =
        header_columns.iter().map(|column| first_row[(column - span.first_column) as usize].clone()).collect();
    (found, header_columns, headers)
}

/// Every row under the headers: the pupils, and how many rows were skipped as unnamed.
fn read_pupils(grid: &mut Grid, span: Span, found: NameColumns, header_columns: &[u32]) -> (Vec<ImportRow>, usize) {
    let mut rows = Vec::new();
    let mut unnamed_rows = 0;
    let mut filled: Vec<u32> = grid.cells.keys().map(|(row, _)| *row).filter(|row| *row > span.first_row).collect();
    filled.dedup();
    for row in filled {
        if grid.is_weights_note(row) {
            continue;
        }
        match read_row(grid, row, found, header_columns) {
            RowRead::Pupil(pupil) => rows.push(pupil),
            RowRead::Unnamed => unnamed_rows += 1,
            RowRead::Blank => {}
        }
    }
    (rows, unnamed_rows)
}

/// What a row under the headers holds.
enum RowRead {
    Pupil(ImportRow),
    /// no first name, but something else in the row: counted, so the report can say it was skipped
    Unnamed,
    /// nothing but errors in it
    Blank,
}

/// One row: its pupil when it has a first name. A row with no first name isn't a pupil, even with
/// a surname; one with anything else in it is `Unnamed`.
fn read_row(grid: &mut Grid, row: u32, found: NameColumns, header_columns: &[u32]) -> RowRead {
    let surname = found.surname.and_then(|column| grid.text(row, column));
    let values: Vec<Option<String>> = header_columns.iter().map(|column| grid.text(row, *column)).collect();
    let Some(first_name) = grid.text(row, found.first_name) else {
        let has_content = surname.is_some() || values.iter().any(Option::is_some);
        return if has_content { RowRead::Unnamed } else { RowRead::Blank };
    };
    let (first_name, surname) = split_name(first_name, surname, found);
    RowRead::Pupil(ImportRow { first_name, surname, values })
}

/// A pupil's names. With no surname column, a name written surname first ("Pérez López, Ana") is
/// split at its comma, as school lists write it; otherwise the first name stands alone.
fn split_name(first_name: String, surname: Option<String>, found: NameColumns) -> (String, String) {
    match surname {
        Some(surname) => (first_name, surname),
        None if found.surname.is_none() => split_listed_name(&first_name).unwrap_or((first_name, String::new())),
        None => (first_name, String::new()),
    }
}

/// Where a file keeps its pupils' names, from the headers of its first row (compared as names are,
/// in any language): the column headed by a first-name label and the one headed by a surname label,
/// wherever they are. With no first-name header, column A holds the first name (or the whole name,
/// when there is no surname header either), or column B when column A is the surname.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct NameColumns {
    first_name: u32,
    surname: Option<u32>,
}

impl NameColumns {
    fn find(first_row: &[String], names: &NameHeaders) -> Self {
        let keys: Vec<String> = first_row.iter().map(|header| name_match_key(header)).collect();
        let headed = |label: &str| {
            let label = name_match_key(label);
            keys.iter().position(|key| *key == label).map(|index| index as u32)
        };
        // both headers of one language first: "Nom" is the first name in Catalan and the surname in French
        let pair = |(first_name, surname): (&&str, &&str)| headed(first_name).zip(headed(surname));
        if let Some((first_name, surname)) = names.first_name.iter().zip(names.surname).find_map(pair) {
            return Self { first_name, surname: Some(surname) };
        }
        let first_name = names.first_name.iter().find_map(|label| headed(label));
        let surname = names.surname.iter().find_map(|label| headed(label)).filter(|column| Some(*column) != first_name);
        Self { first_name: first_name.unwrap_or(if surname == Some(0) { 1 } else { 0 }), surname }
    }

    /// The columns found among headers read from column `first` on, as columns of the sheet.
    fn offset_by(self, first: u32) -> Self {
        Self { first_name: self.first_name + first, surname: self.surname.map(|column| column + first) }
    }

    fn holds(&self, column: u32) -> bool {
        column == self.first_name || Some(column) == self.surname
    }
}

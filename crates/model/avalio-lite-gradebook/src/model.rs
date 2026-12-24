/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/27 23:00:54.337118
+ Revised: 	2026/12/24 23:02:19.543157
*/

//! The gradebook's data types: classes, pupils, the columns and their kinds, and a sheet's rows.
//! How names are cleaned, matched and sorted is in `names`.

mod names;

pub use names::{clean_name, clean_surname, full_name, name_match_key, name_sort_key, split_listed_name};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClassSummary {
    pub id: i64,
    pub name: String,
    pub pupil_count: i64,
}

/// One evaluation of a class (first, second, third...), with a sheet of its own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Evaluation {
    pub id: i64,
    /// its place in the class, from 1
    pub number: usize,
    /// the name the teacher gave it; empty while it goes by its number, in the interface language
    pub title: String,
}

/// A pupil, shared by every class they are in. The first name is never empty; the surname may be
/// (some pupils have one name, and pupils from before surnames existed have none).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Pupil {
    pub id: i64,
    pub first_name: String,
    pub surname: String,
}

impl Pupil {
    /// The name as one string, for confirmations and screen readers: "Ana Pérez López", or just
    /// "Ana" without a surname.
    pub fn full_name(&self) -> String {
        full_name(&self.first_name, &self.surname)
    }

    /// The name as lists show and sort it, surname first: "Pérez López, Ana", or just "Ana"
    /// without a surname.
    pub fn listed_name(&self) -> String {
        if self.surname.is_empty() { self.first_name.clone() } else { format!("{}, {}", self.surname, self.first_name) }
    }

    /// Where lists put the pupil: by surname, then by first name, so "Pérez, Bea" comes before "Pérez López,
    /// Ana"; without a surname, by the first name among the surnames.
    pub fn sort_key(&self) -> (String, String) {
        if self.surname.is_empty() {
            (name_sort_key(&self.first_name), String::new())
        } else {
            (name_sort_key(&self.surname), name_sort_key(&self.first_name))
        }
    }
}

/// A column's kind without its settings. Every kind but the name columns can be added (see
/// `columns::add_column`, which gives the settings sensible defaults); a class gets its one first-name
/// and one surname column when it is created.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ColumnType {
    FirstName,
    Surname,
    Info,
    Test,
    Group,
    Part,
    Weighted,
    Average,
    Round,
}

/// Names new columns: the gradebook numbers them, the caller says how a title reads.
pub trait ColumnTitles {
    fn default_title(&self, column_type: ColumnType, number: usize) -> String;
    /// What `evaluation` is called: the name it was given, or its place in the year.
    fn evaluation_name(&self, evaluation: &Evaluation) -> String;
}

/// A column's kind together with the settings that kind uses.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum ColumnKind {
    /// The pupil's first name or surname: stored with the pupil (shared by their classes), so the
    /// column holds no cells and no settings, only its place and width in this class.
    FirstName,
    Surname,
    Info,
    /// `bonus` tests are extra credit: their weight counts on top of the normal tests' 100 %.
    Test {
        weight: f64,
        max_score: f64,
        bonus: bool,
    },
    /// Counts towards the final grade as a test does, but its mark is the mean of its parts' (each
    /// out of its own maximum), out of `max_score`. `parts_hidden` folds the parts out of the sheet.
    Group {
        weight: f64,
        max_score: f64,
        bonus: bool,
        parts_hidden: bool,
    },
    /// A mark out of `max_score` that counts only through its group; `None` when it has none (the
    /// group was deleted outside the app), and then counts nowhere.
    Part {
        max_score: f64,
        group: Option<i64>,
    },
    Weighted {
        max_score: f64,
    },
    Average {
        max_score: f64,
    },
    /// `source`'s value to `decimals` places, rounding up from `up_from` hundredths of the last
    /// place on: 50 rounds 4.5 up to 5, 60 rounds it down to 4 and 4.6 up to 5.
    Round {
        source: Option<i64>,
        decimals: u8,
        up_from: u8,
    },
}

impl ColumnKind {
    pub fn column_type(&self) -> ColumnType {
        match self {
            Self::FirstName => ColumnType::FirstName,
            Self::Surname => ColumnType::Surname,
            Self::Info => ColumnType::Info,
            Self::Test { .. } => ColumnType::Test,
            Self::Group { .. } => ColumnType::Group,
            Self::Part { .. } => ColumnType::Part,
            Self::Weighted { .. } => ColumnType::Weighted,
            Self::Average { .. } => ColumnType::Average,
            Self::Round { .. } => ColumnType::Round,
        }
    }

    /// Groups, final grades, averages and roundings are calculated; names and typed cells are not.
    pub fn is_computed(&self) -> bool {
        matches!(self, Self::Group { .. } | Self::Weighted { .. } | Self::Average { .. } | Self::Round { .. })
    }

    /// Info, test and part columns hold the marks and notes typed into them; names live with the
    /// pupil, and the rest are calculated (a rounded column's cells hold a pupil's own rounding, which
    /// is a setting, not a mark: see `cells::set_own_round_up_from`).
    pub fn holds_cells(&self) -> bool {
        matches!(self, Self::Info | Self::Test { .. } | Self::Part { .. })
    }

    /// The first-name and surname columns.
    pub fn is_name(&self) -> bool {
        matches!(self, Self::FirstName | Self::Surname)
    }

    /// A rounded column may round a test, a group, a final grade or an average: not another rounded
    /// column, which rules out cycles, nor a part, which counts only through its group.
    pub fn can_be_rounded(&self) -> bool {
        matches!(self, Self::Test { .. } | Self::Group { .. } | Self::Weighted { .. } | Self::Average { .. })
    }
}

impl ColumnType {
    /// Every type, in the order the interface lists them.
    pub const ALL: [Self; 9] = [
        Self::FirstName,
        Self::Surname,
        Self::Info,
        Self::Test,
        Self::Group,
        Self::Part,
        Self::Weighted,
        Self::Average,
        Self::Round,
    ];

    /// The type stored as `code`; `None` for a code no version of the app has written.
    pub fn from_code(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|column_type| column_type.code() == code)
    }

    /// The word a column's type is stored as.
    pub fn code(self) -> &'static str {
        match self {
            Self::FirstName => "first_name",
            Self::Surname => "surname",
            Self::Info => "info",
            Self::Test => "test",
            Self::Group => "group",
            Self::Part => "part",
            Self::Weighted => "weighted",
            Self::Average => "average",
            Self::Round => "round",
        }
    }
}

/// What a duplicated class brings along (see `classes::duplicate_class`). An enum rather than two
/// flags, so marks without pupils can't be asked for.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DuplicateContents {
    /// The evaluations with their columns and settings, no pupils.
    Columns,
    /// The evaluations with their columns, and the same pupils, with empty marks.
    ColumnsAndPupils,
    /// An exact copy: evaluations, columns, pupils and every typed mark.
    Everything,
}

/// The narrowest any column can be set to, in logical pixels: it still fits a "10.00" pill.
pub const MIN_COLUMN_WIDTH: u16 = 72;
/// The widest any column can be set to.
pub const MAX_COLUMN_WIDTH: u16 = 640;

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub id: i64,
    pub title: String,
    pub kind: ColumnKind,
    /// The width the user dragged it to, in logical pixels; `None` follows the default for its kind.
    pub width: Option<u16>,
}

/// `width` within `min..=MAX_COLUMN_WIDTH`; `None` (the default width) stays `None`.
pub fn clamp_width(width: Option<u16>, min: u16) -> Option<u16> {
    width.map(|width| width.clamp(min, MAX_COLUMN_WIDTH))
}

/// One pupil's row: the value per column, in column order: the pupil's first name or surname in the
/// name columns, the typed text in the others ("" when empty or computed). In a rounded column it is
/// the pupil's own place to round up from, in hundredths ("40"), or "" when they follow the column's.
#[derive(Debug, Clone, PartialEq)]
pub struct SheetRow {
    pub pupil: Pupil,
    pub values: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sheet {
    pub columns: Vec<Column>,
    pub rows: Vec<SheetRow>,
}

#[cfg(test)]
mod tests {
    use super::Pupil;

    fn pupil(first_name: &str, surname: &str) -> Pupil {
        Pupil { id: 1, first_name: first_name.to_owned(), surname: surname.to_owned() }
    }

    #[test]
    fn a_full_name_joins_with_one_space_and_drops_an_empty_surname() {
        assert_eq!(pupil("Ana", "Pérez López").full_name(), "Ana Pérez López");
        assert_eq!(pupil("Ana", "").full_name(), "Ana");
    }

    #[test]
    fn a_listed_name_puts_the_surname_first() {
        assert_eq!(pupil("Ana", "Pérez López").listed_name(), "Pérez López, Ana");
        assert_eq!(pupil("Ana", "").listed_name(), "Ana");
    }
}

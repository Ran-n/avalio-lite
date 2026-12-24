/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 00:26:07.378811
+ Revised: 	2026/12/24 23:02:49.215570
*/

//! The spreadsheet topic of `Message`. Its texts are in `english/spreadsheet.rs` and
//! `galician/spreadsheet.rs`.

/// The texts about Excel: exports and imports, and what an import left out.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SpreadsheetMessage<'a> {
    SheetExported {
        class: &'a str,
        path: &'a str,
    },
    /// the `count` texts an export cut because a cell of Excel couldn't hold them; `first` is where the
    /// first one is ("Ana Pérez, Notes")
    ExportCutCells {
        count: usize,
        first: &'a str,
    },
    SpreadsheetFileType,
    /// the note under an exported sheet whose final grades are provisional; `total` is localized
    ExportWeightsWarning {
        total: &'a str,
    },
    /// the note on an exported year's grades while they can still change
    ExportYearProvisional,
    /// the note on an exported grade that is a pass by its number, of a pupil who fails because of an
    /// evaluation that must be passed
    ExportHeldBack,
    ConfirmImportOverwrite {
        count: usize,
        class: &'a str,
    },
    ImportDone {
        pupils: usize,
        new_pupils: usize,
        marks: usize,
        class: &'a str,
    },
    /// the `count` headers an import ignored, already joined
    ImportLeftOut {
        headers: &'a str,
        count: usize,
    },
    ImportErrorCells {
        count: usize,
    },
    /// rows of the file with marks or a surname but no first name, skipped
    ImportUnnamedRows {
        count: usize,
    },
}

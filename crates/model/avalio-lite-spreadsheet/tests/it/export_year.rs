/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:23:36.516512
+ Revised: 	2026/12/25 16:05:21.256054
*/

//! The Final tab as a workbook: what its columns are, and the marks as numbers.

use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_gradebook::{cells, classes, columns, evaluations, pupils, year};
use avalio_lite_spreadsheet::export::export_year;
use avalio_lite_ui_texts::{Language, Wording};
use calamine::{Data, Reader, Xlsx, open_workbook};

use crate::support::{Scratch, text};

/// "1A" with Ana, marked 4 and 5.2 in two evaluations of one test.
fn two_evaluations(scratch: &Scratch) -> (i64, i64, i64) {
    let connection = &scratch.connection;
    let class = classes::create_class(connection, "1A").unwrap();
    let first = evaluations::first_evaluation(connection, class).unwrap();
    let ana = pupils::add_new_pupil(connection, class, "Ana", "Pérez").unwrap();
    let exam = scratch.column(first, ColumnType::Test, "Exam");
    columns::set_weight(connection, exam, "100").unwrap();
    scratch.column(first, ColumnType::Weighted, "Total");
    let second = evaluations::add_evaluation(connection, class).unwrap();
    let other = columns::list_columns(connection, second).unwrap()[2].id;
    cells::set_cell(connection, exam, ana, "4").unwrap();
    cells::set_cell(connection, other, ana, "5,2").unwrap();
    (class, first, ana)
}

fn exported(scratch: &Scratch, class: i64) -> Vec<Vec<Data>> {
    let path = scratch.path("year.xlsx");
    export_year(&scratch.connection, class, Wording(Language::English), &path).unwrap();
    let mut workbook: Xlsx<_> = open_workbook(&path).unwrap();
    assert_eq!(workbook.sheet_names(), ["1A"]);
    workbook.worksheet_range("1A").unwrap().rows().map(<[Data]>::to_vec).collect()
}

#[test]
fn the_year_goes_out_as_numbers_under_the_tab_s_headers() {
    let scratch = Scratch::new();
    let (class, _, _) = two_evaluations(&scratch);
    let rows = exported(&scratch, class);
    let headers = ["First name", "Surname", "1st evaluation", "2nd evaluation", "Final grade", "Rounded"];
    assert_eq!(rows[0], headers.map(text));
    let marks = [4.0, 5.2, 4.6, 5.0].map(Data::Float);
    assert_eq!(rows[1], [vec![text("Ana"), text("Pérez")], marks.to_vec()].concat());
}

#[test]
fn a_resit_too_long_for_excel_is_cut_and_its_place_said() {
    let scratch = Scratch::new();
    let (class, first, ana) = two_evaluations(&scratch);
    year::set_resit(&scratch.connection, first, ana, &"x".repeat(40_000)).unwrap();
    let path = scratch.path("year.xlsx");
    let cuts = export_year(&scratch.connection, class, Wording(Language::English), &path).unwrap();
    assert_eq!((cuts.count(), cuts.first()), (1, Some("Ana Pérez, 1st evaluation: Resit")));
}

#[test]
fn resits_that_count_go_out_even_while_the_tab_hides_them() {
    let scratch = Scratch::new();
    let (class, first, ana) = two_evaluations(&scratch);
    year::set_resit(&scratch.connection, first, ana, "6").unwrap();
    year::set_year_exam(&scratch.connection, class, ana, "ill").unwrap();
    let rows = exported(&scratch, class);
    assert_eq!((&rows[0][3], &rows[0][6]), (&text("1st evaluation: Resit"), &text("Year exam")));
    assert_eq!((&rows[1][3], &rows[1][6]), (&Data::Float(6.0), &text("ill")), "one that isn't a mark stays text");
    assert_eq!(rows[1][7], Data::Float(5.6));
}

#[test]
fn a_year_that_can_still_change_says_so_on_its_grade() {
    let scratch = Scratch::new();
    let (class, ..) = two_evaluations(&scratch);
    assert!(!has_notes(&scratch, class), "both evaluations are marked");
    evaluations::add_evaluation(&scratch.connection, class).unwrap();
    // one with no grade, which can't change, comes first
    pupils::add_new_pupil(&scratch.connection, class, "Aaron", "Abad").unwrap();
    assert!(has_notes(&scratch, class), "the third isn't");
}

#[test]
fn shown_resits_go_out_before_any_is_typed() {
    let scratch = Scratch::new();
    let (class, ..) = two_evaluations(&scratch);
    year::set_resits_shown(&scratch.connection, class, true).unwrap();
    assert_eq!(exported(&scratch, class)[0][3], text("1st evaluation: Resit"));
}

#[test]
fn a_pass_by_its_number_that_fails_the_year_says_why() {
    let scratch = Scratch::new();
    let (class, first, _) = two_evaluations(&scratch);
    assert!(!has_notes(&scratch, class), "a 4.6 that rounds to 5 passes");
    year::set_must_pass(&scratch.connection, first, true).unwrap();
    assert!(has_notes(&scratch, class), "her 4 in the first holds her back");
}

/// Whether the exported year has a note on some cell.
fn has_notes(scratch: &Scratch, class: i64) -> bool {
    let path = scratch.path("year.xlsx");
    export_year(&scratch.connection, class, Wording(Language::English), &path).unwrap();
    let bytes = std::fs::read(&path).unwrap();
    // the notes' own part of the workbook, named in its (uncompressed) list of files
    bytes.windows(b"xl/comments1.xml".len()).any(|window| window == b"xl/comments1.xml")
}

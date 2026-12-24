/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/23 18:23:36.516512
+ Revised: 	2026/12/24 13:15:00.042337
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

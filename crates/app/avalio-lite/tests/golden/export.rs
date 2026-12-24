/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 15:08:10.301363
+ Revised: 	2026/12/10 11:31:54.452324
*/

//! The Excel export and the schema, as text dumps compared with their samples.

use std::fs;
use std::path::Path;

use avalio_lite_db as db;
use avalio_lite_gradebook::classes;
use avalio_lite_ui_texts::{Language, Wording};

use crate::database::fill_current;
use crate::{golden, updating};

/// Every tab of a workbook as tab-separated text: a `# name` line per tab, then its rows, each
/// cell marked with its type (`n:` number, `s:` text), so a number exported as text shows up.
fn workbook_dump(path: &Path) -> String {
    use calamine::{Data, Reader, Xlsx};
    let mut workbook: Xlsx<_> = calamine::open_workbook(path).unwrap();
    let mut dump = String::new();
    for name in workbook.sheet_names() {
        dump.push_str(&format!("# {name}\n"));
        for row in workbook.worksheet_range(&name).unwrap().rows() {
            let cells: Vec<String> = row
                .iter()
                .map(|cell| match cell {
                    Data::Empty => String::new(),
                    Data::Float(number) => format!("n:{number}"),
                    Data::String(text) => format!("s:{text}"),
                    other => panic!("an export only has numbers and text, not {other:?}"),
                })
                .collect();
            dump.push_str(&cells.join("\t"));
            dump.push('\n');
        }
    }
    dump
}

/// The export of the golden class. The .xlsx bytes hold a timestamp, so its contents are compared.
#[test]
fn the_sheet_export_matches_the_golden_dump() {
    let dir = tempfile::tempdir().unwrap();
    let connection = db::open(&dir.path().join("x.db"), None).unwrap();
    fill_current(&connection);
    let class = classes::list_classes(&connection).unwrap()[0].id;
    let path = dir.path().join("1A.xlsx");
    avalio_lite_spreadsheet::export::export_sheet(&connection, class, Wording(Language::English), &path).unwrap();
    let dump = workbook_dump(&path);
    if updating() {
        fs::write(golden("sheet-export.tsv"), &dump).unwrap();
    }
    let expected = fs::read_to_string(golden("sheet-export.tsv")).unwrap().replace('\r', "");
    assert_eq!(dump, expected, "the export changed; see the module docs");
}

/// The schema a fresh database gets, as SQLite stores it. Changing it needs a new migration, and
/// a deliberate update of this sample.
#[test]
fn the_schema_matches_the_golden_dump() {
    let dir = tempfile::tempdir().unwrap();
    let connection = db::open(&dir.path().join("x.db"), None).unwrap();
    let mut statement = connection
        .prepare("SELECT sql FROM sqlite_master WHERE sql IS NOT NULL AND name NOT LIKE 'sqlite_%' ORDER BY name")
        .unwrap();
    let dump: Vec<String> = statement.query_map([], |row| row.get(0)).unwrap().map(Result::unwrap).collect();
    let dump = format!("{};\n", dump.join(";\n\n"));
    if updating() {
        fs::write(golden("schema.sql"), &dump).unwrap();
    }
    assert_eq!(dump, fs::read_to_string(golden("schema.sql")).unwrap(), "the schema changed; see the module docs");
}

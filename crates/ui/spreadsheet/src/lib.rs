/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/29 10:48:30.870291
+ Revised: 	2026/12/24 23:02:32.883491
*/

//! The sheet's Excel menu entries: export the open evaluation to a workbook, and import pupils and
//! marks from one.

use avalio_lite_ui_workspace::sheet::{FINAL_TAB, current_class_id, current_evaluation_id};
use std::cell::RefCell;
use std::path::{Path, PathBuf};
use std::rc::Rc;

use slint::{ComponentHandle, Model};

use avalio_lite_config::documents_dir;
use avalio_lite_gradebook::model::ColumnType;
use avalio_lite_spreadsheet::export::{self, CutCells};
use avalio_lite_spreadsheet::import::{self, ImportSummary, LeftOut};
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook};
use avalio_lite_ui_texts::{self as i18n, Language, Message, SheetMessage, SpreadsheetMessage, Wording};
use avalio_lite_ui_workspace::dialogs::FileKind;
use avalio_lite_ui_workspace::screens::{Redraw, SharedScreens};
use avalio_lite_ui_workspace::view::show_status;
use avalio_lite_ui_workspace::{SharedDialogs, with_window};

pub fn wire(window: &AppWindow, dialogs: &SharedDialogs, screens: &SharedScreens) {
    wire_export(window, dialogs, screens);
    wire_import(window, dialogs, screens);
}

fn wire_export(window: &AppWindow, dialogs: &SharedDialogs, screens: &SharedScreens) {
    // the folder of the last export in this session, where the next one starts
    let last_folder: Rc<RefCell<Option<PathBuf>>> = Rc::default();
    let (screens, dialogs) = (screens.clone(), dialogs.clone());
    window.global::<Gradebook>().on_export_sheet(with_window(window, move |window| {
        let class = window.global::<Gradebook>().get_class_name();
        let start = last_folder.borrow().clone().unwrap_or_else(documents_dir);
        let proposed =
            format!("{}.{}", export::file_name(&proposed_name(window)), FileKind::Spreadsheet.save_extensions()[0]);
        let Some(path) = dialogs.save_file(FileKind::Spreadsheet, &start, &proposed) else { return };
        let evaluation_id = current_evaluation_id(window);
        let mut cuts = CutCells::default();
        let exported = screens.run_on_sheet(window, "export sheet", &mut |connection| {
            cuts = if evaluation_id == FINAL_TAB {
                export::export_year(connection, current_class_id(window), Wording(i18n::current()), &path)?
            } else {
                export::export_sheet(connection, evaluation_id, Wording(i18n::current()), &path)?
            };
            Ok(Redraw::Nothing)
        });
        if exported {
            *last_folder.borrow_mut() = path.parent().map(Path::to_path_buf);
            show_status(window, export_report(i18n::current(), &class, &path, &cuts));
        }
    }));
}

/// Where the export went, then the texts it had to cut, if any.
fn export_report(language: Language, class: &str, path: &Path, cuts: &CutCells) -> String {
    let path = path.display().to_string();
    let saved = i18n::text(language, &Message::Spreadsheet(SpreadsheetMessage::SheetExported { class, path: &path }));
    let Some(first) = cuts.first() else { return saved };
    let cut = Message::Spreadsheet(SpreadsheetMessage::ExportCutCells { count: cuts.count(), first });
    format!("{saved}. {}", i18n::text(language, &cut))
}

/// The class's name, with the open tab's once it has several, so one file doesn't replace another's.
fn proposed_name(window: &AppWindow) -> String {
    let gradebook = window.global::<Gradebook>();
    let class = gradebook.get_class_name();
    let evaluations = gradebook.get_evaluations();
    if evaluations.row_count() < 2 {
        return class.to_string();
    }
    let open = gradebook.get_current_evaluation_id();
    let tab = evaluations.iter().find(|evaluation| evaluation.id == open).map_or_else(
        || i18n::default_column_title(i18n::current(), ColumnType::Weighted, 1),
        |evaluation| evaluation.name.to_string(),
    );
    format!("{class} - {tab}")
}

/// Reads and plans first, so the question about replacing marks comes before anything changes.
fn wire_import(window: &AppWindow, dialogs: &SharedDialogs, screens: &SharedScreens) {
    let (screens, dialogs) = (screens.clone(), dialogs.clone());
    window.global::<Gradebook>().on_import_sheet(with_window(window, move |window| {
        let Some(path) = dialogs.pick_file(FileKind::Spreadsheet) else { return };
        let class = window.global::<Gradebook>().get_class_name();
        let evaluation_id = current_evaluation_id(window);
        let mut plan = None;
        screens.run_on_sheet(window, "read import", &mut |connection| {
            let (first_name, surname): (Vec<&str>, Vec<&str>) =
                (i18n::first_name_headers().collect(), i18n::surname_headers().collect());
            let names = import::NameHeaders { first_name: &first_name, surname: &surname };
            let table = import::read_table(&path, &names)?;
            plan = Some(import::plan_import(connection, evaluation_id, &table)?);
            Ok(Redraw::Nothing)
        });
        let Some(plan) = plan else { return };
        let language = i18n::current();
        if plan.overwrites > 0 && !confirms_overwrite(&dialogs, plan.overwrites, &class) {
            log::info!("import into evaluation {evaluation_id} cancelled before replacing {} values", plan.overwrites);
            return;
        }
        let mut summary = None;
        let mut import = || {
            screens.run_on_sheet(window, "import sheet", &mut |connection| {
                summary = Some(import::apply_import(connection, evaluation_id, &plan)?);
                Ok(Redraw::Everything)
            })
        };
        let imported = if plan.adds_pupils() { screens.with_everyone_shown(window, &mut import) } else { import() };
        if let (true, Some(summary)) = (imported, summary) {
            show_status(window, import_report(language, &class, &summary));
        }
    }));
}

/// Asks before an import replaces `count` marks already in the sheet.
fn confirms_overwrite(dialogs: &SharedDialogs, count: usize, class: &str) -> bool {
    let question = Message::Spreadsheet(SpreadsheetMessage::ConfirmImportOverwrite { count, class });
    dialogs.confirm(&i18n::text(i18n::current(), &question))
}

/// What the import did, then what it left out, each sentence only when it has something to say.
fn import_report(language: Language, class: &str, summary: &ImportSummary) -> String {
    let done = Message::Spreadsheet(SpreadsheetMessage::ImportDone {
        pupils: summary.pupils,
        new_pupils: summary.new_pupils,
        marks: summary.marks,
        class,
    });
    let mut report = vec![i18n::text(language, &done)];
    if !summary.left_out.is_empty() {
        let headers: Vec<String> = summary.left_out.iter().map(|left_out| left_out_name(language, left_out)).collect();
        let left_out = Message::Spreadsheet(SpreadsheetMessage::ImportLeftOut {
            headers: &headers.join(", "),
            count: headers.len(),
        });
        report.push(i18n::text(language, &left_out));
    }
    if summary.error_cells > 0 {
        report.push(i18n::text(
            language,
            &Message::Spreadsheet(SpreadsheetMessage::ImportErrorCells { count: summary.error_cells }),
        ));
    }
    if summary.unnamed_rows > 0 {
        report.push(i18n::text(
            language,
            &Message::Spreadsheet(SpreadsheetMessage::ImportUnnamedRows { count: summary.unnamed_rows }),
        ));
    }
    report.join(" ")
}

fn left_out_name(language: Language, left_out: &LeftOut) -> String {
    match left_out {
        LeftOut::Header(header) => header.clone(),
        LeftOut::Untitled(letter) => i18n::text(language, &Message::Sheet(SheetMessage::UntitledColumn { letter })),
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:13:12.331712
+ Revised: 	2026/12/15 20:13:12.331712
*/

//! Which pupils the sheet shows: a click on the summary's "passing" or "failing" count keeps only
//! those rows, a second click (or "Show all pupils") brings everyone back. The choice is remembered
//! in the settings file; who passes is `gradebook::compute::standing`, and the rows are picked in
//! `view::show_sheet`.

use slint::ComponentHandle;

use super::view::Refresh;
use super::{SharedState, run};
use crate::ui::{AppWindow, Gradebook, RowFilter};
use crate::window::{report_failure, view as window_view, with_window1};
use avalio_lite_config::SheetFilter;

pub fn wire(window: &AppWindow, state: &SharedState) {
    let shared = state.clone();
    window.global::<Gradebook>().on_filter_rows(with_window1(window, move |window, filter| {
        window_view::clear_messages(window);
        window.global::<Gradebook>().set_row_filter(filter);
        // the rows follow the choice even when remembering it fails, which is then reported
        if run(window, &shared, "filter the sheet", |_| Ok(Refresh::Sheet)) {
            remember(window, &shared, filter);
        }
    }));
}

/// Shows the remembered choice, before a database's sheet is drawn.
pub fn show_saved(window: &AppWindow, filter: SheetFilter) {
    window.global::<Gradebook>().set_row_filter(to_ui(filter));
}

/// Shows every pupil again, before a pupil is added, so the new row is never hidden. The sheet is
/// redrawn by the adding.
pub fn show_everyone(window: &AppWindow, state: &SharedState) {
    let gradebook = window.global::<Gradebook>();
    if gradebook.get_row_filter() == RowFilter::All {
        return;
    }
    gradebook.set_row_filter(RowFilter::All);
    remember(window, state, RowFilter::All);
}

/// The filter the window holds, as the sheet applies it.
pub fn current(window: &AppWindow) -> SheetFilter {
    from_ui(window.global::<Gradebook>().get_row_filter())
}

fn remember(window: &AppWindow, state: &SharedState, filter: RowFilter) {
    if let Err(error) = state.borrow_mut().set_sheet_filter(from_ui(filter)) {
        report_failure!(window, "saving the sheet filter", &error);
    }
}

fn to_ui(filter: SheetFilter) -> RowFilter {
    match filter {
        SheetFilter::All => RowFilter::All,
        SheetFilter::Passing => RowFilter::Passing,
        SheetFilter::Failing => RowFilter::Failing,
    }
}

fn from_ui(filter: RowFilter) -> SheetFilter {
    match filter {
        RowFilter::All => SheetFilter::All,
        RowFilter::Passing => SheetFilter::Passing,
        RowFilter::Failing => SheetFilter::Failing,
    }
}

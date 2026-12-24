/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/15 20:13:12.331712
+ Revised: 	2026/12/24 13:15:03.593049
*/

//! Which pupils the sheet shows: a click on one of the summary's counts (passing, failing, passing
//! thanks to the rounding) keeps only those rows, a second click (or "Show all pupils") brings everyone back. The choice is remembered
//! in the settings file; who passes is `gradebook::compute::standing`, and the rows are picked in
//! `view::show_sheet`.

use slint::ComponentHandle;

use super::view::Refresh;
use super::{SharedState, run};
use avalio_lite_config::SheetFilter;
use avalio_lite_ui_shared::ui::{AppWindow, Gradebook, RowFilter};
use avalio_lite_ui_workspace::{report_failure, view as window_view, with_window1};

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

/// Runs `add`, which adds pupils and redraws the sheet, with every pupil shown, so a new row is never
/// hidden. When it fails, the filter stays as it was. True when it worked.
pub fn showing_everyone(window: &AppWindow, state: &SharedState, add: impl FnOnce() -> bool) -> bool {
    let gradebook = window.global::<Gradebook>();
    let before = gradebook.get_row_filter();
    gradebook.set_row_filter(RowFilter::All);
    let added = add();
    if !added {
        gradebook.set_row_filter(before);
    } else if before != RowFilter::All {
        remember(window, state, RowFilter::All);
    }
    added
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
        SheetFilter::ByRounding => RowFilter::ByRounding,
    }
}

fn from_ui(filter: RowFilter) -> SheetFilter {
    match filter {
        RowFilter::All => SheetFilter::All,
        RowFilter::Passing => SheetFilter::Passing,
        RowFilter::Failing => SheetFilter::Failing,
        RowFilter::ByRounding => SheetFilter::ByRounding,
    }
}

/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:56:27.251917
+ Revised: 	2026/12/24 13:14:50.644716
*/

//! Answers what a feature asks of the others (`Screens` in the workspace crate), each with the feature it takes.

use avalio_lite_error::Result;
use avalio_lite_ui_gradebook::view::Refresh;
use avalio_lite_ui_gradebook::{self as gradebook, filter, saved};
use avalio_lite_ui_shared::ui::AppWindow;
use avalio_lite_ui_workspace::screens::{Redraw, Screens, SheetTask};
use avalio_lite_ui_workspace::{SharedState, avatars};
use rusqlite::Connection;

pub struct AppScreens {
    state: SharedState,
}

impl AppScreens {
    pub fn new(state: &SharedState) -> Self {
        Self { state: state.clone() }
    }
}

impl Screens for AppScreens {
    fn show_database(&self, window: &AppWindow) -> bool {
        let loaded = gradebook::show_database(window, &self.state);
        avalio_lite_ui_shortcuts::show(window, &self.state);
        // after the load, whose success clears the banner
        avalio_lite_ui_shortcuts::report_problems(window, &self.state);
        loaded
    }

    fn show_locked(&self, window: &AppWindow) {
        // a pupil's grades aren't there to come back to once the app is unlocked
        avalio_lite_ui_pupil_view::end(window);
        avatars::forget_all();
        avalio_lite_ui_lock::show_locked(window);
    }

    fn redraw_sheet(&self, window: &AppWindow, select: Option<i64>) -> bool {
        gradebook::redraw_selecting(window, &self.state, select)
    }

    fn mark_saved(&self, window: &AppWindow) {
        saved::mark_saved(window);
    }

    fn run_on_sheet(&self, window: &AppWindow, action: &str, task: SheetTask<'_>) -> bool {
        gradebook::run(window, &self.state, action, |connection| refresh_after(task, connection))
    }

    fn with_everyone_shown(&self, window: &AppWindow, add: &mut dyn FnMut() -> bool) -> bool {
        filter::showing_everyone(window, &self.state, add)
    }
}

fn refresh_after(task: SheetTask<'_>, connection: &Connection) -> Result<Refresh> {
    Ok(match task(connection)? {
        Redraw::Nothing => Refresh::Nothing,
        Redraw::Everything => Refresh::All { select: None },
    })
}

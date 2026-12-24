/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:56:27.109559
+ Revised: 	2026/12/24 13:15:15.017779
*/

//! What a feature asks of the app when the answer takes other features: showing the classes of a database just
//! opened, covering everything with the lock screen, running something on the open sheet. The app crate, which
//! knows them all, implements it, so no feature uses another.

use std::rc::Rc;

use avalio_lite_error::Result;
use avalio_lite_ui_shared::ui::AppWindow;
use rusqlite::Connection;

/// What to redraw after a task on the open sheet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Redraw {
    Nothing,
    /// the class list and the open sheet
    Everything,
}

/// Something done with the open database, saying what to redraw. Run once.
pub type SheetTask<'a> = &'a mut dyn FnMut(&Connection) -> Result<Redraw>;

pub type SharedScreens = Rc<dyn Screens>;

pub trait Screens {
    /// Shows the classes of the database just opened. True when it worked; otherwise the error is on screen.
    fn show_database(&self, window: &AppWindow) -> bool;
    /// Covers the window with the lock screen; the database is already closed.
    fn show_locked(&self, window: &AppWindow);
    /// Redraws the class list and opens class `select` (the open class stays when `None`). True when it
    /// worked; otherwise the error is on screen.
    fn redraw_sheet(&self, window: &AppWindow, select: Option<i64>) -> bool;
    /// Marks the summary line "Saved".
    fn mark_saved(&self, window: &AppWindow);
    /// Runs `task` on the open database, redraws what it says and shows or clears the error line; `action`
    /// names it in the log. True when it worked.
    fn run_on_sheet(&self, window: &AppWindow, action: &str, task: SheetTask<'_>) -> bool;
    /// Runs `add`, which adds pupils, with every pupil shown, so a new row is never hidden by the filter.
    fn with_everyone_shown(&self, window: &AppWindow, add: &mut dyn FnMut() -> bool) -> bool;
}

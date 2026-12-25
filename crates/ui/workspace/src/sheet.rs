/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:56:26.915818
+ Revised: 	2026/12/25 03:50:24.203413
*/

//! What several features read of the open sheet: which class and evaluation are on screen, and how a number, an
//! id and a mark's tone go to the window. Drawing and changing the sheet is the gradebook's.

use avalio_lite_gradebook::compute::{Tone, format_number, format_weight_total};
use avalio_lite_ui_shared::ui::{self, AppWindow, Gradebook};
use avalio_lite_ui_texts as i18n;
use slint::ComponentHandle;

/// What stands for the Final tab among the evaluations' ids, which start at 1; `YearSheet.tab-id` in
/// the window.
pub const FINAL_TAB: i64 = 0;

/// The class on screen; below 0 when none is open.
pub fn current_class_id(window: &AppWindow) -> i64 {
    i64::from(window.global::<Gradebook>().get_current_class_id())
}

/// The evaluation whose sheet is on screen.
pub fn current_evaluation_id(window: &AppWindow) -> i64 {
    i64::from(window.global::<Gradebook>().get_current_evaluation_id())
}

pub fn ui_id(id: i64) -> i32 {
    i32::try_from(id).expect("row ids stay far below i32::MAX")
}

/// A setting or total formatted for display in the current language.
pub fn number(value: f64) -> String {
    i18n::localize_number(i18n::current(), &format_number(value))
}

/// A total of weights, never as 100 when it isn't.
pub fn weight_total_text(total: f64) -> String {
    i18n::localize_number(i18n::current(), &format_weight_total(total))
}

pub fn to_ui_tone(tone: Tone) -> ui::Tone {
    match tone {
        Tone::Neutral => ui::Tone::Neutral,
        Tone::Pass => ui::Tone::Pass,
        Tone::Fail => ui::Tone::Fail,
    }
}

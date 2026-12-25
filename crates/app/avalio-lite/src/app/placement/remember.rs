/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/23 01:29:26.658046
+ Revised: 	2026/12/25 16:05:20.934601
*/

//! What the window's place keeps for the next start: how the window is shown as the app closes,
//! and the place it is noted as. A maximised or minimised window keeps the place it last had in
//! its normal size, so a restart returns to it.

use super::fit::{PREFERRED_HEIGHT, PREFERRED_WIDTH};
use super::work_area::{work_area_at, work_area_of};
use avalio_lite_config::WindowPlace;
use avalio_lite_ui_shared::ui::AppWindow;
use avalio_lite_ui_workspace::SharedState;

/// How the window was shown as the app closed.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Shown {
    /// The outer top-left corner in physical pixels and the content size in logical pixels.
    Normal {
        x: i32,
        y: i32,
        width: f32,
        height: f32,
    },
    /// The outer top-left corner of the maximised window, which tells the screen it was on.
    Maximized {
        x: i32,
        y: i32,
    },
    Minimized,
}

/// What to keep for the next start, given what was kept before; `None` keeps that unchanged. A
/// maximised window keeps the place it returns to (unknown to the app while maximised: the one
/// kept before, else the preferred size on the same screen); a minimised one keeps the last.
pub fn remembered(shown: Shown, before: Option<WindowPlace>) -> Option<WindowPlace> {
    match shown {
        Shown::Normal { x, y, width, height } => Some(WindowPlace {
            x,
            y,
            width: width.round().max(0.0) as u32,
            height: height.round().max(0.0) as u32,
            maximized: false,
        }),
        Shown::Maximized { x, y } => Some(match before {
            Some(before) => WindowPlace { maximized: true, ..before },
            None => {
                WindowPlace { x, y, width: PREFERRED_WIDTH as u32, height: PREFERRED_HEIGHT as u32, maximized: true }
            }
        }),
        Shown::Minimized => None,
    }
}

/// How far inside its screen a point next to a maximised window's corner is taken: the corner itself lies a
/// frame's width outside, which may be on the next screen.
const INSIDE: i32 = 40;

/// The place kept before, for a window closed as `shown`: with its size but on the screen the window is on now, when
/// it was moved to another one and maximised there. As it was when the screens can't be read.
pub fn on_the_screen_of(shown: Shown, before: WindowPlace) -> WindowPlace {
    let Shown::Maximized { x, y } = shown else { return before };
    match (work_area_at((x.saturating_add(INSIDE), y.saturating_add(INSIDE))), work_area_of(&before)) {
        (Ok(now), Ok(then)) if then != Some(now) => WindowPlace { x: now.0.left, y: now.0.top, ..before },
        _ => before,
    }
}

/// How `window` is shown now.
pub fn shown(window: &AppWindow) -> Shown {
    use slint::ComponentHandle;

    let window = window.window();
    let position = window.position();
    if window.is_minimized() {
        Shown::Minimized
    } else if window.is_maximized() {
        Shown::Maximized { x: position.x, y: position.y }
    } else {
        let size = window.size().to_logical(window.scale_factor());
        Shown::Normal { x: position.x, y: position.y, width: size.width, height: size.height }
    }
}

/// Notes where `window` is in the settings, for the next start; done as the window closes, by
/// every way it closes. Without settings (before the first-run screen is done) nothing is noted.
pub fn remember(window: &AppWindow, state: &SharedState) {
    let mut state = state.borrow_mut();
    if state.config().is_none() {
        log::info!("no settings yet, so the window's place isn't kept");
        return;
    }
    let shown = shown(window);
    let before = state.preferences().window.map(|before| on_the_screen_of(shown, before));
    let Some(place) = remembered(shown, before) else {
        log::info!("the window closed minimised; its last place is kept");
        return;
    };
    match state.set_window_place(place) {
        Ok(()) => log::info!("window place kept: {place:?}"),
        Err(error) => log::error!("couldn't keep the window's place for the next start: {error}"),
    }
}

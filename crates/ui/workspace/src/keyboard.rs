/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 23:38:55.601786
+ Revised: 	2026/12/25 03:50:30.025088
*/

//! Whether anything in the window has the keyboard. A control taken away while it has it is gone without a
//! word, and Slint then gives the window no keys at all, its shortcuts included; only Slint's internals tell.

use i_slint_core::window::WindowInner;
use slint::ComponentHandle;

use avalio_lite_ui_shared::ui::AppWindow;

/// Lets the window ask, which it does a few times a second (`ui/app-window.slint`).
pub fn wire(window: &AppWindow) {
    let weak = window.as_weak();
    window.on_keyboard_is_lost(move || weak.upgrade().is_some_and(|window| is_lost(&window)));
}

/// Nothing has the focus, and no popup is open to have it instead.
fn is_lost(window: &AppWindow) -> bool {
    let inner = WindowInner::from_pub(window.window());
    inner.active_popups().is_empty() && inner.focus_item.borrow().upgrade().is_none()
}

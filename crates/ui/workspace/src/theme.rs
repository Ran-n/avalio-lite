/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/10/28 10:52:42.488112
+ Revised: 	2026/12/21 11:20:27.392199
*/

//! The light or dark look: the saved choice, or the one Windows uses. The colours are in `ui/theme.slint`.

use std::io;

use avalio_lite_config::{Preferences, ThemeChoice};
use avalio_lite_ui_shared::ui::AppWindow;

/// The key of Windows' own light or dark setting (Settings › Personalisation › Colours).
#[cfg(windows)]
const PERSONALIZE_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Themes\Personalize";

/// The saved choice, or `system_dark` (the Windows setting) when the user hasn't picked one.
#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the Windows setting, a value being shown, not a switch between two behaviours"
)]
pub fn apply_preference(window: &AppWindow, preferences: &Preferences, system_dark: bool) {
    let dark = match preferences.theme {
        Some(ThemeChoice::Dark) => true,
        Some(ThemeChoice::Light) => false,
        None => system_dark,
    };
    apply(window, dark);
}

/// Whether Windows is set to dark for apps. Read from the registry because the window's own colour
/// scheme isn't known until it is on the screen, so asking it first gave the light look on a dark
/// Windows.
#[cfg(windows)]
pub fn windows_prefers_dark() -> bool {
    use avalio_lite_windows::registry::{self, Hive};
    dark_from(registry::read_number(Hive::CurrentUser, PERSONALIZE_KEY, "AppsUseLightTheme"))
}

/// Away from Windows there is no setting to read: the light look.
#[cfg(not(windows))]
pub fn windows_prefers_dark() -> bool {
    false
}

/// `AppsUseLightTheme` 0 is dark; 1, a missing value (Windows' own default is light) or a registry that
/// can't be read (logged) is light.
pub fn dark_from(value: io::Result<Option<u32>>) -> bool {
    match value {
        Ok(light) => light == Some(0),
        Err(error) => {
            log::warn!("couldn't read whether Windows is set to dark; using the light look: {error}");
            false
        }
    }
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the yes/no value being saved or shown, not a switch between two behaviours"
)]
pub fn apply(window: &AppWindow, dark: bool) {
    window.invoke_apply_theme(dark);
    log::info!("theme: {}", if dark { "dark" } else { "light" });
}

#[expect(
    clippy::fn_params_excessive_bools,
    reason = "the yes/no value being saved or shown, not a switch between two behaviours"
)]
pub fn choice(dark: bool) -> ThemeChoice {
    if dark { ThemeChoice::Dark } else { ThemeChoice::Light }
}

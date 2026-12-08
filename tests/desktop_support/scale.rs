/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/08 15:56:29.692017
+ Revised: 	2026/12/08 15:56:29.692017
*/

//! The display scale the app draws at under test. `AVALIO_TEST_SCALE` forces one (`1.25`, `1.5`)
//! through Slint's own override, so every scale is tested without touching the user's display.

/// Set to a display scale (`1.25`, `1.5`), the app draws at it while Windows stays at its own: the
/// screenshots then compare with that scale's baselines (`@125`, `@150`), with no change to the
/// user's display. Unset, the app follows the real display scale.
pub const SCALE_VARIABLE: &str = "AVALIO_TEST_SCALE";

/// The scale override for the app, read by Slint's winit backend, when `SCALE_VARIABLE` asks for one.
pub fn forced_scale() -> Option<(&'static str, String)> {
    let scale = std::env::var(SCALE_VARIABLE).ok()?;
    let valid = scale.parse::<f64>().is_ok_and(|s| (1.0..=3.0).contains(&s));
    assert!(valid, "{SCALE_VARIABLE} is a display scale from 1 to 3, such as 1.25, not {scale:?}");
    Some(("SLINT_SCALE_FACTOR", scale))
}

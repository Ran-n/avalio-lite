/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 12:40:32.647428
+ Revised: 	2026/12/24 12:40:32.647428
*/

//! How the window's key events become shortcut keys, and why a recorded press is refused.

use avalio_lite::shortcuts::ui::key_events;
use avalio_lite_shortcuts::{Action, Key, KeyCombo, Modifiers, ShortcutError, Shortcuts};
use slint::platform::Key as SlintKey;

fn combo(text: &str) -> KeyCombo {
    text.parse().unwrap()
}

#[test]
fn key_presses_map_to_actions() {
    let defaults = Shortcuts::defaults();
    let pressed = |text: &str, ctrl, shift, alt| key_events::combo(text, Modifiers { ctrl, shift, alt });
    assert_eq!(pressed("l", true, false, false), Some(combo("Ctrl+L")));
    assert_eq!(pressed("L", true, true, false), Some(combo("Ctrl+Shift+L")));
    assert_eq!(pressed("D", true, true, false).and_then(|keys| defaults.action_for(&keys)), Some(Action::ToggleTheme));
    let page_down = char::from(SlintKey::PageDown).to_string();
    assert_eq!(
        pressed(&page_down, true, false, false).and_then(|keys| defaults.action_for(&keys)),
        Some(Action::NextClass)
    );
    assert_eq!(pressed(&char::from(SlintKey::F5).to_string(), false, false, false), Some(combo("F5")));
    assert_eq!(
        pressed(",", true, false, false).and_then(|keys| defaults.action_for(&keys)),
        Some(Action::OpenSettings)
    );
    assert_eq!(pressed("2", true, false, true), None, "AltGr+2 types @, it is no shortcut");
    assert_eq!(pressed("l", false, false, false), None, "a plain letter is typing");
    assert_eq!(pressed("ñ", true, false, false), None);
}

#[test]
fn recorded_presses_say_why_they_are_refused() {
    assert_eq!(
        key_events::checked_combo("k", Modifiers { ctrl: false, shift: false, alt: false }),
        Err(ShortcutError::NeedsCtrlOrAlt)
    );
    assert_eq!(
        key_events::checked_combo("2", Modifiers { ctrl: true, shift: false, alt: true }),
        Err(ShortcutError::CtrlAlt)
    );
    assert_eq!(
        key_events::checked_combo("c", Modifiers { ctrl: true, shift: false, alt: false }),
        Err(ShortcutError::EditingKey('C'))
    );
    assert_eq!(
        key_events::checked_combo(" ", Modifiers { ctrl: true, shift: false, alt: false }),
        Err(ShortcutError::UnknownKey)
    );
    assert_eq!(key_events::checked_combo("k", Modifiers { ctrl: true, shift: false, alt: false }), Ok(combo("Ctrl+K")));
}

#[test]
fn slint_special_keys_map_to_their_keys() {
    assert_eq!(key_events::key(&char::from(SlintKey::F5).to_string()), Some(Key::Function(5)));
    assert_eq!(key_events::key(&char::from(SlintKey::Home).to_string()), Some(Key::Home));
    // a key event carries one character: no text, or several, is no key
    assert_eq!(key_events::key(""), None);
    assert_eq!(key_events::key("ab"), None);
    assert_eq!(key_events::key("q"), Some(Key::Letter('Q')));
    assert_eq!(key_events::key(" "), None);
}

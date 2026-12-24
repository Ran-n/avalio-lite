/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:12:32.693654
+ Revised: 	2026/12/24 23:03:00.575024
*/

//! The theme's colours against each other, by WCAG 2: text at least 4.5:1 on every background it is used
//! on, and the switch, which has no text, at least 3:1. The colours are read from `ui/theme.slint` itself.

use std::collections::HashMap;

const TEXT: f64 = 4.5;
const CONTROL: f64 = 3.0;

/// Each text colour with the backgrounds the window puts it on.
const TEXTS: [(&str, &[&str]); 8] = [
    ("text", &["canvas", "surface", "raised", "computed", "line", "accent-soft", "pass-soft", "fail-soft"]),
    ("muted", &["canvas", "surface", "raised", "computed", "line", "accent-soft"]),
    ("faint", &["canvas", "surface", "raised", "computed"]),
    ("accent", &["canvas", "surface", "raised", "computed", "line", "accent-soft"]),
    ("on-accent", &["accent", "accent-hover"]),
    ("pass", &["canvas", "surface", "raised", "computed", "pass-soft"]),
    ("fail", &["canvas", "surface", "raised", "computed", "fail-soft"]),
    ("warn", &["canvas", "surface", "raised", "computed"]),
];

/// What tells a switch from its card, and its knob from the switch.
const CONTROLS: [(&str, &str); 6] = [
    ("toggle-off", "surface"),
    ("accent", "surface"),
    ("toggle-knob", "toggle-off"),
    ("on-accent", "accent"),
    // the focus ring, around a control and inside one filled with the accent
    ("accent", "canvas"),
    ("accent", "raised"),
];

/// The colour tokens, each as (dark, light).
fn tokens() -> HashMap<String, [String; 2]> {
    let source = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/ui/theme.slint")).unwrap();
    source
        .lines()
        .filter_map(|line| {
            let (name, value) = line.trim().strip_prefix("out property <color> ")?.split_once(": dark ? ")?;
            let (dark, light) = value.trim_end_matches(';').split_once(" : ")?;
            Some((name.to_owned(), [dark.to_owned(), light.to_owned()]))
        })
        .collect()
}

/// WCAG's relative luminance of "#rrggbb".
fn luminance(colour: &str) -> f64 {
    let channel = |at: usize| {
        let value = f64::from(u8::from_str_radix(&colour[at..at + 2], 16).unwrap()) / 255.0;
        if value <= 0.04045 { value / 12.92 } else { ((value + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * channel(1) + 0.7152 * channel(3) + 0.0722 * channel(5)
}

fn contrast(one: &str, other: &str) -> f64 {
    let (one, other) = (luminance(one), luminance(other));
    (one.max(other) + 0.05) / (one.min(other) + 0.05)
}

/// Every pair under `least`, in either theme.
fn too_close<'a>(pairs: impl Iterator<Item = (&'a str, &'a str)>, least: f64) -> Vec<String> {
    let tokens = tokens();
    let mut found = Vec::new();
    for (front, back) in pairs {
        for (index, theme) in ["dark", "light"].into_iter().enumerate() {
            let ratio = contrast(&tokens[front][index], &tokens[back][index]);
            if ratio < least {
                found.push(format!("{theme}: {front} on {back} is {ratio:.2}"));
            }
        }
    }
    found
}

#[test]
fn every_text_colour_is_readable_on_its_backgrounds() {
    let pairs = TEXTS.into_iter().flat_map(|(front, backs)| backs.iter().map(move |back| (front, *back)));
    let found = too_close(pairs, TEXT);
    assert!(found.is_empty(), "under {TEXT}:1\n{}", found.join("\n"));
}

#[test]
fn the_switch_and_the_focus_ring_stand_out() {
    let found = too_close(CONTROLS.into_iter(), CONTROL);
    assert!(found.is_empty(), "under {CONTROL}:1\n{}", found.join("\n"));
}

#[test]
fn contrast_is_measured_as_wcag_does() {
    assert!((contrast("#000000", "#ffffff") - 21.0).abs() < 1e-9);
    assert!((contrast("#777777", "#ffffff") - 4.48).abs() < 0.01, "the grey just under the limit");
}

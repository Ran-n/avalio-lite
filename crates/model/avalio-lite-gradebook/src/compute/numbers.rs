/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/11/03 11:39:46.297306
+ Revised: 	2026/12/07 15:50:55.107423
*/

//! Reading and showing marks: decimal commas, rounding, and the float noise in between.

pub const DISPLAY_DECIMALS: u8 = 2;

const FLOAT_SNAP: f64 = 1e6;

/// Accepts both "7.5" and "7,5": digits with at most one decimal separator, and a minus sign in
/// front. Anything else ("1e2", "+5", "inf") isn't a number a teacher types.
pub fn parse_number(text: &str) -> Option<f64> {
    let text = text.trim();
    let digits = text.strip_prefix('-').unwrap_or(text);
    let mut parts = digits.splitn(2, ['.', ',']);
    let whole = parts.next().unwrap_or_default();
    let fraction = parts.next().unwrap_or_default();
    let all_digits = |part: &str| part.bytes().all(|byte| byte.is_ascii_digit());
    if whole.len() + fraction.len() == 0 || !all_digits(whole) || !all_digits(fraction) {
        return None;
    }
    let number: f64 = text.replace(',', ".").parse().ok()?;
    number.is_finite().then_some(number)
}

/// Up to two decimals, rounded half up like `round_to`, without trailing zeros: 8, 7.5, 6.25.
pub fn format_number(value: f64) -> String {
    let text = format!("{:.*}", usize::from(DISPLAY_DECIMALS), round_to(value, DISPLAY_DECIMALS));
    let trimmed = text.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" { "0".to_owned() } else { trimmed.to_owned() }
}

/// Rounds to `decimals` places, up (away from zero) once the part past the last place reaches
/// `up_from` hundredths of it: with 50, 4.5 becomes 5 (as `round_to`); with 60, 4.5 becomes 4 and
/// 4.6 becomes 5. A negative number rounds as its positive does, so -4.5 becomes -5 with 50. Float
/// noise is snapped off first, as in `round_to`.
pub fn round_from(value: f64, decimals: u8, up_from: u8) -> f64 {
    let factor = 10f64.powi(i32::from(decimals));
    let scaled = (value.abs() * factor * FLOAT_SNAP).round() / FLOAT_SNAP;
    let floor = scaled.floor();
    let past = ((scaled - floor) * 100.0 * FLOAT_SNAP).round() / FLOAT_SNAP;
    let rounded = if past >= f64::from(up_from) { floor + 1.0 } else { floor };
    // never "-0": a negative number that rounds to nothing is nothing
    if rounded == 0.0 { 0.0 } else { (rounded / factor).copysign(value) }
}

/// Rounds half away from zero. Float noise is snapped off first, so 7.45 becomes 7.5
/// rather than 7.4 (7.45 × 10 is 74.4999… in binary).
pub fn round_to(value: f64, decimals: u8) -> f64 {
    let factor = 10f64.powi(i32::from(decimals));
    ((value * factor * FLOAT_SNAP).round() / FLOAT_SNAP).round() / factor
}

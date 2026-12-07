/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/07 14:58:50.095800
+ Revised: 	2026/12/07 15:50:59.426859
*/

//! Where a rounded column rounds up from: the arithmetic of `round_from`, and a rounded column
//! that rounds 4.5 down because its teacher said so.

use avalio_lite::gradebook::compute::{evaluate_row, round_from, round_to};
use avalio_lite::gradebook::model::{Column, ColumnKind};
use proptest::prelude::*;

fn column(id: i64, kind: ColumnKind) -> Column {
    Column { id, title: format!("c{id}"), kind, width: None }
}

#[test]
fn from_half_a_mark_up_four_and_a_half_becomes_five() {
    assert_eq!(round_from(4.5, 0, 50), 5.0);
    assert_eq!(round_from(4.49, 0, 50), 4.0);
    assert_eq!(round_from(7.45, 1, 50), 7.5, "float noise is snapped off first");
    assert_eq!(round_from(2.675, 2, 50), 2.68);
}

#[test]
fn from_six_tenths_up_four_and_a_half_becomes_four() {
    assert_eq!(round_from(4.5, 0, 60), 4.0);
    assert_eq!(round_from(4.59, 0, 60), 4.0);
    assert_eq!(round_from(4.6, 0, 60), 5.0, "4.6 is 4.59999… in binary, and still reaches the 0.6");
    assert_eq!(round_from(7.45, 1, 60), 7.4, "a part of the last decimal place, not of the whole mark");
    assert_eq!(round_from(7.46, 1, 60), 7.5);
}

#[test]
fn the_ends_of_the_range_round_almost_always_up_or_down() {
    assert_eq!(round_from(4.01, 0, 1), 5.0);
    assert_eq!(round_from(4.0, 0, 1), 4.0, "a whole mark stays as it is");
    assert_eq!(round_from(4.98, 0, 99), 4.0);
    assert_eq!(round_from(4.99, 0, 99), 5.0);
}

#[test]
fn a_negative_number_rounds_as_its_positive_does() {
    assert_eq!(round_from(-4.5, 0, 50), -5.0);
    assert_eq!(round_from(-4.5, 0, 60), -4.0);
    assert_eq!(round_from(-0.4, 0, 50).to_string(), "0", "never \"-0\"");
}

#[test]
fn a_rounded_column_rounds_up_from_its_own_threshold() {
    let columns = [
        column(1, ColumnKind::Test { weight: 100.0, max_score: 10.0, bonus: false }),
        column(2, ColumnKind::Round { source: Some(1), decimals: 0, up_from: 50 }),
        column(3, ColumnKind::Round { source: Some(1), decimals: 0, up_from: 60 }),
    ];
    let texts = |mark: &str| -> Vec<String> {
        let values = [mark, "", ""].map(str::to_owned);
        evaluate_row(&columns, &values)[1..].iter().map(|cell| cell.text.clone()).collect()
    };
    assert_eq!(texts("4,5"), ["5", "4"]);
    assert_eq!(texts("4,6"), ["5", "5"]);
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    #[test]
    fn at_half_it_rounds_as_round_to_does(value in -1000.0f64..1000.0, decimals in 0u8..=3) {
        prop_assert_eq!(round_from(value, decimals, 50), round_to(value, decimals));
    }

    #[test]
    fn it_lands_on_one_of_the_two_neighbouring_steps(
        value in 0.0f64..1000.0,
        decimals in 0u8..=3,
        up_from in 1u8..=99,
    ) {
        let step = 10f64.powi(-i32::from(decimals));
        let rounded = round_from(value, decimals, up_from);
        prop_assert!((rounded - value).abs() < step + 1e-9, "{value} -> {rounded}");
        prop_assert!((rounded / step - (rounded / step).round()).abs() < 1e-6, "{rounded} is a whole step");
    }

    #[test]
    fn a_higher_threshold_never_rounds_higher(
        value in 0.0f64..1000.0,
        decimals in 0u8..=3,
        low in 1u8..=98,
        gap in 1u8..=98,
    ) {
        let high = low.saturating_add(gap).min(99);
        prop_assert!(round_from(value, decimals, high) <= round_from(value, decimals, low));
    }
}

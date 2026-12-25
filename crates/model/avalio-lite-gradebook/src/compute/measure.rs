/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:00:34.814710
+ Revised: 	2026/12/25 03:49:54.169806
*/

//! How a grade tells a pass from a fail: what it is out of, and the rounding that decides when it is
//! rounded. One rule for an evaluation's sheet, its resit and the year, so the same grade can't pass in one
//! and fail in another.

use super::numbers::{DISPLAY_DECIMALS, round_from, round_to};
use super::{PASS_FRACTION, Standing, passes};

/// How a grade is rounded: to these decimals, up from these hundredths of the last place.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Rounding {
    pub decimals: u8,
    pub up_from: u8,
}

/// What a grade is out of, and the rounding it passes or fails by when it has one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Measure {
    pub max_score: f64,
    pub rounding: Option<Rounding>,
}

impl Measure {
    /// The number a grade, as a share of the maximum, passes or fails by: rounded, or without a
    /// rounding as it shows (so 4.996, shown as 5, passes).
    pub fn judged(&self, share: f64) -> f64 {
        let exact = share * self.max_score;
        match self.rounding {
            Some(rounding) => rounding.round(exact),
            None => round_to(exact, DISPLAY_DECIMALS),
        }
    }

    /// Whether a share of the maximum passes.
    pub fn standing(&self, share: f64) -> Standing {
        if passes(self.judged(share), self.max_score) { Standing::Passing } else { Standing::Failing }
    }

    /// A bare pass, as a share of the maximum: half of it, or the lowest grade that rounds to a pass where
    /// half doesn't (2.5 out of 5 rounds down when grades go up from .60, so there it is 2.6).
    pub fn bare_pass(&self) -> f64 {
        let is_pass = |share: &f64| self.standing(*share) == Standing::Passing;
        let (decimals, up_from) =
            self.rounding.map_or((DISPLAY_DECIMALS, 50), |rounding| (rounding.decimals, rounding.up_from));
        let unit = 10f64.powi(-i32::from(decimals));
        let rounded = (PASS_FRACTION * self.max_score / unit).ceil() * unit;
        let lowest = rounded - unit + unit * f64::from(up_from) / 100.0;
        let shares = [PASS_FRACTION, lowest / self.max_score, rounded / self.max_score];
        shares.into_iter().find(is_pass).unwrap_or(1.0)
    }
}

impl Rounding {
    /// Rounds a grade from the two decimals it shows, so a 4.495 that reads 4.5 rounds as a 4.5, unless
    /// the exact one is higher (a grade never goes down for it). Keeping as many decimals as are shown,
    /// or more, rounds the exact grade.
    pub fn round(&self, exact: f64) -> f64 {
        let shown = if self.decimals < DISPLAY_DECIMALS { round_to(exact, DISPLAY_DECIMALS).max(exact) } else { exact };
        round_from(shown, self.decimals, self.up_from)
    }
}

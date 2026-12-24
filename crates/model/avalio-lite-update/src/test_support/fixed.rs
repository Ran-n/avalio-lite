/*
+ Authors: 	Ran# <ran.hash@proton.me>
+ Created: 	2026/12/24 18:02:38.254168
+ Revised: 	2026/12/24 23:02:58.275086
*/

//! A source that answers with whatever was set last: for the tests and the desktop test driver.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use crate::release::{CheckError, NetworkError, Release};
use crate::source::ReleaseSource;

/// Answers with whatever was set last, and counts the asks.
pub struct FixedRelease {
    name: String,
    answer: Mutex<Option<Result<Release, CheckError>>>,
    calls: Mutex<usize>,
    panics: AtomicBool,
}

impl Default for FixedRelease {
    fn default() -> Self {
        Self::named("GitHub")
    }
}

impl FixedRelease {
    pub fn named(name: &str) -> Self {
        Self { name: name.to_owned(), answer: Mutex::default(), calls: Mutex::default(), panics: AtomicBool::default() }
    }

    /// Makes the next asks panic, as a bug in the lookup would.
    pub fn panic_on_ask(&self) {
        self.panics.store(true, Ordering::Relaxed);
    }

    pub fn set(&self, answer: Result<Release, CheckError>) {
        *self.answer.lock().unwrap_or_else(PoisonError::into_inner) = Some(answer);
    }

    /// How many times the latest release was asked for.
    pub fn calls(&self) -> usize {
        *self.calls.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl ReleaseSource for FixedRelease {
    fn name(&self) -> &str {
        &self.name
    }

    fn latest(&self) -> Result<Release, CheckError> {
        *self.calls.lock().unwrap_or_else(PoisonError::into_inner) += 1;
        assert!(!self.panics.load(Ordering::Relaxed), "the lookup broke");
        self.answer
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
            .unwrap_or(Err(CheckError::Network(NetworkError::ConnectionFailed)))
    }
}

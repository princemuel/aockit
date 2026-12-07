//! The sleeper helper (spec §13.3).
//!
//! Commands that wait (`start --wait`, `cooldown --wait`, the HTTP throttle)
//! never call [`std::thread::sleep`] directly. They ask a [`Sleeper`], so a
//! test can run a "ten minute wait" instantly and then inspect how long the
//! code *asked* to sleep.
//!
//! [`RecordingSleeper`] can optionally be wired to a
//! [`ManualClock`]: every simulated sleep
//! then advances that clock, which keeps "sleep until unlock, then re-check
//! the time" loops honest in tests.
//!
//! # Examples
//!
//! ```
//! use std::sync::Arc;
//! use std::time::Duration;
//!
//! use aoc::helpers::clock::{Clock, ManualClock};
//! use aoc::helpers::sleeper::{RecordingSleeper, Sleeper};
//!
//! let clock = Arc::new(ManualClock::new("2024-12-01T04:59:58Z".parse().unwrap()));
//! let sleeper = RecordingSleeper::with_clock(Arc::clone(&clock));
//!
//! sleeper.sleep(Duration::from_secs(2)); // returns immediately
//!
//! assert_eq!(sleeper.calls(), vec![Duration::from_secs(2)]);
//! assert_eq!(clock.now().to_string(), "2024-12-01T05:00:00Z");
//! ```

use core::time::Duration;
use std::sync::{Arc, Mutex, PoisonError};

use crate::helpers::clock::ManualClock;

/// Something that can pause the current thread.
pub trait Sleeper: Send + Sync {
    /// Pauses for `duration` (or pretends to, for fakes).
    fn sleep(&self, duration: Duration);
}

/// Sleeps for real with [`std::thread::sleep`].
///
/// # Examples
///
/// ```
/// use std::time::Duration;
///
/// use aoc::helpers::sleeper::{RealSleeper, Sleeper};
///
/// RealSleeper.sleep(Duration::from_millis(1));
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct RealSleeper;

impl Sleeper for RealSleeper {
    fn sleep(&self, duration: Duration) { std::thread::sleep(duration); }
}

/// A fake that records every requested sleep and returns immediately.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
///
/// use aoc::helpers::sleeper::{RecordingSleeper, Sleeper};
///
/// let sleeper = RecordingSleeper::new();
/// sleeper.sleep(Duration::from_secs(1));
/// sleeper.sleep(Duration::from_millis(250));
/// assert_eq!(sleeper.total(), Duration::from_millis(1250));
/// ```
#[derive(Debug, Default)]
pub struct RecordingSleeper {
    /// Every duration passed to [`Sleeper::sleep`], in call order.
    calls: Mutex<Vec<Duration>>,
    /// A clock to advance by each recorded sleep, if any.
    clock: Option<Arc<ManualClock>>,
}

impl RecordingSleeper {
    /// Creates a recorder that does not touch any clock.
    pub fn new() -> Self { Self::default() }

    /// Creates a recorder that also advances `clock` by every sleep.
    pub const fn with_clock(clock: Arc<ManualClock>) -> Self {
        Self { calls: Mutex::new(Vec::new()), clock: Some(clock) }
    }

    /// The requested sleeps so far, in call order.
    pub fn calls(&self) -> Vec<Duration> {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }

    /// The sum of all requested sleeps.
    pub fn total(&self) -> Duration { self.calls().iter().sum() }
}

impl Sleeper for RecordingSleeper {
    fn sleep(&self, duration: Duration) {
        self.calls.lock().unwrap_or_else(PoisonError::into_inner).push(duration);

        if let Some(clock) = &self.clock {
            clock.advance(duration);
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::Instant;

    use super::*;
    use crate::helpers::clock::Clock as _;

    #[test]
    fn real_sleeper_actually_waits() {
        let started = Instant::now();
        RealSleeper.sleep(Duration::from_millis(20));
        assert!(started.elapsed() >= Duration::from_millis(20));
    }

    #[test]
    fn recorder_starts_empty() {
        let sleeper = RecordingSleeper::new();
        assert_eq!(sleeper.calls(), []);
        assert_eq!(sleeper.total(), Duration::ZERO);
    }

    #[test]
    fn recorder_keeps_calls_in_order_and_returns_immediately() {
        let sleeper = RecordingSleeper::new();
        let started = Instant::now();
        sleeper.sleep(Duration::from_secs(3600));
        sleeper.sleep(Duration::from_secs(1));
        assert!(started.elapsed() < Duration::from_secs(5));
        assert_eq!(sleeper.calls(), vec![Duration::from_secs(3600), Duration::from_secs(1)]);
        assert_eq!(sleeper.total(), Duration::from_secs(3601));
    }

    #[test]
    fn recorder_with_clock_advances_that_clock() {
        let start = "2024-12-01T04:59:58Z".parse().unwrap();
        let clock = Arc::new(ManualClock::new(start));
        let sleeper = RecordingSleeper::with_clock(Arc::clone(&clock));
        sleeper.sleep(Duration::from_secs(1));
        sleeper.sleep(Duration::from_secs(1));
        assert_eq!(clock.now().to_string(), "2024-12-01T05:00:00Z");
    }

    #[test]
    fn recorder_without_clock_leaves_clocks_alone() {
        let clock = Arc::new(ManualClock::new("2024-12-01T00:00:00Z".parse().unwrap()));
        let sleeper = RecordingSleeper::new();
        sleeper.sleep(Duration::from_secs(60));
        assert_eq!(clock.now().to_string(), "2024-12-01T00:00:00Z");
    }

    #[test]
    fn recorder_is_usable_as_a_shared_trait_object() {
        let sleeper: Arc<dyn Sleeper> = Arc::new(RecordingSleeper::new());
        let other = Arc::clone(&sleeper);
        std::thread::spawn(move || other.sleep(Duration::from_secs(1))).join().unwrap();
    }
}

//! The clock helper.
//!
//! Everything in `aoc` that needs "now" asks a [`Clock`] instead of the
//! operating system. That is what lets the test suite place the program one
//! second before a puzzle unlocks without waiting for December.
//!
//! Three implementations exist:
//!
//! | Type | Behaviour | Used by |
//! | --- | --- | --- |
//! | [`SystemClock`] | the real wall clock | production |
//! | [`OffsetClock`] | starts at a chosen instant, then runs forward in real time | the `AOC_NOW` test hook |
//! | [`ManualClock`] | only moves when told to | unit tests |
//!
//! # Examples
//!
//! ```
//! use std::time::Duration;
//!
//! use aoc::helpers::clock::{Clock, ManualClock};
//!
//! let clock = ManualClock::new("2024-12-01T04:59:58Z".parse().unwrap());
//! assert_eq!(clock.now().to_string(), "2024-12-01T04:59:58Z");
//! clock.advance(Duration::from_secs(2));
//! assert_eq!(clock.now().to_string(), "2024-12-01T05:00:00Z");
//! ```

use std::sync::{Arc, Mutex, PoisonError};
use std::time::{Duration, Instant};

use jiff::Timestamp;

use crate::error::Error;

/// A source of the current instant.
pub trait Clock: Send + Sync {
    /// The current instant according to this clock.
    fn now(&self) -> Timestamp;
}

/// The real wall clock.
///
/// # Examples
///
/// ```
/// use aoc::helpers::clock::{Clock, SystemClock};
///
/// // Any real clock is well past the year 2020.
/// assert!(SystemClock.now() > "2020-01-01T00:00:00Z".parse().unwrap());
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SystemClock;

impl Clock for SystemClock {
    fn now(&self) -> Timestamp { Timestamp::now() }
}

/// A clock that starts at a given instant and then advances in real time.
///
/// Built from the `AOC_NOW` test hook (see [`clock_from_override`]).
///
/// # Examples
///
/// ```
/// use aoc::helpers::clock::{Clock, OffsetClock};
///
/// let start = "2024-12-01T04:59:58Z".parse().unwrap();
/// let clock = OffsetClock::starts_at(start);
/// // It starts at (or immediately after) the chosen instant...
/// assert!(clock.now() >= start);
/// // ...and never goes backwards.
/// let first = clock.now();
/// assert!(clock.now() >= first);
/// ```
#[derive(Clone, Copy, Debug)]
pub struct OffsetClock {
    /// Monotonic reading taken when the clock was created.
    anchor: Instant,
    /// The simulated instant that corresponds to `anchor`.
    base: Timestamp,
}

impl OffsetClock {
    /// Creates a clock that reads `base` now and keeps ticking.
    pub fn starts_at(base: Timestamp) -> Self { Self { anchor: Instant::now(), base } }
}

impl Clock for OffsetClock {
    fn now(&self) -> Timestamp {
        // Overflow is only possible within the last real-time moments of the
        // year 9999; saturating there keeps `now` infallible.
        self.base.checked_add(self.anchor.elapsed()).unwrap_or(Timestamp::MAX)
    }
}

/// A clock that only moves when told to; for deterministic tests.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
///
/// use aoc::helpers::clock::{Clock, ManualClock};
///
/// let clock = ManualClock::new("2024-12-05T05:00:00Z".parse().unwrap());
/// clock.advance(Duration::from_millis(1500));
/// assert_eq!(clock.now().to_string(), "2024-12-05T05:00:01.5Z");
///
/// clock.set("2025-01-01T00:00:00Z".parse().unwrap());
/// assert_eq!(clock.now().to_string(), "2025-01-01T00:00:00Z");
/// ```
#[derive(Debug)]
pub struct ManualClock {
    /// The instant this clock currently reports.
    now: Mutex<Timestamp>,
}

impl ManualClock {
    /// Creates a clock frozen at `start`.
    pub const fn new(start: Timestamp) -> Self { Self { now: Mutex::new(start) } }

    /// Moves the clock forward by `by` (saturating at the largest timestamp).
    pub fn advance(&self, duration: Duration) {
        let mut now = self.now.lock().unwrap_or_else(PoisonError::into_inner);
        *now = now.checked_add(duration).unwrap_or(Timestamp::MAX);
    }

    /// Jumps the clock to `to`, forwards or backwards.
    pub fn set(&self, timestamp: Timestamp) {
        *self.now.lock().unwrap_or_else(PoisonError::into_inner) = timestamp;
    }
}

impl Clock for ManualClock {
    fn now(&self) -> Timestamp { *self.now.lock().unwrap_or_else(PoisonError::into_inner) }
}

/// Builds the process clock from the `AOC_NOW` test hook.
///
/// `None` (the variable is unset) yields the [`SystemClock`]. `Some(text)`
/// must be an RFC 3339 instant with an offset, such as
/// `2024-12-01T04:59:58Z`, and yields an [`OffsetClock`] starting there.
///
/// # Errors
///
/// Returns a usage error (exit 2) when `text` is not a valid RFC 3339
/// instant.
///
/// # Examples
///
/// ```
/// use aoc::helpers::clock::clock_from_override;
///
/// let clock = clock_from_override(Some("2024-12-01T04:59:58Z")).unwrap();
/// assert!(clock.now().to_string().starts_with("2024-12-01T04:59:5"));
///
/// assert!(clock_from_override(None).is_ok());
/// assert_eq!(clock_from_override(Some("tomorrow")).err().unwrap().exit_code(), 2);
/// ```
pub fn clock_from_override(value: Option<&str>) -> Result<Arc<dyn Clock>, Error> {
    match value {
        None => Ok(Arc::new(SystemClock)),
        Some(text) => {
            let base: Timestamp = text.parse().map_err(|e| {
                Error::usage(format!(
                    "invalid AOC_NOW '{text}': expected an RFC 3339 instant such as \
                     2024-12-01T04:59:58Z"
                ))
                .with_source(e)
            })?;
            Ok(Arc::new(OffsetClock::starts_at(base)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Parses a timestamp literal used by the tests.
    fn ts(text: &str) -> Timestamp { text.parse().expect("valid test timestamp") }

    #[test]
    fn system_clock_is_recent_and_monotone_enough() {
        let a = SystemClock.now();
        let b = SystemClock.now();
        assert!(a > ts("2020-01-01T00:00:00Z"));
        assert!(b >= a);
    }

    #[test]
    fn offset_clock_starts_at_its_base() {
        let base = ts("2024-12-01T04:59:58Z");
        let clock = OffsetClock::starts_at(base);
        let now = clock.now();
        assert!(now >= base);
        // A freshly created clock must not already be seconds ahead.
        assert!(now < base.checked_add(Duration::from_secs(5)).unwrap());
    }

    #[test]
    fn offset_clock_advances_in_real_time() {
        let clock = OffsetClock::starts_at(ts("2024-12-01T04:59:58Z"));
        let first = clock.now();
        std::thread::sleep(Duration::from_millis(30));
        let second = clock.now();
        assert!(second > first);
    }

    #[test]
    fn offset_clock_can_be_set_to_the_far_future_without_panicking() {
        let clock = OffsetClock::starts_at(Timestamp::MAX);
        assert_eq!(clock.now(), Timestamp::MAX);
    }

    #[test]
    fn manual_clock_is_frozen_until_advanced() {
        let clock = ManualClock::new(ts("2024-12-01T04:59:58Z"));
        assert_eq!(clock.now(), clock.now());
        clock.advance(Duration::from_secs(2));
        assert_eq!(clock.now(), ts("2024-12-01T05:00:00Z"));
    }

    #[test]
    fn manual_clock_advances_accumulate() {
        let clock = ManualClock::new(ts("2024-12-01T00:00:00Z"));
        clock.advance(Duration::from_secs(60));
        clock.advance(Duration::from_secs(60));
        assert_eq!(clock.now(), ts("2024-12-01T00:02:00Z"));
    }

    #[test]
    fn manual_clock_set_can_move_backwards() {
        let clock = ManualClock::new(ts("2024-12-01T00:00:00Z"));
        clock.set(ts("2020-01-01T00:00:00Z"));
        assert_eq!(clock.now(), ts("2020-01-01T00:00:00Z"));
    }

    #[test]
    fn manual_clock_advance_saturates_at_the_maximum() {
        let clock = ManualClock::new(Timestamp::MAX);
        clock.advance(Duration::from_secs(1));
        assert_eq!(clock.now(), Timestamp::MAX);
    }

    #[test]
    fn override_none_is_the_system_clock() {
        let clock = clock_from_override(None).unwrap();
        assert!(clock.now() > ts("2020-01-01T00:00:00Z"));
    }

    #[test]
    fn override_accepts_utc_and_numeric_offsets() {
        for text in [
            "2024-12-01T04:59:58Z",
            "2024-12-01T04:59:58.250Z",
            "2024-11-30T23:59:58-05:00",
            "2024-12-01T04:59:58+00:00",
        ] {
            assert!(clock_from_override(Some(text)).is_ok(), "{text}");
        }
    }

    #[test]
    fn override_starts_at_the_requested_instant() {
        let clock = clock_from_override(Some("2024-12-01T04:59:58Z")).unwrap();
        let now = clock.now();
        assert!(now >= ts("2024-12-01T04:59:58Z"));
        assert!(now < ts("2024-12-01T05:00:03Z"));
    }

    #[test]
    fn override_rejects_garbage_with_a_usage_error() {
        for text in ["", "tomorrow", "2024-12-01", "2024-12-01T05:00:00", "12345"] {
            let err = clock_from_override(Some(text)).err().expect(text);
            assert_eq!(err.exit_code(), 2, "{text}");
            assert!(err.message().contains("AOC_NOW"), "{text}");
            assert!(std::error::Error::source(&err).is_some(), "{text}");
        }
    }

    #[test]
    fn clocks_are_usable_as_trait_objects_across_threads() {
        let clock: Arc<dyn Clock> = Arc::new(ManualClock::new(ts("2024-12-01T00:00:00Z")));
        let other = Arc::clone(&clock);
        let seen = std::thread::spawn(move || other.now()).join().unwrap();
        assert_eq!(seen, clock.now());
    }
}

//! Human-readable duration formatting (spec §11).
//!
//! | Duration | Format | Example |
//! | --- | --- | --- |
//! | under 1 ms | whole microseconds | `850 µs` |
//! | under 1 s | milliseconds, two decimals | `3.20 ms` |
//! | under 1 min | seconds, two decimals | `2.41 s` |
//! | under 1 h | minutes and zero-padded seconds | `1m 02s` |
//! | 1 h or more | hours, zero-padded minutes and seconds | `1h 03m 07s` |
//!
//! The unit is chosen **after rounding**, so a value that rounds up to the
//! next unit is shown in that unit: 999.9 µs is `1.00 ms`, never
//! `1000 µs`, and 59.999 s is `1m 00s`, never `60.00 s`. All arithmetic is
//! done on integer nanoseconds, so the result never depends on floating
//! point.
//!
//! Spec samples are not fully consistent (`3.20 ms` next to `4.1 ms`); the
//! normative text says "two decimals", so milliseconds and seconds always
//! show exactly two.
//!
//! # Examples
//!
//! ```
//! use std::time::Duration;
//!
//! use aoc::output::duration::format_duration;
//!
//! assert_eq!(format_duration(Duration::from_micros(850)), "850 µs");
//! assert_eq!(format_duration(Duration::from_micros(3_200)), "3.20 ms");
//! assert_eq!(format_duration(Duration::from_millis(2_410)), "2.41 s");
//! assert_eq!(format_duration(Duration::from_secs(62)), "1m 02s");
//! assert_eq!(format_duration(Duration::from_secs(3_787)), "1h 03m 07s");
//! ```

use std::time::Duration;

/// Nanoseconds per microsecond.
const NS_PER_US: u128 = 1_000;
/// Nanoseconds per hundredth of a millisecond (the unit of two-decimal ms).
const NS_PER_CENTI_MS: u128 = 10_000;
/// Nanoseconds per hundredth of a second (the unit of two-decimal s).
const NS_PER_CENTI_S: u128 = 10_000_000;
/// Nanoseconds per second.
const NS_PER_S: u128 = 1_000_000_000;
/// Hundredths of a millisecond in one second (the ms → s switch-over).
const CENTI_MS_PER_S: u128 = 100_000;
/// Hundredths of a second in one minute (the s → min switch-over).
const CENTI_S_PER_MIN: u128 = 6_000;

/// Divides `value` by `unit`, rounding half up.
const fn div_round(value: u128, unit: u128) -> u128 { (value + unit / 2) / unit }

/// Formats `centi` hundredths of a unit as `whole.frac` with two decimals.
fn two_decimals(centi: u128) -> String { format!("{}.{:02}", centi / 100, centi % 100) }

/// Formats a duration for humans, per the table in the module docs.
///
/// # Examples
///
/// ```
/// use std::time::Duration;
///
/// use aoc::output::duration::format_duration;
///
/// assert_eq!(format_duration(Duration::ZERO), "0 µs");
/// // Rounding can promote to the next unit:
/// assert_eq!(format_duration(Duration::from_nanos(999_600)), "1.00 ms");
/// assert_eq!(format_duration(Duration::from_millis(59_999)), "1m 00s");
/// ```
pub fn format_duration(duration: Duration) -> String {
    let ns = duration.as_nanos();

    let micros = div_round(ns, NS_PER_US);
    if micros < 1_000 {
        return format!("{micros} µs");
    }

    let centi_ms = div_round(ns, NS_PER_CENTI_MS);
    if centi_ms < CENTI_MS_PER_S {
        return format!("{} ms", two_decimals(centi_ms));
    }

    let centi_s = div_round(ns, NS_PER_CENTI_S);
    if centi_s < CENTI_S_PER_MIN {
        return format!("{} s", two_decimals(centi_s));
    }

    let total_secs = div_round(ns, NS_PER_S);
    let hours = total_secs / 3_600;
    let minutes = (total_secs % 3_600) / 60;
    let seconds = total_secs % 60;
    if hours > 0 {
        format!("{hours}h {minutes:02}m {seconds:02}s")
    } else {
        format!("{minutes}m {seconds:02}s")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shorthand for a duration of `n` nanoseconds.
    fn ns(n: u64) -> Duration { Duration::from_nanos(n) }

    #[test]
    fn spec_examples_are_reproduced_exactly() {
        for (duration, expected) in [
            (Duration::from_micros(850), "850 µs"),
            (Duration::from_micros(3_200), "3.20 ms"),
            (Duration::from_millis(2_410), "2.41 s"),
            (Duration::from_secs(62), "1m 02s"),
            (Duration::from_secs(3_600 + 3 * 60 + 7), "1h 03m 07s"),
        ] {
            assert_eq!(format_duration(duration), expected);
        }
    }

    #[test]
    fn zero_is_zero_microseconds() {
        assert_eq!(format_duration(Duration::ZERO), "0 µs");
    }

    #[test]
    fn sub_microsecond_values_round_to_the_nearest_microsecond() {
        assert_eq!(format_duration(ns(1)), "0 µs");
        assert_eq!(format_duration(ns(499)), "0 µs");
        assert_eq!(format_duration(ns(500)), "1 µs");
        assert_eq!(format_duration(ns(1_499)), "1 µs");
        assert_eq!(format_duration(ns(1_500)), "2 µs");
    }

    #[test]
    fn microseconds_are_whole_numbers_below_a_millisecond() {
        assert_eq!(format_duration(Duration::from_micros(1)), "1 µs");
        assert_eq!(format_duration(Duration::from_micros(999)), "999 µs");
        assert_eq!(format_duration(ns(999_499)), "999 µs");
    }

    #[test]
    fn microseconds_promote_to_milliseconds_when_rounding_reaches_1000() {
        assert_eq!(format_duration(ns(999_500)), "1.00 ms");
        assert_eq!(format_duration(Duration::from_millis(1)), "1.00 ms");
    }

    #[test]
    fn milliseconds_always_show_two_decimals() {
        assert_eq!(format_duration(Duration::from_micros(1_000)), "1.00 ms");
        assert_eq!(format_duration(Duration::from_micros(3_200)), "3.20 ms");
        assert_eq!(format_duration(Duration::from_micros(3_204)), "3.20 ms");
        assert_eq!(format_duration(Duration::from_micros(3_205)), "3.21 ms"); // half up
        assert_eq!(format_duration(Duration::from_millis(212)), "212.00 ms");
        assert_eq!(format_duration(Duration::from_micros(900)), "900 µs");
    }

    #[test]
    fn milliseconds_promote_to_seconds_when_rounding_reaches_1000() {
        assert_eq!(format_duration(ns(999_994_999)), "999.99 ms");
        assert_eq!(format_duration(ns(999_995_000)), "1.00 s");
        assert_eq!(format_duration(Duration::from_secs(1)), "1.00 s");
    }

    #[test]
    fn seconds_show_two_decimals_below_a_minute() {
        assert_eq!(format_duration(Duration::from_millis(1_500)), "1.50 s");
        assert_eq!(format_duration(Duration::from_millis(2_410)), "2.41 s");
        assert_eq!(format_duration(Duration::from_millis(59_990)), "59.99 s");
        assert_eq!(format_duration(Duration::from_millis(12_345)), "12.35 s"); // half up
    }

    #[test]
    fn seconds_promote_to_minutes_when_rounding_reaches_60() {
        assert_eq!(format_duration(Duration::from_millis(59_994)), "59.99 s");
        assert_eq!(format_duration(Duration::from_millis(59_995)), "1m 00s");
        assert_eq!(format_duration(Duration::from_secs(60)), "1m 00s");
    }

    #[test]
    fn minutes_and_seconds_pad_seconds_only() {
        assert_eq!(format_duration(Duration::from_secs(61)), "1m 01s");
        assert_eq!(format_duration(Duration::from_secs(62)), "1m 02s");
        assert_eq!(format_duration(Duration::from_secs(10 * 60 + 5)), "10m 05s");
        assert_eq!(format_duration(Duration::from_secs(59 * 60 + 59)), "59m 59s");
    }

    #[test]
    fn whole_seconds_round_half_up_from_one_minute_on() {
        assert_eq!(format_duration(Duration::from_millis(62_499)), "1m 02s");
        assert_eq!(format_duration(Duration::from_millis(62_500)), "1m 03s");
    }

    #[test]
    fn minutes_promote_to_hours_when_rounding_reaches_3600() {
        assert_eq!(format_duration(Duration::from_millis(3_599_499)), "59m 59s");
        assert_eq!(format_duration(Duration::from_millis(3_599_500)), "1h 00m 00s");
        assert_eq!(format_duration(Duration::from_secs(3_600)), "1h 00m 00s");
    }

    #[test]
    fn hours_pad_minutes_and_seconds_and_do_not_roll_into_days() {
        assert_eq!(format_duration(Duration::from_secs(3_600 + 5)), "1h 00m 05s");
        assert_eq!(format_duration(Duration::from_secs(10 * 3_600 + 9 * 60 + 8)), "10h 09m 08s");
        assert_eq!(format_duration(Duration::from_hours(72)), "72h 00m 00s");
        assert_eq!(format_duration(Duration::from_hours(100)), "100h 00m 00s");
    }

    #[test]
    fn extreme_durations_do_not_overflow() {
        let text = format_duration(Duration::MAX);
        assert!(text.contains('h'), "{text}");
    }

    #[test]
    fn output_is_monotone_in_the_unit_it_chooses() {
        // As the input grows, the unit only ever moves µs → ms → s → m → h.
        let unit = |d: Duration| {
            let text = format_duration(d);
            if text.ends_with(" µs") {
                0
            } else if text.ends_with(" ms") {
                1
            } else if text.ends_with(" s") {
                2
            } else if text.contains('h') {
                4
            } else {
                3
            }
        };
        let mut last = 0;
        let mut nanos: u64 = 1;
        while nanos < 400_000_000_000_000 {
            let current = unit(ns(nanos));
            assert!(current >= last, "unit went backwards at {nanos} ns");
            last = current;
            nanos = nanos * 3 / 2 + 1;
        }
    }
}

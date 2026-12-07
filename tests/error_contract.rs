//! Black-box check of the exit-code contract through the public API, exactly
//! as a downstream user of the library would see it (spec §12.1).

use aoc::error::{Error, ErrorKind, batch_exit_code};
use aoc::output::report::{render_human, render_json};
use aoc::output::verbosity::Verbosity;

/// The published table: (name, code).
const TABLE: [(&str, i32); 11] = [
    ("internal", 1),
    ("usage", 2),
    ("auth", 3),
    ("locked", 4),
    ("cooldown", 5),
    ("rejected", 6),
    ("verification", 7),
    ("solution", 8),
    ("network", 9),
    ("config", 10),
    ("interrupted", 130),
];

#[test]
fn the_public_table_is_exactly_the_documented_one() {
    let actual: Vec<(&str, i32)> = ErrorKind::ALL.iter().map(|k| (k.name(), k.code())).collect();
    assert_eq!(actual, TABLE.to_vec());
}

#[test]
fn json_errors_carry_the_published_names_and_codes() {
    for (kind, (name, code)) in ErrorKind::ALL.iter().zip(TABLE) {
        let error = match kind {
            ErrorKind::Internal => Error::internal("m"),
            ErrorKind::Usage => Error::usage("m"),
            ErrorKind::Auth => Error::auth("m"),
            ErrorKind::Locked => Error::locked("m"),
            ErrorKind::Cooldown => Error::cooldown("m"),
            ErrorKind::Rejected => Error::rejected("m"),
            ErrorKind::Verification => Error::verification("m"),
            ErrorKind::Solution => Error::solution("m"),
            ErrorKind::Network => Error::network("m"),
            ErrorKind::Config => Error::config("m"),
            ErrorKind::Interrupted => Error::interrupted("m"),
        };
        let value: serde_json::Value = serde_json::from_str(&render_json(&error)).unwrap();
        assert_eq!(value["error"]["kind"], name);
        assert_eq!(value["error"]["code"], code);
        assert_eq!(error.exit_code(), code);
    }
}

#[test]
fn human_errors_follow_the_documented_two_line_format() {
    let error = Error::locked("day 5 unlocks in 3h 12m").with_hint("try again after 05:00 UTC");
    assert_eq!(
        render_human(&error, Verbosity::Normal),
        "error: day 5 unlocks in 3h 12m\nhint: try again after 05:00 UTC\n"
    );
}

#[test]
fn batch_runs_report_the_most_severe_failure() {
    // `aoc test 5.1 && aoc submit 5.1` relies on a non-zero code whenever
    // anything failed, and on the documented ordering when several did.
    assert_eq!(batch_exit_code([]), 0);
    assert_eq!(batch_exit_code([ErrorKind::Locked, ErrorKind::Internal]), 4);
    assert_eq!(batch_exit_code([ErrorKind::Verification, ErrorKind::Rejected]), 7);
    assert_eq!(batch_exit_code([ErrorKind::Network, ErrorKind::Config, ErrorKind::Auth]), 3);
}

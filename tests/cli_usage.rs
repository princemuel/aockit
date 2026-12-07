//! Usage errors: exit code 2, text on stderr, nothing on stdout; and the JSON
//! form of the same errors.
#![expect(unused_results)]
mod common;

use common::aoc;
use predicates::prelude::*;

/// Invocations that must fail with a usage error.
const BAD: &[&[&str]] = &[
    // unknown things
    &["bogus"],
    &["fetch", "--bogus"],
    &["--bogus", "fetch"],
    // missing required arguments or subcommands
    &["auth"],
    &["lang", "show"],
    &["lang", "remove"],
    &["examples"],
    &["examples", "show"],
    &["examples", "add"],
    &["config", "get"],
    &["config", "set", "only-a-key"],
    &["state"],
    &["state", "import"],
    &["state", "reset"],
    &["completions"],
    &["leaderboard", "add", "only-a-name"],
    // invalid values
    &["--color", "rainbow", "doctor"],
    &["init", "--layout", "nested"],
    &["fetch", "--what", "everything"],
    &["fetch", "--format", "pdf"],
    &["stats", "--basis", "never"],
    &["stats", "--runtime", "worst"],
    &["watch", "--cmd", "bench"],
    &["bench", "--export", "xml"],
    &["archive", "--format", "pdf"],
    &["completions", "nushell"],
    &["auth", "login", "--from-browser", "chrome"],
    &["test", "--jobs", "0"],
    &["verify", "--jobs", "0"],
    &["run", "--timeout", "soon"],
    &["leaderboard", "add", "name", "not-a-number"],
    &["examples", "show", "x"],
    // conflicts
    &["-q", "-v", "doctor"],
    &["--no-color", "--color", "always", "doctor"],
    &["auth", "login", "--session", "x", "--stdin"],
    &["auth", "login", "--stdin", "--from-browser", "firefox"],
    &["open", "--puzzle", "--input"],
    &["open", "--leaderboard", "--stats"],
    &["cooldown", "--wait", "--check"],
    &["config", "--user", "--project", "path"],
    &["lang", "add", "x", "--preset", "c", "--from", "f.toml"],
    &["examples", "add", "--expect", "1", "--input", "f", "-"],
    &["state", "export", "--out", "f", "-"],
    &["cache", "clear", "--pages", "--all"],
    // requires
    &["leaderboard", "--force"],
    // unexpected positionals
    &["doctor", "extra"],
    &["countdown", "extra"],
];

#[test]
fn every_bad_invocation_exits_two_with_a_message_on_stderr() {
    for args in BAD {
        aoc()
            .args(*args)
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::starts_with("error:").or(predicate::str::contains("Usage:")));
    }
}

#[test]
fn usage_errors_name_the_problem() {
    aoc().args(["fetch", "--bogus"]).assert().code(2).stderr(predicate::str::contains("--bogus"));
    aoc().args(["bogus"]).assert().code(2).stderr(predicate::str::contains("bogus"));
    aoc()
        .args(["--color", "rainbow", "doctor"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("rainbow"));
}

#[test]
fn no_arguments_prints_usage_and_exits_two() {
    aoc().assert().code(2).stdout("").stderr(predicate::str::contains("Usage:"));
}

#[test]
fn usage_errors_are_plain_text_without_ansi_even_when_colour_is_forced() {
    aoc()
        .args(["--color", "always", "bogus"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("\u{1b}").not());
}

#[test]
fn state_reset_cannot_be_confirmed_with_the_generic_yes_flag() {
    for flag in ["--yes", "-Y"] {
        aoc().args(["state", "reset", flag]).assert().code(2);
    }
    aoc().args(["state", "reset", "--confirm-delete-history"]).assert().code(0);
}

#[test]
fn json_mode_reports_usage_errors_as_one_json_object_on_stdout() {
    let assert = aoc().args(["--json", "bogus"]).assert().code(2).stderr("");
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert_eq!(stdout.matches('\n').count(), 1, "exactly one line: {stdout:?}");
    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(value["error"]["kind"], "usage");
    assert_eq!(value["error"]["code"], 2);
    assert!(value["error"]["message"].as_str().unwrap().contains("bogus"));
    assert_eq!(value["error"]["hint"], "run 'aoc --help' for usage");
}

#[test]
fn json_flag_is_honoured_wherever_it_appears() {
    for args in
        [&["bogus", "--json"][..], &["--json", "fetch", "--bogus"], &["fetch", "--bogus", "--json"]]
    {
        let assert = aoc().args(args).assert().code(2).stderr("");
        let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
        let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
        assert_eq!(value["error"]["kind"], "usage", "{args:?}");
    }
}

#[test]
fn json_flag_after_a_separator_is_not_a_request_for_json() {
    aoc()
        .args(["bogus", "--", "--json"])
        .assert()
        .code(2)
        .stdout("")
        .stderr(predicate::str::starts_with("error:"));
}

#[test]
fn help_and_version_are_never_reported_as_errors_in_json_mode() {
    aoc().args(["--json", "--help"]).assert().code(0).stdout(predicate::str::contains("Usage:"));
    aoc().args(["--json", "--version"]).assert().code(0);
}

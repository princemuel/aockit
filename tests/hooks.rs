//! The two test hooks of spec §14.1, `AOC_NOW` and `AOC_BASE_URL`.
#![expect(unused_results)]
mod common;

use common::aoc;
use predicates::prelude::*;

#[test]
fn valid_aoc_now_values_are_accepted() {
    for value in [
        "2024-12-01T04:59:58Z",
        "2024-12-01T04:59:58.500Z",
        "2024-11-30T23:59:58-05:00",
        "2025-01-01T00:00:00+00:00",
    ] {
        aoc().env("AOC_NOW", value).arg("doctor").assert().success();
    }
}

#[test]
fn invalid_aoc_now_is_a_usage_error_naming_the_variable() {
    for value in ["", "tomorrow", "2024-12-01", "2024-12-01T05:00:00", "12345", "now"] {
        aoc()
            .env("AOC_NOW", value)
            .arg("doctor")
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::starts_with("error: invalid AOC_NOW"));
    }
}

#[test]
fn invalid_aoc_now_in_json_mode_is_a_json_error() {
    let assert =
        aoc().env("AOC_NOW", "tomorrow").args(["--json", "doctor"]).assert().code(2).stderr("");
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    let value: serde_json::Value = serde_json::from_str(&stdout).unwrap();
    assert_eq!(value["error"]["kind"], "usage");
    assert!(value["error"]["message"].as_str().unwrap().contains("AOC_NOW"));
}

#[test]
fn verbose_mode_shows_why_aoc_now_was_rejected() {
    aoc()
        .env("AOC_NOW", "tomorrow")
        .args(["-v", "doctor"])
        .assert()
        .code(2)
        .stderr(predicate::str::contains("caused by:"));
    aoc()
        .env("AOC_NOW", "tomorrow")
        .arg("doctor")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("caused by:").not());
}

#[test]
fn valid_aoc_base_url_values_are_accepted() {
    for value in [
        "http://127.0.0.1:8080",
        "http://127.0.0.1:8080/",
        "https://adventofcode.com",
        "http://localhost:9/base",
    ] {
        aoc().env("AOC_BASE_URL", value).arg("doctor").assert().success();
    }
}

#[test]
fn invalid_aoc_base_url_is_a_usage_error_naming_the_variable() {
    for value in ["", "localhost:8080", "ftp://example.com", "https://", "example.com"] {
        aoc()
            .env("AOC_BASE_URL", value)
            .arg("doctor")
            .assert()
            .code(2)
            .stdout("")
            .stderr(predicate::str::starts_with("error: invalid AOC_BASE_URL"));
    }
}

#[test]
fn both_hooks_together_work() {
    aoc()
        .env("AOC_NOW", "2024-12-01T04:59:58Z")
        .env("AOC_BASE_URL", "http://127.0.0.1:1")
        .arg("doctor")
        .assert()
        .success();
}

#[test]
fn hooks_are_not_consulted_when_the_command_line_is_invalid() {
    // Parsing fails first, so the usage error is about the command line,
    // not about the broken hook.
    aoc()
        .env("AOC_NOW", "tomorrow")
        .arg("bogus")
        .assert()
        .code(2)
        .stderr(predicate::str::contains("AOC_NOW").not());
}

#[test]
fn no_color_and_locale_variables_never_break_a_run() {
    aoc().env("NO_COLOR", "1").arg("doctor").assert().success();
    aoc().env("LANG", "C").arg("doctor").assert().success();
    aoc().env("LC_ALL", "en_US.UTF-8").arg("doctor").assert().success();
}

//! The `man` subcommand exists only with the `man` cargo feature
#![expect(unused_results)]
mod common;

use common::aoc;

#[cfg(not(feature = "man"))]
#[test]
fn man_is_absent_by_default() {
    aoc().arg("man").assert().code(2).stdout("");
    let assert = aoc().arg("--help").assert().success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    assert!(
        !stdout.lines().any(|l| l.trim_start().starts_with("man ")),
        "`man` must not be listed without its feature"
    );
}

#[cfg(feature = "man")]
#[test]
fn man_is_listed_and_stubbed_with_its_feature() {
    use predicates::prelude::*;
    aoc()
        .arg("man")
        .assert()
        .success()
        .stdout("aoc man: not implemented yet (planned for milestone M6)\n");

    aoc()
        .arg("--help")
        .assert()
        .success()
        .stdout(predicate::str::is_match(r"(?m)^\s+man\s").unwrap());
}

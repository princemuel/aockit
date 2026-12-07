//! Every command parses and prints its milestone-M0 stub; flag combinations
//! parse before and after the command.
#![expect(unused_results)]
mod common;

use common::{COMMANDS, aoc};
use predicates::prelude::*;

/// The exact stub line for a command.
fn stub(name: &str, milestone: &str) -> String {
    format!("aoc {name}: not implemented yet (planned for milestone {milestone})\n")
}

#[test]
fn every_command_prints_exactly_its_stub_and_exits_zero() {
    for entry in COMMANDS {
        aoc()
            .args(entry.args)
            .assert()
            .code(0)
            .stdout(stub(entry.name, entry.milestone))
            .stderr("");
    }
}

#[test]
fn stub_names_are_unique() {
    let mut names: Vec<&str> = COMMANDS.iter().map(|e| e.name).collect();
    names.sort_unstable();
    let before = names.len();
    names.dedup();
    assert_eq!(before, names.len(), "duplicate command names in the table");
}

#[test]
fn global_options_are_accepted_before_the_command() {
    aoc()
        .args([
            "--year",
            "2024",
            "--day",
            "5",
            "--part",
            "both",
            "--lang",
            "rust",
            "--account",
            "work",
            "--dir",
            ".",
            "--config",
            "aoc.toml",
            "--json",
            "--color",
            "never",
            "--ascii",
            "--no-pager",
            "--offline",
            "--dry-run",
            "--yes",
            "run",
            "5.1",
        ])
        .assert()
        .success()
        .stdout(stub("run", "M1b"));
}

#[test]
fn global_options_are_accepted_after_the_command() {
    aoc()
        .args([
            "run",
            "5.1",
            "-y",
            "2024",
            "-d",
            "5",
            "-p",
            "2",
            "-l",
            "rust",
            "-C",
            ".",
            "--json",
            "-vv",
            "--ascii",
            "--no-pager",
            "--offline",
            "-n",
            "-Y",
        ])
        .assert()
        .success()
        .stdout(stub("run", "M1b"));
}

#[test]
fn global_options_can_straddle_the_command() {
    aoc()
        .args(["-y", "2024", "status", "--json", "-v"])
        .assert()
        .success()
        .stdout(stub("status", "M4a"));
}

#[test]
fn colour_choices_are_all_accepted() {
    for choice in ["auto", "always", "never"] {
        aoc().args(["--color", choice, "doctor"]).assert().success();
    }
    aoc().args(["--no-color", "doctor"]).assert().success();
}

#[test]
fn verbosity_flags_are_accepted_in_every_spelling() {
    for flags in
        [&["-q"][..], &["--quiet"], &["-v"], &["-vv"], &["-vvv"], &["--verbose", "--verbose"]]
    {
        aoc().args(flags).arg("doctor").assert().success();
    }
}

#[test]
fn environment_variables_feed_the_matching_global_options() {
    aoc().env("AOC_LANG", "python").arg("doctor").assert().success();
    aoc().env("AOC_ACCOUNT", "work").arg("doctor").assert().success();
    aoc().env("AOC_DIR", ".").arg("doctor").assert().success();
    aoc().env("AOC_CONFIG", "aoc.toml").arg("doctor").assert().success();
    for value in ["1", "true", "yes", "0", "false"] {
        aoc().env("AOC_OFFLINE", value).arg("doctor").assert().success();
    }
}

#[test]
fn an_explicit_flag_beats_the_environment() {
    // Both are valid, so this only proves the combination parses; precedence
    // itself is observable from milestone M1a, when config is resolved.
    aoc().env("AOC_LANG", "python").args(["--lang", "rust", "doctor"]).assert().success();
}

#[test]
fn negative_answers_are_accepted_as_values() {
    aoc()
        .args(["submit", "5.1", "--answer", "-17"])
        .assert()
        .success()
        .stdout(stub("submit", "M3"));
    aoc().args(["examples", "add", "--expect", "-5", "--input", "x.txt"]).assert().success();
    aoc().args(["config", "set", "aoc.timeout_s", "-1"]).assert().success();
}

#[test]
fn run_forwards_arguments_after_the_separator() {
    aoc()
        .args(["run", "5.1", "--time", "--", "--flag-for-the-solution", "value"])
        .assert()
        .success()
        .stdout(stub("run", "M1b"));
}

#[test]
fn comma_lists_parse_for_what_and_export() {
    aoc().args(["fetch", "--what", "input,puzzle,examples"]).assert().success();
    aoc().args(["bench", "--export", "csv,json"]).assert().success();
}

#[test]
fn the_target_comes_before_the_action_for_examples() {
    aoc()
        .args(["examples", "2024/5", "list"])
        .assert()
        .success()
        .stdout(stub("examples list", "M1b"));
    aoc()
        .args(["examples", "2024/5", "add", "--expect", "143", "-"])
        .assert()
        .success()
        .stdout(stub("examples add", "M1b"));
}

#[test]
fn state_export_accepts_a_dash_for_stdout() {
    aoc().args(["state", "export", "-"]).assert().success();
    aoc().args(["state", "export", "--out", "-"]).assert().success();
}

#[test]
fn init_collects_repeated_lang_presets() {
    aoc()
        .args(["init", "--lang", "rust", "--lang", "python", "--layout", "by-year", "--git"])
        .assert()
        .success()
        .stdout(stub("init", "M1b"));
}

#[test]
fn verbose_mode_does_not_leak_a_session_value() {
    aoc()
        .args(["-vv", "auth", "login", "--session", "TOP-SECRET-COOKIE"])
        .assert()
        .success()
        .stdout(predicate::str::contains("TOP-SECRET-COOKIE").not())
        .stderr(predicate::str::contains("TOP-SECRET-COOKIE").not());
}

#[test]
fn stub_output_never_contains_ansi_escapes() {
    aoc()
        .args(["--color", "always", "doctor"])
        .assert()
        .success()
        .stdout(predicate::str::contains("\u{1b}").not());
}

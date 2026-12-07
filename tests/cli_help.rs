//! `--help`, `--version` and the shape of the command tree, end to end.
#![expect(unused_results)]
mod common;

use common::{COMMANDS, TOP_LEVEL, aoc};
use predicates::prelude::*;

#[test]
fn top_level_help_lists_every_command() {
    let assert = aoc().arg("--help").assert().success().stderr("");
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    for name in TOP_LEVEL {
        assert!(
            stdout.lines().any(|line| line.trim_start().starts_with(&format!("{name} "))),
            "`aoc --help` does not list `{name}`:\n{stdout}"
        );
    }
}

#[test]
fn short_help_flag_also_succeeds_on_stdout() {
    aoc().arg("-h").assert().success().stdout(predicate::str::contains("Usage:")).stderr("");
}

#[test]
fn top_level_help_describes_the_global_options() {
    let assert = aoc().arg("--help").assert().success();
    let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
    for flag in [
        "--year",
        "--day",
        "--part",
        "--lang",
        "--account",
        "--dir",
        "--config",
        "--json",
        "--quiet",
        "--verbose",
        "--color",
        "--no-color",
        "--ascii",
        "--no-pager",
        "--offline",
        "--dry-run",
        "--yes",
        "--help",
        "--version",
    ] {
        assert!(stdout.contains(flag), "help does not mention {flag}");
    }
}

#[test]
fn every_command_has_working_help() {
    for entry in COMMANDS {
        let mut args: Vec<&str> = entry.path.to_vec();
        args.push("--help");
        aoc()
            .args(&args)
            .assert()
            .success()
            .stdout(predicate::str::contains("Usage: aoc"))
            .stdout(predicate::str::contains(entry.path[0]))
            .stderr("");
    }
}

#[test]
fn group_commands_list_their_subcommands() {
    for (group, subs) in [
        ("auth", &["login", "status", "logout", "list"][..]),
        ("lang", &["list", "show", "add", "edit", "remove", "check"]),
        ("config", &["get", "set", "unset", "list", "edit", "path", "migrate"]),
        ("examples", &["list", "show", "add", "edit", "remove", "extract"]),
        ("leaderboard", &["add", "remove", "list"]),
        ("cache", &["info", "clear"]),
        ("state", &["export", "import", "path", "check", "vacuum", "reset"]),
    ] {
        let assert = aoc().args([group, "--help"]).assert().success();
        let stdout = String::from_utf8(assert.get_output().stdout.clone()).unwrap();
        for sub in subs {
            assert!(
                stdout.lines().any(|l| l.trim_start().starts_with(&format!("{sub} "))),
                "`aoc {group} --help` does not list `{sub}`"
            );
        }
    }
}

#[test]
fn global_options_are_visible_in_subcommand_help() {
    aoc()
        .args(["fetch", "--help"])
        .assert()
        .success()
        .stdout(predicate::str::contains("--offline"))
        .stdout(predicate::str::contains("--json"))
        .stdout(predicate::str::contains("--refresh"));
}

#[test]
fn the_help_subcommand_works() {
    aoc()
        .args(["help", "fetch"])
        .assert()
        .success()
        .stdout(predicate::str::contains("Usage: aoc fetch"));
}

#[test]
fn version_flags_print_the_package_version() {
    let expected = format!("aoc {}\n", env!("CARGO_PKG_VERSION"));
    for flag in ["--version", "-V"] {
        aoc().arg(flag).assert().success().stdout(expected.clone()).stderr("");
    }
}

#[test]
fn help_has_no_ansi_escapes_when_piped() {
    aoc().arg("--help").assert().success().stdout(predicate::str::contains("\u{1b}").not());
}

#[test]
fn help_still_works_when_a_test_hook_is_invalid() {
    // Parsing happens before the context is built, so `--help` never fails
    // because of the environment.
    aoc().env("AOC_NOW", "garbage").arg("--help").assert().success();
    aoc().env("AOC_BASE_URL", "garbage").arg("--version").assert().success();
}

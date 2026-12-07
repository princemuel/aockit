//! Shared helpers for the integration tests.
#![allow(dead_code)]

use assert_cmd::Command;

/// Environment variables that could leak from the developer's shell into a
/// test run and change behaviour.
const ISOLATED_VARS: [&str; 11] = [
    "AOC_LANG",
    "AOC_ACCOUNT",
    "AOC_DIR",
    "AOC_CONFIG",
    "AOC_OFFLINE",
    "AOC_NOW",
    "AOC_BASE_URL",
    "NO_COLOR",
    "LC_ALL",
    "LC_CTYPE",
    "LANG",
];

/// The `aoc` binary with a clean, deterministic environment.
pub(crate) fn aoc() -> Command {
    let mut cmd = assert_cmd::cargo::cargo_bin_cmd!("aoc");
    for var in ISOLATED_VARS {
        let _ = cmd.env_remove(var);
    }
    cmd
}

/// A command path as the user types it, minimal valid arguments to run it,
/// its stub name and the milestone that will implement it.
pub(crate) struct Entry {
    /// Command words, e.g. `["auth", "login"]`.
    pub path: &'static [&'static str],
    /// Minimal valid arguments, including the path.
    pub args: &'static [&'static str],
    /// The name the stub prints.
    pub name: &'static str,
    /// The milestone the stub names.
    pub milestone: &'static str,
}

/// Shorthand constructor for [`Entry`].
const fn entry(
    path: &'static [&'static str],
    args: &'static [&'static str],
    name: &'static str,
    milestone: &'static str,
) -> Entry {
    Entry { path, args, name, milestone }
}

/// Every leaf command of the spec's Appendix A command index.
pub(crate) const COMMANDS: &[Entry] = &[
    entry(&["init"], &["init"], "init", "M1b"),
    entry(&["auth", "login"], &["auth", "login"], "auth login", "M2b"),
    entry(&["auth", "status"], &["auth", "status"], "auth status", "M2b"),
    entry(&["auth", "logout"], &["auth", "logout"], "auth logout", "M2b"),
    entry(&["auth", "list"], &["auth", "list"], "auth list", "M2b"),
    entry(&["lang", "list"], &["lang", "list"], "lang list", "M1b"),
    entry(&["lang", "show"], &["lang", "show", "rust"], "lang show", "M1b"),
    entry(&["lang", "add"], &["lang", "add", "zig"], "lang add", "M1b"),
    entry(&["lang", "edit"], &["lang", "edit", "rust"], "lang edit", "M1b"),
    entry(&["lang", "remove"], &["lang", "remove", "rust"], "lang remove", "M1b"),
    entry(&["lang", "check"], &["lang", "check"], "lang check", "M1b"),
    entry(&["config", "get"], &["config", "get", "aoc.timeout_s"], "config get", "M1b"),
    entry(&["config", "set"], &["config", "set", "aoc.timeout_s", "30"], "config set", "M1b"),
    entry(&["config", "unset"], &["config", "unset", "aoc.timeout_s"], "config unset", "M1b"),
    entry(&["config", "list"], &["config", "list"], "config list", "M1b"),
    entry(&["config", "edit"], &["config", "edit"], "config edit", "M1b"),
    entry(&["config", "path"], &["config", "path"], "config path", "M1b"),
    entry(&["config", "migrate"], &["config", "migrate"], "config migrate", "M1b"),
    entry(&["doctor"], &["doctor"], "doctor", "M2b"),
    entry(&["fetch"], &["fetch"], "fetch", "M2b"),
    entry(&["show"], &["show"], "show", "M2b"),
    entry(&["open"], &["open"], "open", "M2b"),
    entry(&["examples", "list"], &["examples", "list"], "examples list", "M1b"),
    entry(&["examples", "show"], &["examples", "show", "1"], "examples show", "M1b"),
    entry(&["examples", "add"], &["examples", "add", "--expect", "1"], "examples add", "M1b"),
    entry(&["examples", "edit"], &["examples", "edit", "1"], "examples edit", "M1b"),
    entry(&["examples", "remove"], &["examples", "remove", "1"], "examples remove", "M1b"),
    entry(&["examples", "extract"], &["examples", "extract"], "examples extract", "M2b"),
    entry(&["new"], &["new"], "new", "M1b"),
    entry(&["start"], &["start"], "start", "M4b"),
    entry(&["run"], &["run"], "run", "M1b"),
    entry(&["test"], &["test"], "test", "M1b"),
    entry(&["bench"], &["bench"], "bench", "M4b"),
    entry(&["watch"], &["watch"], "watch", "M4b"),
    entry(&["clean"], &["clean"], "clean", "M1b"),
    entry(&["submit"], &["submit"], "submit", "M3"),
    entry(&["answers"], &["answers"], "answers", "M3"),
    entry(&["cooldown"], &["cooldown"], "cooldown", "M3"),
    entry(&["status"], &["status"], "status", "M4a"),
    entry(&["sync"], &["sync"], "sync", "M4a"),
    entry(&["stats"], &["stats"], "stats", "M4a"),
    entry(&["verify"], &["verify"], "verify", "M4a"),
    entry(&["countdown"], &["countdown"], "countdown", "M2b"),
    entry(&["leaderboard"], &["leaderboard"], "leaderboard", "M5"),
    entry(
        &["leaderboard", "add"],
        &["leaderboard", "add", "friends", "1"],
        "leaderboard add",
        "M5",
    ),
    entry(
        &["leaderboard", "remove"],
        &["leaderboard", "remove", "friends"],
        "leaderboard remove",
        "M5",
    ),
    entry(&["leaderboard", "list"], &["leaderboard", "list"], "leaderboard list", "M5"),
    entry(&["cache", "info"], &["cache", "info"], "cache info", "M5"),
    entry(&["cache", "clear"], &["cache", "clear"], "cache clear", "M5"),
    entry(&["archive"], &["archive"], "archive", "M5"),
    entry(&["state", "export"], &["state", "export"], "state export", "M5"),
    entry(&["state", "import"], &["state", "import", "history.jsonl"], "state import", "M5"),
    entry(&["state", "path"], &["state", "path"], "state path", "M5"),
    entry(&["state", "check"], &["state", "check"], "state check", "M5"),
    entry(&["state", "vacuum"], &["state", "vacuum"], "state vacuum", "M5"),
    entry(
        &["state", "reset"],
        &["state", "reset", "--confirm-delete-history"],
        "state reset",
        "M5",
    ),
    entry(&["completions"], &["completions", "bash"], "completions", "M1b"),
    entry(&["version"], &["version"], "version", "M1b"),
];

/// The top-level command names `aoc --help` must list (without `man`).
pub(crate) const TOP_LEVEL: [&str; 30] = [
    "init",
    "auth",
    "lang",
    "config",
    "doctor",
    "fetch",
    "show",
    "open",
    "examples",
    "new",
    "start",
    "run",
    "test",
    "bench",
    "watch",
    "clean",
    "submit",
    "answers",
    "cooldown",
    "status",
    "sync",
    "stats",
    "verify",
    "countdown",
    "leaderboard",
    "cache",
    "archive",
    "state",
    "completions",
    "version",
];

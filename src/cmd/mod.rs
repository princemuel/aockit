//! The command dispatch module.
//!
//! [`dispatch`] maps a parsed [`Command`] to its implementation.
//!
//! # Examples
//!
//! ```
//! use aoc::cli::Cli;
//! use aoc::cmd::{milestone, name};
//! use clap::Parser;
//!
//! let cli = Cli::try_parse_from(["aoc", "auth", "login", "--stdin"]).unwrap();
//! assert_eq!(name(&cli.command), "auth login");
//! assert_eq!(milestone(&cli.command), "M2b");
//! ```

use std::io::Write;

use crate::cli::{
    AuthAction,
    CacheAction,
    Command,
    ConfigAction,
    ExamplesAction,
    LangAction,
    LeaderboardAction,
    StateAction,
};
use crate::ctx::Context;
use crate::error::Error;
use crate::output::emit;

/// The space-separated command path, such as `fetch` or `auth login`.
///
/// Nested commands that fall back to a default action when no
/// subcommand is given (`leaderboard`) report just their own name.
pub const fn name(command: &Command) -> &'static str {
    match command {
        Command::Init(_) => "init",
        Command::Auth { action } => match action {
            AuthAction::Login(_) => "auth login",
            AuthAction::Status => "auth status",
            AuthAction::Logout => "auth logout",
            AuthAction::List => "auth list",
        },
        Command::Lang { action } => match action {
            LangAction::List => "lang list",
            LangAction::Show { .. } => "lang show",
            LangAction::Add { .. } => "lang add",
            LangAction::Edit { .. } => "lang edit",
            LangAction::Remove { .. } => "lang remove",
            LangAction::Check { .. } => "lang check",
        },
        Command::Config(args) => match args.action {
            ConfigAction::Get { .. } => "config get",
            ConfigAction::Set { .. } => "config set",
            ConfigAction::Unset { .. } => "config unset",
            ConfigAction::List { .. } => "config list",
            ConfigAction::Edit => "config edit",
            ConfigAction::Path => "config path",
            ConfigAction::Migrate => "config migrate",
        },
        Command::Doctor => "doctor",
        Command::Fetch(_) => "fetch",
        Command::Show(_) => "show",
        Command::Open(_) => "open",
        Command::Examples(args) => match args.action {
            ExamplesAction::List => "examples list",
            ExamplesAction::Show { .. } => "examples show",
            ExamplesAction::Add { .. } => "examples add",
            ExamplesAction::Edit { .. } => "examples edit",
            ExamplesAction::Remove { .. } => "examples remove",
            ExamplesAction::Extract { .. } => "examples extract",
        },
        Command::New(_) => "new",
        Command::Start(_) => "start",
        Command::Run(_) => "run",
        Command::Test(_) => "test",
        Command::Bench(_) => "bench",
        Command::Watch(_) => "watch",
        Command::Clean(_) => "clean",
        Command::Submit(_) => "submit",
        Command::Answers(_) => "answers",
        Command::Cooldown(_) => "cooldown",
        Command::Status(_) => "status",
        Command::Sync(_) => "sync",
        Command::Stats(_) => "stats",
        Command::Verify(_) => "verify",
        Command::Countdown => "countdown",
        Command::Leaderboard(args) => match args.action {
            Some(LeaderboardAction::Add { .. }) => "leaderboard add",
            Some(LeaderboardAction::Remove { .. }) => "leaderboard remove",
            Some(LeaderboardAction::List) => "leaderboard list",
            None => "leaderboard",
        },
        Command::Cache { action } => match action {
            CacheAction::Info => "cache info",
            CacheAction::Clear(_) => "cache clear",
        },
        Command::Archive(_) => "archive",
        Command::State { action } => match action {
            StateAction::Export { .. } => "state export",
            StateAction::Import { .. } => "state import",
            StateAction::Path => "state path",
            StateAction::Check => "state check",
            StateAction::Vacuum => "state vacuum",
            StateAction::Reset { .. } => "state reset",
        },
        Command::Completions(_) => "completions",
        #[cfg(feature = "man")]
        Command::Man => "man",
        Command::Version => "version",
    }
}

/// The milestone of the delivery plan that implements `command`.
///
/// Follows the plan agreed for this project: M1b local commands, M2b site
/// commands, M3 submission, M4a progress, M4b flow, M5 leaderboard, archive,
/// state and cache, M6 (v1.1) `man`.
pub const fn milestone(command: &Command) -> &'static str {
    match command {
        Command::Init(_)
        | Command::Lang { .. }
        | Command::Config(_)
        | Command::New(_)
        | Command::Run(_)
        | Command::Test(_)
        | Command::Clean(_)
        | Command::Completions(_)
        | Command::Version => "M1b",
        Command::Examples(args) => match args.action {
            ExamplesAction::Extract { .. } => "M2b",
            _ => "M1b",
        },
        Command::Auth { .. }
        | Command::Doctor
        | Command::Fetch(_)
        | Command::Show(_)
        | Command::Open(_)
        | Command::Countdown => "M2b",
        Command::Submit(_) | Command::Answers(_) | Command::Cooldown(_) => "M3",
        Command::Status(_) | Command::Sync(_) | Command::Stats(_) | Command::Verify(_) => "M4a",
        Command::Bench(_) | Command::Watch(_) | Command::Start(_) => "M4b",
        Command::Leaderboard(_)
        | Command::Archive(_)
        | Command::State { .. }
        | Command::Cache { .. } => "M5",
        #[cfg(feature = "man")]
        Command::Man => "M6",
    }
}

/// Runs `command`, writing its output to `out`.
///
/// # Errors
///
/// Whatever the command reports; in M0 only a failure to write the stub
/// line (exit 1).
pub fn dispatch(command: &Command, _ctx: &Context, out: &mut dyn Write) -> Result<(), Error> {
    emit(
        out,
        &format!(
            "aoc {}: not implemented yet (planned for milestone {})\n",
            name(command),
            milestone(command)
        ),
    )
}

#[cfg(test)]
mod tests {
    use clap::Parser as _;

    use super::*;
    use crate::cli::Cli;

    /// Parses a command line (without the program name).
    fn command(args: &[&str]) -> Command {
        let mut full = vec!["aoc"];
        full.extend_from_slice(args);
        Cli::try_parse_from(full).unwrap().command
    }

    /// Every command path with the smallest valid arguments, and its milestone.
    const TABLE: &[(&[&str], &str, &str)] = &[
        (&["init"], "init", "M1b"),
        (&["auth", "login"], "auth login", "M2b"),
        (&["auth", "status"], "auth status", "M2b"),
        (&["auth", "logout"], "auth logout", "M2b"),
        (&["auth", "list"], "auth list", "M2b"),
        (&["lang", "list"], "lang list", "M1b"),
        (&["lang", "show", "rust"], "lang show", "M1b"),
        (&["lang", "add", "zig"], "lang add", "M1b"),
        (&["lang", "edit", "rust"], "lang edit", "M1b"),
        (&["lang", "remove", "rust"], "lang remove", "M1b"),
        (&["lang", "check"], "lang check", "M1b"),
        (&["config", "get", "k"], "config get", "M1b"),
        (&["config", "set", "k", "v"], "config set", "M1b"),
        (&["config", "unset", "k"], "config unset", "M1b"),
        (&["config", "list"], "config list", "M1b"),
        (&["config", "edit"], "config edit", "M1b"),
        (&["config", "path"], "config path", "M1b"),
        (&["config", "migrate"], "config migrate", "M1b"),
        (&["doctor"], "doctor", "M2b"),
        (&["fetch"], "fetch", "M2b"),
        (&["show"], "show", "M2b"),
        (&["open"], "open", "M2b"),
        (&["examples", "list"], "examples list", "M1b"),
        (&["examples", "show", "1"], "examples show", "M1b"),
        (&["examples", "add", "--expect", "1"], "examples add", "M1b"),
        (&["examples", "edit", "1"], "examples edit", "M1b"),
        (&["examples", "remove", "1"], "examples remove", "M1b"),
        (&["examples", "extract"], "examples extract", "M2b"),
        (&["new"], "new", "M1b"),
        (&["start"], "start", "M4b"),
        (&["run"], "run", "M1b"),
        (&["test"], "test", "M1b"),
        (&["bench"], "bench", "M4b"),
        (&["watch"], "watch", "M4b"),
        (&["clean"], "clean", "M1b"),
        (&["submit"], "submit", "M3"),
        (&["answers"], "answers", "M3"),
        (&["cooldown"], "cooldown", "M3"),
        (&["status"], "status", "M4a"),
        (&["sync"], "sync", "M4a"),
        (&["stats"], "stats", "M4a"),
        (&["verify"], "verify", "M4a"),
        (&["countdown"], "countdown", "M2b"),
        (&["leaderboard"], "leaderboard", "M5"),
        (&["leaderboard", "add", "n", "1"], "leaderboard add", "M5"),
        (&["leaderboard", "remove", "n"], "leaderboard remove", "M5"),
        (&["leaderboard", "list"], "leaderboard list", "M5"),
        (&["cache", "info"], "cache info", "M5"),
        (&["cache", "clear"], "cache clear", "M5"),
        (&["archive"], "archive", "M5"),
        (&["state", "export"], "state export", "M5"),
        (&["state", "import", "f"], "state import", "M5"),
        (&["state", "path"], "state path", "M5"),
        (&["state", "check"], "state check", "M5"),
        (&["state", "vacuum"], "state vacuum", "M5"),
        (&["state", "reset", "--confirm-delete-history"], "state reset", "M5"),
        (&["completions", "bash"], "completions", "M1b"),
        (&["version"], "version", "M1b"),
    ];

    #[test]
    fn every_command_path_has_the_expected_name_and_milestone() {
        for (args, expected_name, expected_milestone) in TABLE {
            let cmd = command(args);
            assert_eq!(name(&cmd), *expected_name, "{args:?}");
            assert_eq!(milestone(&cmd), *expected_milestone, "{args:?}");
        }
    }

    #[test]
    fn the_table_covers_every_leaf_command_of_the_clap_tree() {
        use clap::CommandFactory as _;
        fn leaves(cmd: &clap::Command, path: &str, out: &mut Vec<String>) {
            let subs: Vec<_> = cmd.get_subcommands().filter(|s| s.get_name() != "help").collect();
            if subs.is_empty() {
                out.push(path.to_owned());
            }
            for sub in subs {
                leaves(sub, format!("{path} {}", sub.get_name()).trim(), out);
            }
        }
        let mut tree = Vec::new();
        leaves(&Cli::command(), "", &mut tree);
        let mut covered: Vec<String> = TABLE.iter().map(|(_, n, _)| (*n).to_owned()).collect();
        // `man` exists only with its cargo feature and has its own test.
        #[cfg(feature = "man")]
        covered.push("man".to_owned());
        // `leaderboard` is a leaf-and-parent; the table lists it explicitly.
        covered.sort();
        covered.dedup();
        for leaf in tree {
            assert!(covered.contains(&leaf), "command '{leaf}' is missing from the table");
        }
    }

    #[test]
    fn milestones_are_known_labels() {
        for (_, _, label) in TABLE {
            assert!(["M1b", "M2b", "M3", "M4a", "M4b", "M5"].contains(label), "{label}");
        }
    }

    #[test]
    fn dispatch_prints_one_stub_line_ending_in_a_newline() {
        let ctx =
            Context::from_global(&crate::cli::GlobalOpts::default(), &crate::ctx::Host::new(false))
                .unwrap();
        let mut out = Vec::new();
        dispatch(&command(&["fetch"]), &ctx, &mut out).unwrap();
        assert_eq!(
            String::from_utf8(out).unwrap(),
            "aoc fetch: not implemented yet (planned for milestone M2b)\n"
        );
    }

    #[test]
    fn dispatch_survives_a_closed_stdout() {
        struct Closed;
        impl Write for Closed {
            fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }

            fn flush(&mut self) -> std::io::Result<()> {
                Err(std::io::ErrorKind::BrokenPipe.into())
            }
        }
        let ctx =
            Context::from_global(&crate::cli::GlobalOpts::default(), &crate::ctx::Host::new(false))
                .unwrap();
        assert!(dispatch(&command(&["doctor"]), &ctx, &mut Closed).is_ok());
    }

    #[cfg(feature = "man")]
    #[test]
    fn man_is_scheduled_for_the_v1_1_milestone() {
        let cmd = command(&["man"]);
        assert_eq!((name(&cmd), milestone(&cmd)), ("man", "M6"));
    }
}

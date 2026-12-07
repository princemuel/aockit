//! `aoc`: a language-agnostic Advent of Code command-line companion.
//!
//! This crate is the whole program; `main.rs` is a three-line wrapper around
//! [`run`]. Keeping the logic in a library is what lets the test suite call
//! it directly, and lets `cargo test` check every documentation example.
//!
//! # Architecture
//!
//! | Module | Role |
//! | --- | --- |
//! | [`cli`] | the complete `clap` grammar (data only) |
//! | [`cmd`] | one function per command (stubs in milestone M0) |
//! | [`ctx`] | [`ctx::Context`]: clock, sleeper, style, flags |
//! | [`error`] | [`error::Error`] and the exit-code table |
//! | [`output`] | colour, durations, tables, error reporting |
//! | [`helpers`] | the clock, HTTP and sleeper traits with test fakes |
//! | [`panic`](mod@panic) | the panic hook and guard |
//! | [`util`] | small shared helpers |
//!
//! # Examples
//!
//! Running the program in-process, with captured output:
//!
//! ```
//! use aoc::ctx::Host;
//!
//! let (mut out, mut err) = (Vec::new(), Vec::new());
//! let code = aoc::run(["aoc", "version"], &mut out, &mut err, &Host::new(false));
//!
//! assert_eq!(code, 0);
//! assert!(String::from_utf8(out).unwrap().contains("aoc version"));
//! assert!(err.is_empty());
//! ```

pub mod cli;
pub mod cmd;
pub mod ctx;
pub mod error;
pub mod helpers;
pub mod output;
pub mod panic;
pub mod util;

use std::ffi::OsString;
use std::io::Write;

use clap::Parser as _;
use clap::error::ErrorKind as ClapErrorKind;

use crate::cli::Cli;
use crate::ctx::{Context, Host};
use crate::error::Error;
use crate::output::emit;
use crate::output::report::{render_human, render_json};
use crate::output::verbosity::Verbosity;

/// Runs the program with `args` (including the program name) and returns the
/// process exit code.
///
/// Normal output goes to `out`, diagnostics to `err`. Never panics on bad
/// input: every failure is reported through the error taxonomy and mapped
/// to its exit code (spec §12).
///
/// # Examples
///
/// ```
/// use aoc::ctx::Host;
///
/// let (mut out, mut err) = (Vec::new(), Vec::new());
///
/// // A usage error: exit 2, explanation on stderr, nothing on stdout.
/// let code = aoc::run(["aoc", "no-such-command"], &mut out, &mut err, &Host::new(false));
/// assert_eq!(code, 2);
/// assert!(out.is_empty());
/// assert!(String::from_utf8(err).unwrap().starts_with("error:"));
/// ```
pub fn run<I, T>(args: I, out: &mut dyn Write, err: &mut dyn Write, host: &Host) -> i32
where
    I: IntoIterator<Item = T>,
    T: Into<OsString>,
{
    let args: Vec<_> = args.into_iter().map(Into::into).collect();
    let json_requested = args_request_json(&args);

    let cli = match Cli::try_parse_from(&args) {
        Ok(cli) => cli,
        Err(parse_error) => {
            return report_parse_error(&parse_error, json_requested, host, out, err);
        }
    };

    let verbosity = Verbosity::from_flags(cli.global.quiet, cli.global.verbose);
    panic::set_verbose(verbosity >= Verbosity::Verbose);

    let result = Context::from_global(&cli.global, host)
        .and_then(|ctx| cmd::dispatch(&cli.command, &ctx, out));

    match result {
        Ok(()) => 0,
        Err(error) => report_error(&error, cli.global.json, verbosity, out, err),
    }
}

/// Whether `--json` appears among the arguments before any `--` separator.
///
/// Used only when parsing failed, so the error can still be reported in the
/// format the caller asked for.
fn args_request_json(args: &[OsString]) -> bool {
    args.iter().skip(1).take_while(|arg| *arg != "--").any(|arg| arg == "--json")
}

/// Writes `error` in the requested format and returns its exit code.
fn report_error(
    error: &Error,
    json: bool,
    verbosity: Verbosity,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    // If even the report cannot be written there is nothing left to do but
    // exit with the right code, so write failures are ignored here.
    drop(if json {
        emit(out, &render_json(error))
    } else {
        emit(err, &render_human(error, verbosity))
    });
    error.exit_code()
}

/// Handles a `clap` parse outcome that is not a successful parse: `--help`
/// and `--version` (exit 0, stdout) or a usage error (exit 2).
fn report_parse_error(
    parse_error: &clap::Error,
    json_requested: bool,
    host: &Host,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> i32 {
    match parse_error.kind() {
        ClapErrorKind::DisplayHelp | ClapErrorKind::DisplayVersion => {
            let styled = parse_error.render();
            let text = if host.stdout_is_terminal && host.var("NO_COLOR").is_none_or(str::is_empty)
            {
                styled.ansi().to_string()
            } else {
                styled.to_string()
            };
            let _unused = emit(out, &text);
            0
        }
        kind => {
            if json_requested {
                let message = if kind == ClapErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
                    String::from("a command or subcommand is required")
                } else {
                    first_message_line(&parse_error.render().to_string())
                };
                let error = Error::usage(message).with_hint("run 'aoc --help' for usage");
                let _unused = emit(out, &render_json(&error));
            } else {
                let _unused = emit(err, &parse_error.render().to_string());
            }
            Error::usage("").exit_code()
        }
    }
}

/// Extracts the message from the first line of a `clap` error, dropping the
/// `error: ` prefix.
fn first_message_line(rendered: &str) -> String {
    let line = rendered.lines().next().unwrap_or("invalid usage");
    line.strip_prefix("error: ").unwrap_or(line).to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Runs the program and returns (exit code, stdout, stderr).
    fn exec(args: &[&str]) -> (i32, String, String) {
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(args.iter().copied(), &mut out, &mut err, &Host::new(false));
        (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
    }

    #[test]
    fn a_stub_command_exits_zero_with_one_line_on_stdout() {
        let (code, out, err) = exec(&["aoc", "doctor"]);
        assert_eq!(code, 0);
        assert_eq!(out, "aoc doctor: not implemented yet (planned for milestone M2b)\n");
        assert_eq!(err, "");
    }

    #[test]
    fn help_goes_to_stdout_with_exit_zero_and_lists_commands() {
        let (code, out, err) = exec(&["aoc", "--help"]);
        assert_eq!(code, 0);
        assert!(out.contains("Commands:"));
        assert!(out.contains("fetch"));
        assert_eq!(err, "");
    }

    #[test]
    fn version_flag_prints_name_and_version() {
        let (code, out, _) = exec(&["aoc", "--version"]);
        assert_eq!(code, 0);
        assert_eq!(out, format!("aoc {}\n", env!("CARGO_PKG_VERSION")));
    }

    #[test]
    fn usage_errors_exit_two_with_text_on_stderr_only() {
        for args in
            [&["aoc", "bogus"][..], &["aoc", "run", "--bogus"], &["aoc", "-q", "-v", "doctor"], &[
                "aoc", "state", "reset",
            ]]
        {
            let (code, out, err) = exec(args);
            assert_eq!(code, 2, "{args:?}");
            assert_eq!(out, "", "{args:?}");
            assert!(err.starts_with("error:"), "{args:?}: {err}");
        }
    }

    #[test]
    fn no_arguments_is_a_usage_error() {
        let (code, out, err) = exec(&["aoc"]);
        assert_eq!(code, 2);
        assert_eq!(out, "");
        assert!(err.contains("Usage:"));
    }

    #[test]
    fn json_mode_reports_usage_errors_as_json_on_stdout() {
        let (code, out, err) = exec(&["aoc", "--json", "bogus"]);
        assert_eq!(code, 2);
        assert_eq!(err, "");
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(value["error"]["kind"], "usage");
        assert_eq!(value["error"]["code"], 2);
        assert!(value["error"]["message"].as_str().unwrap().contains("bogus"));
    }

    #[test]
    fn json_flag_after_the_separator_does_not_switch_modes() {
        let (code, out, err) = exec(&["aoc", "bogus", "--", "--json"]);
        assert_eq!(code, 2);
        assert_eq!(out, "");
        assert!(err.starts_with("error:"));
    }

    #[test]
    fn json_mode_with_no_command_names_the_missing_subcommand() {
        let (code, out, _) = exec(&["aoc", "--json"]);
        assert_eq!(code, 2);
        let value: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert!(value["error"]["message"].as_str().unwrap().contains("subcommand"));
    }

    #[test]
    fn context_errors_use_their_own_exit_code_and_format() {
        let host = Host::new(false).with_var("AOC_NOW", "not-a-time");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(["aoc", "doctor"], &mut out, &mut err, &host);
        assert_eq!(code, 2);
        assert_eq!(out, [0u8; 0]);
        assert!(String::from_utf8(err).unwrap().starts_with("error: invalid AOC_NOW"));

        let (mut out, mut err) = (Vec::new(), Vec::new());
        let code = run(["aoc", "--json", "doctor"], &mut out, &mut err, &host);
        assert_eq!(code, 2);
        assert_eq!(err, [0u8; 0]);
        assert!(String::from_utf8(out).unwrap().contains("\"kind\":\"usage\""));
    }

    #[test]
    fn verbose_context_errors_show_the_cause_chain() {
        let host = Host::new(false).with_var("AOC_NOW", "not-a-time");
        let (mut out, mut err) = (Vec::new(), Vec::new());
        let _unused = run(["aoc", "-v", "doctor"], &mut out, &mut err, &host);
        assert!(String::from_utf8(err).unwrap().contains("caused by:"));
    }

    #[test]
    fn help_uses_ansi_only_on_a_colour_capable_terminal() {
        let render = |host: &Host| {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let _unused = run(["aoc", "--help"], &mut out, &mut err, host);
            String::from_utf8(out).unwrap()
        };
        assert!(!render(&Host::new(false)).contains('\u{1b}'));
        assert!(!render(&Host::new(true).with_var("NO_COLOR", "1")).contains('\u{1b}'));
        assert!(render(&Host::new(true)).contains('\u{1b}'));
    }

    #[test]
    fn args_request_json_table() {
        let args = |list: &[&str]| list.iter().map(OsString::from).collect::<Vec<_>>();
        assert!(args_request_json(&args(&["aoc", "--json", "x"])));
        assert!(args_request_json(&args(&["aoc", "x", "--json"])));
        assert!(!args_request_json(&args(&["aoc", "x"])));
        assert!(!args_request_json(&args(&["aoc", "x", "--", "--json"])));
        assert!(!args_request_json(&args(&["aoc"])));
        assert!(!args_request_json(&args(&[])));
    }

    #[test]
    fn first_message_line_strips_the_prefix() {
        assert_eq!(first_message_line("error: bad thing\n\nUsage: x"), "bad thing");
        assert_eq!(first_message_line("no prefix\nmore"), "no prefix");
        assert_eq!(first_message_line(""), "invalid usage");
    }
}

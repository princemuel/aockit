//! Rendering of errors for humans and for machines (spec §12.2).
//!
//! * Human mode: `error: <message>`, then `hint: <hint>` when a fix exists.
//!   With `-v` or louder, each link of the cause chain follows as `caused by:
//!   <cause>`.
//! * JSON mode (`--json`): one object on **stdout**,
//!   `{"error":{"kind":"auth","code":3,"message":"...","hint":"..."}}`, with
//!   `hint` set to `null` when there is none. The exit code is the same in both
//!   modes.
//!
//! Both renderers are pure: they return text, and the caller decides which
//! stream it goes to.
//!
//! # Examples
//!
//! ```
//! use aoc::error::Error;
//! use aoc::output::report::{render_human, render_json};
//! use aoc::output::verbosity::Verbosity;
//!
//! let err = Error::auth("session rejected").with_hint("run 'aoc auth login'");
//!
//! assert_eq!(
//!     render_human(&err, Verbosity::Normal),
//!     "error: session rejected\nhint: run 'aoc auth login'\n",
//! );
//! assert_eq!(
//!     render_json(&err),
//!     "{\"error\":{\"kind\":\"auth\",\"code\":3,\"message\":\"session rejected\",\"hint\":\"run \
//!      'aoc auth login'\"}}\n",
//! );
//! ```

use std::error::Error as StdError;
use std::fmt::Write as _;

use serde::Serialize;

use crate::error::Error;
use crate::output::verbosity::Verbosity;

/// The JSON error envelope of spec §11.4.
#[derive(Serialize)]
struct Envelope<'a> {
    /// The error body, under the `error` key.
    error: Body<'a>,
}

/// The fields inside the `error` object, in the documented order.
#[derive(Serialize)]
struct Body<'a> {
    /// The lower-case class name, such as `auth`.
    kind: &'static str,
    /// The process exit code.
    code: i32,
    /// The human-readable message.
    message: &'a str,
    /// The fix suggestion, or `null`.
    hint: Option<&'a str>,
}

/// Renders `error` as the lines printed to stderr in human mode.
///
/// The cause chain is included only when `verbosity` is
/// [`Verbosity::Verbose`] or louder. Every line ends in `\n`.
pub fn render_human(error: &Error, verbosity: Verbosity) -> String {
    let mut text = format!("error: {}\n", error.message());
    if let Some(hint) = error.hint() {
        let _unused = writeln!(text, "hint: {hint}");
    }
    if verbosity >= Verbosity::Verbose {
        let mut cause: Option<&dyn StdError> = error.source();
        while let Some(current) = cause {
            let _unused = writeln!(text, "caused by: {current}");
            cause = current.source();
        }
    }
    text
}

/// Renders `error` as the single JSON line printed to stdout in `--json`
/// mode. The line ends in `\n`.
pub fn render_json(error: &Error) -> String {
    let envelope = Envelope {
        error: Body {
            kind: error.kind().name(),
            code: error.exit_code(),
            message: error.message(),
            hint: error.hint(),
        },
    };
    // Serialising plain strings and integers cannot fail.
    let mut line = serde_json::to_string(&envelope)
        .unwrap_or_else(|_| String::from("{\"error\":{\"kind\":\"internal\",\"code\":1}}"));
    line.push('\n');
    line
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A two-level cause chain: outer wraps inner.
    #[derive(Debug)]
    struct Outer(std::io::Error);

    impl std::fmt::Display for Outer {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("outer failure")
        }
    }

    impl StdError for Outer {
        fn source(&self) -> Option<&(dyn StdError + 'static)> { Some(&self.0) }
    }

    /// An error with a hint and a two-link cause chain.
    fn chained() -> Error {
        Error::network("cannot reach adventofcode.com")
            .with_hint("check your connection or use --offline")
            .with_source(Outer(std::io::Error::other("connection refused")))
    }

    #[test]
    fn human_message_only() {
        let err = Error::usage("bad target");
        assert_eq!(render_human(&err, Verbosity::Normal), "error: bad target\n");
    }

    #[test]
    fn human_message_and_hint() {
        let err =
            Error::config("no workspace").with_hint("run 'aoc init' in your workspace directory");
        assert_eq!(
            render_human(&err, Verbosity::Normal),
            "error: no workspace\nhint: run 'aoc init' in your workspace directory\n"
        );
    }

    #[test]
    fn human_hides_the_cause_chain_below_verbose() {
        for verbosity in [Verbosity::Quiet, Verbosity::Normal] {
            let text = render_human(&chained(), verbosity);
            assert!(!text.contains("caused by"), "{verbosity:?}");
        }
    }

    #[test]
    fn human_shows_every_cause_from_verbose_up() {
        for verbosity in [Verbosity::Verbose, Verbosity::Trace] {
            assert_eq!(
                render_human(&chained(), verbosity),
                "error: cannot reach adventofcode.com\nhint: check your connection or use \
                 --offline\ncaused by: outer failure\ncaused by: connection refused\n",
                "{verbosity:?}"
            );
        }
    }

    #[test]
    fn human_output_ends_with_a_newline_and_has_no_blank_lines() {
        let text = render_human(&chained(), Verbosity::Trace);
        assert!(text.ends_with('\n'));
        assert!(text.lines().all(|l| !l.is_empty()));
    }

    #[test]
    fn json_has_the_documented_shape_and_field_order() {
        let err = Error::auth("session rejected").with_hint("run aoc auth login");
        assert_eq!(
            render_json(&err),
            "{\"error\":{\"kind\":\"auth\",\"code\":3,\"message\":\"session \
             rejected\",\"hint\":\"run aoc auth login\"}}\n"
        );
    }

    #[test]
    fn json_hint_is_null_when_absent() {
        let line = render_json(&Error::locked("day 5 unlocks in 3h"));
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert!(value["error"]["hint"].is_null());
        assert_eq!(value["error"]["kind"], "locked");
        assert_eq!(value["error"]["code"], 4);
    }

    #[test]
    fn json_is_one_line_and_escapes_special_characters() {
        let err = Error::usage("bad \"quote\"\nand newline");
        let line = render_json(&err);
        assert_eq!(line.matches('\n').count(), 1);
        let value: serde_json::Value = serde_json::from_str(&line).unwrap();
        assert_eq!(value["error"]["message"], "bad \"quote\"\nand newline");
    }

    #[test]
    fn json_never_includes_the_cause_chain() {
        assert!(!render_json(&chained()).contains("connection refused"));
    }

    #[test]
    fn json_kind_and_code_agree_for_every_class() {
        for kind in crate::error::ErrorKind::ALL {
            let err = match kind {
                crate::error::ErrorKind::Internal => Error::internal("m"),
                crate::error::ErrorKind::Usage => Error::usage("m"),
                crate::error::ErrorKind::Auth => Error::auth("m"),
                crate::error::ErrorKind::Locked => Error::locked("m"),
                crate::error::ErrorKind::Cooldown => Error::cooldown("m"),
                crate::error::ErrorKind::Rejected => Error::rejected("m"),
                crate::error::ErrorKind::Verification => Error::verification("m"),
                crate::error::ErrorKind::Solution => Error::solution("m"),
                crate::error::ErrorKind::Network => Error::network("m"),
                crate::error::ErrorKind::Config => Error::config("m"),
                crate::error::ErrorKind::Interrupted => Error::interrupted("m"),
            };
            let value: serde_json::Value = serde_json::from_str(&render_json(&err)).unwrap();
            assert_eq!(value["error"]["kind"], kind.name());
            assert_eq!(value["error"]["code"], kind.code());
        }
    }
}

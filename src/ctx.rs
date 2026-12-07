//! The execution context shared by every command.
//!
//! A [`Context`] bundles the things a command needs from the outside world
//! (the clock, the sleeper, the output style, the verbosity) so commands
//! never reach for globals. It is built once per invocation from the parsed
//! [`GlobalOpts`] and a [`Host`], a plain-data snapshot of the process
//! environment.
//!
//! Splitting `Host` from the real environment is what makes the context
//! testable: unit tests build a `Host` by hand instead of mutating the
//! process environment, which is racy under a parallel test runner.
//!
//!
//! # Examples
//!
//! ```
//! use aoc::cli::GlobalOpts;
//! use aoc::ctx::{Context, Host};
//! use aoc::output::verbosity::Verbosity;
//!
//! let host = Host::new(false).with_var("AOC_NOW", "2024-12-01T04:59:58Z");
//! let opts = GlobalOpts { verbose: 1, ..GlobalOpts::default() };
//!
//! let ctx = Context::from_global(&opts, &host).unwrap();
//! assert_eq!(ctx.verbosity, Verbosity::Verbose);
//! assert_eq!(ctx.base_url, "https://adventofcode.com");
//! ```

use std::collections::BTreeMap;
use std::io::IsTerminal as _;
use std::sync::Arc;
use std::{env, io};

use crate::cli::GlobalOpts;
use crate::error::Error;
use crate::helpers::clock::{Clock, clock_from_override};
use crate::helpers::sleeper::{RealSleeper, Sleeper};
use crate::output::style::{ColorChoice, Style, locale_is_utf8};
use crate::output::verbosity::Verbosity;

/// The site the program talks to unless `AOC_BASE_URL` says otherwise.
pub const DEFAULT_BASE_URL: &str = "https://adventofcode.com";

/// The environment variables the program reads *outside* of `clap`.
///
/// `clap` itself reads `AOC_LANG`, `AOC_ACCOUNT`, `AOC_DIR`, `AOC_CONFIG`
/// and `AOC_OFFLINE`. Everything else is captured here: `NO_COLOR`, the two
/// test hooks `AOC_NOW` and `AOC_BASE_URL`, and the locale variables that
/// decide whether glyphs may be Unicode.
const READ_VARS: [&str; 6] = ["NO_COLOR", "AOC_NOW", "AOC_BASE_URL", "LC_ALL", "LC_CTYPE", "LANG"];

/// A snapshot of the environment facts the program needs.
#[derive(Clone, Debug, Default)]
pub struct Host {
    /// Whether stdout is a terminal.
    pub stdout_is_terminal: bool,
    /// The captured environment variables.
    vars: BTreeMap<String, String>,
}

impl Host {
    /// Creates a host with no environment variables.
    pub const fn new(stdout_is_terminal: bool) -> Self {
        Self { stdout_is_terminal, vars: BTreeMap::new() }
    }

    /// Captures the real process: stdout's terminal status and the
    /// variables listed in `READ_VARS`. Non-UTF-8 values are ignored.
    pub fn from_process() -> Self {
        let mut host = Self::new(io::stdout().is_terminal());
        for name in READ_VARS {
            if let Ok(value) = env::var(name) {
                let _ = host.vars.insert(name.to_owned(), value);
            }
        }
        host
    }

    /// Adds or replaces a variable (for tests and examples).
    #[must_use]
    pub fn with_var(mut self, name: &str, value: &str) -> Self {
        let _ = self.vars.insert(name.to_owned(), value.to_owned());
        self
    }

    /// The value of `name`, if captured.
    pub fn var(&self, name: &str) -> Option<&str> { self.vars.get(name).map(String::as_str) }
}

/// Everything a command needs from the outside world.
pub struct Context {
    /// The clock (real, or shifted by `AOC_NOW`).
    pub clock: Arc<dyn Clock>,
    /// The sleeper (always real in production, even under `AOC_NOW`).
    pub sleeper: Arc<dyn Sleeper>,
    /// Colour and glyph settings.
    pub style: Style,
    /// How chatty to be.
    pub verbosity: Verbosity,
    /// Whether `--json` was given.
    pub json: bool,
    /// Whether `--offline` (or `AOC_OFFLINE`) is in effect.
    pub offline: bool,
    /// Whether `--dry-run` was given.
    pub dry_run: bool,
    /// Whether `--yes` was given.
    pub yes: bool,
    /// Whether `--no-pager` was given.
    pub no_pager: bool,
    /// The site root without a trailing slash.
    pub base_url: String,
}

impl Context {
    /// Builds the context for one invocation.
    ///
    /// # Errors
    ///
    /// A usage error (exit 2) when `AOC_NOW` is not an RFC 3339 instant or
    /// `AOC_BASE_URL` is not an `http://` or `https://` URL.
    pub fn from_global(opts: &GlobalOpts, host: &Host) -> Result<Self, Error> {
        let clock = clock_from_override(host.var("AOC_NOW"))?;
        let base_url = base_url_from_override(host.var("AOC_BASE_URL"))?;

        let choice =
            if opts.no_color { ColorChoice::Never } else { opts.color.unwrap_or_default() };
        let style = Style::resolve(
            choice,
            host.var("NO_COLOR"),
            host.stdout_is_terminal,
            opts.ascii,
            locale_is_utf8(host.var("LC_ALL"), host.var("LC_CTYPE"), host.var("LANG")),
        );

        Ok(Self {
            clock,
            sleeper: Arc::new(RealSleeper),
            style,
            verbosity: Verbosity::from_flags(opts.quiet, opts.verbose),
            json: opts.json,
            offline: opts.offline,
            dry_run: opts.dry_run,
            yes: opts.yes,
            no_pager: opts.no_pager,
            base_url,
        })
    }
}

/// Validates the `AOC_BASE_URL` test hook and strips trailing slashes.
///
/// `None` yields [`DEFAULT_BASE_URL`].
///
/// # Errors
///
/// A usage error (exit 2) unless the value starts with `http://` or
/// `https://` and has something after the scheme.
///
/// # Examples
///
/// ```
/// use aoc::ctx::base_url_from_override;
///
/// assert_eq!(base_url_from_override(None).unwrap(), "https://adventofcode.com");
/// assert_eq!(
///     base_url_from_override(Some("http://127.0.0.1:8080/")).unwrap(),
///     "http://127.0.0.1:8080",
/// );
/// assert!(base_url_from_override(Some("ftp://x")).is_err());
/// ```
pub fn base_url_from_override(value: Option<&str>) -> Result<String, Error> {
    let Some(text) = value else {
        return Ok(DEFAULT_BASE_URL.to_owned());
    };

    let rest = text
        .strip_prefix("https://")
        .or_else(|| text.strip_prefix("http://"))
        .filter(|rest| !rest.trim_matches('/').is_empty());

    match rest {
        Some(_) => Ok(text.trim_end_matches('/').to_owned()),
        None => Err(Error::usage(format!(
            "invalid AOC_BASE_URL '{text}': expected an http:// or https:// URL"
        ))),
    }
}

#[cfg(test)]
mod tests {
    use core::time::Duration;
    use std::time::Instant;

    use super::*;

    /// Builds a context from options and a non-terminal host with `vars`.
    fn ctx_with(opts: &GlobalOpts, vars: &[(&str, &str)]) -> Result<Context, Error> {
        let mut host = Host::new(false);
        for (k, v) in vars {
            host = host.with_var(k, v);
        }
        Context::from_global(opts, &host)
    }

    #[test]
    fn host_returns_only_variables_it_was_given() {
        let host = Host::new(true).with_var("A", "1");
        assert_eq!(host.var("A"), Some("1"));
        assert_eq!(host.var("B"), None);
        assert!(host.stdout_is_terminal);
        assert!(!Host::default().stdout_is_terminal);
    }

    #[test]
    fn host_with_var_replaces_earlier_values() {
        assert_eq!(Host::new(false).with_var("A", "1").with_var("A", "2").var("A"), Some("2"));
    }

    #[test]
    fn read_vars_lists_exactly_the_non_clap_variables() {
        assert_eq!(READ_VARS, [
            "NO_COLOR",
            "AOC_NOW",
            "AOC_BASE_URL",
            "LC_ALL",
            "LC_CTYPE",
            "LANG"
        ]);
    }

    #[test]
    fn default_context_has_the_documented_defaults() {
        let ctx = ctx_with(&GlobalOpts::default(), &[]).unwrap();
        assert_eq!(ctx.verbosity, Verbosity::Normal);
        assert_eq!(ctx.base_url, DEFAULT_BASE_URL);
        assert!(!ctx.json && !ctx.offline && !ctx.dry_run && !ctx.yes && !ctx.no_pager);
        assert!(!ctx.style.color(), "a non-terminal host never gets colour by default");
        assert!(!ctx.style.ascii());
    }

    #[test]
    fn flags_are_copied_into_the_context() {
        let opts = GlobalOpts {
            json: true,
            offline: true,
            dry_run: true,
            yes: true,
            no_pager: true,
            quiet: true,
            ..GlobalOpts::default()
        };
        let ctx = ctx_with(&opts, &[]).unwrap();
        assert!(ctx.json && ctx.offline && ctx.dry_run && ctx.yes && ctx.no_pager);
        assert_eq!(ctx.verbosity, Verbosity::Quiet);
    }

    #[test]
    fn verbosity_follows_the_verbose_count() {
        for (count, expected) in
            [(0, Verbosity::Normal), (1, Verbosity::Verbose), (2, Verbosity::Trace)]
        {
            let opts = GlobalOpts { verbose: count, ..GlobalOpts::default() };
            assert_eq!(ctx_with(&opts, &[]).unwrap().verbosity, expected);
        }
    }

    #[test]
    fn colour_resolution_uses_flags_terminal_and_no_color() {
        let on_tty = |opts: &GlobalOpts, vars: &[(&str, &str)]| {
            let mut host = Host::new(true);
            for (k, v) in vars {
                host = host.with_var(k, v);
            }
            Context::from_global(opts, &host).unwrap().style.color()
        };
        assert!(on_tty(&GlobalOpts::default(), &[]));
        assert!(!on_tty(&GlobalOpts::default(), &[("NO_COLOR", "1")]));
        assert!(!on_tty(&GlobalOpts { no_color: true, ..GlobalOpts::default() }, &[]));
        assert!(!on_tty(
            &GlobalOpts { color: Some(ColorChoice::Never), ..GlobalOpts::default() },
            &[]
        ));
        assert!(on_tty(
            &GlobalOpts { color: Some(ColorChoice::Always), ..GlobalOpts::default() },
            &[("NO_COLOR", "1")]
        ));
    }

    #[test]
    fn ascii_follows_flag_and_locale() {
        let ascii =
            |opts: &GlobalOpts, vars: &[(&str, &str)]| ctx_with(opts, vars).unwrap().style.ascii();
        assert!(!ascii(&GlobalOpts::default(), &[("LANG", "en_US.UTF-8")]));
        assert!(ascii(&GlobalOpts::default(), &[("LANG", "C")]));
        assert!(ascii(&GlobalOpts { ascii: true, ..GlobalOpts::default() }, &[(
            "LANG",
            "en_US.UTF-8"
        )]));
    }

    #[test]
    fn aoc_now_shifts_the_clock() {
        let ctx = ctx_with(&GlobalOpts::default(), &[("AOC_NOW", "2024-12-01T04:59:58Z")]).unwrap();
        let now = ctx.clock.now();
        assert!(
            now.to_string().starts_with("2024-12-01T04:59:5")
                || now.to_string().starts_with("2024-12-01T05:00:0"),
            "{now}"
        );
    }

    #[test]
    fn invalid_aoc_now_is_a_usage_error() {
        let err = ctx_with(&GlobalOpts::default(), &[("AOC_NOW", "soon")]).err().unwrap();
        assert_eq!(err.exit_code(), 2);
        assert!(err.message().contains("AOC_NOW"));
    }

    #[test]
    fn aoc_base_url_is_validated_and_normalised() {
        let ctx =
            ctx_with(&GlobalOpts::default(), &[("AOC_BASE_URL", "http://127.0.0.1:9/")]).unwrap();
        assert_eq!(ctx.base_url, "http://127.0.0.1:9");
        let err =
            ctx_with(&GlobalOpts::default(), &[("AOC_BASE_URL", "localhost:9")]).err().unwrap();
        assert_eq!(err.exit_code(), 2);
        assert!(err.message().contains("AOC_BASE_URL"));
    }

    #[test]
    fn base_url_table() {
        for (input, expected) in [
            (None, Some("https://adventofcode.com")),
            (Some("https://adventofcode.com"), Some("https://adventofcode.com")),
            (Some("https://adventofcode.com///"), Some("https://adventofcode.com")),
            (Some("http://localhost:8080"), Some("http://localhost:8080")),
            (Some("http://localhost:8080/base/"), Some("http://localhost:8080/base")),
            (Some(""), None),
            (Some("https://"), None),
            (Some("http:///"), None),
            (Some("ftp://example.com"), None),
            (Some("example.com"), None),
            (Some("HTTP://example.com"), None),
        ] {
            let got = base_url_from_override(input).ok();
            assert_eq!(got.as_deref(), expected, "{input:?}");
        }
    }

    #[test]
    fn production_sleeper_is_real_even_under_aoc_now() {
        // `AOC_NOW` shifts the clock only; sleeping stays real (spec §14.1).
        let ctx = ctx_with(&GlobalOpts::default(), &[("AOC_NOW", "2024-12-01T04:59:58Z")]).unwrap();
        let started = Instant::now();
        ctx.sleeper.sleep(Duration::from_millis(15));
        assert!(started.elapsed() >= Duration::from_millis(15));
    }

    #[test]
    fn from_process_is_callable_and_reports_a_terminal_flag() {
        // The values depend on the test environment; only the contract is
        // checked.
        let host = Host::from_process();
        let _ = host.stdout_is_terminal;
        for name in ["AOC_NOW", "AOC_BASE_URL", "NO_COLOR"] {
            assert_eq!(host.var(name).is_some(), env::var(name).is_ok(), "{name}");
        }
    }
}

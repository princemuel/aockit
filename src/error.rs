//! Error taxonomy and exit codes.
//!
//! [`Error`] has exactly one variant per exit-code class, and every
//! variant maps to one [`ErrorKind`]. Lower-level errors (I/O, HTTP, SQLite)
//! are attached as a [`source`](std::error::Error::source) so that `-v` can
//! print a cause chain, but they never decide the exit code themselves.
//!
//! # Examples
//!
//! ```
//! use aoc::error::{Error, ErrorKind};
//!
//! let err = Error::auth("session rejected by adventofcode.com").with_hint("run 'aoc auth login'");
//! assert_eq!(err.kind(), ErrorKind::Auth);
//! assert_eq!(err.exit_code(), 3);
//! assert_eq!(err.hint(), Some("run 'aoc auth login'"));
//! ```

use core::error::Error as StdError;

/// A boxed lower-level error attached to an [`Error`] as its cause.
pub type BoxError = Box<dyn StdError + Send + Sync + 'static>;

/// The exit codes (everything except success).
///
/// Success (exit code 0) is deliberately not a variant: this type only
/// describes failures.
///
/// # Examples
///
/// ```
/// use aoc::error::ErrorKind;
///
/// assert_eq!(ErrorKind::Locked.code(), 4);
/// assert_eq!(ErrorKind::Locked.name(), "locked");
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ErrorKind {
    /// Unexpected failure, unparseable site response, unexpected HTTP status.
    Internal,
    /// Bad target or flags, or a confirmation that cannot be asked.
    Usage,
    /// Session missing, rejected or expired.
    Auth,
    /// Puzzle or part is not unlocked yet.
    Locked,
    /// Rate-limited by the site, or a local cooldown or pending attempt.
    Cooldown,
    /// Answer rejected (wrong, duplicate or outside known bounds).
    Rejected,
    /// Examples or `verify` comparisons failed.
    Verification,
    /// Solution or build crashed, timed out or printed no answer.
    Solution,
    /// Network failure, or the network is needed but `--offline` was given.
    Network,
    /// Invalid or missing configuration, profile or workspace.
    Config,
    /// Interrupted by Ctrl-C.
    Interrupted,
}

impl ErrorKind {
    /// Every failure class, in the order of the §12.1 table.
    pub const ALL: [Self; 11] = [
        Self::Internal,
        Self::Usage,
        Self::Auth,
        Self::Locked,
        Self::Cooldown,
        Self::Rejected,
        Self::Verification,
        Self::Solution,
        Self::Network,
        Self::Config,
        Self::Interrupted,
    ];
    /// Batch-aggregation priority, highest first (spec §12.1: 3, 10, 9, 8, 7,
    /// 6, 5, 4, 1).
    ///
    /// `Usage` and `Interrupted` are not in the spec's list: usage errors
    /// happen before any target runs, and Ctrl-C ends the whole run. They
    /// are ranked last so aggregation stays total and never reports success
    /// when something failed.
    const BATCH_PRIORITY: [Self; 11] = [
        Self::Auth,
        Self::Config,
        Self::Network,
        Self::Solution,
        Self::Verification,
        Self::Rejected,
        Self::Cooldown,
        Self::Locked,
        Self::Internal,
        Self::Usage,
        Self::Interrupted,
    ];

    /// The process exit code of this class.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::ErrorKind;
    ///
    /// assert_eq!(ErrorKind::Internal.code(), 1);
    /// assert_eq!(ErrorKind::Config.code(), 10);
    /// assert_eq!(ErrorKind::Interrupted.code(), 130);
    /// ```
    pub const fn code(self) -> i32 {
        match self {
            Self::Internal => 1,
            Self::Usage => 2,
            Self::Auth => 3,
            Self::Locked => 4,
            Self::Cooldown => 5,
            Self::Rejected => 6,
            Self::Verification => 7,
            Self::Solution => 8,
            Self::Network => 9,
            Self::Config => 10,
            Self::Interrupted => 130,
        }
    }

    /// The lower-case name used in the `kind` field of JSON errors (§11.4).
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::ErrorKind;
    ///
    /// assert_eq!(ErrorKind::Verification.name(), "verification");
    /// ```
    pub const fn name(self) -> &'static str {
        match self {
            Self::Internal => "internal",
            Self::Usage => "usage",
            Self::Auth => "auth",
            Self::Locked => "locked",
            Self::Cooldown => "cooldown",
            Self::Rejected => "rejected",
            Self::Verification => "verification",
            Self::Solution => "solution",
            Self::Network => "network",
            Self::Config => "config",
            Self::Interrupted => "interrupted",
        }
    }

    /// Position of this kind in the batch priority list (0 = most severe).
    fn batch_rank(self) -> usize {
        Self::BATCH_PRIORITY.iter().position(|k| *k == self).unwrap_or(usize::MAX)
    }
}

/// The exit code of a batch run given the kinds of its failed targets.
///
/// Per the result is the code of the highest-priority failure in
/// the order 3, 10, 9, 8, 7, 6, 5, 4, 1, and `0` when nothing failed. This
/// is what lets scripts write `aoc test 5.1 && aoc submit 5.1`.
///
/// # Examples
///
/// ```
/// use aoc::error::{ErrorKind, batch_exit_code};
///
/// assert_eq!(batch_exit_code([]), 0);
/// // A crash (8) outranks a failed example (7)...
/// assert_eq!(batch_exit_code([ErrorKind::Verification, ErrorKind::Solution]), 8);
/// // ...and an auth failure (3) outranks everything.
/// assert_eq!(batch_exit_code([ErrorKind::Network, ErrorKind::Auth]), 3);
/// ```
pub fn batch_exit_code<I>(failures: I) -> i32
where
    I: IntoIterator<Item = ErrorKind>,
{
    failures.into_iter().min_by_key(|kind| kind.batch_rank()).map_or(0, ErrorKind::code)
}

/// The one error type of the program (spec §12, §13.2).
///
/// Every variant carries a lower-case `message` without a trailing period,
/// an optional one-line `hint` describing a fix, and an optional `source`
/// (the lower-level error, shown by `-v`). Build values with the
/// constructor named after the class, such as [`Error::auth`], then
/// refine them with [`with_hint`](Self::with_hint) and
/// [`with_source`](Self::with_source).
///
/// # Examples
///
/// ```
/// use aoc::error::{Error, ErrorKind};
///
/// let io = std::io::Error::new(std::io::ErrorKind::NotFound, "no such file");
/// let err = Error::config("cannot read aoc.toml")
///     .with_hint("run 'aoc init' in your workspace directory")
///     .with_source(io);
///
/// assert_eq!(err.kind(), ErrorKind::Config);
/// assert_eq!(err.exit_code(), 10);
/// assert_eq!(err.to_string(), "cannot read aoc.toml");
/// assert!(std::error::Error::source(&err).is_some());
/// ```
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// Exit 1: an unexpected failure.
    #[error("{message}")]
    Internal {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 2: bad invocation.
    #[error("{message}")]
    Usage {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 3: authentication failure.
    #[error("{message}")]
    Auth {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 4: puzzle or part not unlocked.
    #[error("{message}")]
    Locked {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 5: rate limit or cooldown.
    #[error("{message}")]
    Cooldown {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 6: answer rejected.
    #[error("{message}")]
    Rejected {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 7: examples or verification failed.
    #[error("{message}")]
    Verification {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 8: the solution or its build failed.
    #[error("{message}")]
    Solution {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 9: network failure.
    #[error("{message}")]
    Network {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 10: configuration problem.
    #[error("{message}")]
    Config {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
    /// Exit 130: interrupted by Ctrl-C.
    #[error("{message}")]
    Interrupted {
        /// What happened.
        message: String,
        /// How to fix it, when a fix exists.
        hint: Option<String>,
        /// The lower-level cause.
        #[source]
        source: Option<BoxError>,
    },
}

/// Generates one documented constructor per [`Error`] variant.
macro_rules! constructors {
    ($($(#[$doc:meta])* $name:ident => $variant:ident;)*) => {
        impl Error {
            $(
                $(#[$doc])*
                pub fn $name(message: impl Into<String>) -> Self {
                    Error::$variant {
                        message: message.into(),
                        hint: None,
                        source: None,
                    }
                }
            )*
        }
    };
}

constructors! {
    /// Builds an [`Error::Internal`] (exit 1).
    internal => Internal;
    /// Builds an [`Error::Usage`] (exit 2).
    usage => Usage;
    /// Builds an [`Error::Auth`] (exit 3).
    auth => Auth;
    /// Builds an [`Error::Locked`] (exit 4).
    locked => Locked;
    /// Builds an [`Error::Cooldown`] (exit 5).
    cooldown => Cooldown;
    /// Builds an [`Error::Rejected`] (exit 6).
    rejected => Rejected;
    /// Builds an [`Error::Verification`] (exit 7).
    verification => Verification;
    /// Builds an [`Error::Solution`] (exit 8).
    solution => Solution;
    /// Builds an [`Error::Network`] (exit 9).
    network => Network;
    /// Builds an [`Error::Config`] (exit 10).
    config => Config;
    /// Builds an [`Error::Interrupted`] (exit 130).
    interrupted => Interrupted;
}

impl Error {
    /// The class of this error.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::{Error, ErrorKind};
    ///
    /// assert_eq!(Error::network("connection refused").kind(), ErrorKind::Network);
    /// ```
    pub const fn kind(&self) -> ErrorKind {
        match self {
            Self::Internal { .. } => ErrorKind::Internal,
            Self::Usage { .. } => ErrorKind::Usage,
            Self::Auth { .. } => ErrorKind::Auth,
            Self::Locked { .. } => ErrorKind::Locked,
            Self::Cooldown { .. } => ErrorKind::Cooldown,
            Self::Rejected { .. } => ErrorKind::Rejected,
            Self::Verification { .. } => ErrorKind::Verification,
            Self::Solution { .. } => ErrorKind::Solution,
            Self::Network { .. } => ErrorKind::Network,
            Self::Config { .. } => ErrorKind::Config,
            Self::Interrupted { .. } => ErrorKind::Interrupted,
        }
    }

    /// The process exit code (shorthand for `self.kind().code()`).
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::Error;
    ///
    /// assert_eq!(Error::rejected("wrong answer").exit_code(), 6);
    /// ```
    pub const fn exit_code(&self) -> i32 { self.kind().code() }

    /// The human-readable message (no `error:` prefix).
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::Error;
    ///
    /// assert_eq!(Error::locked("day 5 unlocks in 3h").message(), "day 5 unlocks in 3h");
    /// ```
    pub const fn message(&self) -> &str { self.parts().0.as_str() }

    /// The one-line fix suggestion, if any (no `hint:` prefix).
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::Error;
    ///
    /// assert_eq!(Error::usage("bad target").hint(), None);
    /// assert_eq!(
    ///     Error::usage("bad target").with_hint("see 'aoc --help'").hint(),
    ///     Some("see 'aoc --help'"),
    /// );
    /// ```
    pub fn hint(&self) -> Option<&str> { self.parts().1.as_deref() }

    /// Attaches (or replaces) the fix suggestion.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::Error;
    ///
    /// let err = Error::auth("no session").with_hint("run 'aoc auth login'");
    /// assert_eq!(err.hint(), Some("run 'aoc auth login'"));
    /// ```
    #[must_use]
    pub fn with_hint(mut self, hint: impl Into<String>) -> Self {
        *self.parts_mut().1 = Some(hint.into());
        self
    }

    /// Attaches (or replaces) the lower-level cause shown by `-v`.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::error::Error;
    ///
    /// let cause = std::io::Error::other("disk full");
    /// let err = Error::internal("cannot write input").with_source(cause);
    /// assert!(std::error::Error::source(&err).is_some());
    /// ```
    #[must_use]
    pub fn with_source(mut self, source: impl Into<BoxError>) -> Self {
        *self.parts_mut().2 = Some(source.into());
        self
    }

    /// Borrows the three payload fields, whatever the variant.
    const fn parts(&self) -> (&String, &Option<String>, &Option<BoxError>) {
        match self {
            Self::Internal { message, hint, source }
            | Self::Usage { message, hint, source }
            | Self::Auth { message, hint, source }
            | Self::Locked { message, hint, source }
            | Self::Cooldown { message, hint, source }
            | Self::Rejected { message, hint, source }
            | Self::Verification { message, hint, source }
            | Self::Solution { message, hint, source }
            | Self::Network { message, hint, source }
            | Self::Config { message, hint, source }
            | Self::Interrupted { message, hint, source } => (message, hint, source),
        }
    }

    /// Mutably borrows the three payload fields, whatever the variant.
    const fn parts_mut(&mut self) -> (&mut String, &mut Option<String>, &mut Option<BoxError>) {
        match self {
            Self::Internal { message, hint, source }
            | Self::Usage { message, hint, source }
            | Self::Auth { message, hint, source }
            | Self::Locked { message, hint, source }
            | Self::Cooldown { message, hint, source }
            | Self::Rejected { message, hint, source }
            | Self::Verification { message, hint, source }
            | Self::Solution { message, hint, source }
            | Self::Network { message, hint, source }
            | Self::Config { message, hint, source }
            | Self::Interrupted { message, hint, source } => (message, hint, source),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The (kind, code, name) of the error.
    const SPEC_TABLE: [(ErrorKind, i32, &str); 11] = [
        (ErrorKind::Internal, 1, "internal"),
        (ErrorKind::Usage, 2, "usage"),
        (ErrorKind::Auth, 3, "auth"),
        (ErrorKind::Locked, 4, "locked"),
        (ErrorKind::Cooldown, 5, "cooldown"),
        (ErrorKind::Rejected, 6, "rejected"),
        (ErrorKind::Verification, 7, "verification"),
        (ErrorKind::Solution, 8, "solution"),
        (ErrorKind::Network, 9, "network"),
        (ErrorKind::Config, 10, "config"),
        (ErrorKind::Interrupted, 130, "interrupted"),
    ];

    /// One error of every class, built through the public constructors.
    fn one_of_each() -> Vec<Error> {
        vec![
            Error::internal("m"),
            Error::usage("m"),
            Error::auth("m"),
            Error::locked("m"),
            Error::cooldown("m"),
            Error::rejected("m"),
            Error::verification("m"),
            Error::solution("m"),
            Error::network("m"),
            Error::config("m"),
            Error::interrupted("m"),
        ]
    }

    #[test]
    fn codes_and_names_match_the_spec_table() {
        for (kind, code, name) in SPEC_TABLE {
            assert_eq!(kind.code(), code, "{kind:?}");
            assert_eq!(kind.name(), name, "{kind:?}");
        }
    }

    #[test]
    fn all_lists_every_kind_once_in_table_order() {
        let listed: Vec<ErrorKind> = SPEC_TABLE.iter().map(|(k, ..)| *k).collect();
        assert_eq!(ErrorKind::ALL.to_vec(), listed);
    }

    #[test]
    fn exit_codes_are_unique_nonzero_and_fit_in_a_byte() {
        let mut seen = std::collections::HashSet::new();
        for kind in ErrorKind::ALL {
            let code = kind.code();
            assert!(code > 0, "{kind:?} must not collide with success");
            assert!(u8::try_from(code).is_ok(), "{kind:?} must fit in u8");
            assert!(seen.insert(code), "duplicate exit code {code}");
        }
    }

    #[test]
    fn names_are_unique_lowercase_ascii() {
        let mut seen = std::collections::HashSet::new();
        for kind in ErrorKind::ALL {
            let name = kind.name();
            assert!(name.chars().all(|c| c.is_ascii_lowercase()), "{name}");
            assert!(seen.insert(name), "duplicate name {name}");
        }
    }

    #[test]
    fn every_constructor_builds_its_own_kind() {
        let kinds: Vec<ErrorKind> = one_of_each().iter().map(Error::kind).collect();
        assert_eq!(kinds, ErrorKind::ALL.to_vec());
    }

    #[test]
    fn exit_code_follows_kind() {
        for err in one_of_each() {
            assert_eq!(err.exit_code(), err.kind().code());
        }
    }

    #[test]
    fn display_is_the_bare_message() {
        for err in one_of_each() {
            assert_eq!(err.to_string(), "m");
            assert_eq!(err.message(), "m");
        }
    }

    #[test]
    fn hint_is_absent_by_default_and_settable_on_every_variant() {
        for err in one_of_each() {
            assert_eq!(err.hint(), None);
            let kind = err.kind();
            let hinted = err.with_hint("fix it");
            assert_eq!(hinted.hint(), Some("fix it"));
            assert_eq!(hinted.kind(), kind, "with_hint must not change the class");
        }
    }

    #[test]
    fn with_hint_replaces_an_earlier_hint() {
        let err = Error::usage("m").with_hint("first").with_hint("second");
        assert_eq!(err.hint(), Some("second"));
    }

    #[test]
    fn source_is_absent_by_default_and_settable_on_every_variant() {
        for err in one_of_each() {
            assert!(StdError::source(&err).is_none());
            let kind = err.kind();
            let caused = err.with_source(std::io::Error::other("root cause"));
            let source = StdError::source(&caused).expect("source attached");
            assert_eq!(source.to_string(), "root cause");
            assert_eq!(caused.kind(), kind, "with_source must not change the class");
        }
    }

    #[test]
    fn with_source_accepts_plain_strings() {
        let err = Error::internal("m").with_source("a string cause");
        assert_eq!(StdError::source(&err).unwrap().to_string(), "a string cause");
    }

    #[test]
    fn builders_keep_message_hint_and_source_together() {
        let err = Error::network("m").with_source("cause").with_hint("hint");
        assert_eq!(err.message(), "m");
        assert_eq!(err.hint(), Some("hint"));
        assert!(StdError::source(&err).is_some());
    }

    #[test]
    fn batch_of_nothing_is_success() {
        assert_eq!(batch_exit_code([]), 0);
    }

    #[test]
    fn batch_of_one_failure_is_that_failures_code() {
        for kind in ErrorKind::ALL {
            assert_eq!(batch_exit_code([kind]), kind.code());
        }
    }

    #[test]
    fn batch_priority_is_3_10_9_8_7_6_5_4_1() {
        let spec_order = [
            ErrorKind::Auth,
            ErrorKind::Config,
            ErrorKind::Network,
            ErrorKind::Solution,
            ErrorKind::Verification,
            ErrorKind::Rejected,
            ErrorKind::Cooldown,
            ErrorKind::Locked,
            ErrorKind::Internal,
        ];
        let codes: Vec<i32> = spec_order.iter().map(|k| k.code()).collect();
        assert_eq!(codes, vec![3, 10, 9, 8, 7, 6, 5, 4, 1]);
        // For every pair, the earlier kind wins regardless of input order.
        for (i, high) in spec_order.iter().enumerate() {
            for low in &spec_order[i + 1..] {
                assert_eq!(batch_exit_code([*high, *low]), high.code());
                assert_eq!(batch_exit_code([*low, *high]), high.code());
            }
        }
    }

    #[test]
    fn batch_ignores_duplicates_and_order() {
        let failures = [
            ErrorKind::Locked,
            ErrorKind::Verification,
            ErrorKind::Locked,
            ErrorKind::Verification,
        ];
        assert_eq!(batch_exit_code(failures), 7);
    }

    #[test]
    fn batch_never_reports_success_for_unranked_kinds() {
        assert_eq!(batch_exit_code([ErrorKind::Usage]), 2);
        assert_eq!(batch_exit_code([ErrorKind::Interrupted]), 130);
        // Listed kinds still outrank the unlisted ones.
        assert_eq!(batch_exit_code([ErrorKind::Usage, ErrorKind::Internal]), 1);
    }

    #[test]
    fn aoc_error_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync + 'static>() {}
        assert_send_sync::<Error>();
    }
}

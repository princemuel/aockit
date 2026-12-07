//! Verbosity levels (spec §3.7).
//!
//! `-q` prints errors only; the default prints results and warnings; `-v`
//! adds decisions and file operations; `-vv` adds HTTP method, URL and
//! status, spawned command lines and SQL timings. No logging framework is
//! needed for three levels (spec §13.2): commands compare against
//! [`Verbosity`] directly.
//!
//! # Examples
//!
//! ```
//! use aoc::output::verbosity::Verbosity;
//!
//! assert_eq!(Verbosity::from_flags(false, 0), Verbosity::Normal);
//! assert_eq!(Verbosity::from_flags(false, 2), Verbosity::Trace);
//! assert!(Verbosity::Trace >= Verbosity::Verbose);
//! ```

/// How chatty the program is on stderr, ordered from quietest to loudest.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Verbosity {
    /// `-q`: errors only.
    Quiet,
    /// The default: results and warnings.
    #[default]
    Normal,
    /// `-v`: decisions and file operations, plus error cause chains.
    Verbose,
    /// `-vv`: HTTP traffic summaries, spawned commands, SQL timings.
    Trace,
}

impl Verbosity {
    /// Maps the `-q` flag and the number of `-v` flags to a level.
    ///
    /// `quiet` wins if both are somehow set (the command line parser rejects
    /// that combination, so this is only a safe fallback). Three or more
    /// `-v` are the same as two.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::output::verbosity::Verbosity;
    ///
    /// assert_eq!(Verbosity::from_flags(true, 0), Verbosity::Quiet);
    /// assert_eq!(Verbosity::from_flags(false, 1), Verbosity::Verbose);
    /// assert_eq!(Verbosity::from_flags(false, 9), Verbosity::Trace);
    /// ```
    #[must_use]
    pub const fn from_flags(quiet: bool, verbose: u8) -> Self {
        match (quiet, verbose) {
            (false, 0) => Self::Normal,
            (false, 1) => Self::Verbose,
            (true, _) => Self::Quiet,
            (false, _) => Self::Trace,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_is_normal() {
        assert_eq!(Verbosity::default(), Verbosity::Normal);
    }

    #[test]
    fn levels_are_ordered_quietest_to_loudest() {
        assert!(Verbosity::Quiet < Verbosity::Normal);
        assert!(Verbosity::Normal < Verbosity::Verbose);
        assert!(Verbosity::Verbose < Verbosity::Trace);
    }

    #[test]
    fn from_flags_table() {
        for (quiet, verbose, expected) in [
            (false, 0, Verbosity::Normal),
            (false, 1, Verbosity::Verbose),
            (false, 2, Verbosity::Trace),
            (false, 3, Verbosity::Trace),
            (false, u8::MAX, Verbosity::Trace),
            (true, 0, Verbosity::Quiet),
            (true, 1, Verbosity::Quiet),
            (true, 2, Verbosity::Quiet),
        ] {
            assert_eq!(Verbosity::from_flags(quiet, verbose), expected, "q={quiet} v={verbose}");
        }
    }
}

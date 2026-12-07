//! Rendering and output helpers (spec §11, §13.3 `output/`).
//!
//! Renderers in this module take plain data and a [`style::Style`] and
//! *return strings*. Only the command layer writes to stdout and stderr, via
//! [`emit`]. That split keeps golden tests deterministic: a test calls the
//! renderer and compares text, with no terminal involved.
//!
//! | Module | Purpose |
//! | --- | --- |
//! | [`style`] | colour, ASCII fallback, glyphs |
//! | [`duration`] | `3.20 ms`, `1m 02s`, ... |
//! | [`table`] | aligned borderless tables |
//! | [`report`] | error rendering, human and JSON |
//! | [`verbosity`] | `-q`, default, `-v`, `-vv` |

pub mod duration;
pub mod report;
pub mod style;
pub mod table;
pub mod verbosity;

use std::io::{ErrorKind as IoErrorKind, Write};

use crate::error::Error;

/// Writes `text` to `writer` and flushes.
///
/// A closed pipe (`aoc status | head -1`) is not an error: the reader got
/// what it wanted, so the write is silently dropped and `Ok` is returned.
///
/// # Errors
///
/// An internal error (exit 1) for any other I/O failure.
///
/// # Examples
///
/// ```
/// use aoc::output::emit;
///
/// let mut buffer = Vec::new();
/// emit(&mut buffer, "hello\n").unwrap();
/// assert_eq!(buffer, b"hello\n");
/// ```
pub fn emit(writer: &mut dyn Write, text: &str) -> Result<(), Error> {
    match writer.write_all(text.as_bytes()).and_then(|()| writer.flush()) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == IoErrorKind::BrokenPipe => Ok(()),
        Err(e) => Err(Error::internal("cannot write output").with_source(e)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A writer that always fails with the given error kind.
    struct Failing(IoErrorKind);

    impl Write for Failing {
        fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
            Err(std::io::Error::new(self.0, "simulated"))
        }

        fn flush(&mut self) -> std::io::Result<()> { Err(std::io::Error::new(self.0, "simulated")) }
    }

    #[test]
    fn emit_writes_the_exact_bytes() {
        let mut buffer = Vec::new();
        emit(&mut buffer, "a\nb").unwrap();
        emit(&mut buffer, "").unwrap();
        emit(&mut buffer, "µ").unwrap();
        assert_eq!(buffer, "a\nbµ".as_bytes());
    }

    #[test]
    fn emit_treats_a_closed_pipe_as_success() {
        assert!(emit(&mut Failing(IoErrorKind::BrokenPipe), "x").is_ok());
    }

    #[test]
    fn emit_reports_other_failures_as_internal_errors_with_a_cause() {
        let err = emit(&mut Failing(IoErrorKind::PermissionDenied), "x").unwrap_err();
        assert_eq!(err.exit_code(), 1);
        assert_eq!(err.message(), "cannot write output");
        assert!(std::error::Error::source(&err).is_some());
    }
}

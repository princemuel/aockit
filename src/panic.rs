//! Panic handling.
//!
//! Panics are bugs, never control flow. When one happens the program must
//! still behave like a well-mannered command-line tool: print
//! `error: internal error` with a request to report it, and exit with code 1
//! (not Rust's default 101).
//!
//! * [`install_hook`] replaces the default panic message with that report.
//! * [`guard`] runs the program body and converts an unwinding panic into exit
//!   code 1.
//!
//! The release profile keeps `panic = "unwind"` precisely so this works and
//! so database transactions can roll back.
//!
//! # Examples
//!
//! ```
//! use aoc::panic::guard;
//!
//! assert_eq!(guard(|| 0), 0);
//! // (A panicking closure would return 1; the hook, not shown here,
//! // prints the report.)
//! ```
use core::panic::AssertUnwindSafe;
use std::fmt::Write as _;
use std::panic::PanicHookInfo;
use std::sync::atomic::{AtomicBool, Ordering};
use std::{io, panic};

/// Whether the hook should include the panic message and location (`-v`).
static VERBOSE: AtomicBool = AtomicBool::new(false);

/// Tells the hook whether `-v` (or louder) is in effect.
///
/// # Examples
///
/// ```
/// aoc::panic::set_verbose(true);
/// aoc::panic::set_verbose(false);
/// ```
pub fn set_verbose(verbose: bool) { VERBOSE.store(verbose, Ordering::Relaxed); }

/// Formats the text the hook prints.
///
/// `detail` is the panic message and location; it is included only when
/// `verbose` is true, so ordinary users see a short, calm report.
///
/// # Examples
///
/// ```
/// use aoc::panic::format_report;
///
/// assert_eq!(
///     format_report(Some("index out of bounds at src/x.rs:1:1"), false),
///     "error: internal error\nhint: this is a bug in aoc; please report it\n",
/// );
/// assert!(format_report(Some("boom at src/x.rs:1:1"), true).contains("boom at src/x.rs:1:1"));
/// ```
pub fn format_report(detail: Option<&str>, verbose: bool) -> String {
    let mut text =
        "error: internal error\nhint: this is a bug in aoc; please report it\n".to_owned();

    if let (true, Some(detail)) = (verbose, detail) {
        let _ignored = writeln!(text, "caused by: panic: {detail}");
    }
    text
}

/// Describes a panic as `message at file:line:col`.
fn describe(info: &PanicHookInfo<'_>) -> String {
    let payload = info.payload();

    let message = payload
        .downcast_ref::<&str>()
        .map(|s| (*s).to_owned())
        .or_else(|| payload.downcast_ref::<String>().cloned())
        .unwrap_or_else(|| "(non-string panic payload)".to_owned());

    if let Some(loc) = info.location() {
        format!("{message} at {}:{}:{}", loc.file(), loc.line(), loc.column())
    } else {
        message
    }
}

/// Installs the panic hook, sending reports to `sink`.
///
/// Production passes a closure that writes to stderr; tests pass a
/// collector. The hook replaces any previous hook for the whole process.
pub fn install_hook_with<F>(sink: F)
where
    F: Fn(&str) + Send + Sync + 'static,
{
    panic::set_hook(Box::new(move |info| {
        let detail = describe(info);
        sink(&format_report(Some(&detail), VERBOSE.load(Ordering::Relaxed)));
    }));
}

/// Installs the production hook, which writes reports to stderr.
pub fn install_hook() {
    install_hook_with(|text| {
        use io::Write as _;
        // Writing inside a panic hook must never panic again.
        let _unused = io::stderr().write_all(text.as_bytes());
    });
}

/// Runs `body` and returns its exit code, or 1 if it panicked.
///
/// # Examples
///
/// ```
/// use aoc::panic::guard;
///
/// assert_eq!(guard(|| 7), 7);
/// ```
pub fn guard<F>(body: F) -> i32
where
    F: FnOnce() -> i32,
{
    panic::catch_unwind(AssertUnwindSafe(body)).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn report_is_short_and_calm_by_default() {
        assert_eq!(
            format_report(Some("secret detail"), false),
            "error: internal error\nhint: this is a bug in aoc; please report it\n"
        );
        assert_eq!(format_report(None, false), format_report(Some("x"), false));
    }

    #[test]
    fn verbose_report_adds_the_panic_detail() {
        let text = format_report(Some("boom at src/lib.rs:1:2"), true);
        assert!(text.starts_with("error: internal error\n"));
        assert!(text.ends_with("caused by: panic: boom at src/lib.rs:1:2\n"));
    }

    #[test]
    fn verbose_report_without_detail_is_the_short_one() {
        assert_eq!(format_report(None, true), format_report(None, false));
    }

    #[test]
    fn guard_passes_the_exit_code_through() {
        for code in [0, 1, 2, 130] {
            assert_eq!(guard(|| code), code);
        }
    }

    #[test]
    fn guard_turns_a_panic_into_exit_code_one() {
        // Silence the default hook's message for this expected panic.
        let previous = panic::take_hook();
        panic::set_hook(Box::new(|_| {}));
        let code = guard(|| panic!("expected test panic"));
        panic::set_hook(previous);
        assert_eq!(code, 1);
    }
}

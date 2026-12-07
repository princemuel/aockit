//! Color and glyph styling
//!
//! A [`Style`] is a tiny value answering two questions: *may I use ANSI
//! colors?* and *may I use Unicode glyphs?* Renderers take a `&Style` and
//! return plain `String`s, so the same renderer produces colored output on a
//! terminal and byte-for-byte deterministic text in golden tests.
//!
//! # Resolution rules
//!
//! Color is decided by [`Style::resolve`]:
//!
//! | `--color` | Result |
//! | --- | --- |
//! | `never` (or `--no-color`) | off |
//! | `always` | on, even when piped and even if `NO_COLOR` is set (an explicit flag outranks an environment default, as the `NO_COLOR` convention allows) |
//! | `auto` (default) | on only when stdout is a terminal **and** `NO_COLOR` is unset or empty |
//!
//! Glyphs fall back to ASCII with `--ascii` or when the locale is not UTF-8
//! (see [`locale_is_utf8`]).
//!
//! # Examples
//!
//! ```
//! use aoc::output::style::{ColorChoice, Glyph, Paint, Style};
//!
//! // Piped output, default flags: no color, Unicode glyphs.
//! let style = Style::resolve(ColorChoice::Auto, None, false, false, true);
//! assert_eq!(style.paint("done", Paint::Bold), "done");
//! assert_eq!(style.glyph(Glyph::TwoStars), "★★");
//!
//! // `--color always --ascii`:
//! let style = Style::resolve(ColorChoice::Always, None, false, true, true);
//! assert_eq!(style.paint("done", Paint::Bold), "\u{1b}[1mdone\u{1b}[0m");
//! assert_eq!(style.glyph(Glyph::TwoStars), "**");
//! ```

use std::borrow::Cow;

use clap::ValueEnum;

/// The value of `--color`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, ValueEnum)]
pub enum ColorChoice {
    /// Color only when stdout is a terminal and `NO_COLOR` is unset.
    #[default]
    Auto,
    /// Always color.
    Always,
    /// Never color.
    Never,
}

/// The text attributes `aoc` uses.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    /// Bold, for headings.
    Bold,
    /// Dimmed, for code and locked days.
    Dim,
    /// Gold, for two-star days.
    Gold,
    /// Silver, for one-star days.
    Silver,
}

impl Paint {
    /// The SGR parameter that switches this attribute on.
    const fn sgr(self) -> &'static str {
        match self {
            Self::Bold => "1",
            Self::Dim => "2",
            Self::Gold => "33",
            Self::Silver => "37",
        }
    }
}

/// The symbols of spec §11, each with a Unicode and an ASCII form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Glyph {
    /// Both parts solved: `★★` or `**`.
    TwoStars,
    /// Part 1 only: `★☆` or `*.`.
    OneStar,
    /// Unsolved: `☆☆` or `..`.
    NoStars,
    /// Not yet unlocked: `··` or `--`.
    Locked,
    /// Today's puzzle marker: `▸` or `>`.
    Today,
}

/// How output should look: colored or not, Unicode or ASCII.
///
/// Construct it with [`Style::resolve`] in the program and with
/// [`Style::plain`] in tests.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Style {
    /// Whether ANSI escape sequences may be emitted.
    color: bool,
    /// Whether glyphs must be limited to ASCII.
    ascii: bool,
}

impl Style {
    /// No color, Unicode glyphs: the style golden tests normally use.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::output::style::Style;
    ///
    /// assert!(!Style::plain().color());
    /// assert!(!Style::plain().ascii());
    /// ```
    pub const fn plain() -> Self { Self { color: false, ascii: false } }

    /// Creates a style with explicit settings.
    ///
    /// # Examples
    ///
    /// ```
    /// use aoc::output::style::Style;
    ///
    /// let style = Style::new(true, true);
    /// assert!(style.color() && style.ascii());
    /// ```
    pub const fn new(color: bool, ascii: bool) -> Self { Self { color, ascii } }

    /// Decides the style from the command line and the environment.
    ///
    /// * `choice`: the effective `--color` value (`--no-color` means `Never`).
    /// * `no_color_env`: the value of `NO_COLOR`, if set; empty counts as
    ///   unset.
    /// * `stdout_is_terminal`: whether stdout is a terminal.
    /// * `ascii_flag`: whether `--ascii` was given.
    /// * `locale_utf8`: the result of [`locale_is_utf8`].
    pub const fn resolve(
        choice: ColorChoice,
        no_color_env: Option<&str>,
        stdout_is_terminal: bool,
        ascii_flag: bool,
        locale_utf8: bool,
    ) -> Self {
        // no_color_env.is_none_or(str::is_empty);
        let color = match choice {
            ColorChoice::Never => false,
            ColorChoice::Always => true,
            ColorChoice::Auto => {
                stdout_is_terminal
                    && if let Some(color) = no_color_env { color.is_empty() } else { true }
            }
        };
        Self { color, ascii: ascii_flag || !locale_utf8 }
    }

    /// Whether ANSI color may be used.
    pub const fn color(&self) -> bool { self.color }

    /// Whether glyphs are restricted to ASCII.
    pub const fn ascii(&self) -> bool { self.ascii }

    /// Wraps `text` in the ANSI sequence for `paint`, or returns it unchanged
    /// when color is off.
    pub fn paint<'a>(&self, text: &'a str, paint: Paint) -> Cow<'a, str> {
        if self.color {
            Cow::Owned(format!("\u{1b}[{}m{text}\u{1b}[0m", paint.sgr()))
        } else {
            Cow::Borrowed(text)
        }
    }

    /// The symbol for `glyph` in this style's character set.
    pub const fn glyph(&self, glyph: Glyph) -> &'static str {
        match (glyph, self.ascii) {
            (Glyph::TwoStars, false) => "★★",
            (Glyph::TwoStars, true) => "**",
            (Glyph::OneStar, false) => "★☆",
            (Glyph::OneStar, true) => "*.",
            (Glyph::NoStars, false) => "☆☆",
            (Glyph::NoStars, true) => "..",
            (Glyph::Locked, false) => "··",
            (Glyph::Locked, true) => "--",
            (Glyph::Today, false) => "▸",
            (Glyph::Today, true) => ">",
        }
    }
}

impl Default for Style {
    /// Same as [`Style::plain`].
    fn default() -> Self { Self::plain() }
}

/// Whether the locale selects a UTF-8 character set.
///
/// Follows the POSIX precedence: the first **non-empty** of `LC_ALL`,
/// `LC_CTYPE` and `LANG` decides, and it is UTF-8 when it contains `utf-8`
/// or `utf8` in any letter case (`en_US.UTF-8`, `C.utf8`). A plain `C` or
/// `POSIX` locale is not UTF-8. When none of the three is set at all the
/// program assumes a modern UTF-8 terminal, because an absent setting is not
/// evidence of a legacy one.
///
/// # Examples
///
/// ```
/// use aoc::output::style::locale_is_utf8;
///
/// assert!(locale_is_utf8(None, None, Some("en_US.UTF-8")));
/// assert!(!locale_is_utf8(None, None, Some("C")));
/// // LC_ALL outranks LANG:
/// assert!(!locale_is_utf8(Some("POSIX"), None, Some("en_US.UTF-8")));
/// // Nothing set: assume UTF-8.
/// assert!(locale_is_utf8(None, None, None));
/// ```
pub fn locale_is_utf8(lc_all: Option<&str>, lc_ctype: Option<&str>, lang: Option<&str>) -> bool {
    [lc_all, lc_ctype, lang].into_iter().flatten().find(|value| !value.is_empty()).is_none_or(
        |value| {
            let lower = value.to_ascii_lowercase();
            lower.contains("utf-8") || lower.contains("utf8")
        },
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const ALL_GLYPHS: [Glyph; 5] =
        [Glyph::TwoStars, Glyph::OneStar, Glyph::NoStars, Glyph::Locked, Glyph::Today];

    #[test]
    fn plain_style_has_no_color_and_unicode_glyphs() {
        let style = Style::plain();
        assert!(!style.color());
        assert!(!style.ascii());
        assert_eq!(Style::default(), style);
    }

    #[test]
    fn color_never_is_always_off() {
        for tty in [false, true] {
            for env in [None, Some(""), Some("1")] {
                let style = Style::resolve(ColorChoice::Never, env, tty, false, true);
                assert!(!style.color(), "tty={tty} env={env:?}");
            }
        }
    }

    #[test]
    fn color_always_is_always_on_even_with_no_color_set() {
        for tty in [false, true] {
            for env in [None, Some(""), Some("1")] {
                let style = Style::resolve(ColorChoice::Always, env, tty, false, true);
                assert!(style.color(), "tty={tty} env={env:?}");
            }
        }
    }

    #[test]
    fn color_auto_needs_a_terminal_and_no_no_color() {
        let resolve = |env, tty| Style::resolve(ColorChoice::Auto, env, tty, false, true).color();
        assert!(resolve(None, true));
        assert!(resolve(Some(""), true), "empty NO_COLOR counts as unset");
        assert!(!resolve(Some("1"), true));
        assert!(!resolve(Some("anything"), true));
        assert!(!resolve(None, false));
        assert!(!resolve(Some("1"), false));
    }

    #[test]
    fn ascii_follows_flag_or_non_utf8_locale() {
        let ascii =
            |flag, utf8| Style::resolve(ColorChoice::Never, None, false, flag, utf8).ascii();
        assert!(!ascii(false, true));
        assert!(ascii(true, true));
        assert!(ascii(false, false));
        assert!(ascii(true, false));
    }

    #[test]
    fn paint_is_identity_without_color() {
        let style = Style::new(false, false);
        for paint in [Paint::Bold, Paint::Dim, Paint::Gold, Paint::Silver] {
            assert_eq!(style.paint("text", paint), "text");
        }
    }

    #[test]
    fn paint_wraps_in_sgr_and_resets_with_color() {
        let style = Style::new(true, false);
        assert_eq!(style.paint("x", Paint::Bold), "\u{1b}[1mx\u{1b}[0m");
        assert_eq!(style.paint("x", Paint::Dim), "\u{1b}[2mx\u{1b}[0m");
        assert_eq!(style.paint("x", Paint::Gold), "\u{1b}[33mx\u{1b}[0m");
        assert_eq!(style.paint("x", Paint::Silver), "\u{1b}[37mx\u{1b}[0m");
    }

    #[test]
    fn paint_handles_empty_text() {
        assert_eq!(Style::new(true, false).paint("", Paint::Bold), "\u{1b}[1m\u{1b}[0m");
        assert_eq!(Style::plain().paint("", Paint::Bold), "");
    }

    #[test]
    fn unicode_glyphs_match_the_spec() {
        let style = Style::new(false, false);
        let rendered: Vec<&str> = ALL_GLYPHS.iter().map(|g| style.glyph(*g)).collect();
        assert_eq!(rendered, vec!["★★", "★☆", "☆☆", "··", "▸"]);
    }

    #[test]
    fn ascii_glyphs_match_the_spec() {
        let style = Style::new(false, true);
        let rendered: Vec<&str> = ALL_GLYPHS.iter().map(|g| style.glyph(*g)).collect();
        assert_eq!(rendered, vec!["**", "*.", "..", "--", ">"]);
    }

    #[test]
    fn ascii_glyphs_really_are_ascii() {
        let style = Style::new(false, true);
        for glyph in ALL_GLYPHS {
            assert!(style.glyph(glyph).is_ascii(), "{glyph:?}");
        }
    }

    #[test]
    fn locale_precedence_is_lc_all_then_lc_ctype_then_lang() {
        assert!(locale_is_utf8(Some("en_US.UTF-8"), Some("C"), Some("C")));
        assert!(!locale_is_utf8(Some("C"), Some("en_US.UTF-8"), Some("en_US.UTF-8")));
        assert!(locale_is_utf8(None, Some("de_DE.utf8"), Some("C")));
        assert!(!locale_is_utf8(None, Some("POSIX"), Some("en_US.UTF-8")));
        assert!(locale_is_utf8(None, None, Some("C.UTF-8")));
    }

    #[test]
    fn locale_skips_empty_values() {
        assert!(!locale_is_utf8(Some(""), Some("C"), Some("en_US.UTF-8")));
        assert!(locale_is_utf8(Some(""), Some(""), Some("en_US.UTF-8")));
    }

    #[test]
    fn locale_detection_ignores_letter_case_and_hyphen_style() {
        for value in ["en_US.UTF-8", "en_US.utf-8", "en_US.utf8", "EN_US.UTF8"] {
            assert!(locale_is_utf8(Some(value), None, None), "{value}");
        }
        for value in ["C", "POSIX", "en_US.ISO-8859-1", "ja_JP.eucJP"] {
            assert!(!locale_is_utf8(Some(value), None, None), "{value}");
        }
    }

    #[test]
    fn unset_locale_assumes_utf8() {
        assert!(locale_is_utf8(None, None, None));
        assert!(locale_is_utf8(Some(""), Some(""), Some("")));
    }
}

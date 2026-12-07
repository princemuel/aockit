//! A minimal aligned-text table renderer.
//!
//! The tables in `aoc status`, `stats` and `verify` have no borders: columns
//! are separated by two spaces, numbers are right-aligned and text is
//! left-aligned. [`Table`] does exactly that and nothing more.
//!
//! Column widths are measured in *visible characters*: ANSI colour sequences
//! are skipped, so a cell painted with [`paint`](crate::output::style::Style::paint)
//! lines up with an unpainted one. Width is the `char` count, which is right
//! for the Latin text, digits and the star glyphs `aoc` prints; wide (CJK or
//! emoji) characters are not specially handled.
//!
//! # Examples
//!
//! ```
//! use aoc::output::table::{Align, Table};
//!
//! let mut table =
//!     Table::new(&["Day", "Title", "Tries"]).align(0, Align::Right).align(2, Align::Right);
//! table.push_row(&["1", "Historian Hysteria", "2"]);
//! table.push_row(&["12", "Red-Nosed Reports", "10"]);
//!
//! let expected = [
//!     "Day  Title               Tries",
//!     "  1  Historian Hysteria      2",
//!     " 12  Red-Nosed Reports      10",
//! ];
//! assert_eq!(table.render(), expected.join("\n") + "\n");
//! ```

use core::iter;

/// Horizontal alignment of a column.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    /// Pad on the right (text).
    #[default]
    Left,
    /// Pad on the left (numbers).
    Right,
}

/// The gap between columns.
const GAP: &str = "  ";

/// A table of text cells with optional headers.
#[derive(Clone, Debug, Default)]
pub struct Table {
    /// Header cells; an empty vector means "no header line".
    headers: Vec<String>,
    /// Per-column alignment; missing entries are [`Align::Left`].
    aligns: Vec<Align>,
    /// Body rows.
    rows: Vec<Vec<String>>,
    /// Number of spaces printed before every line.
    indent: usize,
}

impl Table {
    /// Creates a table with the given header cells.
    ///
    /// Pass an empty slice for a table without a header line.
    pub fn new(headers: &[&str]) -> Self {
        Self {
            headers: headers.iter().map(|header| (*header).to_owned()).collect(),
            ..Self::default()
        }
    }

    /// Sets the alignment of column `column` (0-based).
    ///
    /// Columns beyond the current alignment list are created left-aligned.
    #[must_use]
    pub fn align(mut self, column: usize, align: Align) -> Self {
        if self.aligns.len() <= column {
            self.aligns.resize(column + 1, Align::Left);
        }
        self.aligns[column] = align;
        self
    }

    /// Prints `spaces` spaces before every line.
    #[must_use]
    pub const fn indent(mut self, spaces: usize) -> Self {
        self.indent = spaces;
        self
    }

    /// Appends a body row.
    ///
    /// Rows may have different lengths: missing cells render empty, and a
    /// row longer than the header simply widens the table.
    pub fn push_row<S: AsRef<str>>(&mut self, cells: &[S]) {
        self.rows.push(cells.iter().map(|c| c.as_ref().to_string()).collect());
    }

    /// Renders the table. Every line, including the last, ends in `\n`;
    /// trailing spaces are trimmed from each line. An empty table renders
    /// as the empty string.
    pub fn render(&self) -> String {
        let columns =
            self.rows.iter().map(Vec::len).chain(iter::once(self.headers.len())).max().unwrap_or(0);

        let mut widths = vec![0usize; columns];
        for row in iter::once(&self.headers).chain(self.rows.iter()) {
            for (index, cell) in row.iter().enumerate() {
                widths[index] = widths[index].max(visible_width(cell));
            }
        }

        let mut out = String::new();
        if !self.headers.is_empty() {
            self.render_line(&self.headers, &widths, &mut out);
        }
        for row in &self.rows {
            self.render_line(row, &widths, &mut out);
        }
        out
    }

    /// Appends one rendered line for `cells` to `out`.
    fn render_line(&self, cells: &[String], widths: &[usize], out: &mut String) {
        let mut line = " ".repeat(self.indent);
        for (index, width) in widths.iter().enumerate() {
            if index > 0 {
                line.push_str(GAP);
            }
            let cell = cells.get(index).map_or("", String::as_str);
            let padding = width - visible_width(cell);
            match self.aligns.get(index).copied().unwrap_or_default() {
                Align::Left => {
                    line.push_str(cell);
                    line.push_str(&" ".repeat(padding));
                }
                Align::Right => {
                    line.push_str(&" ".repeat(padding));
                    line.push_str(cell);
                }
            }
        }
        out.push_str(line.trim_end());
        out.push('\n');
    }
}

/// The number of visible characters in `text`, skipping ANSI CSI sequences
/// (`ESC [ ... final-byte`).
///
/// # Examples
///
/// ```
/// use aoc::output::table::visible_width;
///
/// assert_eq!(visible_width("hello"), 5);
/// assert_eq!(visible_width("\u{1b}[33m★★\u{1b}[0m"), 2);
/// ```
pub fn visible_width(text: &str) -> usize {
    let mut width = 0;
    let mut chars = text.chars();

    while let Some(c) = chars.next() {
        if c == '\u{1b}' {
            // Skip `[`, parameters and intermediates, up to the final byte.
            if chars.next() == Some('[') {
                for next in chars.by_ref() {
                    if ('\u{40}'..='\u{7e}').contains(&next) {
                        break;
                    }
                }
            }
        } else {
            width += 1;
        }
    }
    width
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::output::style::{Paint, Style};

    #[test]
    fn empty_table_renders_nothing() {
        assert_eq!(Table::new(&[]).render(), "");
        assert_eq!(Table::default().render(), "");
    }

    #[test]
    fn header_only_table_renders_one_line() {
        assert_eq!(Table::new(&["A", "B"]).render(), "A  B\n");
    }

    #[test]
    fn columns_are_separated_by_two_spaces_and_padded_to_the_widest_cell() {
        let mut table = Table::new(&["Lang", "Parts"]);
        table.push_row(&["rust", "19"]);
        table.push_row(&["python", "6"]);
        assert_eq!(table.render(), "Lang    Parts\nrust    19\npython  6\n");
    }

    #[test]
    fn right_alignment_pads_on_the_left() {
        let mut table = Table::new(&["N"]).align(0, Align::Right);
        table.push_row(&["1"]);
        table.push_row(&["100"]);
        assert_eq!(table.render(), "  N\n  1\n100\n");
    }

    #[test]
    fn trailing_whitespace_is_trimmed_from_every_line() {
        let mut table = Table::new(&["A", "B"]);
        table.push_row(&["x", ""]);
        for line in table.render().lines() {
            assert_eq!(line, line.trim_end());
        }
    }

    #[test]
    fn indent_prefixes_every_line() {
        let mut table = Table::new(&["A"]).indent(3);
        table.push_row(&["x"]);
        assert_eq!(table.render(), "   A\n   x\n");
    }

    #[test]
    fn headerless_table_has_no_header_line() {
        let mut table = Table::new(&[]);
        table.push_row(&["a", "b"]);
        assert_eq!(table.render(), "a  b\n");
    }

    #[test]
    fn short_rows_are_padded_and_long_rows_widen_the_table() {
        let mut table = Table::new(&["A"]);
        table.push_row(&["1", "extra"]);
        table.push_row(&["2"]);
        assert_eq!(table.render(), "A\n1  extra\n2\n");
    }

    #[test]
    fn align_on_a_distant_column_defaults_the_gap_to_left() {
        let mut table = Table::new(&["A", "B", "C"]).align(2, Align::Right);
        table.push_row(&["x", "y", "1"]);
        table.push_row(&["x", "y", "100"]);
        assert_eq!(table.render(), "A  B    C\nx  y    1\nx  y  100\n");
    }

    #[test]
    fn visible_width_skips_ansi_sequences() {
        assert_eq!(visible_width(""), 0);
        assert_eq!(visible_width("abc"), 3);
        assert_eq!(visible_width("\u{1b}[1mabc\u{1b}[0m"), 3);
        assert_eq!(visible_width("\u{1b}[38;5;220mx\u{1b}[0m"), 1);
        assert_eq!(visible_width("★★"), 2);
        assert_eq!(visible_width("µs"), 2);
    }

    #[test]
    fn visible_width_tolerates_truncated_escape_sequences() {
        assert_eq!(visible_width("ab\u{1b}"), 2);
        assert_eq!(visible_width("ab\u{1b}[31"), 2);
        assert_eq!(visible_width("\u{1b}x"), 0);
    }

    #[test]
    fn painted_and_plain_cells_align_identically() {
        let plain = Style::plain();
        let colour = Style::new(true, false);
        let build = |style: &Style| {
            let mut table = Table::new(&["Day", "Stars"]);
            table.push_row(&["1", &style.paint("★★", Paint::Gold)]);
            table.push_row(&["2", &style.paint("★☆", Paint::Silver)]);
            table.render()
        };
        let strip = |text: &str| {
            let mut out = String::new();
            let mut chars = text.chars();
            while let Some(c) = chars.next() {
                if c == '\u{1b}' {
                    for n in chars.by_ref() {
                        if n == 'm' {
                            break;
                        }
                    }
                } else {
                    out.push(c);
                }
            }
            out
        };
        assert_eq!(strip(&build(&colour)), build(&plain));
    }

    #[test]
    fn unicode_cells_are_measured_in_characters_not_bytes() {
        let mut table = Table::new(&["S", "N"]);
        table.push_row(&["★★", "1"]);
        table.push_row(&["ab", "2"]);
        assert_eq!(table.render(), "S   N\n★★  1\nab  2\n");
    }

    #[test]
    fn rendering_twice_gives_the_same_text() {
        let mut table = Table::new(&["A"]);
        table.push_row(&["x"]);
        assert_eq!(table.render(), table.render());
    }
}

//! Soft wrap: a line wider than the view is drawn on several rows, broken
//! after a space where it can be, and inside a word only when the word is
//! wider than a row. Rows after a line's first hang under its indent.
//!
//! What a line wraps to is kept, so a frame only reads where its rows
//! start. Breaking a line means reading it through, so only lines that
//! need it are broken again: those an edit touched, and on a narrower or
//! wider view only those too wide for it (a line that fits never wraps).

use std::ops::Range;

use unicode_segmentation::UnicodeSegmentation;

use crate::columns::{advance, byte_at_column_in, column_from};
use crate::document::{Document, TextEdit};

/// Where a row after a line's first starts: the byte in the line, and the
/// column it is at there.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) struct Break {
    pub(crate) byte: usize,
    pub(crate) column: usize,
}

/// One line, wrapped.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Line {
    /// The columns the whole line takes.
    pub(crate) columns: usize,
    /// How far rows after the first are drawn in: the line's indent, unless
    /// that would leave less than half a row.
    pub(crate) hang: usize,
    /// Where each row after the first starts.
    pub(crate) breaks: Box<[Break]>,
}

impl Line {
    /// A line only just edited, not yet broken.
    fn stale() -> Self {
        Self {
            columns: usize::MAX,
            ..Self::default()
        }
    }

    fn is_stale(&self) -> bool {
        self.columns == usize::MAX
    }
}

/// `line` broken into rows of `width` columns. A space may hang past a
/// row's end; what follows it starts the next row. A word wider than a row
/// is broken between two of its characters.
pub(crate) fn wrap_line(line: &str, tab_size: usize, width: usize) -> Line {
    let width = width.max(1);
    let mut breaks = Vec::new();
    let mut column = 0;
    // The line's indent, once its first character that isn't a space is
    // reached, and so how far its later rows hang.
    let mut indented = false;
    let mut hang = 0;
    let mut row = Break::default();
    // The last place the row may be broken: a word's start after a space.
    let mut opening: Option<Break> = None;
    let mut after_space = false;
    for (at, grapheme) in line.grapheme_indices(true) {
        let space = grapheme == " " || grapheme == "\t";
        let next = advance(column, grapheme, tab_size);
        if !space {
            if !indented {
                indented = true;
                hang = if column * 2 <= width { column } else { 0 };
            } else if after_space && at > row.byte {
                opening = Some(Break { byte: at, column });
            }
            let room = |row: &Break| width - if row.byte == 0 { 0 } else { hang };
            if next - row.column > room(&row) && at > row.byte {
                row = opening.take().unwrap_or(Break { byte: at, column });
                breaks.push(row);
                // A word from the opening still too wide for a row of its
                // own is broken here as well.
                if next - row.column > room(&row) && at > row.byte {
                    row = Break { byte: at, column };
                    breaks.push(row);
                }
            }
        }
        after_space = space;
        column = next;
    }
    Line {
        columns: column,
        hang,
        breaks: breaks.into_boxed_slice(),
    }
}

/// One row as it is drawn: its line, which of the line's rows it is, and
/// the bytes of the line it holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub(crate) line: usize,
    /// Which of its line's rows: 0 for the first.
    pub(crate) index: usize,
    /// Where it starts in its line, and the column there.
    pub(crate) start: Break,
    /// Where it ends in its line: where the next row starts, or the line's
    /// end.
    pub(crate) end: usize,
    /// How far in it is drawn, in columns.
    pub(crate) hang: usize,
    /// It is its line's last row.
    pub(crate) last: bool,
}

impl Row {
    /// A line that isn't wrapped, on one row.
    pub(crate) fn whole(line: usize, len: usize) -> Self {
        Self {
            line,
            index: 0,
            start: Break::default(),
            end: len,
            hang: 0,
            last: true,
        }
    }

    /// The bytes of its line it holds.
    pub(crate) fn bytes(&self) -> Range<usize> {
        self.start.byte..self.end
    }

    /// Whether a caret at `byte` of its line is drawn on it: a caret where
    /// a row breaks is at the start of the next.
    pub(crate) fn holds(&self, byte: usize) -> bool {
        byte >= self.start.byte && (byte < self.end || (self.last && byte <= self.end))
    }

    /// Columns to add to a column of its line for where it is drawn.
    pub(crate) fn shift(&self) -> f32 {
        self.hang as f32 - self.start.column as f32
    }
}

/// A document's lines wrapped to a width.
#[derive(Clone, Debug)]
pub(crate) struct Wrapping {
    width: usize,
    tab_size: usize,
    lines: Vec<Line>,
    /// The first row of each line, and after them the number of rows.
    starts: Vec<usize>,
    /// Lines read through to break them, for tests.
    #[cfg(test)]
    pub(crate) scanned: usize,
}

impl Wrapping {
    /// `document`'s lines wrapped to `width` columns.
    pub(crate) fn new(document: &Document, tab_size: usize, width: usize) -> Self {
        let mut wrapping = Self {
            width: width.max(1),
            tab_size,
            lines: vec![Line::stale(); document.line_count()],
            starts: Vec::new(),
            #[cfg(test)]
            scanned: 0,
        };
        wrapping.mend(document);
        wrapping
    }

    /// The columns a row holds.
    #[cfg(test)]
    pub(crate) fn width(&self) -> usize {
        self.width
    }

    /// Wrap to `width` columns instead: only lines too wide for it are
    /// broken again.
    pub(crate) fn rewrap(&mut self, document: &Document, width: usize) {
        let width = width.max(1);
        if width == self.width {
            return;
        }
        self.width = width;
        for (index, line) in self.lines.iter_mut().enumerate() {
            if line.columns <= width {
                if !line.breaks.is_empty() {
                    line.breaks = Box::new([]);
                }
            } else {
                *line = wrap_line(&document.line(index), self.tab_size, width);
                #[cfg(test)]
                {
                    self.scanned += 1;
                }
            }
        }
        self.count();
    }

    /// Follow `edits`, made in this order, to the `document` they made:
    /// the lines they touched are broken again.
    pub(crate) fn follow(&mut self, document: &Document, edits: &[TextEdit]) {
        if edits.is_empty() {
            return;
        }
        for edit in edits {
            let from = edit.start_point.row.min(self.lines.len());
            let to = (edit.old_end_point.row + 1).clamp(from, self.lines.len());
            let made = edit.new_end_point.row + 1 - edit.start_point.row;
            self.lines
                .splice(from..to, std::iter::repeat_n(Line::stale(), made));
        }
        if self.lines.len() != document.line_count() {
            // Line breaks the edits didn't account for (a `\r` and a `\n`
            // put together): start over.
            self.lines = vec![Line::stale(); document.line_count()];
        }
        self.mend(document);
    }

    /// Break the stale lines, and count the rows again.
    fn mend(&mut self, document: &Document) {
        for (index, line) in self.lines.iter_mut().enumerate() {
            if line.is_stale() {
                *line = wrap_line(&document.line(index), self.tab_size, self.width);
                #[cfg(test)]
                {
                    self.scanned += 1;
                }
            }
        }
        self.count();
    }

    fn count(&mut self) {
        self.starts.clear();
        self.starts.reserve(self.lines.len() + 1);
        let mut rows = 0;
        for line in &self.lines {
            self.starts.push(rows);
            rows += line.breaks.len() + 1;
        }
        self.starts.push(rows);
    }

    /// How many rows the document takes.
    pub(crate) fn rows(&self) -> usize {
        *self.starts.last().unwrap_or(&0)
    }

    /// The first row of `line`.
    pub(crate) fn first_row(&self, line: usize) -> usize {
        self.starts[line.min(self.lines.len())]
    }

    /// Row `index` of `line` (its last, past them), which is `len` bytes
    /// long. [`Self::line_of_row`] finds the line of a row of the document.
    pub(crate) fn row(&self, line: usize, index: usize, len: usize) -> Row {
        let wrapped = &self.lines[line];
        let index = index.min(wrapped.breaks.len());
        let last = index == wrapped.breaks.len();
        Row {
            line,
            index,
            start: if index == 0 {
                Break::default()
            } else {
                wrapped.breaks[index - 1]
            },
            end: if last {
                len
            } else {
                wrapped.breaks[index].byte
            },
            hang: if index == 0 { 0 } else { wrapped.hang },
            last,
        }
    }

    /// The line row `row` of the document is in, and which of its rows it
    /// is; the last row for one past the end.
    pub(crate) fn line_of_row(&self, row: usize) -> (usize, usize) {
        let row = row.min(self.rows().saturating_sub(1));
        // The last line starting at or before it.
        let line = self.starts[..self.lines.len()].partition_point(|&start| start <= row) - 1;
        (line, row - self.starts[line])
    }

    /// Which of `line`'s rows a caret at `byte` of it is drawn on.
    pub(crate) fn index_of(&self, line: usize, byte: usize) -> usize {
        self.lines[line]
            .breaks
            .partition_point(|brk| brk.byte <= byte)
    }

    /// The row of the document a caret at `at` in `document` is drawn on,
    /// and the column it is drawn at in that row, its hang included.
    pub(crate) fn place(&self, document: &Document, at: usize) -> (usize, usize) {
        let line = document.line_of(at);
        let start = document.line_start(line);
        let text = document.line(line);
        let byte = (at - start).min(text.len());
        let index = self.index_of(line, byte);
        let row = self.row(line, index, text.len());
        let column = column_from(&text, row.start.byte, row.start.column, byte, self.tab_size);
        (
            self.first_row(line) + index,
            column - row.start.column + row.hang,
        )
    }

    /// The caret position in `document` nearest the drawn `column` of row
    /// `row` of it. Past the end of a row other than its line's last, it is
    /// before the row's last character, so it stays on that row.
    pub(crate) fn byte_at(&self, document: &Document, row: usize, column: f32) -> usize {
        let (line, index) = self.line_of_row(row);
        let text = document.line(line);
        let row = self.row(line, index, text.len());
        let column = row.start.column as f32 + (column - row.hang as f32).max(0.0);
        document.line_start(line)
            + byte_at_column_in(
                &text,
                row.bytes(),
                row.start.column,
                column,
                self.tab_size,
                row.last,
            )
    }
}

#[cfg(test)]
#[path = "wrap_tests.rs"]
mod tests;

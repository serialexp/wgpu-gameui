use super::*;
use crate::columns::column_of;
use crate::document::{Change, EditKind, Selection};

/// The rows `line` wraps to at `width`, as text.
fn rows(line: &str, width: usize) -> Vec<&str> {
    let wrapped = wrap_line(line, 4, width);
    let mut starts: Vec<usize> = vec![0];
    starts.extend(wrapped.breaks.iter().map(|brk| brk.byte));
    starts.push(line.len());
    starts
        .windows(2)
        .map(|pair| &line[pair[0]..pair[1]])
        .collect()
}

#[test]
fn a_line_that_fits_is_one_row() {
    assert_eq!(rows("hello world", 11), ["hello world"]);
    assert_eq!(rows("", 4), [""]);
}

#[test]
fn a_line_breaks_after_a_space() {
    assert_eq!(rows("hello world foo", 11), ["hello world ", "foo"]);
    assert_eq!(
        rows("one two three four", 9),
        ["one two ", "three ", "four"]
    );
}

#[test]
fn spaces_hang_past_the_row_end() {
    // The spaces don't start a row of their own.
    assert_eq!(rows("abc      def", 4), ["abc      ", "def"]);
    assert_eq!(rows("    ", 2), ["    "]);
}

#[test]
fn a_word_wider_than_a_row_is_broken_inside() {
    assert_eq!(rows("abcdefghij", 4), ["abcd", "efgh", "ij"]);
    assert_eq!(rows("ab cdefghij", 4), ["ab ", "cdef", "ghij"]);
}

#[test]
fn later_rows_hang_under_the_indent() {
    let wrapped = wrap_line("    aaaa bbbb cccc", 4, 10);
    assert_eq!(wrapped.hang, 4);
    assert_eq!(
        rows("    aaaa bbbb cccc", 10),
        ["    aaaa ", "bbbb ", "cccc"]
    );
    // An indent of more than half a row isn't kept.
    assert_eq!(wrap_line("      aaaa bbbb", 4, 10).hang, 0);
    // A tab is an indent to its stop.
    assert_eq!(wrap_line("\taaaa bbbb cccc", 4, 10).hang, 4);
}

#[test]
fn no_row_is_wider_than_the_width() {
    let lines = [
        "日本語日本語日本語",
        "the quick brown fox jumps over the lazy dog",
        "\tlet x = some_function_with_a_long_name(argument, another);",
        "a\u{301}b\u{301}c\u{301}d\u{301}e\u{301}f\u{301}",
    ];
    for line in lines {
        for width in 3..20 {
            let wrapped = wrap_line(line, 4, width);
            let mut starts: Vec<Break> = vec![Break::default()];
            starts.extend(wrapped.breaks.iter().copied());
            for (index, pair) in starts.windows(2).enumerate() {
                let hang = if index == 0 { 0 } else { wrapped.hang };
                // Up to where the next row starts, less any hanging spaces.
                let text = line[pair[0].byte..pair[1].byte].trim_end();
                let end = column_of(line, pair[0].byte + text.len(), 4);
                let used = end - pair[0].column + hang;
                assert!(used <= width.max(2), "{line:?} at {width}: {used}");
            }
            assert_eq!(wrapped.columns, column_of(line, line.len(), 4));
        }
    }
}

#[test]
fn rows_are_found_from_lines_and_lines_from_rows() {
    let document = Document::new("short\nabcdefghij\nend");
    let wrapping = Wrapping::new(&document, 4, 4);
    // short: 2 rows ("shor", "t"), abcdefghij: 3, end: 1.
    assert_eq!(wrapping.rows(), 6);
    assert_eq!(wrapping.first_row(1), 2);
    assert_eq!(wrapping.first_row(2), 5);
    assert_eq!(wrapping.line_of_row(0), (0, 0));
    assert_eq!(wrapping.line_of_row(3), (1, 1));
    assert_eq!(wrapping.line_of_row(5), (2, 0));
    assert_eq!(wrapping.line_of_row(99), (2, 0), "past the end: the last");
    let row = wrapping.row(1, 1, 10);
    assert_eq!(row.bytes(), 4..8);
    assert_eq!(row.start.column, 4);
    assert!(!row.last);
    assert!(wrapping.row(1, 2, 10).last);
    // A caret where a row breaks is on the next.
    assert_eq!(wrapping.index_of(1, 3), 0);
    assert_eq!(wrapping.index_of(1, 4), 1);
    assert_eq!(wrapping.index_of(1, 10), 2);
    assert!(wrapping.row(1, 1, 10).holds(4));
    assert!(!wrapping.row(1, 0, 10).holds(4));
    assert!(
        wrapping.row(1, 2, 10).holds(10),
        "the line's end, on its last row"
    );
}

fn edit(document: &mut Document, range: Range<usize>, text: &str) -> Vec<TextEdit> {
    document.edit(
        vec![Change {
            range,
            text: text.to_owned(),
        }],
        Selection::caret(0),
        EditKind::Other,
    );
    document.take_edits()
}

fn assert_same(wrapping: &Wrapping, document: &Document) {
    let fresh = Wrapping::new(document, wrapping.tab_size, wrapping.width);
    assert_eq!(wrapping.lines, fresh.lines);
    assert_eq!(wrapping.starts, fresh.starts);
}

#[test]
fn an_edit_wraps_again_only_the_lines_it_touched() {
    let mut document = Document::new("aaaa bbbb\ncccc dddd\neeee ffff\ngggg");
    let mut wrapping = Wrapping::new(&document, 4, 6);
    wrapping.scanned = 0;
    // Typing in a line.
    let edits = edit(&mut document, 12..12, "xx yy zz ");
    wrapping.follow(&document, &edits);
    assert_eq!(wrapping.scanned, 1);
    assert_same(&wrapping, &document);
    // A line break typed, and lines joined.
    let edits = edit(&mut document, 3..3, "\n");
    wrapping.follow(&document, &edits);
    assert_same(&wrapping, &document);
    let edits = edit(&mut document, 5..25, "");
    wrapping.follow(&document, &edits);
    assert_same(&wrapping, &document);
    // Several edits before it hears of them.
    let mut edits = edit(&mut document, 0..0, "one\ntwo three four\n");
    edits.extend(edit(&mut document, 4..7, "2"));
    wrapping.follow(&document, &edits);
    assert_same(&wrapping, &document);
}

#[test]
fn a_new_width_breaks_again_only_the_lines_too_wide_for_it() {
    let mut text = String::new();
    // A file of 30 000 short lines, and every thousandth a long one.
    for index in 0..30_000 {
        if index % 1_000 == 0 {
            text.push_str(&"word ".repeat(100));
        } else {
            text.push_str("let x = 1;");
        }
        text.push('\n');
    }
    let mut document = Document::new(&text);
    let mut wrapping = Wrapping::new(&document, 4, 80);
    assert_eq!(wrapping.scanned, document.line_count());
    wrapping.scanned = 0;
    wrapping.rewrap(&document, 60);
    assert_eq!(wrapping.scanned, 30, "only the long lines");
    assert_same(&wrapping, &document);
    wrapping.scanned = 0;
    wrapping.rewrap(&document, 600);
    assert_eq!(wrapping.scanned, 0, "they all fit now");
    assert_same(&wrapping, &document);
    // An edit reads only its own line, however long the file.
    wrapping.scanned = 0;
    let edits = edit(&mut document, 0..0, "x");
    wrapping.follow(&document, &edits);
    assert_eq!(wrapping.scanned, 1);
}

#[test]
fn a_caret_is_placed_on_its_row_and_found_from_it() {
    // "    aaaa bbbb cccc" at 10: "    aaaa ", "bbbb ", "cccc", the later
    // rows hanging 4 in.
    let document = Document::new("x\n    aaaa bbbb cccc\ny");
    let wrapping = Wrapping::new(&document, 4, 10);
    let line = document.line_start(1);
    assert_eq!(wrapping.place(&document, line + 4), (1, 4));
    // The start of "bbbb": its row's first column, after the hang.
    assert_eq!(wrapping.place(&document, line + 9), (2, 4));
    assert_eq!(wrapping.place(&document, line + 11), (2, 6));
    assert_eq!(
        wrapping.place(&document, line + 18),
        (3, 8),
        "the line's end"
    );
    assert_eq!(wrapping.byte_at(&document, 2, 6.0), line + 11);
    // In the hang: the row's start.
    assert_eq!(wrapping.byte_at(&document, 2, 0.0), line + 9);
    // Past a row's end: before its last character (the space), not on to
    // the next row.
    assert_eq!(wrapping.byte_at(&document, 2, 40.0), line + 13);
    // Past the line's last row: its end.
    assert_eq!(wrapping.byte_at(&document, 3, 40.0), line + 18);
}

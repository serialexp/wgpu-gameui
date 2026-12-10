use super::super::*;
use crate::text::{shaping_passes, shared_font_system};

const LONG: &str = "a label far too long for the hundred and twenty pixels it gets";

fn ellipsized(max_width: f32) -> LayoutSpec<'static> {
    LayoutSpec {
        ellipsize: true,
        single_line: true,
        ..LayoutSpec::plain(14.0, Some(max_width))
    }
}

/// A hard line break in an ellipsized label is shown as a space: the label is
/// drawn, measured and cut as one line, with every glyph still at its own
/// byte of the content.
#[test]
fn a_line_break_in_an_ellipsized_label_is_a_space() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let broken = "first line\nsecond\r\nthird";
    let spaced = "first line second  third";
    for width in [1000.0, 80.0] {
        let spec = ellipsized(width);
        for spec in [spec, spec.natural()] {
            let got = shared.layout(&spec, broken);
            let got = (
                got.lines.len(),
                got.size,
                got.shown,
                got.glyphs.iter().map(|g| g.byte_start).collect::<Vec<_>>(),
            );
            let want = shared.layout(&spec, spaced);
            let want = (
                want.lines.len(),
                want.size,
                want.shown,
                want.glyphs.iter().map(|g| g.byte_start).collect::<Vec<_>>(),
            );
            assert_eq!(got.0, 1, "{width}: one line");
            assert_eq!(got, want, "{width}");
        }
    }
}

#[test]
fn a_cut_label_is_shaped_unwrapped_once_then_cut() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    // The ellipsis is laid out once for the spec, with the first label cut.
    shared.layout(
        &ellipsized(120.0),
        "another label far too long for its width",
    );
    let before = shaping_passes();
    let shown = shared.layout(&ellipsized(120.0), LONG).shown as usize;
    assert!(shown < LONG.len(), "cut at {shown}");
    assert_eq!(
        shaping_passes() - before,
        2,
        "the text unwrapped, then its cut line"
    );
    // Measuring the block reads the unwrapped layout the cut was read from.
    let before = shaping_passes();
    shared.layout(&ellipsized(120.0).natural(), LONG);
    assert_eq!(shaping_passes() - before, 0, "measuring the label");
}

#[test]
fn a_label_that_fits_and_is_only_drawn_is_shaped_once() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let spec = ellipsized(1000.0);
    let before = (shaping_passes(), shared.layout_stats());
    let shown = shared.layout(&spec, LONG).shown as usize;
    assert_eq!(shown, LONG.len(), "it fits");
    let stats = shared.layout_stats();
    assert_eq!(
        shaping_passes() - before.0,
        1,
        "unwrapped, then laid out again"
    );
    assert_eq!(stats.shaped - before.1.shaped, 1);
    assert_eq!(stats.laid_out - before.1.laid_out, 1);
    // Measuring it afterwards finds the unwrapped layout kept.
    let before = shaping_passes();
    shared.layout(&spec.natural(), LONG);
    assert_eq!(shaping_passes(), before, "measuring the label");
}

#[test]
fn a_label_measured_then_drawn_is_shaped_twice_as_before() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let spec = ellipsized(1000.0);
    shared.layout(&spec.natural(), LONG);
    let before = shaping_passes();
    shared.layout(&spec, LONG);
    assert_eq!(shaping_passes() - before, 1, "the cut layout's own shape");
}

/// Laid out again from the unwrapped shaping, a fitting label is what
/// shaping it within its width gives, whatever its alignment, direction or
/// lines.
#[test]
fn a_fitting_label_laid_out_again_is_the_one_shaped_within_its_width() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let texts = ["short", "שלום עולם", "two\nlines", "mixed אב text"];
    let aligns = [
        crate::text::TextAlign::Start,
        crate::text::TextAlign::Center,
        crate::text::TextAlign::End,
        crate::text::TextAlign::Right,
    ];
    for text in texts {
        for align in aligns {
            let spec = LayoutSpec {
                align,
                ..ellipsized(300.5)
            };
            let got = shared.layout(&spec, text);
            let got = (got.glyphs.clone(), got.lines.clone(), got.shown, got.size);
            let want = shape_layout(shared.font_system(), &spec, text);
            let what = format!("{text:?} {align:?}");
            assert_eq!(got.0.len(), want.glyphs.len(), "{what}");
            let key = |g: &ShapedGlyph| {
                (
                    g.glyph_id,
                    g.rel_x.to_bits(),
                    g.rel_y.to_bits(),
                    g.byte_start,
                )
            };
            for (g, w) in got.0.iter().zip(&want.glyphs) {
                assert_eq!(key(g), key(w), "{what}");
            }
            for (l, w) in got.1.iter().zip(&want.lines) {
                assert_eq!(
                    (l.left.to_bits(), l.right.to_bits(), l.top.to_bits()),
                    (w.left.to_bits(), w.right.to_bits(), w.top.to_bits()),
                    "{what}"
                );
            }
            assert_eq!((got.2, got.3), (want.shown, want.size), "{what}");
        }
    }
}

#[test]
fn a_label_that_fits_is_not_cut() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    assert_eq!(shared.layout(&ellipsized(1000.0), "short").shown, 5);
}

/// Room worked out by layout arithmetic (a key's width less its padding)
/// can land a rounding error under the label's own width. The label still
/// fits: a cut there would end a label that has room in a '…'.
#[test]
fn a_label_a_rounding_error_too_wide_is_not_cut() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let width = shared
        .layout(&ellipsized(1000.0).natural(), "Add Server")
        .size
        .0;
    let shy = width - width * f32::EPSILON * 4.0;
    assert!(shy < width, "the room is short of the label");
    assert_eq!(shared.layout(&ellipsized(shy), "Add Server").shown, 10);
    let short = shared.layout(&ellipsized(width - 0.5), "Add Server").shown;
    assert!(short < 10, "half a pixel short is cut: {short}");
}

#[test]
fn a_cut_label_ends_in_an_ellipsis_and_fits() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let layout = shared.layout(&ellipsized(80.0), LONG);
    let shown = layout.shown as usize;
    assert!(0 < shown && shown < LONG.len(), "cut at {shown}");
    assert!(layout.size.0 <= 80.0, "{} wide", layout.size.0);
    let last = layout.glyphs.last().expect("glyphs");
    assert!(last.byte_start as usize >= shown, "the ellipsis is last");
}

#[test]
fn with_no_room_for_a_letter_a_label_is_just_the_ellipsis() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let layout = shared.layout(&ellipsized(2.0), "anything");
    assert_eq!(layout.shown, 0);
    assert_eq!(layout.glyphs.len(), 1, "the ellipsis alone");
}

#[test]
fn a_right_to_left_label_keeps_the_start_of_its_text() {
    let text = "שלום עולם, זהו משפט ארוך מאוד שלא נכנס ברוחב";
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    for direction in [TextDirection::Auto, TextDirection::Rtl] {
        let spec = LayoutSpec {
            direction,
            ..ellipsized(90.0)
        };
        let layout = shared.layout(&spec, text);
        let shown = layout.shown as usize;
        assert!(
            0 < shown && shown < text.len(),
            "{direction:?}: cut at {shown}"
        );
        assert!(
            layout.size.0 <= 90.0,
            "{direction:?}: {} wide",
            layout.size.0
        );
        assert!(
            layout.glyphs.iter().any(|g| g.byte_start == 0),
            "{direction:?}: the first letter is kept"
        );
    }
}

// Wrapped text clamped to a number of lines.

const PARAGRAPH: &str = "a message long enough to wrap onto many lines at the width it is \
     given here, so a clamp to two of them has to cut it and end it in an ellipsis";

fn clamped(max_width: f32, lines: u32) -> LayoutSpec<'static> {
    LayoutSpec {
        max_lines: Some(lines),
        ..LayoutSpec::plain(14.0, Some(max_width))
    }
}

/// The glyphs a layout shows of the content, in order, as text.
fn shown_text(layout: &ShapedLayout, content: &str) -> String {
    content[..layout.shown as usize].to_owned()
}

#[test]
fn a_clamped_text_that_fits_is_laid_out_as_it_is() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let text = "short";
    let want = {
        let l = shared.layout(&LayoutSpec::plain(14.0, Some(200.0)), text);
        (l.glyphs.len(), l.lines.len(), l.shown, l.size)
    };
    let got = shared.layout(&clamped(200.0, 2), text);
    assert_eq!(
        (got.glyphs.len(), got.lines.len(), got.shown, got.size),
        want
    );
}

#[test]
fn a_text_of_exactly_its_lines_is_not_cut() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let text = "first line\nsecond line";
    let got = shared.layout(&clamped(400.0, 2), text);
    assert_eq!(got.lines.len(), 2);
    assert_eq!(got.shown as usize, text.len());
}

#[test]
fn a_clamped_text_is_cut_to_its_lines_and_ends_in_an_ellipsis() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let whole = shared.layout(&LayoutSpec::plain(14.0, Some(160.0)), PARAGRAPH);
    let (whole_lines, line_height) = (whole.lines.len(), whole.lines[0].height);
    assert!(whole_lines > 2, "the text wraps to {whole_lines} lines");
    for lines in [1, 2, 3] {
        let layout = shared.layout(&clamped(160.0, lines), PARAGRAPH);
        let shown = layout.shown as usize;
        assert_eq!(layout.lines.len(), lines as usize, "{lines}: line count");
        assert!(
            0 < shown && shown < PARAGRAPH.len(),
            "{lines}: cut at {shown}"
        );
        assert!(layout.size.0 <= 160.0, "{lines}: {} wide", layout.size.0);
        assert!(
            (layout.size.1 - line_height * lines as f32).abs() < 0.01,
            "{lines}: {} tall",
            layout.size.1
        );
        let last = layout.glyphs.last().expect("glyphs");
        assert!(
            last.byte_start as usize >= shown,
            "{lines}: the ellipsis is last"
        );
        assert!(
            !shown_text(layout, PARAGRAPH).ends_with(' '),
            "{lines}: no space before the ellipsis"
        );
    }
}

#[test]
fn a_clamp_keeps_more_of_the_text_the_more_lines_it_allows() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let one = shared.layout(&clamped(160.0, 1), PARAGRAPH).shown;
    let two = shared.layout(&clamped(160.0, 2), PARAGRAPH).shown;
    let three = shared.layout(&clamped(160.0, 3), PARAGRAPH).shown;
    assert!(one < two && two < three, "{one} {two} {three}");
}

/// A last line that ends at a hard break, with more text after it, keeps
/// the whole line and puts the ellipsis after it.
#[test]
fn a_last_line_ending_at_a_line_break_is_kept_whole_before_the_ellipsis() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let text = "first\nsecond  \nthird\nfourth";
    let layout = shared.layout(&clamped(400.0, 2), text);
    assert_eq!(layout.lines.len(), 2);
    assert_eq!(shown_text(layout, text), "first\nsecond");
}

#[test]
fn a_word_wider_than_the_width_is_cut_within_its_line() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let text = "Averyveryverylongwordwiderthananywidthwhatsoeverandthensome more";
    let layout = shared.layout(&clamped(60.0, 2), text);
    let shown = layout.shown as usize;
    assert!(layout.lines.len() <= 2, "{} lines", layout.lines.len());
    assert!(0 < shown && shown < text.len(), "cut at {shown}");
    assert!(layout.size.0 <= 60.0, "{} wide", layout.size.0);
}

#[test]
fn a_clamp_under_an_ellipsis_changes_nothing_and_without_a_width_counts_paragraphs() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    // An ellipsized label is one line already.
    let label = LayoutSpec {
        max_lines: Some(2),
        ..ellipsized(80.0)
    };
    let want = shared.layout(&ellipsized(80.0), PARAGRAPH).shown;
    assert_eq!(shared.layout(&label, PARAGRAPH).shown, want);
    // Without a width the text has only its own lines, and those are cut.
    let unwrapped = LayoutSpec {
        max_lines: Some(1),
        ..LayoutSpec::plain(14.0, None)
    };
    let layout = shared.layout(&unwrapped, "one\ntwo");
    assert_eq!(layout.lines.len(), 1);
    assert_eq!(shown_text(layout, "one\ntwo"), "one");
}

#[test]
fn clamped_and_unclamped_layouts_are_kept_apart() {
    let handle = shared_font_system();
    let mut shared = handle.lock().unwrap();
    let whole = shared
        .layout(&LayoutSpec::plain(14.0, Some(160.0)), PARAGRAPH)
        .lines
        .len();
    let cut = shared.layout(&clamped(160.0, 2), PARAGRAPH).lines.len();
    let again = shared
        .layout(&LayoutSpec::plain(14.0, Some(160.0)), PARAGRAPH)
        .lines
        .len();
    assert_eq!((cut, again), (2, whole));
}

use super::{
    CaretPos, FontHandle, FontVMetrics, GlyphSnap, LINE_HEIGHT_RATIO, PixelGrid, SelRect,
    TextAlign, TextBlock, TextDirection, TextMeasurer, TextSpan, Underline, VisualGlyph, WrapMode,
    byte_at_point, byte_on_adjacent_line, caret_for_byte, color_to_rgba, cosmic_align,
    direction_prefix, field_reach, has_cjk, has_lowercase, line_starts, load_font_bytes,
    resolve_range_color, resolve_span_color, selection_rects, shared_font_system, vcentered_line_y,
    vertical_stack_string, visual_caret_neighbor,
};
#[cfg(feature = "bundled-font")]
use super::{MsdfInstance, TextStyleRange, srgb8};
use crate::render::{GlyphSizing, MAX_HINTED_PX};
use crate::shaping::{LayoutSpec, LayoutStats, shape_layout};
use cosmic_text::{Attrs, Buffer, Color, Family, Metrics, Shaping, Style, Weight};

#[test]
fn a_shared_label_is_handed_to_blocks_without_copying_and_reads_like_a_str() {
    let label: super::TextContent = "42".into();
    let (a, b) = (
        TextBlock::new(label.clone(), 0.0, 0.0),
        TextBlock::new(&label, 0.0, 0.0),
    );
    assert!(std::ptr::eq(a.content.as_ptr(), label.as_ptr()));
    assert!(std::ptr::eq(b.content.as_ptr(), label.as_ptr()));

    let owned = String::from("42");
    assert_eq!(a.content, "42");
    assert_eq!(a.content, owned);
    assert_eq!("42", a.content);
    assert_eq!(a.content.len(), 2);
    assert_eq!(a.content.to_string(), "42");
    assert_eq!(format!("{:?}", a.content), "\"42\"");
    // Text given by value or by reference is copied once.
    let copied = TextBlock::new(&owned, 0.0, 0.0);
    assert!(!std::ptr::eq(copied.content.as_ptr(), owned.as_ptr()));
    assert_eq!(copied.content, owned);
}

#[test]
fn plain_blocks_share_their_empty_range_lists_and_styled_ones_do_not() {
    let (a, b) = (TextBlock::new("a", 0.0, 0.0), TextBlock::new("b", 0.0, 0.0));
    assert!(std::sync::Arc::ptr_eq(&a.style_ranges, &b.style_ranges));
    assert!(std::sync::Arc::ptr_eq(&a.face_ranges, &b.face_ranges));
    assert!(a.style_ranges.is_empty() && a.face_ranges.is_empty());

    let styled = TextBlock::new("c", 0.0, 0.0).with_face_ranges(vec![super::FaceRange {
        range: 0..1,
        font: None,
        weight: Weight::BOLD,
        style: Style::Normal,
    }]);
    assert_eq!(styled.face_ranges.len(), 1);
    assert!(a.face_ranges.is_empty(), "the shared list is untouched");
}

#[test]
fn a_block_in_a_font_is_built_from_shared_text_without_allocating() {
    use crate::counting_alloc::count_allocations;
    let theme_font = Some(FontHandle("IBM Plex Sans".into()));
    let content = TextBlock::new("Label", 0.0, 0.0).content;
    // The empty range lists are made at the first block.
    let (block, allocations) = count_allocations(|| {
        TextBlock::new(&content, 4.0, 8.0)
            .with_size(13.0)
            .with_font_opt(theme_font.clone())
    });
    assert_eq!(allocations, 0);
    assert_eq!(block.font, theme_font);
}

/// A grid at `scale` device pixels per logical pixel, viewing the canvas
/// from `origin`.
fn grid(snap: GlyphSnap, scale: f32, origin: f32) -> PixelGrid {
    PixelGrid {
        snap,
        scale,
        view_origin: [origin, origin],
        hint: true,
        target: None,
    }
}

#[test]
fn rounding_without_the_library_call_matches_round_bit_for_bit() {
    let mut values = vec![
        f32::NAN,
        f32::INFINITY,
        f32::NEG_INFINITY,
        0.0,
        -0.0,
        0.5,
        -0.5,
        0.49999997,
        -0.49999997,
        1.5,
        -1.5,
        2.5,
        -2.5,
        8_388_607.5,
        -8_388_607.5,
        8_388_608.0,
        16_777_216.0,
        1e30,
        -1e30,
        f32::MAX,
        f32::MIN,
        f32::MIN_POSITIVE,
    ];
    let mut v = -40.0f32;
    while v < 40.0 {
        values.push(v);
        v += 0.03125;
    }
    for v in values {
        let (a, b) = (super::round_half_away(v), v.round());
        assert!(
            a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
            "{v}: {a} vs {b}"
        );
    }
}

#[test]
fn snapping_off_places_glyphs_exactly_where_layout_put_them() {
    let g = grid(GlyphSnap::Off, 1.0, 0.0);
    assert_eq!(g.pen_x(10.4, 0.7), 10.4);
    assert_eq!(g.baseline_y(33.62), 33.62);
}

#[test]
fn baseline_snapping_rounds_the_baseline_and_leaves_x_alone() {
    let g = grid(GlyphSnap::Baseline, 1.0, 0.0);
    assert_eq!(g.baseline_y(33.62), 34.0);
    assert_eq!(g.baseline_y(33.2), 33.0);
    // Horizontal position is deliberately untouched — this mirrors
    // FreeType's `hintslight`, which grid-fits vertically only.
    assert_eq!(g.pen_x(10.4, 0.7), 10.4);
}

#[test]
fn stem_snapping_lands_the_glyphs_ink_on_a_whole_pixel() {
    let g = grid(GlyphSnap::BaselineAndStem, 1.0, 0.0);
    // Pen at 10.4 with the outline starting 0.7px further right puts the
    // ink at 11.1; it should be pulled back to 11.0, so the pen moves to
    // 10.3 — the offset between pen and ink is preserved exactly.
    let pen = g.pen_x(10.4, 0.7);
    assert!((pen + 0.7 - 11.0).abs() < 1e-5, "ink edge at {}", pen + 0.7);
    assert!((pen - 10.3).abs() < 1e-5, "pen at {pen}");
}

#[test]
fn a_glyph_never_moves_more_than_half_a_device_pixel() {
    // The whole trade-off — sharper stems for quantised advances — rests on
    // the shift being bounded by half a pixel, so spacing error stays sub-pixel.
    let g = grid(GlyphSnap::BaselineAndStem, 1.0, 0.0);
    for i in 0..100 {
        let x = i as f32 * 0.137;
        let ink = 0.31;
        assert!(
            (g.pen_x(x, ink) - x).abs() <= 0.5 + 1e-5,
            "pen moved {} at x={x}",
            g.pen_x(x, ink) - x
        );
        assert!((g.baseline_y(x) - x).abs() <= 0.5 + 1e-5);
    }
}

#[test]
fn snapping_targets_device_pixels_not_logical_ones() {
    // At 2x DPI a logical half-pixel *is* a whole device pixel, so it is
    // already on the grid and must not be rounded away — snapping in logical
    // space would blur every glyph on a HiDPI display.
    let g = grid(GlyphSnap::BaselineAndStem, 2.0, 0.0);
    assert_eq!(g.baseline_y(33.5), 33.5);
    assert_eq!(g.baseline_y(33.6), 33.5);
    assert_eq!(g.baseline_y(33.8), 34.0);
}

#[test]
fn snapping_is_measured_from_the_view_origin() {
    // A scrolled view puts canvas point `origin` on the target's top-left
    // corner. The grid that matters is the target's, so a fractional origin
    // shifts where the whole-pixel positions fall.
    let g = grid(GlyphSnap::BaselineAndStem, 1.0, 0.25);
    assert_eq!(g.baseline_y(33.25), 33.25);
    assert_eq!(g.baseline_y(33.3), 33.25);
    assert_eq!(g.baseline_y(33.8), 34.25);
}

#[test]
fn ui_sizes_are_hinted_and_large_text_is_not() {
    let g = grid(GlyphSnap::Baseline, 1.0, 0.0);
    assert_eq!(g.sizing(11.0), GlyphSizing::Hinted(11));
    assert_eq!(
        g.sizing(MAX_HINTED_PX as f32),
        GlyphSizing::Hinted(MAX_HINTED_PX)
    );
    // Past the cap a stem is several pixels wide, so a half-pixel of
    // misalignment no longer shows and the per-size tiles stop paying off.
    assert_eq!(g.sizing(MAX_HINTED_PX as f32 + 1.0), GlyphSizing::Scalable);
    assert_eq!(g.sizing(64.0), GlyphSizing::Scalable);
}

#[test]
fn hinting_targets_device_pixels_so_dpi_picks_a_different_field() {
    // 11 logical px on a 2x display is a 22px glyph, which is past the cap —
    // and if it weren't, it would still need the 22px fit, not the 11px one.
    let one_x = grid(GlyphSnap::Baseline, 1.0, 0.0);
    let two_x = grid(GlyphSnap::Baseline, 2.0, 0.0);
    assert_eq!(one_x.sizing(9.0), GlyphSizing::Hinted(9));
    assert_eq!(two_x.sizing(9.0), GlyphSizing::Hinted(18));
}

#[test]
fn snapping_off_also_turns_hinting_off() {
    // A hinted outline is fitted to a pixel grid; with the baseline left
    // wherever layout put it the glyph misses that grid, so the entry would
    // cost atlas space and generation time to buy nothing.
    let g = grid(GlyphSnap::Off, 1.0, 0.0);
    assert_eq!(g.sizing(11.0), GlyphSizing::Scalable);
}

#[test]
fn hinting_can_be_turned_off_on_its_own() {
    let mut g = grid(GlyphSnap::Baseline, 1.0, 0.0);
    g.hint = false;
    assert_eq!(g.sizing(11.0), GlyphSizing::Scalable);
    // Snapping still applies — the two are independent.
    assert_eq!(g.baseline_y(33.62), 34.0);
}

#[test]
fn degenerate_font_sizes_never_ask_for_a_hinted_field() {
    let g = grid(GlyphSnap::Baseline, 1.0, 0.0);
    for size in [0.0, -3.0, f32::NAN, f32::INFINITY, 0.4] {
        assert_eq!(
            g.sizing(size),
            GlyphSizing::Scalable,
            "size {size} must not reach the hinter"
        );
    }
}

#[test]
fn snapping_defaults_to_baseline_only() {
    // The conservative default: it sharpens horizontal strokes and cannot
    // disturb letter spacing. `BaselineAndStem` sharpens vertical stems too
    // but quantises advances, which is a look worth opting into rather than
    // getting by surprise.
    assert_eq!(GlyphSnap::default(), GlyphSnap::Baseline);
}

/// The shared layout cache behind a measurer.
fn layout_stats(measurer: &TextMeasurer) -> LayoutStats {
    measurer.font_system_handle().lock().unwrap().layout_stats()
}

// ---- TextSpan / resolve_span_color ----

fn red() -> [f32; 4] {
    [1.0, 0.0, 0.0, 1.0]
}
fn green() -> [f32; 4] {
    [0.0, 1.0, 0.0, 1.0]
}
fn blue() -> [f32; 4] {
    [0.0, 0.0, 1.0, 1.0]
}

#[test]
fn resolve_span_color_picks_correct_span_for_each_byte() {
    // Spans: "Hello" (red) | " " (no color) | "World" (blue)
    // Bytes: 0..5            5..6              6..11
    let spans = vec![
        TextSpan {
            text: "Hello".into(),
            color: Some(red()),
            underline: Underline::None,
        },
        TextSpan {
            text: " ".into(),
            color: None,
            underline: Underline::None,
        },
        TextSpan {
            text: "World".into(),
            color: Some(blue()),
            underline: Underline::None,
        },
    ];
    // First span: bytes 0–4
    assert_eq!(resolve_span_color(0, &spans), Some(red()));
    assert_eq!(resolve_span_color(4, &spans), Some(red()));
    // Second span: byte 5, color None
    assert_eq!(resolve_span_color(5, &spans), None);
    // Third span: bytes 6–10
    assert_eq!(resolve_span_color(6, &spans), Some(blue()));
    assert_eq!(resolve_span_color(10, &spans), Some(blue()));
}

#[test]
fn resolve_span_color_empty_spans_returns_none() {
    assert_eq!(resolve_span_color(0, &[]), None);
}

#[test]
fn resolve_range_color_binary_searches_sorted_ranges() {
    let ranges = vec![
        super::TextStyleRange {
            range: 0..5,
            color: Some(red()),
            underline: Underline::None,
        },
        super::TextStyleRange {
            range: 8..12,
            color: Some(blue()),
            underline: Underline::None,
        },
    ];
    assert_eq!(resolve_range_color(4, &ranges), Some(red()));
    assert_eq!(resolve_range_color(5, &ranges), None);
    assert_eq!(resolve_range_color(9, &ranges), Some(blue()));
    assert_eq!(resolve_range_color(12, &ranges), None);
}

#[test]
fn resolve_span_color_all_no_color_returns_none() {
    let spans = vec![
        TextSpan {
            text: "abc".into(),
            color: None,
            underline: Underline::None,
        },
        TextSpan {
            text: "def".into(),
            color: None,
            underline: Underline::None,
        },
    ];
    assert_eq!(resolve_span_color(0, &spans), None);
    assert_eq!(resolve_span_color(3, &spans), None);
}

#[test]
fn resolve_span_color_multibyte_utf8_boundary() {
    // "café" is 5 bytes (c-a-f-é where é = 2 bytes)
    let spans = vec![
        TextSpan {
            text: "café".into(),
            color: Some(red()),
            underline: Underline::None,
        },
        TextSpan {
            text: "!".into(),
            color: Some(green()),
            underline: Underline::None,
        },
    ];
    // 'é' is at byte offset 3 (0xc3 0xa9), so byte 3 and 4 are in first span
    assert_eq!(resolve_span_color(3, &spans), Some(red()));
    assert_eq!(resolve_span_color(4, &spans), Some(red()));
    // '!' is at byte offset 5
    assert_eq!(resolve_span_color(5, &spans), Some(green()));
}

// ---- TextBlock::with_spans ----

#[test]
fn with_spans_derives_content_from_span_texts() {
    let block = TextBlock::new("", 0.0, 0.0).with_spans(vec![
        TextSpan {
            text: "Hello".into(),
            color: None,
            underline: Underline::None,
        },
        TextSpan {
            text: " ".into(),
            color: None,
            underline: Underline::None,
        },
        TextSpan {
            text: "World".into(),
            color: None,
            underline: Underline::None,
        },
    ]);
    // Content is derived by DrawList::text at draw time, not in the builder.
    // The builder just stores the spans; the content field is the caller's
    // responsibility or derived from spans at draw time.
    assert_eq!(block.spans.len(), 3);
    assert_eq!(block.spans[0].text, "Hello");
    assert_eq!(block.spans[2].text, "World");
}

#[test]
fn with_spans_empty_vec_is_plain_mode() {
    let block = TextBlock::new("Hello", 0.0, 0.0).with_spans(vec![]);
    assert!(block.spans.is_empty());
    assert_eq!(block.content, "Hello");
}

#[test]
fn color_to_rgba_normalizes_channels() {
    let c = Color::rgba(255, 128, 0, 64);
    let v = color_to_rgba(c);
    assert!((v[0] - 1.0).abs() < 1e-6);
    assert!((v[1] - 128.0 / 255.0).abs() < 1e-6);
    assert!((v[2] - 0.0).abs() < 1e-6);
    assert!((v[3] - 64.0 / 255.0).abs() < 1e-6);
}

#[test]
fn with_color_f32_round_trips_hex_and_keeps_alpha() {
    // A hex colour survives the f32 round-trip exactly (rounding, not the
    // truncation `as u8` would do: 0xbf/255*255 can land just below 191).
    let block =
        TextBlock::new("x", 0.0, 0.0).with_color_f32(crate::color::rgba8([0x3e, 0xbf, 0xc6], 0.5));
    assert_eq!(block.color, Color::rgba(0x3e, 0xbf, 0xc6, 128));
    // Out-of-range channels clamp instead of wrapping.
    let block = TextBlock::new("x", 0.0, 0.0).with_color_f32([1.5, -0.2, 0.5, 1.0]);
    assert_eq!(block.color, Color::rgba(255, 0, 128, 255));
}

#[test]
fn field_reach_scales_with_font_size() {
    // Reach grows linearly with font size and is zero (clamped) for tiny fonts.
    let small = field_reach(8.0, 12.0, 40.0);
    let large = field_reach(40.0, 12.0, 40.0);
    assert!(large > small);
    // At 40px with px_range 12 / ref 40: 0.5*12*40/40 - 0.5 = 5.5 px.
    assert!((large - 5.5).abs() < 1e-4);
    // Never negative.
    assert_eq!(
        field_reach(0.5, 12.0, 40.0).max(0.0),
        field_reach(0.5, 12.0, 40.0)
    );
    assert!(field_reach(0.1, 12.0, 40.0) >= 0.0);
}

#[test]
fn effect_builders_are_opt_in_and_set_fields() {
    let plain = TextBlock::new("x", 0.0, 0.0);
    assert!(plain.outline.is_none() && plain.shadow.is_none() && plain.glow.is_none());

    let styled = TextBlock::new("x", 0.0, 0.0)
        .with_outline(0, 0, 0, 255, 2.0)
        .with_shadow(10, 20, 30, 200, 1.0, 2.0, 1.5)
        .with_glow(80, 180, 255, 255, 3.0);
    let o = styled.outline.unwrap();
    assert_eq!(o.width_px, 2.0);
    let s = styled.shadow.unwrap();
    assert_eq!(s.offset, [1.0, 2.0]);
    assert_eq!(s.softness, 1.5);
    let g = styled.glow.unwrap();
    assert_eq!(g.radius_px, 3.0);
}

#[test]
fn measures_text_with_glyphon_layout() {
    let mut measurer = TextMeasurer::new();
    let (hello_width, hello_height) = measurer.measure("Hello", 16.0, None);
    assert!(hello_width > 0.0);
    assert!(hello_height > 0.0);

    let font_size = 16.0;
    let (m_width, _) = measurer.measure("M", font_size, None);
    let approximate_width = "M".len() as f32 * font_size * 0.5;
    assert!((m_width - approximate_width).abs() > f32::EPSILON);
}

#[test]
fn measure_with_max_width_wraps_to_multiple_lines() {
    let mut measurer = TextMeasurer::new();
    let long = "The quick brown fox jumps over the lazy dog repeatedly each morning.";
    let (_, h_unwrapped) = measurer.measure(long, 14.0, None);
    let (_, h_wrapped) = measurer.measure(long, 14.0, Some(80.0));
    assert!(h_wrapped > h_unwrapped);
}

/// Helper: number of laid-out lines = height / line_height (font_size*1.25).
fn line_count(measurer: &mut TextMeasurer, text: &str, size: f32, w: f32, wrap: WrapMode) -> u32 {
    let (_, h) = measurer.measure_styled(
        text,
        size,
        Some(w),
        None,
        Weight::NORMAL,
        Style::Normal,
        wrap,
    );
    (h / (size * 1.25)).round() as u32
}

#[test]
fn wrap_mode_controls_line_count() {
    let mut m = TextMeasurer::new();
    let size = 14.0;
    let w = 70.0;

    // A multi-word string narrower than its natural width: every wrapping
    // mode breaks it; `None` keeps it on one line. (Word- vs glyph-packing
    // line *counts* are font-dependent, so we don't compare those two here —
    // see the unbreakable-word case below for that distinction.)
    let words = "alpha beta gamma delta epsilon";
    assert_eq!(
        line_count(&mut m, words, size, w, WrapMode::None),
        1,
        "Wrap::None must stay on a single line",
    );
    assert!(
        line_count(&mut m, words, size, w, WrapMode::Word) > 1,
        "Word should wrap"
    );
    assert!(
        line_count(&mut m, words, size, w, WrapMode::WordOrGlyph) > 1,
        "WordOrGlyph should wrap",
    );
    assert!(
        line_count(&mut m, words, size, w, WrapMode::Glyph) > 1,
        "Glyph should wrap"
    );

    // A single word with no break opportunities: `Word` cannot break it (it
    // overflows on one line) while `Glyph`/`WordOrGlyph` break mid-word.
    // This is the font-independent Word-vs-Glyph distinction.
    let long_word = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";
    assert_eq!(
        line_count(&mut m, long_word, size, w, WrapMode::Word),
        1,
        "Word wrap cannot split a single long word — it overflows on one line",
    );
    assert!(
        line_count(&mut m, long_word, size, w, WrapMode::Glyph) > 1,
        "Glyph wrap must break a long word across lines",
    );
    assert!(
        line_count(&mut m, long_word, size, w, WrapMode::WordOrGlyph) > 1,
        "WordOrGlyph falls back to glyph breaks for a too-long word",
    );
}

#[test]
fn wrap_mode_default_is_word_or_glyph() {
    // The TextBlock default and the bare `measure` default must agree.
    assert_eq!(WrapMode::default(), WrapMode::WordOrGlyph);
    let block = TextBlock::new("x", 0.0, 0.0);
    assert_eq!(block.wrap, WrapMode::WordOrGlyph);
    let with = block.with_wrap(WrapMode::None);
    assert_eq!(with.wrap, WrapMode::None);

    // `measure` (no wrap arg) must match `measure_styled` with the default,
    // proving the convenience path forwards the same policy.
    let mut m = TextMeasurer::new();
    let text = "alpha beta gamma delta epsilon";
    let bare = m.measure(text, 14.0, Some(70.0));
    let styled = m.measure_styled(
        text,
        14.0,
        Some(70.0),
        None,
        Weight::NORMAL,
        Style::Normal,
        WrapMode::default(),
    );
    assert_eq!(bare, styled);
}

#[test]
fn a_block_is_measured_at_its_own_line_height() {
    let mut measurer = TextMeasurer::new();
    let block = TextBlock::new("one two three four five six", 0.0, 0.0)
        .with_size(14.0)
        .with_max_width(60.0);
    let (_, default_h) = measurer.measure_block(&block);
    let lines = (default_h / (14.0 * LINE_HEIGHT_RATIO)).round();
    assert!(lines >= 3.0, "wraps to several lines: {lines}");
    let (_, loose_h) = measurer.measure_block(&block.clone().with_line_height(22.0));
    assert!(
        (loose_h - lines * 22.0).abs() < 0.01,
        "{lines} lines of 22px, got {loose_h}"
    );
}

#[test]
fn a_block_of_spans_measures_as_the_text_it_draws() {
    let mut measurer = TextMeasurer::new();
    let plain = TextBlock::new("Applies to leviticus, kept there", 0.0, 0.0)
        .with_size(14.0)
        .with_max_width(90.0);
    let spans = TextBlock::new("", 0.0, 0.0)
        .with_size(14.0)
        .with_max_width(90.0)
        .with_spans(vec![
            TextSpan {
                text: "Applies to ".into(),
                ..TextSpan::default()
            },
            TextSpan {
                text: "leviticus".into(),
                color: Some([1.0, 1.0, 1.0, 1.0]),
                ..TextSpan::default()
            },
            TextSpan {
                text: ", kept there".into(),
                ..TextSpan::default()
            },
        ]);
    let measured = measurer.measure_block(&plain);
    assert!(
        measured.1 > 14.0 * LINE_HEIGHT_RATIO * 1.5,
        "precondition: it wraps"
    );
    assert_eq!(measurer.measure_block(&spans), measured);
    assert_eq!(
        measurer.measure_block_ink(&spans),
        measurer.measure_block_ink(&plain)
    );
}

#[test]
fn measuring_text_and_measuring_its_block_share_one_layout() {
    let mut measurer = TextMeasurer::new();
    let start = layout_stats(&measurer);
    let text = measurer.measure("Shared layout", 16.0, Some(800.0));
    // A default block: 800px wide, default face, line height and wrap.
    let block = measurer.measure_block(&TextBlock::new("Shared layout", 5.0, 9.0).with_size(16.0));
    assert_eq!(text, block);
    let stats = layout_stats(&measurer);
    assert_eq!(
        (stats.shaped - start.shaped, stats.hits - start.hits),
        (1, 1)
    );
}

#[test]
fn wrap_mode_is_part_of_measure_cache_key() {
    // Same content/metrics, different wrap → distinct cached results (None
    // stays one line, Glyph wraps), so the wrap must be in the key.
    let mut m = TextMeasurer::new();
    let text = "alpha beta gamma delta epsilon";
    let (_, h_none) = m.measure_styled(
        text,
        14.0,
        Some(70.0),
        None,
        Weight::NORMAL,
        Style::Normal,
        WrapMode::None,
    );
    let (_, h_glyph) = m.measure_styled(
        text,
        14.0,
        Some(70.0),
        None,
        Weight::NORMAL,
        Style::Normal,
        WrapMode::Glyph,
    );
    assert!(
        h_glyph > h_none,
        "distinct wrap modes must not collide in the cache"
    );
    // Re-measuring None still returns the one-line height (key really splits).
    let (_, h_none2) = m.measure_styled(
        text,
        14.0,
        Some(70.0),
        None,
        Weight::NORMAL,
        Style::Normal,
        WrapMode::None,
    );
    assert_eq!(h_none, h_none2);
}

// ---- caret layouts / caret helpers ----

/// 16px text on 20px lines, `max_width` wide, wrapping by `wrap`.
fn caret_spec(wrap: WrapMode, max_width: f32, direction: TextDirection) -> LayoutSpec<'static> {
    LayoutSpec {
        line_height: 20.0,
        wrap,
        direction,
        ..LayoutSpec::plain(16.0, Some(max_width))
    }
}

/// `text`'s carets as the shared font system keeps them with its layout
/// under `spec` (CPU-only — no GPU needed).
fn carets_of(spec: &LayoutSpec, text: &str) -> Vec<CaretPos> {
    shared_font_system()
        .lock()
        .unwrap()
        .caret_layout(spec, text)
        .to_vec()
}

/// `text`'s glyphs in visual order, as the shared font system keeps them
/// with its layout under `spec`.
fn visual_of(spec: &LayoutSpec, text: &str) -> Vec<VisualGlyph> {
    shared_font_system()
        .lock()
        .unwrap()
        .visual_layout(spec, text)
        .to_vec()
}

/// Lay out `text` `max_width` wide (no wrap unless `\n` with
/// `WrapMode::None`) and return the caret entries.
fn caret_layout(text: &str, wrap: WrapMode, max_width: f32) -> Vec<CaretPos> {
    carets_of(&caret_spec(wrap, max_width, TextDirection::Auto), text)
}

#[test]
fn caret_layout_empty_text_has_single_origin_entry() {
    let layout = caret_layout("", WrapMode::None, 1000.0);
    assert_eq!(layout.len(), 1);
    assert_eq!(layout[0].byte, 0);
    assert_eq!(layout[0].x, 0.0);
    assert_eq!(layout[0].line, 0);
}

#[test]
fn caret_layout_newline_splits_into_distinct_visual_lines() {
    // "ab\ncd": line 0 = "ab" (bytes 0,1,2), line 1 = "cd" (bytes 3,4,5).
    let layout = caret_layout("ab\ncd", WrapMode::None, 1000.0);
    let max_line = layout.iter().map(|p| p.line).max().unwrap();
    assert_eq!(max_line, 1, "two visual lines expected");

    // Line 1 must start at x=0 and at a byte after the newline (>=3).
    let line1: Vec<_> = layout.iter().filter(|p| p.line == 1).collect();
    assert!(!line1.is_empty());
    assert_eq!(line1[0].x, 0.0, "second line starts at x=0");
    assert!(
        line1[0].byte >= 3,
        "second line bytes are after the newline"
    );

    // Every byte index in the source is addressable, including the final one.
    assert!(layout.iter().any(|p| p.byte == "ab\ncd".len()));
    // line_top strictly increases between the two lines.
    let top0 = layout.iter().find(|p| p.line == 0).unwrap().line_top;
    let top1 = layout.iter().find(|p| p.line == 1).unwrap().line_top;
    assert!(top1 > top0, "second line sits below the first");
}

#[test]
fn caret_layout_bytes_are_absolute_across_lines() {
    // The keystone correctness property: byte offsets on later lines are
    // absolute into the whole string, NOT relative to the buffer line.
    let text = "hello\nworld";
    let layout = caret_layout(text, WrapMode::None, 1000.0);
    // "world" starts at byte 6 (after "hello\n"). Some caret entry on line 1
    // must reference byte 6, and none may reference a byte < 6 there.
    let line1: Vec<_> = layout.iter().filter(|p| p.line == 1).collect();
    assert!(
        line1.iter().all(|p| p.byte >= 6),
        "line-1 bytes are absolute (>=6)"
    );
    assert!(
        line1.iter().any(|p| p.byte == 6),
        "line 1 begins at absolute byte 6"
    );
    assert!(layout.iter().any(|p| p.byte == text.len()));
}

#[test]
fn caret_layout_blank_line_is_addressable() {
    // "a\n\nb": three buffer lines, the middle one empty. The blank middle
    // line must still get a caret entry at x=0.
    let layout = caret_layout("a\n\nb", WrapMode::None, 1000.0);
    let max_line = layout.iter().map(|p| p.line).max().unwrap();
    assert_eq!(max_line, 2, "three visual lines (incl. the empty middle)");
    let mid: Vec<_> = layout.iter().filter(|p| p.line == 1).collect();
    assert!(!mid.is_empty(), "blank middle line must be addressable");
    assert!(
        mid.iter().all(|p| p.x == 0.0),
        "blank line caret sits at x=0"
    );
    // The blank line's byte is the position just after the first '\n' (byte 2).
    assert!(mid.iter().any(|p| p.byte == 2));
}

#[test]
fn caret_layout_long_line_wraps_into_multiple_lines() {
    // A long unbreakable run forces a glyph wrap at a narrow width → >1 line,
    // each line's carets x-monotonic increasing.
    let text = "abcdefghijklmnopqrstuvwxyz0123456789";
    let layout = caret_layout(text, WrapMode::WordOrGlyph, 60.0);
    let max_line = layout.iter().map(|p| p.line).max().unwrap();
    assert!(max_line >= 1, "narrow width must wrap the long run");
    // Within each visual line, x is non-decreasing.
    for line in 0..=max_line {
        let xs: Vec<f32> = layout
            .iter()
            .filter(|p| p.line == line)
            .map(|p| p.x)
            .collect();
        for w in xs.windows(2) {
            assert!(w[1] >= w[0] - 0.01, "x is monotonic within a line");
        }
    }
}

#[test]
fn caret_for_byte_finds_exact_and_clamps() {
    let layout = caret_layout("ab\ncd", WrapMode::None, 1000.0);
    // Exact match for the first byte.
    assert_eq!(caret_for_byte(&layout, 0).byte, 0);
    // A byte past the end clamps to the last entry.
    let last = *layout.last().unwrap();
    assert_eq!(caret_for_byte(&layout, 9999).byte, last.byte);
}

#[test]
fn byte_at_point_picks_line_by_y_then_nearest_x() {
    let text = "ab\ncd";
    let layout = caret_layout(text, WrapMode::None, 1000.0);
    let lh = layout[0].line_height;
    // A click well into the second line's y band, far left → its start byte.
    let y_line1 = layout.iter().find(|p| p.line == 1).unwrap().line_top + lh * 0.5;
    let b = byte_at_point(&layout, 0.0, y_line1);
    let line1_start = layout.iter().find(|p| p.line == 1).unwrap().byte;
    assert_eq!(
        b, line1_start,
        "click on line 1 left edge → line-1 start byte"
    );

    // A click above everything clamps to line 0.
    let b_top = byte_at_point(&layout, 0.0, -100.0);
    assert_eq!(caret_for_byte(&layout, b_top).line, 0);
    // A click far below clamps to the last line.
    let b_bot = byte_at_point(&layout, 1e6, 1e6);
    assert_eq!(caret_for_byte(&layout, b_bot).line, 1);
}

#[test]
fn byte_on_adjacent_line_moves_with_sticky_column() {
    // Two lines of different content; moving down from line 0 at a desired x
    // lands on line 1, and moving up returns toward line 0.
    let text = "hello\nworld";
    let layout = caret_layout(text, WrapMode::None, 1000.0);
    // Start near the end of line 0 (byte 5 = the '\n' position, x≈line_w).
    let start = caret_for_byte(&layout, 5);
    let down = byte_on_adjacent_line(&layout, start.byte, 1, start.x);
    assert_eq!(
        caret_for_byte(&layout, down).line,
        1,
        "down moves to line 1"
    );
    // Moving up from there returns to line 0.
    let up = byte_on_adjacent_line(&layout, down, -1, start.x);
    assert_eq!(caret_for_byte(&layout, up).line, 0, "up returns to line 0");
    // At the top line, up is a no-op.
    let top = byte_on_adjacent_line(&layout, 0, -1, 0.0);
    assert_eq!(top, 0);
}

#[test]
fn cache_returns_identical_results_on_repeat() {
    let mut measurer = TextMeasurer::new();
    let first = measurer.measure("Cached label", 16.0, None);
    // Second call must hit the cache and return the exact same dimensions.
    let second = measurer.measure("Cached label", 16.0, None);
    assert_eq!(first, second);
}

#[test]
fn cache_keys_on_font_size_and_max_width() {
    let mut measurer = TextMeasurer::new();
    let small = measurer.measure("Hello", 12.0, None);
    let large = measurer.measure("Hello", 24.0, None);
    // Different font sizes are distinct cache entries with distinct metrics.
    assert!(large.0 > small.0);
    assert!(large.1 > small.1);
    // Re-measuring each still returns its own cached value.
    assert_eq!(measurer.measure("Hello", 12.0, None), small);
    assert_eq!(measurer.measure("Hello", 24.0, None), large);
}

#[test]
fn positive_letter_spacing_changes_width_and_uses_distinct_cache_entry() {
    let mut measurer = TextMeasurer::new();
    let plain = TextBlock::new("Spacing", 0.0, 0.0).with_size(20.0);
    let spaced = plain.clone().with_letter_spacing(3.0);

    let plain_size = measurer.measure_block(&plain);
    assert_eq!(layout_stats(&measurer).layouts, 1);
    let spaced_size = measurer.measure_block(&spaced);
    assert_eq!(
        layout_stats(&measurer).layouts,
        2,
        "spacing must distinguish cache keys"
    );
    assert!(
        spaced_size.0 > plain_size.0,
        "positive spacing should widen text: plain={}, spaced={}",
        plain_size.0,
        spaced_size.0
    );
    assert_eq!(measurer.measure_block(&plain), plain_size);
    let stats = layout_stats(&measurer);
    assert_eq!(
        (stats.layouts, stats.hits),
        (2, 1),
        "repeat should hit plain cache entry"
    );
}

#[test]
fn letter_spacing_is_in_pixels_at_any_font_size() {
    // cosmic-text takes letter spacing in em; the block's value is pixels,
    // so four glyphs with 2 px each widen by ~8 px whatever the size.
    let mut measurer = TextMeasurer::new();
    for size in [10.0, 20.0, 40.0] {
        let plain = TextBlock::new("abcd", 0.0, 0.0).with_size(size);
        let spaced = plain.clone().with_letter_spacing(2.0);
        let grown = measurer.measure_block(&spaced).0 - measurer.measure_block(&plain).0;
        assert!(
            (grown - 8.0).abs() < 1.0,
            "at {size} px, 2 px spacing over four glyphs grew the width by {grown}"
        );
    }
}

#[test]
fn clear_cache_forces_remeasure_without_changing_result() {
    let mut measurer = TextMeasurer::new();
    let before = measurer.measure("Persistent", 18.0, None);
    measurer.clear_cache();
    let after = measurer.measure("Persistent", 18.0, None);
    assert_eq!(before, after);
}

#[cfg(feature = "bundled-font")]
#[test]
fn bundled_sans_font_returns_family_name() {
    let fs = shared_font_system();
    let handle = super::register_bundled_fonts(&fs).expect("register bundled fonts");
    assert_eq!(handle.family(), "IBM Plex Sans");
}

#[test]
fn font_systems_share_one_read_of_the_system_fonts() {
    let a = shared_font_system();
    let b = shared_font_system();
    let _measurer = TextMeasurer::new();
    assert_eq!(
        super::SYSTEM_FONT_SCANS.load(std::sync::atomic::Ordering::Relaxed),
        1
    );
    let faces = |fs: &super::FontSystemHandle| fs.lock().unwrap().db().len();
    // Both know every system face (plus the bundled ones).
    assert_eq!(faces(&a), faces(&b));
    assert!(faces(&a) >= super::system_font_db().1.len());
    // And none of them reopens its file to be read.
    assert!(
        super::system_font_db()
            .1
            .faces()
            .all(|face| !matches!(face.source, cosmic_text::fontdb::Source::File(_)))
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn a_font_loaded_into_one_font_system_is_not_seen_by_another() {
    let a = shared_font_system();
    let b = shared_font_system();
    let before = b.lock().unwrap().db().len();
    load_font_bytes(&a, super::IBM_PLEX_SANS_REGULAR_TTF).unwrap();
    assert_eq!(a.lock().unwrap().db().len(), before + 1);
    assert_eq!(b.lock().unwrap().db().len(), before);
}

#[test]
fn load_font_bytes_rejects_garbage() {
    let fs = shared_font_system();
    assert!(load_font_bytes(&fs, &[0u8, 1, 2, 3, 4, 5, 6, 7]).is_err());
}

#[cfg(feature = "bundled-font")]
#[test]
fn loaded_font_is_actually_selected_during_shaping() {
    // The real proof that `with_font` works: shape a string selecting the
    // loaded family and confirm cosmic-text resolved glyphs to *that* face.
    let fs = shared_font_system();
    let handle = super::register_bundled_fonts(&fs).unwrap();
    let mut shared = fs.lock().unwrap();
    let guard = shared.font_system();
    let mut buffer = Buffer::new(guard, Metrics::new(20.0, 25.0));
    buffer.set_text(
        "Ag",
        &Attrs::new().family(Family::Name(handle.family())),
        Shaping::Advanced,
        None,
    );
    buffer.shape_until_scroll(guard, false);
    let font_id = buffer.layout_runs().next().unwrap().glyphs[0].font_id;
    let info = guard.db().face(font_id).expect("resolved face exists");
    let family = info.families.first().map(|(n, _)| n.as_str()).unwrap_or("");
    assert_eq!(family, handle.family());
}

#[cfg(feature = "bundled-font")]
#[test]
fn measure_with_font_is_cached_per_font() {
    // Default and explicit bundled-mono measurements live under distinct
    // cache keys and each round-trips.
    let fs = shared_font_system();
    let mono = super::bundled_mono_font(&fs).unwrap();
    let mut measurer = TextMeasurer::with_font_system(fs);
    let default = measurer.measure("Hello world", 16.0, None);
    let mono_measure = measurer.measure_with_font("Hello world", 16.0, None, Some(&mono));
    assert!(default.0 > 0.0 && mono_measure.0 > 0.0);
    // Re-measuring each returns its own cached value.
    assert_eq!(measurer.measure("Hello world", 16.0, None), default);
    assert_eq!(
        measurer.measure_with_font("Hello world", 16.0, None, Some(&mono)),
        mono_measure
    );
}

#[test]
fn font_and_align_defaults_and_builders() {
    let plain = TextBlock::new("x", 0.0, 0.0);
    assert!(plain.font.is_none());
    assert_eq!(plain.align, TextAlign::Start);

    let styled = TextBlock::new("x", 0.0, 0.0)
        .with_font(FontHandle("IBM Plex Sans".into()))
        .with_align(TextAlign::Center);
    assert_eq!(styled.font.as_ref().unwrap().family(), "IBM Plex Sans");
    assert_eq!(styled.align, TextAlign::Center);
}

// ---- RTL / bidi display knobs ----

#[test]
fn direction_prefix_emits_the_right_bidi_mark() {
    assert_eq!(direction_prefix(TextDirection::Auto), "");
    assert_eq!(direction_prefix(TextDirection::Ltr), "\u{200E}"); // LRM
    assert_eq!(direction_prefix(TextDirection::Rtl), "\u{200F}"); // RLM
}

#[test]
fn cosmic_align_maps_logical_and_absolute_variants() {
    use cosmic_text::Align as CA;
    // Start is cosmic-text's direction-relative default → no override.
    assert!(cosmic_align(TextAlign::Start).is_none());
    assert!(matches!(cosmic_align(TextAlign::Center), Some(CA::Center)));
    assert!(matches!(cosmic_align(TextAlign::End), Some(CA::End)));
    assert!(matches!(cosmic_align(TextAlign::Left), Some(CA::Left)));
    assert!(matches!(cosmic_align(TextAlign::Right), Some(CA::Right)));
}

#[test]
fn direction_and_align_defaults_and_builders() {
    let plain = TextBlock::new("x", 0.0, 0.0);
    assert_eq!(
        plain.align,
        TextAlign::Start,
        "default align is reading-start"
    );
    assert_eq!(
        plain.direction,
        TextDirection::Auto,
        "default direction is auto"
    );

    let forced = TextBlock::new("x", 0.0, 0.0)
        .with_direction(TextDirection::Rtl)
        .with_align(TextAlign::End);
    assert_eq!(forced.direction, TextDirection::Rtl);
    assert_eq!(forced.align, TextAlign::End);
}

#[test]
fn forced_rtl_right_flushes_neutral_content() {
    // A forced-RTL base direction makes a line flush to the right edge (cosmic
    // lays an RTL paragraph out from `line_width`), so even Latin content is
    // pushed rightward versus the LTR default. Mirrors the renderer's
    // prefix mechanism.
    let fs = shared_font_system();
    let mut shared = fs.lock().unwrap();
    let guard = shared.font_system();
    let leftmost = |guard: &mut cosmic_text::FontSystem, prefix: &str| -> f32 {
        let mut buffer = Buffer::new(guard, Metrics::new(16.0, 20.0));
        buffer.set_size(Some(400.0), None);
        buffer.set_text(
            &format!("{prefix}short"),
            &Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
            None,
        );
        buffer.shape_until_scroll(guard, false);
        // First glyph that carries ink (skip the zero-width mark at index 0).
        buffer
            .layout_runs()
            .next()
            .unwrap()
            .glyphs
            .iter()
            .map(|g| g.x)
            .fold(f32::MAX, f32::min)
    };
    let ltr = leftmost(guard, direction_prefix(TextDirection::Ltr));
    let rtl = leftmost(guard, direction_prefix(TextDirection::Rtl));
    assert!(
        rtl > ltr + 100.0,
        "forced RTL should right-flush: rtl {rtl} vs ltr {ltr}"
    );
}

// ---- Bidi editing primitives (pure, synthetic glyphs) ----

/// A synthetic bidi line: logical "ab" (LTR) followed by "גד" (RTL, 2-byte
/// chars). Visually: a@0 b@10 then the RTL run reversed — ד@20 ג@30 — each 10px.
/// Byte layout: a=0..1, b=1..2, ג=2..4, ד=4..6.
fn bidi_line() -> Vec<VisualGlyph> {
    let vg = |byte_start, byte_end, x, rtl| VisualGlyph {
        byte_start,
        byte_end,
        x,
        w: 10.0,
        line: 0,
        line_top: 0.0,
        line_height: 20.0,
        rtl,
    };
    vec![
        vg(0, 1, 0.0, false),  // a
        vg(1, 2, 10.0, false), // b
        vg(4, 6, 20.0, true),  // ד (logical-last, visually-left of the RTL run)
        vg(2, 4, 30.0, true),  // ג
    ]
}

#[test]
fn selection_rects_split_across_a_bidi_boundary() {
    // Selecting logical [1,4) covers b (LTR, x 10..20) and ג (RTL, x 30..40),
    // skipping ד (x 20..30) which is outside the range → two disjoint rects.
    let rects = selection_rects(&bidi_line(), 1, 4);
    assert_eq!(
        rects.len(),
        2,
        "bidi-straddling selection is two visual spans"
    );
    let mut xs: Vec<f32> = rects.iter().map(|r| r.x).collect();
    xs.sort_by(f32::total_cmp);
    assert!((xs[0] - 10.0).abs() < 0.6, "first span starts at b: {xs:?}");
    assert!(
        (xs[1] - 30.0).abs() < 0.6,
        "second span starts at ג: {xs:?}"
    );
}

#[test]
fn selection_rects_contiguous_run_is_one_rect() {
    // Selecting just "ab" (logical 0..2) is one merged visual span [0,20].
    let rects = selection_rects(&bidi_line(), 0, 2);
    assert_eq!(rects.len(), 1);
    let r = rects[0];
    assert!(
        r.x.abs() < 0.6 && (r.w - 20.0).abs() < 0.6,
        "merged ab span: {r:?}"
    );
}

#[test]
fn selection_rects_empty_when_degenerate() {
    assert!(
        selection_rects(&bidi_line(), 3, 3).is_empty(),
        "empty range"
    );
    assert!(selection_rects(&[], 0, 5).is_empty(), "no glyphs");
}

/// The byte one visual step from `byte`, with no stop to start from.
fn step(line: &[VisualGlyph], byte: usize, dir: i32) -> usize {
    visual_caret_neighbor(line, byte, dir, None).0
}

#[test]
fn visual_caret_moves_left_to_right_on_screen() {
    let line = bidi_line();
    // LTR portion: stepping right increases byte (0→1→2 at x 0,10,20).
    assert_eq!(step(&line, 0, 1), 1, "a→b");
    assert_eq!(step(&line, 1, 1), 2, "b→ab/RTL seam");
    // RTL interior: stepping right *decreases* logical byte (visual right in an
    // RTL run is logically backward): ד-left=6 → ג-left=4.
    assert_eq!(step(&line, 6, 1), 4, "ד→ג moving right");
    // Leftward is the mirror.
    assert_eq!(step(&line, 1, -1), 0, "b→a moving left");
}

#[test]
fn visual_caret_pure_ltr_is_logical() {
    let vg = |byte_start, byte_end, x| VisualGlyph {
        byte_start,
        byte_end,
        x,
        w: 10.0,
        line: 0,
        line_top: 0.0,
        line_height: 20.0,
        rtl: false,
    };
    let line = vec![vg(0, 1, 0.0), vg(1, 2, 10.0), vg(2, 3, 20.0)]; // "abc"
    assert_eq!(step(&line, 0, 1), 1);
    assert_eq!(step(&line, 1, 1), 2);
    assert_eq!(step(&line, 2, -1), 1);
    // No-op at the visual extremes (single line, nowhere to wrap).
    assert_eq!(step(&line, 0, -1), 0);
    assert_eq!(step(&line, 3, 1), 3);
}

#[test]
fn visual_layout_tags_bidi_levels() {
    // Real shaping of a Latin+Hebrew string: cosmic assigns bidi levels per
    // glyph regardless of whether a Hebrew face is installed, so the rtl flags
    // are deterministic. 'a' is LTR, the Hebrew letters are RTL.
    let glyphs = visual_of(
        &caret_spec(WrapMode::None, 400.0, TextDirection::Auto),
        "aאב",
    );
    assert!(!glyphs.is_empty(), "shaped some glyphs");
    assert!(glyphs.iter().any(|g| !g.rtl), "the Latin 'a' is LTR");
    assert!(glyphs.iter().any(|g| g.rtl), "the Hebrew letters are RTL");
    // Byte offsets stay within the source string (prefix-adjusted, here no prefix).
    assert!(glyphs.iter().all(|g| g.byte_end <= "aאב".len()));
}

#[test]
fn visual_layout_strips_forced_direction_mark() {
    // Forcing a direction prepends a zero-width mark; it must not appear as a
    // glyph nor shift the reported byte offsets.
    let glyphs = visual_of(&caret_spec(WrapMode::None, 400.0, TextDirection::Rtl), "hi");
    assert!(
        glyphs.iter().all(|g| g.byte_end <= 2),
        "byte offsets map back to 'hi', not the prefixed string: {glyphs:?}"
    );
}

// `SelRect` is part of the public surface; touch it so the import is used in
// builds that compile only a subset of tests.
#[allow(dead_code)]
fn _selrect_is_constructible() -> SelRect {
    SelRect {
        x: 0.0,
        y: 0.0,
        w: 0.0,
        h: 0.0,
    }
}

#[test]
fn alignment_shifts_leftmost_glyph_within_max_width() {
    // Mirrors the renderer's shaping: a short line in a wide box
    // moves rightward under Center then Right. Asserting on cosmic-text's
    // per-glyph x (which the renderer adds to `block.x`) keeps this GPU-free.
    let fs = shared_font_system();
    let mut shared = fs.lock().unwrap();
    let guard = shared.font_system();
    let mut leftmost = |align: TextAlign| -> f32 {
        let mut buffer = Buffer::new(guard, Metrics::new(16.0, 20.0));
        buffer.set_size(Some(400.0), None);
        buffer.set_text(
            "short",
            &Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
            None,
        );
        if let Some(a) = cosmic_align(align) {
            for line in buffer.lines.iter_mut() {
                line.set_align(Some(a));
            }
        }
        buffer.shape_until_scroll(guard, false);
        buffer.layout_runs().next().unwrap().glyphs[0].x
    };
    let left = leftmost(TextAlign::Left);
    let center = leftmost(TextAlign::Center);
    let right = leftmost(TextAlign::Right);
    assert!(center > left, "center {center} should exceed left {left}");
    assert!(
        right > center,
        "right {right} should exceed center {center}"
    );
}

#[test]
fn with_ellipsis_is_opt_in() {
    assert!(!TextBlock::new("x", 0.0, 0.0).ellipsize);
    assert!(TextBlock::new("x", 0.0, 0.0).with_ellipsis().ellipsize);
}

#[test]
fn a_clamped_block_measures_as_the_lines_it_shows() {
    let mut measurer = TextMeasurer::new();
    let text = "a paragraph long enough to wrap onto several lines at the \
                narrow width this block is given, and then some more";
    let block = TextBlock::new(text, 0.0, 0.0)
        .with_size(14.0)
        .with_max_width(120.0);
    assert_eq!(block.max_lines, None, "unclamped by default");
    let whole = measurer.measure_block(&block);
    assert!(
        whole.1 > block.line_height * 2.5,
        "{whole:?} wraps past two lines"
    );
    let clamped = measurer.measure_block(&block.clone().with_max_lines(2));
    assert!(
        (clamped.1 - block.line_height * 2.0).abs() < 0.01,
        "{clamped:?}: two lines"
    );
    assert!(clamped.0 <= 120.0);
    let one = measurer.measure_block(&block.clone().with_max_lines(0));
    assert!(
        (one.1 - block.line_height).abs() < 0.01,
        "{one:?}: 0 is one line"
    );
}

#[test]
fn weight_and_style_defaults_and_builders() {
    let plain = TextBlock::new("x", 0.0, 0.0);
    assert_eq!(plain.weight, Weight::NORMAL);
    assert_eq!(plain.style, Style::Normal);

    assert_eq!(TextBlock::new("x", 0.0, 0.0).bold().weight, Weight::BOLD);
    assert_eq!(TextBlock::new("x", 0.0, 0.0).italic().style, Style::Italic);
    assert_eq!(
        TextBlock::new("x", 0.0, 0.0)
            .with_weight(Weight(500))
            .weight,
        Weight(500)
    );
    assert_eq!(
        TextBlock::new("x", 0.0, 0.0)
            .with_style(Style::Oblique)
            .style,
        Style::Oblique
    );
}

#[test]
fn with_font_opt_only_applies_some() {
    let none = TextBlock::new("x", 0.0, 0.0).with_font_opt(None);
    assert!(none.font.is_none());
    let some =
        TextBlock::new("x", 0.0, 0.0).with_font_opt(Some(FontHandle("IBM Plex Sans".into())));
    assert_eq!(some.font.as_ref().unwrap().family(), "IBM Plex Sans");
    // Some over an existing font replaces it; None leaves it untouched.
    let kept = TextBlock::new("x", 0.0, 0.0)
        .with_font(FontHandle("A".into()))
        .with_font_opt(None);
    assert_eq!(kept.font.as_ref().unwrap().family(), "A");
}

#[test]
fn style_disc_is_stable() {
    assert_eq!(super::style_disc(Style::Normal), 0);
    assert_eq!(super::style_disc(Style::Italic), 1);
    assert_eq!(super::style_disc(Style::Oblique), 2);
}

#[cfg(feature = "bundled-font")]
#[test]
fn bold_measures_wider_than_regular() {
    // The regular + bold IBM Plex Sans faces share one family; weight selects
    // between them at shape time. GPU-free — measurer only.
    let fs = shared_font_system();
    let regular = super::register_bundled_fonts(&fs).unwrap();
    let mut m = TextMeasurer::with_font_system(fs);
    let text = "The quick brown fox jumps";
    let (rw, _) = m.measure_styled(
        text,
        18.0,
        None,
        Some(&regular),
        Weight::NORMAL,
        Style::Normal,
        WrapMode::default(),
    );
    let (bw, _) = m.measure_styled(
        text,
        18.0,
        None,
        Some(&regular),
        Weight::BOLD,
        Style::Normal,
        WrapMode::default(),
    );
    assert!(rw > 0.0 && bw > 0.0);
    assert!(bw > rw, "bold width {bw} should exceed regular {rw}");
    // Distinct cache entries keyed by weight: re-measuring regular still
    // returns the regular width (proves weight is part of the key).
    let (rw2, _) = m.measure_styled(
        text,
        18.0,
        None,
        Some(&regular),
        Weight::NORMAL,
        Style::Normal,
        WrapMode::default(),
    );
    assert_eq!(rw2, rw);
}

#[cfg(feature = "bundled-font")]
#[test]
fn bundled_font_is_default_sans_serif() {
    // `shared_font_system` registers bundled IBM Plex Sans and makes it the
    // default sans-serif, so `Family::SansSerif` resolves to that family.
    let fs = shared_font_system();
    let mut shared = fs.lock().unwrap();
    let guard = shared.font_system();

    let mut buffer = Buffer::new(guard, Metrics::new(18.0, 22.0));
    buffer.set_text(
        "Ag",
        &Attrs::new().family(Family::SansSerif),
        Shaping::Advanced,
        None,
    );
    buffer.shape_until_scroll(guard, false);
    let font_id = buffer.layout_runs().next().unwrap().glyphs[0].font_id;
    let fam = guard
        .db()
        .face(font_id)
        .and_then(|f| f.families.first().map(|(n, _)| n.clone()))
        .unwrap_or_default();
    assert_eq!(
        fam, "IBM Plex Sans",
        "default sans-serif should be the bundled Plex Sans family"
    );

    // Bold weight selects a heavier face from the same bundled family.
    let mut bold = Buffer::new(guard, Metrics::new(18.0, 22.0));
    bold.set_text(
        "Ag",
        &Attrs::new().family(Family::SansSerif).weight(Weight::BOLD),
        Shaping::Advanced,
        None,
    );
    bold.shape_until_scroll(guard, false);
    let bold_id = bold.layout_runs().next().unwrap().glyphs[0].font_id;
    let bold_weight = guard.db().face(bold_id).map(|f| f.weight.0).unwrap_or(0);
    assert!(
        bold_weight >= 600,
        "bold weight should select a bold face (>=600), got {bold_weight}"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn bundled_mono_font_loads_nothing_into_a_font_system_that_has_it() {
    let fs = shared_font_system();
    let faces = || fs.lock().unwrap().db().faces().count();
    let before = faces();
    for _ in 0..3 {
        assert_eq!(
            super::bundled_mono_font(&fs).unwrap().family(),
            super::BUNDLED_MONO_FAMILY
        );
    }
    assert_eq!(faces(), before);
    assert_eq!(
        crate::Theme::default().mono_font.unwrap().family(),
        super::BUNDLED_MONO_FAMILY
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn bundled_mono_font_selects_the_technical_companion_family() {
    let fs = shared_font_system();
    let mono = super::bundled_mono_font(&fs).expect("bundled mono is available");
    assert_eq!(mono.family(), "IBM Plex Mono");

    let mut shared = fs.lock().unwrap();
    let guard = shared.font_system();
    let mut buffer = Buffer::new(guard, Metrics::new(18.0, 22.0));
    buffer.set_text(
        "x=42",
        &Attrs::new().family(Family::Name(mono.family())),
        Shaping::Advanced,
        None,
    );
    buffer.shape_until_scroll(guard, false);
    let font_id = buffer.layout_runs().next().unwrap().glyphs[0].font_id;
    let face = guard.db().face(font_id).expect("resolved face exists");
    let family = face.families.first().map(|(name, _)| name.as_str());
    assert_eq!(family, Some("IBM Plex Mono"));
}

// ---- single-line caret layout ----

/// One line of `text`, 800px wide.
fn line_carets(text: &str) -> Vec<CaretPos> {
    caret_layout(text, WrapMode::None, 800.0)
}

#[test]
fn single_line_carets_of_empty_text() {
    let carets = line_carets("");
    assert_eq!(carets.len(), 1, "{carets:?}");
    assert_eq!((carets[0].byte, carets[0].x), (0, 0.0));
}

#[test]
fn single_line_carets_start_at_the_origin() {
    let first = line_carets("Hi")[0];
    assert_eq!((first.byte, first.x), (0, 0.0));
}

#[test]
fn single_line_carets_end_at_the_text_end() {
    let text = "Hello";
    assert_eq!(line_carets(text).last().map(|c| c.byte), Some(text.len()));
}

#[test]
fn single_line_carets_increase_monotonically() {
    let carets = line_carets("The quick brown fox");
    for pair in carets.windows(2) {
        assert!(pair[0].x <= pair[1].x, "x regressed: {pair:?}");
        assert!(pair[0].byte <= pair[1].byte, "byte regressed: {pair:?}");
    }
}

#[test]
fn single_line_carets_end_at_the_measured_width() {
    let text = "Hello World";
    let font_size = 16.0;
    let final_x = line_carets(text).last().map_or(0.0, |c| c.x);
    let fs = shared_font_system();
    let mut shared = fs.lock().unwrap();
    let (total_w, _) = shape_layout(
        shared.font_system(),
        &LayoutSpec::plain(font_size, None),
        text,
    )
    .size;
    assert!(
        (final_x - total_w).abs() < 2.0,
        "final x {final_x} differs from measured width {total_w} by >2px"
    );
}

#[test]
fn single_line_carets_stand_on_utf8_boundaries() {
    // "é" is 2 bytes (U+00E9), "あ" is 3 bytes (U+3042):
    //   "éXあ" → bytes: [0..2) = é, [2..3) = X, [3..6) = あ
    let bytes: Vec<usize> = line_carets("éXあ").iter().map(|c| c.byte).collect();
    assert_eq!(bytes, [0, 2, 3, 6]);
}

// ----- Shaped-text cache -----

#[cfg(feature = "bundled-font")]
/// The CPU half of a text renderer: all that drawing text needs before
/// the GPU, so these tests need none.
struct Prep {
    cpu: super::MsdfCpu,
    prepared: super::MsdfPrepared,
}

#[cfg(feature = "bundled-font")]
impl Prep {
    /// The instances drawing `blocks` as one command uploads, placed as a
    /// new renderer places them.
    fn build_instances(&mut self, blocks: &[TextBlock]) -> Vec<MsdfInstance> {
        let grid = PixelGrid {
            snap: GlyphSnap::default(),
            scale: 1.0,
            view_origin: [0.0, 0.0],
            hint: true,
            target: None,
        };
        self.cpu.prepare_texts(
            &mut self.prepared,
            grid,
            blocks,
            std::iter::once(0..blocks.len() as u32),
        );
        self.prepared.text_instances.clone()
    }

    fn clear_shape_cache(&mut self) {
        self.cpu
            .font_system
            .lock()
            .expect("FontSystem poisoned")
            .clear_caches();
    }
}

#[cfg(feature = "bundled-font")]
/// A text renderer's CPU half on a font system of its own, and a bundled
/// Plex Sans handle.
fn text_prep() -> (Prep, FontHandle) {
    let fs = shared_font_system();
    let font = super::register_bundled_fonts(&fs).expect("register bundled fonts");
    let prep = Prep {
        cpu: super::MsdfCpu::new(fs),
        prepared: super::MsdfPrepared::default(),
    };
    (prep, font)
}

#[cfg(feature = "bundled-font")]
/// Layouts kept in the renderer's shared font system.
fn cache_total(r: &Prep) -> usize {
    r.cpu.font_system.lock().unwrap().layout_stats().layouts
}

/// What a glyph uploads: one packed record, not six vertices.
#[test]
fn an_msdf_instance_is_64_bytes() {
    assert_eq!(std::mem::size_of::<super::MsdfInstance>(), 64);
}

#[cfg(feature = "bundled-font")]
/// Reinterpret an instance slice as raw bytes, to compare instances bit
/// for bit.
fn vbytes(v: &[MsdfInstance]) -> &[u8] {
    bytemuck::cast_slice(v)
}

#[cfg(feature = "bundled-font")]
fn label(text: &str, font: &FontHandle) -> TextBlock {
    TextBlock::new(text, 40.0, 40.0)
        .with_size(18.0)
        .with_font(font.clone())
}

#[cfg(feature = "bundled-font")]
#[test]
fn shape_cache_reuses_layout_and_matches_cold() {
    let (mut r, font) = text_prep();
    let blocks = [label("Cached label", &font)];

    // Cold: shapes and records exactly one entry.
    let cold = r.build_instances(&blocks);
    assert_eq!(cache_total(&r), 1, "one shaping entry recorded");
    assert!(!cold.is_empty(), "non-empty glyph geometry");

    // Warm: served from the cache, byte-identical output, still one entry.
    let warm = r.build_instances(&blocks);
    assert_eq!(cache_total(&r), 1, "warm frame adds no new entries");
    assert_eq!(vbytes(&cold), vbytes(&warm), "cache must not change pixels");
}

#[cfg(feature = "bundled-font")]
#[test]
fn moving_block_reuses_cache_and_shifts() {
    let (mut r, font) = text_prep();
    let a = r.build_instances(&[label("Move me", &font)]);
    let mut moved = label("Move me", &font);
    moved.x += 100.0;
    moved.y += 50.0;
    let b = r.build_instances(&[moved]);

    // Same key + content => still a single cache entry (a hit, not a re-shape).
    assert_eq!(cache_total(&r), 1, "moved block reuses the cached layout");
    assert_eq!(a.len(), b.len());
    for (va, vb) in a.iter().zip(b.iter()) {
        for (ca, cb) in va.corners().iter().zip(vb.corners()) {
            assert!((cb[0] - ca[0] - 100.0).abs() < 1e-3);
            assert!((cb[1] - ca[1] - 50.0).abs() < 1e-3);
        }
        // Everything but position is unchanged: compare uv + fill.
        assert_eq!(va.texels, vb.texels);
        assert_eq!(va.fill, vb.fill);
    }
}

/// 2,000 lines of 20px, and a 100px clip on lines 50 to 55.
#[cfg(feature = "bundled-font")]
fn long_block(font: &FontHandle, clip: crate::layout::Rect) -> TextBlock {
    let content = (0..2_000)
        .map(|i| format!("line {i}: the quick brown fox"))
        .collect::<Vec<_>>()
        .join("\n");
    let mut block = TextBlock::new(content, 0.0, 0.0)
        .with_size(16.0)
        .with_max_width(800.0)
        .with_font(font.clone());
    block.clip = Some(clip);
    block
}

/// Each glyph quad's corners in `instances`.
#[cfg(feature = "bundled-font")]
fn quads(instances: &[MsdfInstance]) -> Vec<[[f32; 2]; 4]> {
    instances.iter().map(|quad| quad.corners()).collect()
}

#[cfg(feature = "bundled-font")]
#[test]
fn a_long_block_clipped_to_a_screenful_places_a_screenful() {
    let (mut r, font) = text_prep();
    let clip = crate::layout::Rect::new(0.0, 1_000.0, 800.0, 100.0);
    let all = r.build_instances(&[long_block(
        &font,
        crate::layout::Rect::new(0.0, 0.0, 800.0, 1e6),
    )]);
    let shown = r.build_instances(&[long_block(&font, clip)]);
    assert!(!shown.is_empty());
    assert!(
        shown.len() * 100 < all.len(),
        "{} instances of {}",
        shown.len(),
        all.len()
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn a_clipped_block_keeps_every_glyph_its_clip_shows() {
    let (mut r, font) = text_prep();
    let clip = crate::layout::Rect::new(30.0, 1_003.0, 120.0, 90.0);
    let all = quads(&r.build_instances(&[long_block(
        &font,
        crate::layout::Rect::new(0.0, 0.0, 800.0, 1e6),
    )]));
    let shown = quads(&r.build_instances(&[long_block(&font, clip)]));
    let in_clip: Vec<_> = all
        .iter()
        .filter(|quad| {
            let xs = quad.iter().map(|p| p[0]);
            let ys = quad.iter().map(|p| p[1]);
            let (left, right) = (
                xs.clone().fold(f32::MAX, f32::min),
                xs.fold(f32::MIN, f32::max),
            );
            let (top, bottom) = (
                ys.clone().fold(f32::MAX, f32::min),
                ys.fold(f32::MIN, f32::max),
            );
            right > clip.x
                && left < clip.x + clip.width
                && bottom > clip.y
                && top < clip.y + clip.height
        })
        .collect();
    assert!(
        in_clip.len() > 20,
        "the clip shows some text: {}",
        in_clip.len()
    );
    for quad in in_clip {
        assert!(shown.contains(quad), "a glyph in the clip went: {quad:?}");
    }
    assert!(
        shown.len() * 50 < all.len(),
        "and the rest did: {}",
        shown.len()
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn distinct_attributes_create_distinct_entries() {
    let (mut r, font) = text_prep();
    // Each variant differs in exactly one keyed attribute, so each is a miss.
    let base = label("Same", &font);
    let mut bigger = label("Same", &font);
    bigger.font_size = 24.0;
    let mut narrower = label("Same", &font);
    narrower.max_width = 20.0;
    let mut centered = label("Same", &font);
    centered.align = TextAlign::Center;
    let mut clipped_ellipsis = label("Same", &font);
    clipped_ellipsis.ellipsize = true;
    let other_content = label("Different", &font);
    let default_font = label("Same", &font).with_max_width(800.0);
    let mut default_font = default_font;
    default_font.font = None; // None vs Noto => different family hash
    let bold_variant = label("Same", &font).bold();
    let italic_variant = label("Same", &font).italic();

    r.build_instances(&[
        base,
        bigger,
        narrower,
        centered,
        clipped_ellipsis,
        other_content,
        default_font,
        bold_variant,
        italic_variant,
    ]);
    // The ellipsized label also keeps itself unwrapped, which its cut is
    // read from (and its measure).
    assert_eq!(
        cache_total(&r),
        10,
        "each distinct (content|size|width|align|ellipsize|font|weight|style) is its own entry"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn direction_is_part_of_the_shape_cache_key() {
    let (mut r, font) = text_prep();
    // Same content/metrics, three base directions → three distinct entries.
    let auto = label("dir", &font);
    let ltr = label("dir", &font).with_direction(TextDirection::Ltr);
    let rtl = label("dir", &font).with_direction(TextDirection::Rtl);
    r.build_instances(&[auto, ltr, rtl]);
    assert_eq!(
        cache_total(&r),
        3,
        "each base direction caches and shapes independently"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn span_colours_survive_the_direction_prefix() {
    let (mut r, font) = text_prep();
    // A two-span string: the direction prefix shifts cosmic's byte offsets,
    // but `byte_start` is corrected back so per-span colour resolution is
    // unaffected. The set of emitted fills must match between Auto and Rtl.
    let spans = vec![
        TextSpan {
            text: "AB".into(),
            color: Some(red()),
            underline: Underline::None,
        },
        TextSpan {
            text: "cd".into(),
            color: Some(blue()),
            underline: Underline::None,
        },
    ];
    let auto = label("ABcd", &font).with_spans(spans.clone());
    let rtl = label("ABcd", &font)
        .with_spans(spans)
        .with_direction(TextDirection::Rtl);
    let va = r.build_instances(&[auto]);
    let vb = r.build_instances(&[rtl]);

    let fills = |v: &[MsdfInstance]| -> std::collections::BTreeSet<[u8; 4]> {
        v.iter().map(|x| x.fill).collect()
    };
    let fa = fills(&va);
    assert!(
        fa.contains(&srgb8(red())) && fa.contains(&srgb8(blue())),
        "both span colours present in the LTR baseline"
    );
    assert_eq!(
        fa,
        fills(&vb),
        "forcing RTL must not corrupt per-span colour mapping"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn a_block_measured_for_layout_is_drawn_without_shaping_it_again() {
    let (mut r, font) = text_prep();
    let mut measurer = TextMeasurer::with_font_system(std::sync::Arc::clone(&r.cpu.font_system));
    let block = label("Measured, then drawn", &font)
        .with_max_width(90.0)
        .with_align(TextAlign::Center);
    let start = layout_stats(&measurer);
    let size = measurer.measure_block(&block);
    assert!(size.1 > block.line_height, "wraps: {size:?}");
    let measured = layout_stats(&measurer);
    assert_eq!(
        (measured.shaped - start.shaped, measured.hits - start.hits),
        (1, 0)
    );

    let verts = r.build_instances(std::slice::from_ref(&block));
    assert!(!verts.is_empty());
    let drawn = layout_stats(&measurer);
    assert_eq!(
        (drawn.shaped - start.shaped, drawn.hits - start.hits),
        (1, 1),
        "the renderer used the measured layout"
    );

    // And it draws exactly what shaping it afresh draws.
    r.clear_shape_cache();
    assert_eq!(vbytes(&verts), vbytes(&r.build_instances(&[block])));
}

#[cfg(feature = "bundled-font")]
#[test]
fn clear_shape_cache_forces_reshape_with_identical_result() {
    let (mut r, font) = text_prep();
    let blocks = [label("Reshape", &font)];
    let before = r.build_instances(&blocks);
    assert_eq!(cache_total(&r), 1);

    r.clear_shape_cache();
    assert_eq!(cache_total(&r), 0, "clear empties the cache");

    let after = r.build_instances(&blocks);
    assert_eq!(cache_total(&r), 1, "re-shaped and re-cached");
    assert_eq!(vbytes(&before), vbytes(&after), "re-shape is identical");
}

// ---- per-glyph byte mapping (style ranges / syntax highlighting) ----

/// A glyph's `byte_start` must address the **whole block content**, not its
/// buffer line. cosmic-text reports `glyph.start` relative to the original
/// text *line*, so the horizontal shaping path must rebase it by the line's
/// starting byte — exactly what the caret layouts and the vertical shaping
/// branch already do. Without the rebase, every
/// line after the first resolves style ranges against earlier lines' bytes
/// and syntax highlighting drifts off the text it describes.
#[cfg(feature = "bundled-font")]
#[test]
fn style_ranges_map_to_the_correct_glyphs_across_lines() {
    let (mut r, font) = text_prep();
    // Two lines; the second starts at byte 4 ("RED\n"). Only the first
    // line's bytes carry a style range, so only "RED" may render red. The
    // block colour is white — any red on line 2 is the bug.
    let content = "RED\nBLUE";
    let red = [1.0, 0.0, 0.0, 1.0];
    let block = label(content, &font)
        .with_wrap(WrapMode::None)
        .with_style_ranges(vec![TextStyleRange {
            range: 0..3,
            color: Some(red),
            underline: Underline::None,
        }]);
    let verts = r.build_instances(&[block]);

    // Fills are the last back-to-front sweep, one instance per glyph.
    // With the line-rebase fix exactly "RED" (3 glyphs) is red; the bug
    // mapped "BLUE"'s line-relative bytes (0..3) into the same range and
    // turned B/L/U red too (6 red quads).
    let red_quads: Vec<_> = verts.iter().filter(|q| q.fill == srgb8(red)).collect();
    assert_eq!(
        red_quads.len(),
        3,
        "only the 3 glyphs of the styled range may resolve to the range colour"
    );
    let first_line_bottom = 40.0 + 18.0 * super::LINE_HEIGHT_RATIO; // block.y + one line box
    for quad in &red_quads {
        let y = quad.corners()[0][1];
        assert!(
            y < first_line_bottom,
            "red glyph quad at y={y} is below the first line — \
             style bytes leaked across lines"
        );
    }
}

/// Same mapping with an explicit base direction: the 3-byte zero-width LRM
/// sits once at the head of the shaped string. Line bases are computed over
/// the *shaped* text (mark included), and the prefix is subtracted once from
/// the absolute byte — so line 2's glyphs must land on caller bytes 8.. and
/// stay white; the styled range still colours only line 1's "RED".
#[cfg(feature = "bundled-font")]
#[test]
fn style_ranges_stay_aligned_with_a_direction_prefix() {
    let (mut r, font) = text_prep();
    let content = "RED\nBLUE";
    let red = [1.0, 0.0, 0.0, 1.0];
    let block = label(content, &font)
        .with_wrap(WrapMode::None)
        .with_direction(TextDirection::Ltr)
        .with_style_ranges(vec![TextStyleRange {
            range: 0..3,
            color: Some(red),
            underline: Underline::None,
        }]);
    let verts = r.build_instances(&[block]);
    assert_eq!(verts.iter().filter(|q| q.fill == srgb8(red)).count(), 3);
}

/// Soft-wrap mapping: a narrow `max_width` splits "REDBLUE" into several
/// visual rows of the *same* buffer line. Every row's glyphs must keep
/// addressing their true content bytes — the styled "RED" prefix stays red
/// and the rest falls back to the block colour, never the reverse.
#[cfg(feature = "bundled-font")]
#[test]
fn style_ranges_survive_soft_wrapping() {
    let (mut r, font) = text_prep();
    // Wide-ish glyphs at 18px: force a wrap after ~3 glyphs.
    let content = "REDBLUE";
    let red = [1.0, 0.0, 0.0, 1.0];
    let block = label(content, &font)
        .with_max_width(40.0)
        .with_style_ranges(vec![TextStyleRange {
            range: 0..3,
            color: Some(red),
            underline: Underline::None,
        }]);
    let verts = r.build_instances(&[block]);
    let quads: Vec<_> = verts.iter().collect();
    assert!(quads.len() >= 7, "every letter produced a quad");
    // The red ones are exactly the 3 "R E D" glyphs, and they sit on the
    // top row (smallest y).
    let mut reds: Vec<[f32; 2]> = quads
        .iter()
        .filter(|q| q.fill == srgb8(red))
        .map(|q| q.corners()[0])
        .collect();
    reds.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
    assert_eq!(reds.len(), 3);
    let top_y = quads
        .iter()
        .map(|q| q.corners()[0][1])
        .fold(f32::MAX, f32::min);
    for p in &reds {
        assert!(
            (p[1] - top_y).abs() < 1.0,
            "red quad at {:?} left the top row — wrap rows mis-resolve ranges",
            p
        );
    }
}

// ---- optical vertical centring metrics ----

#[test]
fn has_lowercase_detects_case() {
    assert!(has_lowercase("Apply"));
    assert!(has_lowercase("a"));
    // No lowercase letters: all-caps, digits, symbols, and (case-less) CJK.
    assert!(!has_lowercase("OK"));
    assert!(!has_lowercase("100%"));
    assert!(!has_lowercase(""));
    assert!(!has_lowercase("漢字"));
}

#[test]
fn vmetrics_default_font_in_plausible_ranges() {
    let mut m = TextMeasurer::new();
    let v = m.vmetrics(None, Weight::NORMAL, Style::Normal);
    // IBM Plex Sans stays in these broad optical-centering-safe ranges.
    assert!(
        v.baseline_ratio > 0.9 && v.baseline_ratio < 1.1,
        "baseline {v:?}"
    );
    assert!(v.x_ratio > 0.4 && v.x_ratio < 0.65, "x-height {v:?}");
    assert!(v.cap_ratio > 0.6 && v.cap_ratio < 0.85, "cap {v:?}");
    // The lowercase body is shorter than the caps.
    assert!(
        v.x_ratio < v.cap_ratio,
        "x-height must be below cap height {v:?}"
    );
    // CJK centre sits above the baseline. It is either measured from a real
    // CJK face (a touch above the cap-band centre) or, with no CJK font
    // installed, falls back exactly to the cap-band centre.
    assert!(
        v.cjk_center_ratio > 0.2 && v.cjk_center_ratio < 0.6,
        "cjk {v:?}"
    );
    // CJK baseline is at least as far down as the roman one (CJK rides taller).
    assert!(
        v.cjk_baseline_ratio >= v.baseline_ratio - 0.05,
        "cjk baseline {v:?}"
    );
}

#[test]
fn has_cjk_detects_ideographs() {
    assert!(has_cjk("中"));
    assert!(has_cjk("こんにちは"));
    assert!(has_cjk("한글"));
    assert!(has_cjk("Tab 中")); // mixed
    assert!(!has_cjk("Apply"));
    assert!(!has_cjk("OK"));
    assert!(!has_cjk("100%"));
    assert!(!has_cjk(""));
}

#[test]
fn visual_center_picks_band_by_script_then_case() {
    let mut m = TextMeasurer::new();
    let v = m.vmetrics(None, Weight::NORMAL, Style::Normal);
    // Roman: centre measured down from block top on the roman baseline.
    assert_eq!(
        v.visual_center_ratio("Apply"),
        v.baseline_ratio - v.x_ratio / 2.0
    );
    assert_eq!(
        v.visual_center_ratio("OK"),
        v.baseline_ratio - v.cap_ratio / 2.0
    );
    // CJK wins over case and uses its OWN baseline, not the roman one.
    let cjk_center = v.cjk_baseline_ratio - v.cjk_center_ratio;
    assert_eq!(v.visual_center_ratio("中"), cjk_center);
    assert_eq!(v.visual_center_ratio("Tab 中"), cjk_center);
}

#[test]
fn vmetrics_is_deterministic_across_calls() {
    let mut m = TextMeasurer::new();
    let a = m.vmetrics(None, Weight::NORMAL, Style::Normal);
    let b = m.vmetrics(None, Weight::NORMAL, Style::Normal); // cache hit
    assert_eq!(a, b);
}

#[test]
fn band_ratio_picks_band_by_case() {
    let mut m = TextMeasurer::new();
    let v = m.vmetrics(None, Weight::NORMAL, Style::Normal);
    // Lowercase present → x-height band; absent → cap-height band.
    assert_eq!(v.band_ratio(true), v.x_ratio);
    assert_eq!(v.band_ratio(false), v.cap_ratio);
    assert_eq!(v.band_ratio(has_lowercase("Apply")), v.x_ratio);
    assert_eq!(v.band_ratio(has_lowercase("OK")), v.cap_ratio);
}

// ---- Ink band ----

#[cfg(feature = "bundled-font")]
#[test]
fn ink_band_sits_inside_the_line_box() {
    let mut m = TextMeasurer::new();
    let block = TextBlock::new("Medium", 0.0, 0.0).with_size(16.0);
    let (_, line_h) = m.measure_block(&block);
    let (top, bottom) = m.measure_block_ink(&block).expect("glyphs ink");
    assert!(
        top > 0.0 && bottom < line_h,
        "ink {top}..{bottom} should sit strictly inside the {line_h}px line box"
    );
    // Leading above the ascent is what makes the line box taller than the
    // ink, and it is exactly what `vcentered_text_y` compensates for.
    assert!(
        bottom - top < line_h,
        "ink height {} should be under the line box {line_h}",
        bottom - top
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn a_descender_reaches_below_a_baseline_only_glyph() {
    let mut m = TextMeasurer::new();
    let no_desc = TextBlock::new("mow", 0.0, 0.0).with_size(16.0);
    let desc = TextBlock::new("mop", 0.0, 0.0).with_size(16.0);
    let (_, b_no) = m.measure_block_ink(&no_desc).expect("inks");
    let (_, b_yes) = m.measure_block_ink(&desc).expect("inks");
    assert!(
        b_yes > b_no,
        "the 'p' descender should extend the band: {b_no} vs {b_yes}"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn an_ascender_reaches_above_an_x_height_glyph() {
    let mut m = TextMeasurer::new();
    let low = TextBlock::new("nom", 0.0, 0.0).with_size(16.0);
    let tall = TextBlock::new("nomd", 0.0, 0.0).with_size(16.0);
    let (t_low, _) = m.measure_block_ink(&low).expect("inks");
    let (t_tall, _) = m.measure_block_ink(&tall).expect("inks");
    assert!(
        t_tall < t_low,
        "the 'd' ascender should raise the band top: {t_low} vs {t_tall}"
    );
}

#[test]
fn text_without_outlines_inks_nothing() {
    let mut m = TextMeasurer::new();
    assert_eq!(
        m.measure_block_ink(&TextBlock::new("", 0.0, 0.0).with_size(16.0)),
        None
    );
    assert_eq!(
        m.measure_block_ink(&TextBlock::new("   ", 0.0, 0.0).with_size(16.0)),
        None,
        "spaces have no outline, so there is no ink band to report"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn ink_band_scales_with_font_size() {
    let mut m = TextMeasurer::new();
    let small = m
        .measure_block_ink(&TextBlock::new("Medium", 0.0, 0.0).with_size(10.0))
        .expect("inks");
    let large = m
        .measure_block_ink(&TextBlock::new("Medium", 0.0, 0.0).with_size(20.0))
        .expect("inks");
    let ratio = (large.1 - large.0) / (small.1 - small.0);
    assert!(
        (ratio - 2.0).abs() < 0.05,
        "doubling the font size should double the ink height (got {ratio}x)"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn a_wrapped_block_inks_across_every_line() {
    let mut m = TextMeasurer::new();
    let one = TextBlock::new("Medium", 0.0, 0.0).with_size(16.0);
    let mut two = TextBlock::new("Medium medium", 0.0, 0.0).with_size(16.0);
    two.max_width = 50.0; // forces a wrap
    let (_, h_two) = m.measure_block(&two);
    assert!(h_two > m.measure_block(&one).1, "precondition: it wrapped");
    let single = m.measure_block_ink(&one).expect("inks");
    let wrapped = m.measure_block_ink(&two).expect("inks");
    assert!(
        wrapped.1 - wrapped.0 > single.1 - single.0,
        "a wrapped block's ink must span its lines: {single:?} vs {wrapped:?}"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn ink_band_is_cached_per_key() {
    let mut m = TextMeasurer::new();
    let block = TextBlock::new("Medium", 0.0, 0.0).with_size(16.0);
    let a = m.measure_block_ink(&block);
    let b = m.measure_block_ink(&block); // cache hit
    assert_eq!(a, b);
    // A different size is a different key, so it must re-measure, not reuse.
    let bigger = TextBlock::new("Medium", 0.0, 0.0).with_size(32.0);
    assert_ne!(a, m.measure_block_ink(&bigger));
}

#[test]
fn embox_fallback_matches_line_box_centring() {
    // When a font lacks cap/x metrics, `resolve_vmetrics` stores the em-box
    // equivalent so optical centring degrades to `vcentered_line_y`. Construct
    // that fallback explicitly and verify the identity holds.
    let baseline_ratio = 1.013_f32;
    let embox = 2.0 * (baseline_ratio - LINE_HEIGHT_RATIO / 2.0);
    let v = FontVMetrics {
        baseline_ratio,
        x_ratio: embox,
        cap_ratio: embox,
        cjk_baseline_ratio: baseline_ratio,
        cjk_center_ratio: embox / 2.0,
    };
    let (top, height, fs) = (10.0_f32, 40.0_f32, 16.0_f32);
    // Optical y using the (fallback) band.
    let optical = top + height / 2.0 - fs * v.visual_center_ratio("Apply");
    let line_box = vcentered_line_y(top, height, fs);
    assert!(
        (optical - line_box).abs() < 1e-4,
        "optical {optical} vs line-box {line_box}"
    );
}

// ---- Vertical (stacked) text ----

#[test]
fn vertical_stack_string_one_cluster_per_line() {
    // Three kana → three lines joined by '\n', clusters intact and in order.
    assert_eq!(vertical_stack_string("あいう"), "あ\nい\nう");
    // Empty stays empty; a single cluster has no separator.
    assert_eq!(vertical_stack_string(""), "");
    assert_eq!(vertical_stack_string("あ"), "あ");
}

#[test]
fn vertical_stack_string_keeps_grapheme_clusters_intact() {
    // A base + combining dakuten is one grapheme cluster — it must NOT be split
    // across rows (no newline injected between base and mark).
    let combining = "\u{304B}\u{3099}"; // か + combining ゛ = が
    assert_eq!(vertical_stack_string(combining), combining);
    // A ZWJ emoji sequence (family) is a single cluster too.
    let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
    assert_eq!(vertical_stack_string(family), family);
    // Mixed: each of two clusters on its own line, the combining one whole.
    assert_eq!(
        vertical_stack_string(&format!("{combining}A")),
        format!("{combining}\nA")
    );
}

#[test]
fn vertical_measure_is_tall_and_narrow() {
    // The vertical column of N clusters is ~N rows tall and one glyph wide —
    // the transpose of the same string measured horizontally (wide and short).
    let mut m = TextMeasurer::new();
    let text = "あいうえお"; // 5 clusters
    let (vw, vh) = m.measure_vertical(text, 24.0);
    let (hw, hh) = m.measure(text, 24.0, None);

    assert!(
        vh > vw,
        "vertical column should be taller than wide: {vw}x{vh}"
    );
    assert!(
        hw > hh,
        "horizontal run should be wider than tall: {hw}x{hh}"
    );
    // Stacked height ≈ 5 rows; clearly taller than the single-line height.
    assert!(
        vh > hh * 4.0,
        "5-cluster column ({vh}) should dwarf one line ({hh})"
    );
    // Column width ≈ one glyph: far narrower than the 5-glyph horizontal run.
    assert!(
        vw < hw * 0.5,
        "column width ({vw}) should be a fraction of the run width ({hw})"
    );
}

#[test]
fn vertical_measure_height_scales_with_cluster_count() {
    // Each extra cluster adds one row of `line_height` (= size * ratio).
    let mut m = TextMeasurer::new();
    let (_, h3) = m.measure_vertical("あいう", 20.0);
    let (_, h6) = m.measure_vertical("あいうえおか", 20.0);
    let row = 20.0 * LINE_HEIGHT_RATIO;
    assert!(
        (h6 - h3 - 3.0 * row).abs() < row * 0.5,
        "doubling 3→6 clusters should add ~3 rows ({row} each): {h3} -> {h6}"
    );
}

#[test]
fn vertical_and_horizontal_measure_cache_independently() {
    // The orientation is part of the measure cache key, so the two never
    // collide on the same (text, size).
    let mut m = TextMeasurer::new();
    let v = m.measure_vertical("漢字", 18.0);
    let h = m.measure("漢字", 18.0, None);
    assert_ne!(v, h, "vertical and horizontal dims must differ for CJK");
    // Re-measuring returns the cached value unchanged.
    assert_eq!(m.measure_vertical("漢字", 18.0), v);
    assert_eq!(m.measure("漢字", 18.0, None), h);
}

// GPU-gated: exercise the real `build_vertices` vertical layout via the shape
// cache (stacking, in-column centering, and the byte→content offset map).

/// Pull the cached `ShapedGlyph`s for a block's content, sorted by `rel_y`
/// then `rel_x` (visual top→bottom, left→right within a row).
#[cfg(feature = "bundled-font")]
fn cached_vertical_glyphs(r: &Prep, content: &str) -> Vec<(f32, f32, u32)> {
    let shared = r.cpu.font_system.lock().unwrap();
    let mut out: Vec<(f32, f32, u32)> = shared
        .kept_layouts(content)
        .flat_map(|layout| layout.glyphs.iter())
        .map(|g| (g.rel_x, g.rel_y, g.byte_start))
        .collect();
    out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
    out
}

#[cfg(feature = "bundled-font")]
#[test]
fn vertical_stacks_glyphs_top_to_bottom() {
    let (mut r, font) = text_prep();
    let content = "あいう";
    let block = TextBlock::new(content, 0.0, 0.0)
        .with_size(24.0)
        .with_font(font)
        .with_vertical();
    r.build_instances(&[block]);

    let glyphs = cached_vertical_glyphs(&r, content);
    assert_eq!(glyphs.len(), 3, "three kana → three glyphs");
    // Strictly descending rows.
    assert!(glyphs[0].1 < glyphs[1].1 && glyphs[1].1 < glyphs[2].1);
    // Byte offsets map back to the caller's content (3-byte kana: 0,3,6) —
    // guards the `glyph.start - run.line_i` correction.
    assert_eq!(glyphs[0].2, 0);
    assert_eq!(glyphs[1].2, 3);
    assert_eq!(glyphs[2].2, 6);
}

#[cfg(feature = "bundled-font")]
#[test]
fn vertical_centers_narrow_glyph_in_column() {
    let (mut r, font) = text_prep();
    // A wide full-width kanji over a thin Latin 'l': the narrow row gets pushed
    // right so it centers under the wide one (manual in-column centering).
    let content = "漢l";
    let block = TextBlock::new(content, 0.0, 0.0)
        .with_size(28.0)
        .with_font(font)
        .with_vertical();
    r.build_instances(&[block]);

    let glyphs = cached_vertical_glyphs(&r, content);
    assert_eq!(glyphs.len(), 2);
    let (wide_x, _, _) = glyphs[0]; // top row = 漢
    let (thin_x, _, _) = glyphs[1]; // bottom row = l
    assert!(
        thin_x > wide_x,
        "narrow glyph ({thin_x}) should be centered right of the wide one ({wide_x})"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn vertical_align_center_offsets_column_within_max_width() {
    let (mut r, font) = text_prep();
    // Full-width kana (equal advance) so per-row centering is zero — any x
    // offset is purely the column being centred within `max_width`.
    let content = "あいう";
    let max_width = 120.0;
    let block = TextBlock::new(content, 0.0, 0.0)
        .with_size(24.0)
        .with_font(font)
        .with_max_width(max_width)
        .with_align(TextAlign::Center)
        .with_vertical();
    r.build_instances(&[block]);

    let glyphs = cached_vertical_glyphs(&r, content);
    assert_eq!(glyphs.len(), 3);
    let min_x = glyphs.iter().fold(f32::MAX, |m, g| m.min(g.0));
    let max_x = glyphs.iter().fold(0.0f32, |m, g| m.max(g.0));
    // Clearly inset from the left (a left-flushed column starts at ~0) and
    // still within the box — i.e. the column sits centred, not flush-left.
    assert!(
        (30.0..70.0).contains(&min_x),
        "centred column should be inset ~half the slack from the left (min_x={min_x})"
    );
    assert!(
        max_x < max_width,
        "column stays within max_width (max_x={max_x})"
    );
}

#[test]
fn line_starts_follow_every_line_break_cosmic_text_knows() {
    assert_eq!(line_starts(""), [0]);
    assert_eq!(line_starts("ab"), [0]);
    assert_eq!(line_starts("ab\n"), [0, 3]);
    assert_eq!(line_starts("a\r\nb"), [0, 3]);
    assert_eq!(line_starts("a\rb\n\rc"), [0, 2, 5]);
    assert_eq!(line_starts("a\n\nb"), [0, 2, 3]);
}

#[test]
fn caret_and_visual_layouts_place_bytes_after_a_lone_cr_on_the_next_line() {
    let text = "a\rb";
    let spec = caret_spec(WrapMode::None, 400.0, TextDirection::default());
    let carets = carets_of(&spec, text);
    let b = carets.iter().find(|c| c.line == 1).expect("a second line");
    assert_eq!(b.byte, 2, "{carets:?}");
    let visual = visual_of(&spec, text);
    let b = visual.iter().find(|g| g.line == 1).expect("a second line");
    assert_eq!(b.byte_start..b.byte_end, 2..3, "{visual:?}");
}

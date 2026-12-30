//! Text: spans, bidi, vertical text, centring and fonts.

use super::*;

pub(super) fn text_sections(flow: &mut Flow, list: &mut DrawList, theme: &Theme) {
    // ---- Text -------------------------------------------------------
    flow.section(
        list,
        Category::Foundations,
        "Text",
        "outline, shadow, glow, alignment",
    );

    let r = flow.cell(list, "Plain", 190.0, 20.0);
    list.text(
        TextBlock::new("The quick brown fox", r.x, r.y)
            .with_size(16.0)
            .with_color(200, 210, 230),
    );

    let r = flow.cell(list, "Outline", 130.0, 24.0);
    list.text(
        TextBlock::new("Outlined", r.x, r.y)
            .with_size(20.0)
            .with_color(255, 255, 255)
            .with_outline(10, 12, 18, 255, 2.0),
    );

    let r = flow.cell(list, "Shadow", 120.0, 20.0);
    list.text(
        TextBlock::new("Shadowed", r.x, r.y)
            .with_size(16.0)
            .with_color(200, 220, 255)
            .with_shadow(0, 0, 0, 200, 1.0, 1.0, 1.0),
    );

    let r = flow.cell(list, "Glow", 120.0, 26.0);
    list.text(
        TextBlock::new("Glow", r.x, r.y)
            .with_size(24.0)
            .with_color(255, 255, 200)
            .with_glow(80, 200, 255, 255, 3.0),
    );

    let r = flow.cell(list, "Align right", 150.0, 20.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("Right", r.x, r.y + 2.0)
            .with_size(14.0)
            .with_color(180, 190, 210)
            .with_max_width(r.width)
            .with_align(TextAlign::Right),
    );

    let r = flow.cell(list, "Align center", 150.0, 20.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("Center", r.x, r.y + 2.0)
            .with_size(14.0)
            .with_color(180, 190, 210)
            .with_max_width(r.width)
            .with_align(TextAlign::Center),
    );

    // ---- RTL / bidi ------------------------------------------------
    // cosmic-text already runs the Unicode bidi algorithm, so Arabic/Hebrew
    // shape and lay out right-to-left automatically (via system fallback
    // faces — the glyphs only render where those faces are installed). The
    // public knobs added on top are: a forced base `TextDirection` (for
    // direction-neutral content that would otherwise auto-resolve LTR) and
    // direction-relative `TextAlign::{Start, End}`.
    flow.section(
        list,
        Category::Foundations,
        "Bidi",
        "RTL / bidi text and input",
    );

    let r = flow.cell(list, "Arabic (auto)", 200.0, 22.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("مرحبا بالعالم", r.x, r.y + 2.0)
            .with_size(16.0)
            .with_color(210, 220, 240)
            .with_max_width(r.width),
    );

    let r = flow.cell(list, "Hebrew (auto)", 200.0, 22.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("שלום עולם", r.x, r.y + 2.0)
            .with_size(16.0)
            .with_color(210, 220, 240)
            .with_max_width(r.width),
    );

    // Direction-neutral content (digits + punctuation) auto-resolves LTR;
    // forcing the base direction to RTL right-flushes and reorders it.
    let r = flow.cell(list, "Neutral: Auto", 200.0, 22.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("12:34 + 56", r.x, r.y + 2.0)
            .with_size(15.0)
            .with_color(200, 210, 230)
            .with_max_width(r.width),
    );

    let r = flow.cell(list, "Neutral: forced RTL", 200.0, 22.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("12:34 + 56", r.x, r.y + 2.0)
            .with_size(15.0)
            .with_color(200, 210, 230)
            .with_max_width(r.width)
            .with_direction(TextDirection::Rtl),
    );

    // Direction-relative alignment over RTL content: Start = reading start
    // (right edge for RTL), End = reading end (left); Left/Right stay
    // absolute regardless of direction.
    for (label, align) in [
        ("RTL Start", TextAlign::Start),
        ("RTL End", TextAlign::End),
        ("RTL Left", TextAlign::Left),
        ("RTL Right", TextAlign::Right),
    ] {
        let r = flow.cell(list, label, 120.0, 20.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("שלום", r.x, r.y + 2.0)
                .with_size(14.0)
                .with_color(180, 190, 210)
                .with_max_width(r.width)
                .with_align(align),
        );
    }

    // A focused LTR text input with the whole value selected — the LTR
    // counterpart to the RTL field below. Both show the single-line selection
    // band + caret centred on the box (not riding high at the line-box top).
    let r = flow.cell(list, "Input (selected)", 200.0, 28.0);
    {
        const SEL_ID: u64 = 204;
        let sel_input = InputState::default();
        let mut sel_focus = FocusState::new();
        sel_focus.focus(SEL_ID);
        sel_focus.begin_frame(&sel_input);
        let mut field = TextInput::new(r.x, r.y, r.width, r.height).with_value("Hello, world");
        field.cursor_pos = field.value.len();
        field.selection_start = Some(0);
        field.draw(
            SEL_ID,
            &mut DrawContext::new(list, &mut sel_focus, theme, &sel_input, W as f32, 600.0),
        );
    }

    // A focused, forced-RTL text input with an active selection — exercises
    // the bidi selection rectangles and edge-correct caret. Local
    // focus/input so it doesn't disturb the shared owner above.
    let r = flow.cell(list, "RTL input (selected)", 200.0, 28.0);
    {
        const RTL_ID: u64 = 203;
        let rtl_input = InputState::default();
        let mut rtl_focus = FocusState::new();
        rtl_focus.focus(RTL_ID);
        rtl_focus.begin_frame(&rtl_input);
        let mut field = TextInput::new(r.x, r.y, r.width, r.height)
            .with_direction(TextDirection::Rtl)
            .with_value("שלום עולם");
        field.cursor_pos = field.value.len();
        field.selection_start = Some(0);
        field.draw(
            RTL_ID,
            &mut DrawContext::new(list, &mut rtl_focus, theme, &rtl_input, W as f32, 600.0),
        );
    }

    // ---- Vertical (stacked) text -----------------------------------
    // `TextBlock::with_vertical` stacks each grapheme cluster on its own row,
    // top-to-bottom, centered within the column — the casual upright look for
    // Japanese game labels (not true CJK `vertical-rl`). Shown beside the same
    // phrase laid out horizontally for contrast.
    flow.section(list, Category::Foundations, "VerticalText", "");

    let r = flow.cell(list, "Stacked JP", 40.0, 160.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("こんにちは", r.x, r.y + 2.0)
            .with_size(22.0)
            .with_color(210, 220, 240)
            .with_max_width(r.width)
            .with_align(TextAlign::Center)
            .with_vertical(),
    );

    let r = flow.cell(list, "vs horizontal", 200.0, 28.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("こんにちは", r.x + 4.0, r.y + 4.0)
            .with_size(22.0)
            .with_color(210, 220, 240),
    );

    // Mixed full-width kana + Latin digits: each cluster stacks individually
    // (per-letter for the Latin run — the documented label-scope behaviour).
    let r = flow.cell(list, "Mixed JP+digits", 56.0, 200.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    list.text(
        TextBlock::new("レベル99", r.x, r.y + 2.0)
            .with_size(24.0)
            .with_color(255, 240, 200)
            .with_max_width(r.width)
            .with_align(TextAlign::Center)
            .with_vertical(),
    );

    // Tighter row pitch (line_height = font_size) reads better for full-width
    // kana than the default 1.25× airy spacing.
    let r = flow.cell(list, "Tight pitch", 40.0, 160.0);
    list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
    let mut tight = TextBlock::new("たてがき", r.x, r.y + 2.0)
        .with_size(24.0)
        .with_color(200, 230, 210)
        .with_max_width(r.width)
        .with_align(TextAlign::Center)
        .with_vertical();
    tight.line_height = 24.0;
    list.text(tight);

    flow.reserve(200.0);

    // ---- Vertical centering (debug) --------------------------------
    // Visualises the per-label optical centerer (`DrawList::vcentered_text_y`).
    // The band it centres is chosen from the *text*: a label with lowercase
    // letters centres on the x-height body; an all-caps/numeric label centres
    // on the taller cap height. For each sample we draw the container box, the
    // centred text, and guide lines:
    //   • GREEN  = the box's geometric centre.
    //   • RED (two lines) = the band the centerer actually chose (its top and
    //     the baseline) — its midpoint should sit on the green line.
    //   • dim GREY = the *other*, non-chosen band top (reference only).
    // Correct centring ⇒ the red band straddles the green line: for "Hxngy"
    // the lowercase body sits centred (caps overshoot up, descenders hang
    // below); for "HX100%" the cap/digit body sits centred.
    flow.section(
        list,
        Category::Engine,
        "TextCentering",
        "vertical centering debug",
    );
    let samples: [&str; 2] = ["Hxngy", "HX100%"];
    for sample in samples {
        for size in [15.0f32, 24.0] {
            let box_h = (size * 1.25 + 20.0).max(36.0);
            let has_lc = sample.chars().any(|c| c.is_lowercase());
            let label = format!(
                "{sample} ({}) @ {size:.0}px",
                if has_lc { "x" } else { "cap" }
            );
            let r = flow.cell(list, &label, 150.0, box_h);
            // Container.
            list.rect_outline(r, 1.0, [0.30, 0.34, 0.42, 1.0]);
            // Centre this exact sample, then recover the band it chose.
            let ty = list.vcentered_text_y(r.y, r.height, size, theme.font.as_ref(), sample);
            let m = list.font_vmetrics(theme.font.as_ref());
            let baseline = ty + m.baseline_ratio * size;
            let chosen = if has_lc { m.x_ratio } else { m.cap_ratio };
            let other = if has_lc { m.cap_ratio } else { m.x_ratio };
            let chosen_top = baseline - chosen * size;
            let other_top = baseline - other * size;
            // Green: box centre.
            list.quad(
                r.x,
                r.y + r.height / 2.0 - 0.5,
                r.width,
                1.0,
                [0.25, 1.0, 0.45, 0.7],
            );
            // Grey (reference): the non-chosen band top.
            list.quad(r.x, other_top - 0.5, r.width, 1.0, [0.55, 0.58, 0.64, 0.6]);
            // Red: the chosen band (its top + the baseline) — the centring target.
            list.quad(r.x, chosen_top - 0.5, r.width, 1.0, [1.0, 0.25, 0.25, 0.95]);
            list.quad(r.x, baseline - 0.5, r.width, 1.0, [1.0, 0.25, 0.25, 0.95]);
            list.text(
                TextBlock::new(sample, r.x + 6.0, ty)
                    .with_size(size)
                    .with_color(228, 232, 240),
            );
        }
    }
    // CJK centres on the ideographic ink centre: ideographs overhang the em
    // square and dip below the baseline, so neither the x- nor cap-band
    // applies. Here RED = the computed visual centre, which should land on the
    // GREEN box centre with the ideograph optically centred on it. (If no CJK
    // font is installed the glyphs render as tofu and this falls back to the
    // cap-band centre.)
    for sample in ["中字", "あ漢A"] {
        for size in [15.0f32, 24.0] {
            let box_h = (size * 1.25 + 20.0).max(36.0);
            let label = format!("{sample} (cjk) @ {size:.0}px");
            let r = flow.cell(list, &label, 150.0, box_h);
            list.rect_outline(r, 1.0, [0.30, 0.34, 0.42, 1.0]);
            let ty = list.vcentered_text_y(r.y, r.height, size, theme.font.as_ref(), sample);
            let m = list.font_vmetrics(theme.font.as_ref());
            let visual_center = ty + m.visual_center_ratio(sample) * size;
            // Green: box centre.
            list.quad(
                r.x,
                r.y + r.height / 2.0 - 0.5,
                r.width,
                1.0,
                [0.25, 1.0, 0.45, 0.7],
            );
            // Red: computed ideographic visual centre (should coincide with green).
            list.quad(
                r.x,
                visual_center - 0.5,
                r.width,
                1.0,
                [1.0, 0.25, 0.25, 0.95],
            );
            list.text(
                TextBlock::new(sample, r.x + 6.0, ty)
                    .with_size(size)
                    .with_color(228, 232, 240),
            );
        }
    }
    // Numeric readout of the resolved per-font ratios.
    let font_name = theme
        .font
        .as_ref()
        .map(|f| f.family().to_string())
        .unwrap_or_else(|| "default sans (IBM Plex Sans)".to_string());
    let m = list.font_vmetrics(theme.font.as_ref());
    let r = flow.cell(list, "resolved ratios", 440.0, 36.0);
    list.text(
        TextBlock::new(
            format!(
                "{font_name}: baseline {:.3} · x-height {:.3} · cap {:.3} · cjk-baseline {:.3} · cjk-centre {:.3}  (×font_size)",
                m.baseline_ratio, m.x_ratio, m.cap_ratio, m.cjk_baseline_ratio, m.cjk_center_ratio
            ),
            r.x,
            r.y + 9.0,
        )
        .with_size(13.0)
        .with_color(200, 210, 230),
    );

    // ---- Fonts ------------------------------------------------------
    // The bundled IBM Plex Sans family (registered by `shared_font_system`)
    // resolves the default sans-serif and provides real bold/italic faces.
    flow.section(list, Category::Foundations, "Fonts", "weights and styles");

    let r = flow.cell(list, "Regular", 130.0, 24.0);
    list.text(
        TextBlock::new("Regular", r.x, r.y)
            .with_size(22.0)
            .with_color(220, 225, 235),
    );

    let r = flow.cell(list, "Bold", 130.0, 24.0);
    list.text(
        TextBlock::new("Bold", r.x, r.y)
            .with_size(22.0)
            .with_color(220, 225, 235)
            .bold(),
    );

    let r = flow.cell(list, "Italic", 130.0, 24.0);
    list.text(
        TextBlock::new("Italic", r.x, r.y)
            .with_size(22.0)
            .with_color(220, 225, 235)
            .italic(),
    );

    let r = flow.cell(list, "Bold Italic", 140.0, 24.0);
    list.text(
        TextBlock::new("Bold Italic", r.x, r.y)
            .with_size(22.0)
            .with_color(220, 225, 235)
            .bold()
            .italic(),
    );

    // ---- Span-coloured text ----------------------------------------
    flow.section(
        list,
        Category::Foundations,
        "TextSpans",
        "span colour + underline",
    );

    let r = flow.cell(list, "Colour spans", 200.0, 24.0);
    list.text(
        TextBlock::new("", r.x, r.y)
            .with_size(20.0)
            .with_color(255, 255, 255)
            .with_spans(vec![
                TextSpan {
                    text: "Red".into(),
                    color: Some([1.0, 0.2, 0.2, 1.0]),
                    underline: Underline::None,
                },
                TextSpan {
                    text: " · ".into(),
                    color: Some([0.8, 0.8, 0.8, 1.0]),
                    underline: Underline::None,
                },
                TextSpan {
                    text: "Green".into(),
                    color: Some([0.2, 1.0, 0.4, 1.0]),
                    underline: Underline::None,
                },
                TextSpan {
                    text: " · ".into(),
                    color: Some([0.8, 0.8, 0.8, 1.0]),
                    underline: Underline::None,
                },
                TextSpan {
                    text: "Blue".into(),
                    color: Some([0.3, 0.6, 1.0, 1.0]),
                    underline: Underline::None,
                },
            ]),
    );

    let r = flow.cell(list, "Underline", 200.0, 28.0);
    list.text(
        TextBlock::new("", r.x, r.y)
            .with_size(20.0)
            .with_color(220, 225, 235)
            .with_spans(vec![
                TextSpan {
                    text: "normal ".into(),
                    color: None,
                    underline: Underline::None,
                },
                TextSpan {
                    text: "underlined".into(),
                    color: Some([1.0, 0.9, 0.3, 1.0]),
                    // Inherit → the underline tracks the glyph colour (the
                    // common case); use `Underline::Color` for a contrast rule.
                    underline: Underline::Inherit,
                },
                TextSpan {
                    text: " end".into(),
                    color: None,
                    underline: Underline::None,
                },
            ]),
    );
}

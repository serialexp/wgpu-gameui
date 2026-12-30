//! Badges, status marks, panels and sheets.

use super::*;

pub(super) fn surface_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    // --- 4a design additions --------------------------------------------
    // The new widgets ported from the "4a" UI design folder, one section
    // per component; every widget is drawn from its public API.
    let s = StyleResolver::new(theme);

    flow.section(list, Category::Forms, "Switch", "Toggle");
    {
        let labeled = Toggle::new().label("shadows");
        let (w, h) = Toggle::new().intrinsic_size(list, &s);
        let off = flow.cell(list, "Off", w, h);
        let (w, h) = labeled.intrinsic_size(list, &s);
        let on = flow.cell(list, "On, labeled", w, h);
        let mut tctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        Toggle::new().draw(false, off, &mut tctx);
        labeled.draw(true, on, &mut tctx);
    }

    flow.section(
        list,
        Category::Feedback,
        "Badge",
        "status tones, any hue, compact",
    );
    {
        let tones = [
            ("queued", BadgeTone::Draft),
            ("exit 0", BadgeTone::Baked),
            ("killed", BadgeTone::Stale),
            ("exit 101", BadgeTone::Error),
            ("running", BadgeTone::Live),
        ];
        let hues = [
            ("claude opus", BadgeTone::Hue(45.0)),
            ("vertex", BadgeTone::Hue(230.0)),
            ("codex", BadgeTone::Hue(160.0)),
            ("gothab · codex", BadgeTone::Hue(255.0)),
        ];
        // A row of badges from the left of `r`, 6px apart.
        let row = |list: &mut DrawList,
                   r: Rect,
                   badges: &[(&str, BadgeTone)],
                   compact: bool,
                   on_selection: bool| {
            let mut x = r.x;
            for &(text, tone) in badges {
                let mut badge = Badge::new(tone).on_selection(on_selection);
                if compact {
                    badge = badge.compact();
                }
                x = badge.draw(list, &s, x, r.y, text).right() + 6.0;
            }
        };
        // Forge Badge's status tones, one cell each.
        let labels = [
            "Tone: draft",
            "Tone: baked",
            "Tone: stale",
            "Tone: error",
            "Tone: live",
        ];
        for (label, (text, tone)) in labels.into_iter().zip(tones) {
            let w = Badge::new(tone).width(list, &s, text);
            let r = flow.cell(list, label, w.max(70.0), BADGE_HEIGHT);
            Badge::new(tone).draw(list, &s, r.x, r.y, text);
        }
        let r = flow.cell(list, "Status tones, compact", 280.0, BADGE_HEIGHT);
        row(list, r, &tones, true, false);
        let r = flow.cell(list, "Any hue", 400.0, BADGE_HEIGHT);
        row(list, r, &hues, false, false);
        let r = flow.cell(list, "Any hue, compact", 300.0, BADGE_HEIGHT);
        row(list, r, &hues, true, false);
        // On a selected row the plate goes flat to read on its fill.
        let r = flow.cell(list, "On selection: regular, then compact", 460.0, 20.0);
        list.quad(r.x, r.y, r.width, r.height, theme.selection);
        let inner = Rect::new(r.x + 4.0, r.y + 2.5, r.width - 8.0, BADGE_HEIGHT);
        let pair = [hues[0], tones[4]];
        row(list, inner, &pair, false, true);
        let compact_x = inner.x + 240.0;
        let inner = Rect::new(compact_x, r.y + 3.5, r.right() - compact_x, BADGE_HEIGHT);
        row(list, inner, &pair, true, true);
    }

    flow.section(
        list,
        Category::Data,
        "CountBubble",
        "raised: an arriving quantity",
    );
    {
        for count in [3, 12, 128] {
            let w = CountBubble::new(count).width(list, &s);
            let r = flow.cell(list, &count.to_string(), w.max(40.0), COUNT_BUBBLE_HEIGHT);
            CountBubble::new(count).draw(list, &s, r.x, r.y);
        }
        // Beside a label, where it usually lives.
        let r = flow.cell(list, "Beside a row label", 140.0, 22.0);
        let mut label = s.sans_block("Problems", r.x, r.y, TextSize::Row, Ink::Row);
        let (label_w, label_h) = list.measure_block(&label);
        label.y = r.y + (r.height - label_h) * 0.5;
        list.text(label);
        let y = r.y + (r.height - COUNT_BUBBLE_HEIGHT) * 0.5;
        CountBubble::new(7).draw(list, &s, r.x + label_w + 6.0, y);
    }

    flow.section(
        list,
        Category::Feedback,
        "StatusIcon",
        "tone by glyph and colour · 22 px and 14 px",
    );
    {
        let tones = [
            ("Info", Severity::Info),
            ("Success", Severity::Success),
            ("Warning", Severity::Warning),
            ("Error", Severity::Error),
        ];
        for (label, tone) in tones {
            let r = flow.cell(list, label, 50.0, STATUS_ICON_SIZE);
            StatusIcon::new(tone).draw(list, &s, r.x, r.y);
            StatusIcon::new(tone).size(STATUS_ICON_INLINE_SIZE).draw(
                list,
                &s,
                r.x + STATUS_ICON_SIZE + 8.0,
                r.y + (STATUS_ICON_SIZE - STATUS_ICON_INLINE_SIZE) * 0.5,
            );
        }
        let r = flow.cell(list, "Inline in a 22 px row", 200.0, 22.0);
        let icon_y = r.y + (22.0 - STATUS_ICON_INLINE_SIZE) * 0.5;
        StatusIcon::new(Severity::Warning)
            .size(STATUS_ICON_INLINE_SIZE)
            .draw(list, &s, r.x, icon_y);
        let text = s.sans_block("3 missing textures", 0.0, 0.0, TextSize::Row, Ink::Row);
        let text_h = list.measure_block(&text).1;
        list.text(TextBlock {
            x: r.x + STATUS_ICON_INLINE_SIZE + 6.0,
            y: r.y + (22.0 - text_h) * 0.5,
            ..text
        });
    }

    flow.section(
        list,
        Category::Feedback,
        "Placeholder",
        "static stand-in: image · round · text",
    );
    {
        let r = flow.cell(list, "Image 16:9", 192.0, 108.0);
        Placeholder::image()
            .label("Level preview · 16:9")
            .draw(r, list, &s);
        let r = flow.cell(list, "Image, no caption", 64.0, 64.0);
        Placeholder::image().label("").draw(r, list, &s);
        let r = flow.cell(list, "Round", 64.0, 64.0);
        Placeholder::image().round(true).label("").draw(r, list, &s);
        let text = Placeholder::text(3).label("Description");
        let h = text.height(list, &s);
        let r = flow.cell(list, "Text, 3 lines", 180.0, h);
        text.draw(r, list, &s);
        let bare = Placeholder::text(5);
        let h = bare.height(list, &s);
        let r = flow.cell(list, "Text, 5 lines", 180.0, h);
        bare.draw(r, list, &s);
    }

    flow.section(
        list,
        Category::Data,
        "DropZone",
        "outline, not fill · idle / active",
    );
    {
        let (w, h) = DROP_ZONE_SIZE;
        let r = flow.cell(list, "Idle", w, h);
        DropZone::new("Drop to group").draw(r, list, &s);
        let r = flow.cell(list, "Active (drag over)", w, h);
        DropZone::new("Drop to group")
            .active(true)
            .draw(r, list, &s);
        let r = flow.cell(list, "Wide, over content", 260.0, h);
        Placeholder::text(4).draw(r.inset(6.0), list, &s);
        DropZone::new("Drop textures here to import them")
            .active(true)
            .draw(r, list, &s);
    }

    flow.section(
        list,
        Category::Forms,
        "FieldLabel",
        "mono caps above the well · optional readout",
    );
    {
        let label_h = FieldLabel::height(list, &s);
        let r = flow.cell(list, "Label", 160.0, label_h);
        FieldLabel::new("Albedo").draw(list, &s, r.x, r.y, r.width);
        let r = flow.cell(list, "With readout", 160.0, label_h);
        FieldLabel::new("Roughness")
            .value("0.42")
            .draw(list, &s, r.x, r.y, r.width);
        // Above its field, as it's used.
        let r = flow.cell(list, "Over a slider", 180.0, label_h + 4.0 + 16.0);
        let line = FieldLabel::new("Metallic")
            .value("0.80")
            .draw(list, &s, r.x, r.y, r.width);
        let slider_r = Rect::new(r.x, line.bottom() + 4.0, r.width, 16.0);
        let mut capture = DragCapture::default();
        Slider::new(0.0, 1.0).draw(
            0.8,
            0,
            &mut capture,
            slider_r,
            &mut ctx(list, focus, theme, input),
        );
    }

    flow.section(
        list,
        Category::Layout,
        "Panel",
        "card on the app ground · mono caption",
    );
    {
        let r = flow.cell(list, "Captioned, with aside", 220.0, 110.0);
        let body = Panel::new().title("Physics").aside("3").draw(r, list, &s);
        for (i, (name, value)) in [("Mass", "72 kg"), ("Drag", "0.05"), ("Bounce", "0.3")]
            .into_iter()
            .enumerate()
        {
            let y = body.y + i as f32 * 20.0;
            list.text(s.sans_block(name, body.x, y, TextSize::Row, Ink::Row));
            let v = s.mono_block(value, 0.0, y, TextSize::Dense, Ink::Second);
            let vw = list.measure_block(&v).0;
            list.text(TextBlock {
                x: body.right() - vw,
                ..v
            });
        }
        let r = flow.cell(list, "No caption", 160.0, 110.0);
        let body = Panel::new().draw(r, list, &s);
        Placeholder::text(3).draw(body, list, &s);
    }

    flow.section(
        list,
        Category::Layout,
        "Sheet",
        "raised surface · header, body, footer keys",
    );
    {
        use wgpu_gameui::Tone;
        let keys = [
            SheetAction::new("Cancel"),
            SheetAction::new("Export").tone(Tone::Accent),
        ];
        let sheet = Sheet::new()
            .title("Export level")
            .description("Bakes lighting and packs every asset the level uses.")
            .body(46.0)
            .meta("~38 MB")
            .actions(&keys)
            .width(300.0);
        let h = sheet.height(300.0, list, &s);
        let r = sheet_cell(flow, list, &s, "Body and meta", 300.0, h);
        sheet.draw_with(r, &mut ctx(list, focus, theme, input), |_, body, ctx| {
            let s = ctx.styles();
            let label = FieldLabel::new("Target").value("PC · x64").draw(
                ctx.draw_list,
                &s,
                body.x,
                body.y,
                body.width,
            );
            let rest = Rect::new(
                body.x,
                label.bottom() + 6.0,
                body.width,
                body.bottom() - label.bottom() - 6.0,
            );
            Placeholder::text(2).draw(rest, ctx.draw_list, &s);
        });

        let keys = [
            SheetAction::new("Don't save").leading(true),
            SheetAction::new("Cancel"),
            SheetAction::new("Save").tone(Tone::Accent),
        ];
        let sheet = Sheet::new()
            .tone(Severity::Warning)
            .title("Unsaved changes")
            .description("city_block_07 has edits that haven't been saved.")
            .actions(&keys)
            .width(320.0);
        let h = sheet.height(320.0, list, &s);
        let r = sheet_cell(flow, list, &s, "Tone, leading key", 320.0, h);
        sheet.draw(r, &mut ctx(list, focus, theme, input));
    }

    flow.section(
        list,
        Category::Layout,
        "Modal",
        "sheet over a dimmed backdrop",
    );
    {
        let r = flow.cell(list, "Over a scene", 380.0, 230.0);
        dialog_stage(list, &s, r, "Level view");
        let keys = [
            SheetAction::new("Keep editing"),
            SheetAction::new("Discard").tone(wgpu_gameui::Tone::Danger),
        ];
        let mut state = ModalState::new();
        state.open();
        let mut modal_focus = FocusState::new();
        Modal::new()
            .tone(Severity::Warning)
            .title("Discard changes?")
            .message("Your terrain edits since the last save will be lost.")
            .actions(&keys)
            .focusable(900)
            .autofocus(None)
            .draw(
                r,
                &mut state,
                &mut ctx(list, &mut modal_focus, theme, input),
            );
    }
}

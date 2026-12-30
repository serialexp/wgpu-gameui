//! Rendering and layout machinery.

use super::*;

pub(super) fn engine_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    // ---- Instanced chrome (SDF rounded-rect) ------------------------
    // Every `Button` already routes its background+border through the
    // instanced `chrome_rect` path; this section makes the batching
    // explicit (a strip of same-shape buttons collapses to one base mesh +
    // N instances) and shows rotated chrome staying one smooth instance.
    flow.section(
        list,
        Category::Engine,
        "InstancedChrome",
        "SDF rounded-rect batching",
    );

    for i in 0..6 {
        let r = flow.cell(list, "", 70.0, 30.0);
        Button::new(format!("#{i}")).draw(r, &mut ctx(list, focus, theme, input));
    }

    // Rotated chrome: the instance carries the whole transform and the
    // shader rotates it, so edges stay anti-aliased and the gradient stays
    // inside the rounded corners. The cell fits the rotated bounds.
    let (angle, size) = (0.18, [80.0, 40.0]);
    let bounds = rotated_bounds(size, angle);
    let r = flow.cell(list, "Rotated, gradient", bounds[0], bounds[1]);
    list.push_transform();
    list.translate(r.x + r.width / 2.0, r.y + r.height / 2.0);
    list.rotate(angle);
    list.chrome_rect_gradient(
        Rect::new(-size[0] / 2.0, -size[1] / 2.0, size[0], size[1]),
        8.0,
        2.0,
        [0.40, 0.65, 0.45, 1.0],
        [0.20, 0.42, 0.26, 1.0],
        [0.80, 0.90, 0.80, 1.0],
    );
    list.pop_transform();

    // ---- Hit zone (draw-free sensor) --------------------------------
    // `HitZone` draws NOTHING — it only senses pointer interaction over a
    // rect (Teardown's UiMakeInteractive), for sensors over things the UI
    // didn't draw (3D viewports, world-projected regions). The gallery
    // can't show "nothing", so each cell paints its own outline + a caption
    // reporting the state `HitZone::test` returns for a synthetic pointer.
    flow.section(list, Category::Engine, "HitZone", "invisible sensor");

    // Idle: pointer parked far away → not hovered.
    let r = flow.cell(list, "Idle (no pointer)", 150.0, 44.0);
    {
        let away = InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        let out = HitZone::new().test(r, &away);
        list.rounded_rect_outline(r, 4.0, 1.5, [0.40, 0.45, 0.55, 1.0]);
        list.text(
            TextBlock::new(
                if out.hovered { "hovered" } else { "idle" },
                r.x + 10.0,
                r.y + 14.0,
            )
            .with_size(12.0)
            .with_color(150, 160, 180),
        );
    }

    // Hovered + clicked: synthetic pointer at the cell centre with a click.
    let r = flow.cell(list, "Hovered + click", 150.0, 44.0);
    {
        let over = InputState {
            mouse_x: r.x + r.width / 2.0,
            mouse_y: r.y + r.height / 2.0,
            mouse_down: true,
            mouse_clicked: true,
            ..InputState::default()
        };
        let out = HitZone::new().test(r, &over);
        // Highlight to reflect the sensed hover (the widget itself draws
        // none of this — the gallery does, from the returned state).
        let glow = if out.hovered {
            [0.20, 0.55, 0.95, 0.18]
        } else {
            [0.0, 0.0, 0.0, 0.0]
        };
        list.rounded_rect(r, 4.0, glow);
        list.rounded_rect_outline(r, 4.0, 1.5, [0.35, 0.65, 1.0, 1.0]);
        let caption = if out.clicked {
            "hovered + clicked"
        } else if out.hovered {
            "hovered"
        } else {
            "idle"
        };
        list.text(
            TextBlock::new(caption, r.x + 10.0, r.y + 14.0)
                .with_size(12.0)
                .with_color(200, 215, 240),
        );
    }

    // --- Styling / overrides -------------------------------------------
    // Per-widget restyling with NO theme clone: a scoped `StyleOverlay`
    // layered over the theme via `DrawContext::with_style`, plus a custom
    // (mod-defined) key resolved by name.
    flow.section(
        list,
        Category::Engine,
        "Styling",
        "theme, overlay and custom keys",
    );

    // Baseline button — straight theme colors.
    let r = flow.cell(list, "Button (theme)", 120.0, 32.0);
    Button::new("Normal").draw(r, &mut ctx(list, focus, theme, input));

    // Same widget under an overlay — recolored fill/border/text only.
    let mut overlay = StyleOverlay::new();
    overlay
        .set_color(StyleKey::Button, [0.45, 0.12, 0.55, 1.0])
        .set_color(StyleKey::ButtonBorder, [0.85, 0.55, 0.95, 1.0])
        .set_color(StyleKey::Text, [1.0, 0.92, 1.0, 1.0]);
    let r = flow.cell(list, "Button (overlay)", 120.0, 32.0);
    {
        let mut octx =
            DrawContext::new(list, focus, theme, input, W as f32, 600.0).with_style(&overlay);
        Button::new("Restyled").draw(r, &mut octx);
    }

    // Custom key: a mod-defined style resolved through the overlay (a custom
    // widget can carry its own style with zero core changes). Swatch + name.
    let mut custom = StyleOverlay::new();
    let glow_key = StyleKey::custom("mywidget.glow");
    custom.set_color(glow_key, [0.20, 0.85, 0.65, 1.0]);
    let r = flow.cell(list, "Custom key", 170.0, 32.0);
    let resolver = StyleResolver::with_overlay(theme, &custom);
    let c = resolver.color_or(glow_key, [1.0, 0.0, 1.0, 1.0]);
    list.rounded_rect(Rect::new(r.x, r.y, 28.0, 28.0), 6.0, c);
    list.text(
        TextBlock::new("mywidget.glow", r.x + 36.0, r.y + 8.0)
            .with_size(12.0)
            .with_color(200, 210, 230),
    );

    // --- Layout primitives (weighted + flow) ---------------------------
    // The declarative layout engine (`wgpu_gameui::layout`), not widgets:
    // a weighted `HStack` Fill split and the wrapping `Flow` grid. Each
    // computed `Rect` is painted as a plain rounded rect so the split ratios
    // and the row-wrapping are eyeballable.
    flow.section(
        list,
        Category::Engine,
        "Layout",
        "weighted HStack + Flow grid",
    );

    // Weighted HStack — remaining width split 2:1:1 across three Fill cells.
    {
        let r = flow.cell(list, "HStack weight 2:1:1", 300.0, 36.0);
        let split = HStack::new(6.0)
            .child_fill(0.0)
            .weight(2.0)
            .child_fill(0.0)
            .weight(1.0)
            .child_fill(0.0)
            .weight(1.0);
        let res = split.layout(r);
        let colors = [
            [0.30, 0.50, 0.90, 1.0],
            [0.30, 0.75, 0.55, 1.0],
            [0.85, 0.55, 0.30, 1.0],
        ];
        for (i, c) in colors.iter().enumerate() {
            list.rounded_rect(res.get(i + 1), 4.0, *c);
        }
    }

    // Flow grid — nine uniform 40px tiles wrapping within a fixed width.
    {
        let grid_w = 200.0;
        let mut grid = LayoutFlow::new(8.0);
        for _ in 0..9 {
            grid = grid.item(40.0, 40.0);
        }
        let grid_h = grid.measure_height(grid_w);
        let r = flow.cell(list, "Flow grid (wraps)", grid_w, grid_h);
        let res = grid.layout(r);
        for (i, rc) in res.children().enumerate() {
            let t = i as f32 / 8.0;
            list.rounded_rect(rc, 6.0, [0.25 + 0.5 * t, 0.45, 0.85 - 0.4 * t, 1.0]);
        }
    }

    // Main-axis justification (justify-content) — the same three fixed-size
    // cells distributed six ways across a fixed-width track, so the spacing
    // policies are eyeballable stacked vertically.
    flow.section(list, Category::Engine, "Justify", "main-axis distribution");
    for (label, mode) in [
        ("Start", MainAlign::Start),
        ("Center", MainAlign::Center),
        ("End", MainAlign::End),
        ("SpaceBetween", MainAlign::SpaceBetween),
        ("SpaceAround", MainAlign::SpaceAround),
        ("SpaceEvenly", MainAlign::SpaceEvenly),
    ] {
        let track_w = 300.0;
        let r = flow.cell(list, label, track_w, 28.0);
        // Faint track backing so empty space reads as "the container".
        list.rounded_rect(r, 4.0, [0.16, 0.16, 0.20, 1.0]);
        let row = HStack::new(0.0)
            .justify(mode)
            .child(44.0, 24.0)
            .child(44.0, 24.0)
            .child(44.0, 24.0);
        let res = row.layout(r);
        for rc in res.children() {
            list.rounded_rect(rc, 4.0, [0.30, 0.55, 0.90, 1.0]);
        }
    }

    // --- Separators / dividers -----------------------------------------
    // Thin rules, centered in their cell. Defaults pull thickness from the
    // theme border width and color from the panel-border; the third row
    // overrides both. The vertical demo splits a cell into two columns.
    flow.section(list, Category::Layout, "Separator", "");
    {
        let style = StyleResolver::new(theme);

        // Plain horizontal rule (theme defaults), centered in a tall cell.
        let r = flow.cell(list, "horizontal", 200.0, 20.0);
        Separator::horizontal().draw(r, list, &style);

        // Inset horizontal rule between two faux text lines.
        let r = flow.cell(list, "inset 16px", 200.0, 40.0);
        list.text(TextBlock::new("above", r.x, r.y).with_size(13.0));
        Separator::horizontal().with_inset(16.0).draw(
            Rect::new(r.x, r.y + 18.0, r.width, 4.0),
            list,
            &style,
        );
        list.text(TextBlock::new("below", r.x, r.y + 24.0).with_size(13.0));

        // Thick accent rule (overridden thickness + color).
        let r = flow.cell(list, "thick accent", 200.0, 20.0);
        Separator::horizontal()
            .with_thickness(4.0)
            .with_color(theme.accent)
            .draw(r, list, &style);

        // Vertical divider splitting a cell into two columns.
        let r = flow.cell(list, "vertical", 120.0, 48.0);
        list.text(TextBlock::new("L", r.x + 16.0, r.y + 16.0).with_size(13.0));
        Separator::vertical().with_inset(6.0).draw(
            Rect::new(r.x + r.width * 0.5 - 2.0, r.y, 4.0, r.height),
            list,
            &style,
        );
        list.text(TextBlock::new("R", r.x + r.width - 28.0, r.y + 16.0).with_size(13.0));
    }

    // --- Splitter ------------------------------------------------------
    flow.section(
        list,
        Category::Layout,
        "Splitter",
        "Forge dark chrome states",
    );
    {
        // Vertical idle / hover / captured-drag states plus the rotated
        // horizontal variant. The pointer leaves the dragging strip to
        // exercise capture-persistent feedback in the static gallery.
        for (index, label) in ["Vertical idle", "Vertical hover", "Vertical dragging"]
            .iter()
            .enumerate()
        {
            let r = flow.cell(list, label, 72.0, 80.0);
            let strip = Rect::new(r.x + 33.0, r.y, 6.0, r.height);
            let mut splitter_input = InputState::default();
            let mut capture = DragCapture::new();
            if index == 1 {
                splitter_input.mouse_x = strip.x + 3.0;
                splitter_input.mouse_y = strip.y + 40.0;
            } else if index == 2 {
                capture.try_begin(0x5A10 + index as u64);
                splitter_input.mouse_x = strip.right() + 20.0;
                splitter_input.mouse_y = strip.y + 40.0;
                splitter_input.mouse_down = true;
                splitter_input.is_dragging = true;
            }
            let mut sctx = DrawContext::new(list, focus, theme, &splitter_input, W as f32, 600.0);
            Splitter::vertical(6.0).draw(0x5A10 + index as u64, &mut capture, strip, &mut sctx);
        }

        let r = flow.cell(list, "Horizontal idle", 80.0, 72.0);
        let strip = Rect::new(r.x, r.y + 33.0, r.width, 6.0);
        let mut capture = DragCapture::new();
        let splitter_input = InputState::default();
        let mut sctx = DrawContext::new(list, focus, theme, &splitter_input, W as f32, 600.0);
        Splitter::horizontal(6.0).draw(0x5A20, &mut capture, strip, &mut sctx);
    }

    // --- Color picker --------------------------------------------------
    // SV square (white→hue across, →black down) + vertical hue spectrum,
    // optionally an alpha bar (checkerboard under an opaque→transparent
    // fade). Cursors sit at the fixed sample colors below.
    flow.section(list, Category::Editors, "ColorPicker", "");
    {
        let mut cap = DragCapture::new();

        // HSV only — a warm orange.
        let r = flow.cell(list, "HSV (no alpha)", 220.0, 120.0);
        {
            let mut c = ctx(list, focus, theme, input);
            ColorPicker::new().draw(Hsva::opaque(28.0, 0.85, 0.95), 900, &mut cap, r, &mut c);
        }

        // HSVA — a half-transparent teal, showing the alpha bar.
        let r = flow.cell(list, "HSVA (alpha bar)", 248.0, 120.0);
        {
            let mut c = ctx(list, focus, theme, input);
            ColorPicker::new().with_alpha(true).draw(
                Hsva::new(175.0, 0.7, 0.8, 0.5),
                901,
                &mut cap,
                r,
                &mut c,
            );
        }
    }

    // --- Gradients -----------------------------------------------------
    // Linear (horizontal / vertical / arbitrary angle) and radial fills,
    // built straight on the DrawList's per-vertex color path.
    flow.section(list, Category::Engine, "Gradients", "");
    {
        let h = 80.0;
        let r = flow.cell(list, "Horizontal", 150.0, h);
        list.horizontal_gradient(r, [0.95, 0.30, 0.35, 1.0], [0.20, 0.45, 0.95, 1.0]);

        let r = flow.cell(list, "Vertical", 150.0, h);
        list.vertical_gradient(r, [0.26, 0.72, 0.42, 1.0], [0.09, 0.10, 0.13, 1.0]);

        let r = flow.cell(list, "Linear 135°", 150.0, h);
        list.linear_gradient(
            r,
            [0.95, 0.70, 0.20, 1.0],
            [0.55, 0.20, 0.75, 1.0],
            wgpu_gameui::GradientAxis::Angle(135.0),
        );

        // The chrome path: rounded and bordered, at a CSS angle.
        let r = flow.cell(list, "Rounded 45°", 150.0, h);
        list.paint_quad(
            r,
            wgpu_gameui::QuadStyle {
                background: wgpu_gameui::Background::LinearGradient {
                    start: [0.20, 0.45, 0.95, 1.0],
                    end: [0.26, 0.72, 0.42, 1.0],
                    axis: wgpu_gameui::GradientAxis::Angle(45.0),
                },
                border_widths: wgpu_gameui::EdgeWidths::uniform(1.0),
                border_color: [1.0, 1.0, 1.0, 0.25],
                corner_radii: wgpu_gameui::CornerRadii::uniform(14.0),
            },
        );

        let r = flow.cell(list, "Radial", 150.0, h);
        list.radial_gradient(r, [1.0, 1.0, 1.0, 1.0], [0.09, 0.10, 0.13, 1.0], 64);
    }

    // --- Contextual measured layout ------------------------------------
    // Text and button are measured once under the active style/font, then a
    // reusable plain-data HStack aligns their first baselines. Each arranged
    // body is drawn once through `draw_in_rect`.
    flow.section(
        list,
        Category::Engine,
        "MeasuredLayout",
        "contextual measured layout",
    );
    {
        let r = flow.cell(list, "Measured baseline row", 360.0, 54.0);
        let mut state = UiState::new();
        let mut layout = wgpu_gameui::layout::LayoutResult::default();
        let mut measured = MeasureBuffer::new();
        let mut ui = UiContext::interactive(list, input, &mut state, theme);
        let label = ui.measure(
            MeasureConstraints::UNBOUNDED,
            1.0,
            wgpu_gameui::WrapMode::None,
            |cx| cx.measure_text(cx.text_block("Player name")).measurement,
        );
        let save = ui.measure_text_button("Save", MeasureConstraints::UNBOUNDED, 1.0);
        measured.push(
            MeasuredChild::fit(label)
                .align(wgpu_gameui::layout::CrossAlign::Baseline)
                .id(1),
        );
        measured.push(
            MeasuredChild::fit(save)
                .align(wgpu_gameui::layout::CrossAlign::Baseline)
                .id(2),
        );
        measured
            .arrange_hstack_into(r, 12.0, 0.0, MainAlign::Start, &mut layout)
            .unwrap();
        ui.draw_in_rect_named(
            "MeasuredLabel",
            layout.get_by_id(1_u64).unwrap(),
            false,
            |ui| {
                ui.text("Player name");
            },
        );
        ui.draw_in_rect_named(
            "MeasuredSave",
            layout.get_by_id(2_u64).unwrap(),
            false,
            |ui| {
                ui.text_button("Save", Some(save.preferred[0]), Some(save.preferred[1]));
            },
        );
    }

    // --- Group / titled panel ------------------------------------------
    // A bordered container with a header strip; `draw` returns the inner
    // content rect, which we fill with a couple of child widgets.
    flow.section(list, Category::Layout, "Group", "titled panel");
    {
        let style = StyleResolver::new(theme);
        let r = flow.cell(list, "Group", 240.0, 130.0);
        let content = Group::new("Inventory").draw(r, list, &style);
        // Place children inside the returned content rect.
        Separator::horizontal().draw(
            Rect::new(content.x, content.y + 24.0, content.width, 2.0),
            list,
            &style,
        );
        list.text(
            TextBlock::new("12 items · 3.4 kg", content.x, content.y)
                .with_size(13.0)
                .with_color(190, 200, 220),
        );
        list.text(
            TextBlock::new("Capacity: 60%", content.x, content.y + 34.0)
                .with_size(13.0)
                .with_color(150, 160, 180),
        );
    }
}

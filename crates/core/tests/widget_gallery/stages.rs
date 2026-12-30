//! Backgrounds to draw a section on, and the viewport HUD's sections.

use super::*;

/// A stage for a modal to cover, like the Forge dialogs card: a viewport-blue
/// ground, its name in the corner, and a card of content, so the backdrop's
/// dimming shows.
pub(super) fn dialog_stage(list: &mut DrawList, s: &StyleResolver, r: Rect, name: &str) {
    list.paint_quad_background(
        r,
        wgpu_gameui::Background::LinearGradient {
            start: [0.17, 0.35, 0.4, 1.0],
            end: [0.05, 0.11, 0.14, 1.0],
            axis: wgpu_gameui::GradientAxis::Vertical,
        },
        wgpu_gameui::CornerRadii::uniform(2.0),
    );
    list.text(
        s.mono_block(
            name.to_uppercase(),
            r.x + 9.0,
            r.y + 7.0,
            TextSize::Caption,
            Ink::Glyph,
        )
        .with_color_f32([1.0, 1.0, 1.0, 0.45]),
    );
    let card = Rect::new(r.x + 12.0, r.y + 26.0, (r.width * 0.45).round(), 70.0);
    let body = Panel::new().padding(10.0).draw(card, list, s);
    Placeholder::text(3).draw(body, list, s);
}

/// A stand-in 3D scene for viewport overlays to float over, like the Forge
/// viewport card: a sky-to-floor gradient with a faint ground grid, so the
/// HUD glass reads against unknown pixels.
pub(super) fn viewport_stage(list: &mut DrawList, r: Rect) {
    list.paint_quad_background(
        r,
        wgpu_gameui::Background::LinearGradient {
            start: [0.2, 0.27, 0.32, 1.0],
            end: [0.07, 0.09, 0.1, 1.0],
            axis: wgpu_gameui::GradientAxis::Vertical,
        },
        wgpu_gameui::CornerRadii::uniform(2.0),
    );
    let horizon = r.y + r.height * 0.45;
    let grid = [1.0, 1.0, 1.0, 0.05];
    let mut y = horizon;
    let mut step = 4.0;
    while y < r.bottom() {
        list.quad(r.x, y, r.width, 1.0, grid);
        y += step;
        step *= 1.45;
    }
    let cx = r.x + r.width * 0.5;
    list.push_clip(r);
    for i in -3..=3 {
        let x = cx + i as f32 * r.width * 0.16;
        list.line(
            [cx + i as f32 * r.width * 0.03, horizon],
            [x, r.bottom()],
            1.0,
            grid,
        );
    }
    list.pop_clip();
}

/// Shading modes for the HUD select previews.
pub(super) const HUD_SHADING: &[HudOption<'static>] = &[
    HudOption::new("Lit").shortcut("Alt 1"),
    HudOption::new("Unlit").shortcut("Alt 2"),
    HudOption::new("Wireframe").shortcut("Alt 3"),
    HudOption::new("Lightmap density").short("Density"),
    HudOption::new("Path traced").disabled("Needs a ray-tracing GPU"),
];
/// Grid sizes for the HUD select previews.
pub(super) const HUD_GRID: &[HudOption<'static>] = &[
    HudOption::new("0.25 m"),
    HudOption::new("1 m"),
    HudOption::new("4 m"),
];

/// The viewport HUD sections: bars over a stand-in scene, then the key,
/// separator and select on their own. Seeds one select's sheet open in
/// `hud`; the caller draws it on its layer after the base content.
pub(super) fn hud_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
    hud: &mut HudState,
) {
    let s = StyleResolver::new(theme);

    flow.section(
        list,
        Category::Viewport,
        "HudBar",
        "over a scene, top + left rail",
    );
    {
        let r = flow.cell(list, "Viewport corner bars", 420.0, 200.0);
        viewport_stage(list, r);
        let top = [
            HudItem::Select(HudSelect::new(HUD_SHADING, 0).caption("View")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("#").on(true)),
            HudItem::Select(HudSelect::new(HUD_GRID, 1).caption("Grid")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("Snap")),
        ];
        let rail = [
            HudItem::Key(HudKey::new("Q").on(true)),
            HudItem::Key(HudKey::new("W")),
            HudItem::Key(HudKey::new("E")),
            HudItem::Key(HudKey::new("R")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("F")),
        ];
        let mut dctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        HudBar::new(1, &top).draw([r.x + 8.0, r.y + 8.0], hud, &mut dctx);
        let fps = [HudItem::Key(HudKey::new("62 fps").mono())];
        let bar = HudBar::new(3, &fps);
        let [w, _] = bar.size(dctx.draw_list, &s);
        bar.draw([r.right() - 8.0 - w, r.y + 8.0], hud, &mut dctx);
        HudBar::new(2, &rail)
            .vertical()
            .draw([r.x + 8.0, r.y + 44.0], hud, &mut dctx);
    }

    flow.section(
        list,
        Category::Viewport,
        "HudKey",
        "off / on / mono / disabled",
    );
    for (index, (label, key)) in [
        ("Off", HudKey::new("#")),
        ("On (latched)", HudKey::new("#").on(true)),
        ("Text", HudKey::new("Snap")),
        ("Text, on", HudKey::new("Snap").on(true)),
        ("Mono", HudKey::new("1.0 m").mono()),
        ("Disabled", HudKey::new("Bake").enabled(false)),
    ]
    .into_iter()
    .enumerate()
    {
        let items = [HudItem::Key(key)];
        let bar = HudBar::new(10 + index as u64, &items);
        let [w, h] = bar.size(list, &s);
        let r = flow.cell(list, label, w + 16.0, h + 16.0);
        viewport_stage(list, r);
        bar.draw(
            [r.x + 8.0, r.y + 8.0],
            hud,
            &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
        );
    }

    flow.section(list, Category::Viewport, "HudSep", "horizontal / vertical");
    {
        let keys = [
            HudItem::Key(HudKey::new("A")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("B")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("C")),
        ];
        for (index, vertical) in [false, true].into_iter().enumerate() {
            let mut bar = HudBar::new(20 + index as u64, &keys);
            if vertical {
                bar = bar.vertical();
            }
            let [w, h] = bar.size(list, &s);
            let label = if vertical { "Vertical" } else { "Horizontal" };
            let r = flow.cell(list, label, w + 16.0, h + 16.0);
            viewport_stage(list, r);
            bar.draw(
                [r.x + 8.0, r.y + 8.0],
                hud,
                &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
            );
        }
    }

    flow.section(
        list,
        Category::Viewport,
        "HudSelect",
        "closed / caption / short / open",
    );
    for (index, (label, select)) in [
        ("Closed", HudSelect::new(HUD_SHADING, 0)),
        ("Caption", HudSelect::new(HUD_GRID, 1).caption("Grid")),
        ("Short label", HudSelect::new(HUD_SHADING, 3)),
        ("Open", HudSelect::new(HUD_SHADING, 2).caption("View")),
    ]
    .into_iter()
    .enumerate()
    {
        let items = [HudItem::Select(select)];
        let id = 30 + index as u64;
        let bar = HudBar::new(id, &items);
        let [w, h] = bar.size(list, &s);
        let open = label == "Open";
        let r = flow.cell(list, label, w.max(160.0) + 16.0, h + 16.0);
        viewport_stage(list, r);
        let origin = [r.x + 8.0, r.y + 8.0];
        if open {
            let key = Rect::new(origin[0] + 2.0, origin[1] + 2.0, w - 4.0, h - 4.0);
            hud.open_for_test(id, 0, &select, key);
            // The sheet floats on a layer drawn later; keep its footprint
            // inside the section.
            flow.reserve(h + 16.0 + 150.0);
        }
        bar.draw(
            origin,
            hud,
            &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
        );
    }
}

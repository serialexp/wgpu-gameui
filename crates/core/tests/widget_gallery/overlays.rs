//! Selection and measurement over a viewport, and samples other sections show.

use super::*;

pub(super) fn viewport_overlay_sections(flow: &mut Flow, list: &mut DrawList, theme: &Theme) {
    let s = StyleResolver::new(theme);

    flow.section(
        list,
        Category::Viewport,
        "TransformReadout",
        "axis / plane / rotate / scale / typed",
    );
    let readouts: [(&str, TransformReadout); 5] = [
        (
            "Move on X, snapped",
            TransformReadout::new(GizmoHandle::X, GizmoValue::Translate([1.5, 0.0, 0.0]))
                .snap(Some("0.5 m")),
        ),
        (
            "Move on the XZ plane",
            TransformReadout::new(GizmoHandle::XZ, GizmoValue::Translate([0.84, 0.0, -2.1])),
        ),
        (
            "Rotate about Y",
            TransformReadout::new(GizmoHandle::Y, GizmoValue::Rotate(-45.0)).precision(1),
        ),
        (
            "Uniform scale",
            TransformReadout::new(GizmoHandle::Uniform, GizmoValue::Scale([1.25; 3])),
        ),
        (
            "Typing a value",
            TransformReadout::new(GizmoHandle::Z, GizmoValue::Translate([0.0, 0.0, 0.4]))
                .typed(Some("2.5")),
        ),
    ];
    for (label, readout) in readouts {
        let [w, h] = readout.size(list, &s);
        let r = flow.cell(list, label, w + 30.0, h + 28.0);
        viewport_stage(list, r);
        // The pointer the readout trails, with a crosshair to show it.
        let pointer = [r.x + 6.0, r.y + 6.0];
        list.line(
            [pointer[0] - 4.0, pointer[1]],
            [pointer[0] + 4.0, pointer[1]],
            1.0,
            [1.0; 4],
        );
        list.line(
            [pointer[0], pointer[1] - 4.0],
            [pointer[0], pointer[1] + 4.0],
            1.0,
            [1.0; 4],
        );
        readout.draw(list, &s, pointer, r);
    }

    flow.section(
        list,
        Category::Viewport,
        "SelectionMarquee",
        "replace / add / subtract",
    );
    // (label, drag start, pointer, mode, objects inside), in cell coordinates.
    for (label, from, to, mode, count) in [
        (
            "Replace, 4 objects",
            [20.0, 16.0],
            [150.0, 86.0],
            MarqueeMode::Replace,
            4,
        ),
        (
            "Add (⇧), dragged up-left",
            [210.0, 104.0],
            [86.0, 34.0],
            MarqueeMode::Add,
            1,
        ),
        (
            "Subtract (Ctrl)",
            [20.0, 16.0],
            [150.0, 86.0],
            MarqueeMode::Subtract,
            2,
        ),
    ] {
        let r = flow.cell(list, label, 240.0, 120.0);
        viewport_stage(list, r);
        let at = |p: [f32; 2]| [p[0] + r.x, p[1] + r.y];
        SelectionMarquee::new(at(from), at(to))
            .mode(mode)
            .count(count)
            .draw(list, &s);
    }

    flow.section(
        list,
        Category::Viewport,
        "MeasureLine",
        "free / snapped ends",
    );
    for (label, a, b, text, snapped) in [
        (
            "Free ends",
            [20.0, 90.0],
            [220.0, 30.0],
            "6.32 m",
            [false, false],
        ),
        (
            "Snapped ends",
            [30.0, 30.0],
            [210.0, 100.0],
            "4.25 m",
            [true, true],
        ),
        (
            "One end snapped",
            [24.0, 60.0],
            [216.0, 60.0],
            "12.00 m",
            [true, false],
        ),
    ] {
        let r = flow.cell(list, label, 240.0, 120.0);
        viewport_stage(list, r);
        MeasureLine::new([r.x + a[0], r.y + a[1]], [r.x + b[0], r.y + b[1]])
            .label(text)
            .snapped(snapped[0], snapped[1])
            .draw(list, &s);
    }

    flow.section(
        list,
        Category::Viewport,
        "ViewportStats",
        "in budget / over budget",
    );
    let calm = [
        StatRow::text("Frame", "8.4 ms"),
        StatRow::number("Draw calls", 1840.0).budget(4000.0),
        StatRow::number("Tris", 642_118.0).budget(1_000_000.0),
        StatRow::text("Selected", "3 objects"),
    ];
    let busy = [
        StatRow::text("Frame", "21.7 ms").warn(true),
        StatRow::number("Draw calls", 5212.0).budget(4000.0),
        StatRow::number("Tris", 1_204_330.0).budget(1_000_000.0),
        StatRow::number("Lights", 6.0).budget(8.0),
    ];
    for (label, stats) in [
        ("In budget", ViewportStats::new(&calm)),
        (
            "Over budget, titled",
            ViewportStats::new(&busy).title("Scene"),
        ),
    ] {
        let [w, h] = stats.size(list, &s);
        let r = flow.cell(list, label, w + 24.0, h + 24.0);
        viewport_stage(list, r);
        stats.draw(list, &s, [r.x + 12.0, r.y + 12.0]);
    }
}

/// Reserve a cell for a free-standing `w`×`h` sheet that takes in its drop
/// shadow, so the shadow doesn't fall on the neighbouring cells; returns the
/// sheet's rect inside the cell.
pub(super) fn sheet_cell(
    flow: &mut Flow,
    list: &mut DrawList,
    s: &StyleResolver,
    label: &str,
    w: f32,
    h: f32,
) -> Rect {
    shadowed_cell(flow, list, &s.sheet().shadows, label, w, h)
}

/// Reserve a cell for a free-standing `w`×`h` surface casting `shadows`,
/// taking the shadows in so they don't fall on the neighbouring cells;
/// returns the surface's rect inside the cell.
pub(super) fn shadowed_cell(
    flow: &mut Flow,
    list: &mut DrawList,
    shadows: &[wgpu_gameui::BoxShadow],
    label: &str,
    w: f32,
    h: f32,
) -> Rect {
    let surface = Rect::new(0.0, 0.0, w, h);
    let ink = shadows
        .iter()
        .fold(surface, |area, shadow| area.union(shadow.ink_rect(surface)));
    let cell = flow.cell(list, label, ink.width, ink.height);
    Rect::new(cell.x - ink.x, cell.y - ink.y, w, h)
}

/// Forge's inspector card content: Transform, Material and Physics groups
/// for a bridge, or for three bridges at once when `mixed`.
pub(super) fn inspector_body(mixed: bool) -> impl Fn(&mut PropertyStack, &mut DrawContext) {
    move |body, ctx| {
        let mut scrub = PropertyScrub::new();
        let mut capture = DragCapture::default();
        let mut open = true;
        let summary = |one| if mixed { "—" } else { one };
        PropertyGroup::new("Transform")
            .summary(summary("3"))
            .draw_in(body, &mut open, ctx, |rows, ctx| {
                for (i, (axis, v)) in [("X", 12.4), ("Y", 0.0), ("Z", -3.25)]
                    .into_iter()
                    .enumerate()
                {
                    PropertyRow::new(axis)
                        .label_width(11.0)
                        .unit("m")
                        .mixed(mixed)
                        .draw(700 + i as u64, rows.row(), v, &mut scrub, &mut capture, ctx);
                }
            });
        let mut open = true;
        PropertyGroup::new("Material")
            .summary(summary("lit · 0.42"))
            .draw_in(body, &mut open, ctx, |rows, ctx| {
                let s = ctx.styles();
                let file = FileRef {
                    name: "brick_wall_02.ktx2",
                    meta: "2048 × 2048 · BC7 · 4.1 MB",
                };
                let h = FileField::height(ctx.draw_list, &s);
                FileField::new("Albedo")
                    .file((!mixed).then_some(file))
                    .mixed(mixed)
                    .mixed_count(3)
                    .draw(rows.take(h), ctx);
                let slot = PropertyRow::new("Rough").draw_slot(rows.row(), ctx);
                let slider = Rect::new(
                    slot.x,
                    slot.y + (slot.height - 16.0) * 0.5,
                    slot.width,
                    16.0,
                );
                Slider::new(0.0, 1.0)
                    .mixed(mixed)
                    .draw(0.42, 710, &mut capture, slider, ctx);
                let slot = PropertyRow::new("Shadow").draw_slot(rows.row(), ctx);
                let check = Rect::new(
                    slot.x,
                    slot.y + (slot.height - 20.0) * 0.5,
                    slot.width,
                    20.0,
                );
                Checkbox::new().mixed(mixed).draw(true, "Cast", check, ctx);
            });
        let mut open = true;
        PropertyGroup::new("Physics")
            .summary(summary("72 kg"))
            .draw_in(body, &mut open, ctx, |rows, ctx| {
                PropertyRow::new("Mass")
                    .unit("kg")
                    .step(1.0)
                    .precision(1)
                    .mixed(mixed)
                    .draw(720, rows.row(), 72.0, &mut scrub, &mut capture, ctx);
            });
    }
}

/// A small disk for the FileDialog gallery cells.
pub(super) struct GalleryDisk {
    folders: Vec<(Vec<String>, Vec<FileEntry>)>,
}

impl FileSource for GalleryDisk {
    fn list(&mut self, path: &[String]) -> Listing<'_> {
        match self.folders.iter().find(|(p, _)| p == path) {
            Some((_, entries)) => Listing::Entries {
                entries,
                generation: 0,
            },
            None => Listing::Failed("No such folder"),
        }
    }
}

pub(super) fn gallery_disk() -> GalleryDisk {
    const DAY: i64 = 86_400;
    let now = 1_791_468_120;
    let folder = |name: &str, age: i64, count: u64| FileEntry {
        modified: Some(now - age),
        count: Some(count),
        ..FileEntry::folder(name)
    };
    let file = |name: &str, age: i64, size: u64| FileEntry {
        modified: Some(now - age),
        size: Some(size),
        hidden: name.starts_with('.'),
        ..FileEntry::file(name)
    };
    let projects = vec![
        folder("assets", 2 * 3_600, 14),
        folder("city-builder", 3 * DAY, 9),
        folder("forge-editor", 3_600, 22),
        folder("level-tools", 40 * DAY, 6),
        folder("shaders", 400 * DAY, 31),
        file("notes.md", 5 * DAY, 2_310),
        file(".DS_Store", DAY, 6_148),
    ];
    let assets = vec![
        folder("audio", 6 * DAY, 18),
        folder("textures", 2 * DAY, 64),
        file("city_block_07.lvl", 3_600, 482_113),
        file("city_block_08.lvl", 2 * DAY, 391_870),
        file("lamp_post.prefab", 9 * DAY, 12_004),
        file("terrain.png", 4 * 3_600, 2_402_331),
        file("water_normal.png", 12 * DAY, 1_048_576),
        file("ambience.ogg", 30 * DAY, 3_811_002),
        file("readme.txt", 90 * DAY, 812),
    ];
    GalleryDisk {
        folders: vec![
            (
                Vec::new(),
                vec![folder("Projects", DAY, 5), folder("Downloads", DAY, 40)],
            ),
            (vec!["Projects".into()], projects),
            (vec!["Projects".into(), "assets".into()], assets),
        ],
    }
}

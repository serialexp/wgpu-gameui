//! Headless GPU parity test for the instanced nine-slice path.
//!
//! `DrawList::nine_slice` now rasterizes a panel from a single instanced draw:
//! one unit-quad base mesh + one `NineSliceInstance`, with the fragment shader
//! remapping local coords into the source UV via the classic nine-region
//! piecewise-linear map. This replaces re-tessellating 9 quads (54 verts) per
//! panel into the textured soup every frame.
//!
//! This test renders the same grid of panels two ways — once via the instanced
//! `nine_slice` path, once via 9 individually-cropped `image_cropped` quads
//! (which reproduce, region-for-region, what the old CPU tessellator emitted) —
//! reads both frames back, and asserts the images match within a tolerance.
//! They are not bit-exact: linear filtering at the region seams diverges a hair
//! between a single spanning quad and 9 abutting quads, so a small fraction of
//! pixels (the seams) may differ.
//!
//! GPU-only, like `widget_gallery` — run with:
//! ```
//! DISPLAY=:0 cargo test --test nine_slice_instancing -- --ignored
//! ```

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::{BLACK, SrgbTarget};
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{DrawList, Placement, write_png};

const W: u32 = 480;
const H: u32 = 320;

/// Sprite dimensions + nine-slice border (source px).
const SPRITE: u32 = 32;
const BORDER: u32 = 8;

/// A `SPRITE×SPRITE` sprite painted with 9 distinct colors, one per nine-slice
/// source region (corners / edges / center), so any UV-mapping error between the
/// two render paths shows up as a color mismatch rather than hiding in a flat
/// fill.
fn nine_region_sprite() -> Vec<u8> {
    // Region color per (row, col) in the 3×3 nine-slice grid.
    const COLORS: [[u8; 4]; 9] = [
        [220, 40, 40, 255],
        [40, 220, 40, 255],
        [40, 40, 220, 255],
        [220, 220, 40, 255],
        [220, 40, 220, 255],
        [40, 220, 220, 255],
        [255, 140, 0, 255],
        [140, 0, 255, 255],
        [120, 120, 120, 255],
    ];
    let b = BORDER;
    let s = SPRITE;
    let mut out = vec![0u8; (s * s * 4) as usize];
    for y in 0..s {
        let row = if y < b {
            0
        } else if y < s - b {
            1
        } else {
            2
        };
        for x in 0..s {
            let col = if x < b {
                0
            } else if x < s - b {
                1
            } else {
                2
            };
            let c = COLORS[row * 3 + col];
            let idx = ((y * s + x) * 4) as usize;
            out[idx..idx + 4].copy_from_slice(&c);
        }
    }
    out
}

/// Lay out a 3×3 grid of 120×80 panels (each comfortably larger than 2×border,
/// so no middle-region collapse).
fn panel_rects() -> Vec<Rect> {
    let mut rects = Vec::new();
    for row in 0..3 {
        for col in 0..3 {
            rects.push(Rect::new(
                20.0 + col as f32 * 150.0,
                20.0 + row as f32 * 100.0,
                120.0,
                80.0,
            ));
        }
    }
    rects
}

/// Emit the 9 cropped-image quads that reproduce the old CPU nine-slice
/// tessellation for one panel `r`.
fn reference_nine_slice(list: &mut DrawList, sprite: wgpu_gameui::render::SpriteId, r: Rect) {
    let b = BORDER as f32;
    let s = SPRITE as f32;
    // Screen-space region stops.
    let xs = [r.x, r.x + b, r.x + r.width - b, r.x + r.width];
    let ys = [r.y, r.y + b, r.y + r.height - b, r.y + r.height];
    // Normalized within-sprite UV stops.
    let us = [0.0, b / s, (s - b) / s, 1.0];
    let vs = [0.0, b / s, (s - b) / s, 1.0];

    for row in 0..3 {
        for col in 0..3 {
            let dest = Rect::new(
                xs[col],
                ys[row],
                xs[col + 1] - xs[col],
                ys[row + 1] - ys[row],
            );
            let src_uv = [us[col], vs[row], us[col + 1], vs[row + 1]];
            list.image_cropped(sprite, dest, src_uv, [1.0; 4]);
        }
    }
}

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn instanced_nine_slice_matches_immediate() {
    let mut target = SrgbTarget::new();
    let ui = &mut target.ui;

    let pixels = nine_region_sprite();
    // In a shared atlas, so the border math runs against a texture larger than
    // the sprite.
    let atlas = ui.create_atlas(1024);
    let sprite = ui
        .load_sprite_rgba8(
            "parity_frame",
            SPRITE,
            SPRITE,
            &pixels,
            Placement::Atlas(atlas),
        )
        .expect("load the frame sprite");
    let id = ui.register_nine_slice("parity_frame", sprite, [BORDER, BORDER, BORDER, BORDER]);

    let rects = panel_rects();

    // Instanced path.
    let mut instanced = target.draw_list();
    for r in &rects {
        instanced.nine_slice_id(id, r.x, r.y, r.width, r.height, [1.0; 4]);
    }

    // Reference path: 9 cropped image quads per panel.
    let mut immediate = target.draw_list();
    for r in &rects {
        reference_nine_slice(&mut immediate, sprite, *r);
    }

    let img_inst = target.capture(&instanced, (W, H), BLACK);
    let img_imm = target.capture(&immediate, (W, H), BLACK);

    // Persist for eyeballing.
    write_png("test_output/nine_slice_instanced.png", &img_inst, (W, H)).expect("save png");
    write_png("test_output/nine_slice_immediate.png", &img_imm, (W, H)).expect("save png");

    assert_eq!(img_inst.len(), img_imm.len());

    let mut differing = 0usize;
    let mut drawn = 0usize;
    for (a, b) in img_inst
        .as_chunks::<4>()
        .0
        .iter()
        .zip(img_imm.as_chunks::<4>().0.iter())
    {
        let da = (a[0] as i32 - b[0] as i32).abs()
            + (a[1] as i32 - b[1] as i32).abs()
            + (a[2] as i32 - b[2] as i32).abs();
        if da > 48 {
            differing += 1;
        }
        if a[0] as i32 + a[1] as i32 + a[2] as i32 > 30 {
            drawn += 1;
        }
    }
    let total = (W * H) as usize;
    assert!(drawn > total / 20, "too few pixels drawn ({drawn}/{total})");

    // Differences confined to the region seams (linear-filter divergence between
    // one spanning quad and 9 abutting quads): well under 6% of all pixels.
    let frac = differing as f64 / total as f64;
    assert!(
        frac < 0.06,
        "instanced vs immediate nine-slice differ in {:.2}% of pixels (>6%) — not just seams",
        frac * 100.0
    );
}

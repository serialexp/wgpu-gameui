//! Headless GPU golden-pixel test for the instanced SDF circle path.
//!
//! `DrawList::circle` / `circle_outline` rasterize a disc (or ring) from a
//! signed distance field in one instanced draw, instead of tessellating a
//! triangle fan into the colored soup. There is no axis-aligned soup reference
//! to diff against (the public primitives always instance under a translate-only
//! transform), so this is a *geometric* golden test: it renders a filled disc
//! and a ring and samples known points (center / inside / on-ring / outside) to
//! confirm the SDF produces a circle of the right radius and band.
//!
//! GPU-only, like `widget_gallery` — run with:
//! ```
//! DISPLAY=:0 cargo test --test circle_instancing -- --ignored
//! ```

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::{BLACK, SrgbTarget};
use wgpu_gameui::write_png;

const W: u32 = 240;
const H: u32 = 240;

/// Sample the RGB of one pixel.
fn px(img: &[u8], x: u32, y: u32) -> [u8; 3] {
    let i = ((y * W + x) * 4) as usize;
    [img[i], img[i + 1], img[i + 2]]
}

fn is_red(p: [u8; 3]) -> bool {
    p[0] > 180 && p[1] < 70 && p[2] < 70
}
fn is_green(p: [u8; 3]) -> bool {
    p[1] > 150 && p[0] < 70 && p[2] < 70
}
fn is_black(p: [u8; 3]) -> bool {
    p[0] < 30 && p[1] < 30 && p[2] < 30
}

const CX: f32 = 120.0;
const CY: f32 = 120.0;
const R: f32 = 60.0;
const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
const GREEN: [f32; 4] = [0.0, 1.0, 0.0, 1.0];

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn instanced_circle_fill_is_a_disc() {
    let mut target = SrgbTarget::new();

    let mut list = target.draw_list();
    list.circle((CX, CY), R, RED);
    let img = target.capture(&list, (W, H), BLACK);

    write_png("test_output/circle_fill.png", &img, (W, H)).expect("save png");

    // Center is filled.
    assert!(
        is_red(px(&img, CX as u32, CY as u32)),
        "center should be red"
    );
    // Well inside the radius is filled.
    assert!(
        is_red(px(&img, (CX + R * 0.5) as u32, CY as u32)),
        "inside radius should be red"
    );
    // Well outside the radius is background.
    assert!(
        is_black(px(&img, (CX + R + 12.0) as u32, CY as u32)),
        "outside radius should be background"
    );
    // The corner of the bounding box is outside the disc → background.
    assert!(
        is_black(px(&img, (CX + R - 2.0) as u32, (CY + R - 2.0) as u32)),
        "bounding-box corner should be background (disc, not square)"
    );
}

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn instanced_circle_outline_is_a_ring() {
    let mut target = SrgbTarget::new();

    let thickness = 10.0_f32;
    let mut list = target.draw_list();
    list.circle_outline((CX, CY), R, thickness, GREEN);
    let img = target.capture(&list, (W, H), BLACK);

    write_png("test_output/circle_outline.png", &img, (W, H)).expect("save png");

    // Center is hollow.
    assert!(
        is_black(px(&img, CX as u32, CY as u32)),
        "ring center should be background"
    );
    // On the ring (at radius R) is filled.
    assert!(
        is_green(px(&img, (CX + R) as u32, CY as u32)),
        "ring at radius should be green"
    );
    // Well inside the ring band is hollow.
    assert!(
        is_black(px(&img, (CX + R - thickness - 8.0) as u32, CY as u32)),
        "inside the band should be background"
    );
    // Well outside the ring band is hollow.
    assert!(
        is_black(px(&img, (CX + R + thickness) as u32, CY as u32)),
        "outside the band should be background"
    );
}

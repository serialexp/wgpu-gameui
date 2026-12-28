//! Headless offscreen render of MSDF text → PNG, for visual parity inspection.
//!
//! Ignored by default (needs a GPU adapter). Run with:
//! ```
//! cargo test -p wgpu-gameui --test msdf_render -- --ignored --nocapture
//! ```
//! Writes `test_output/msdf_render.png`. Eyeball it to confirm fill crispness and
//! glyph placement across sizes before declaring fill parity.

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::SrgbTarget;
use wgpu_gameui::TextBlock;

/// Target clear colour (sRGB-encoded, `#0d0f14`); the pixel checks below
/// compare against the same bytes.
const CLEAR: [f32; 4] = wgpu_gameui::color::hex(0x0d0f14);

const W: u32 = 512;
const H: u32 = 256;

#[test]
#[ignore = "needs a GPU adapter; writes a PNG for manual inspection"]
fn render_text_to_png() {
    let mut target = SrgbTarget::new();
    let mut list = target.draw_list();
    list.text(
        TextBlock::new("Ag", 16.0, 4.0)
            .with_size(64.0)
            .with_color(255, 255, 255),
    );
    // Outlined (white fill, black 2px outline).
    list.text(
        TextBlock::new("Outlined", 150.0, 20.0)
            .with_size(40.0)
            .with_color(255, 255, 255)
            .with_outline(0, 0, 0, 255, 2.5),
    );
    list.text(
        TextBlock::new("Hello World 0123", 16.0, 90.0)
            .with_size(28.0)
            .with_color(255, 255, 255),
    );
    // Drop shadow.
    list.text(
        TextBlock::new("Shadowed text", 300.0, 88.0)
            .with_size(24.0)
            .with_color(255, 255, 255)
            .with_shadow(0, 0, 0, 200, 2.0, 2.0, 1.5),
    );
    list.text(
        TextBlock::new("The quick brown fox jumps", 16.0, 140.0)
            .with_size(18.0)
            .with_color(210, 220, 240),
    );
    // Glow.
    list.text(
        TextBlock::new("Glowing", 360.0, 135.0)
            .with_size(26.0)
            .with_color(255, 255, 255)
            .with_glow(80, 180, 255, 255, 2.5),
    );
    list.text(
        TextBlock::new("small 12px: the quick brown fox.,!?@#", 16.0, 180.0)
            .with_size(12.0)
            .with_color(255, 230, 150),
    );
    // Small outlined text — checks effect reach at UI font sizes.
    list.text(
        TextBlock::new("14px outlined", 16.0, 210.0)
            .with_size(14.0)
            .with_color(255, 255, 255)
            .with_outline(20, 20, 20, 255, 1.5),
    );

    let pixels = target.capture(&list, (W, H), CLEAR);

    std::fs::create_dir_all("test_output").unwrap();
    let img = image::RgbaImage::from_raw(W, H, pixels).expect("image from raw");
    img.save("test_output/msdf_render.png").expect("save png");
    eprintln!("wrote test_output/msdf_render.png");

    // Sanity: at least some pixels are not the clear color (text actually drew).
    let clear = [0x0d_u8, 0x0f, 0x14];
    let drew = img.pixels().any(|p| {
        let d = (p.0[0] as i32 - clear[0] as i32).abs()
            + (p.0[1] as i32 - clear[1] as i32).abs()
            + (p.0[2] as i32 - clear[2] as i32).abs();
        d > 30
    });
    assert!(
        drew,
        "no text pixels rendered — pipeline produced an empty frame"
    );
}

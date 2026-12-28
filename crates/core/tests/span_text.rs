//! Headless offscreen render of span-coloured text and underlines → PNG.
//!
//! Ignored by default (needs a GPU adapter). Run with:
//! ```
//! DISPLAY=:0 cargo test -p wgpu-gameui --test span_text -- --ignored --nocapture
//! ```
//! Writes `test_output/span_text.png`. Eyeball it to confirm:
//! - "RED" appears in red, "WHITE" in white, "BLUE" in blue (top row).
//! - The second row shows a yellow underline beneath an underlined word.

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::SrgbTarget;
use wgpu_gameui::{TextBlock, TextSpan, Underline};

/// Target clear colour (sRGB-encoded, `#0d0f14`); the pixel checks below
/// compare against the same bytes.
const CLEAR: [f32; 4] = wgpu_gameui::color::hex(0x0d0f14);

const W: u32 = 512;
const H: u32 = 256;

#[test]
#[ignore = "needs a GPU adapter; writes a PNG for manual inspection"]
fn render_span_colours_and_underline() {
    let mut target = SrgbTarget::new();
    let mut list = target.draw_list();

    // Row 1: three colour spans — "RED" (red), " | " (white), "BLUE" (blue).
    list.text(
        TextBlock::new("", 16.0, 10.0)
            .with_size(32.0)
            .with_color(255, 255, 255)
            .with_spans(vec![
                TextSpan {
                    text: "RED".into(),
                    color: Some([1.0, 0.0, 0.0, 1.0]),
                    underline: Underline::None,
                },
                TextSpan {
                    text: " | ".into(),
                    color: Some([1.0, 1.0, 1.0, 1.0]),
                    underline: Underline::None,
                },
                TextSpan {
                    text: "BLUE".into(),
                    color: Some([0.0, 0.3, 1.0, 1.0]),
                    underline: Underline::None,
                },
            ]),
    );

    // Row 2: underline — "normal " (white, no underline) + "underlined" (white,
    // yellow underline) + " text" (white, no underline).
    list.text(
        TextBlock::new("", 16.0, 80.0)
            .with_size(28.0)
            .with_color(255, 255, 255)
            .with_spans(vec![
                TextSpan {
                    text: "normal ".into(),
                    color: None,
                    underline: Underline::None,
                },
                TextSpan {
                    text: "underlined".into(),
                    color: None,
                    underline: Underline::Color([1.0, 0.9, 0.0, 1.0]), // explicit yellow override
                },
                TextSpan {
                    text: " text".into(),
                    color: None,
                    underline: Underline::None,
                },
            ]),
    );

    // Row 3: plain block (no spans) — regression check that span-free blocks
    // still render with their original colour.
    list.text(
        TextBlock::new("Plain (no spans)", 16.0, 150.0)
            .with_size(24.0)
            .with_color(200, 220, 200),
    );

    let pixels = target.capture(&list, (W, H), CLEAR);

    std::fs::create_dir_all("test_output").unwrap();
    let img = image::RgbaImage::from_raw(W, H, pixels).expect("image from raw");
    img.save("test_output/span_text.png").expect("save png");
    eprintln!("wrote test_output/span_text.png");

    // Sanity: at least some pixels differ from the clear colour (text actually rendered).
    let clear = [0x0d_u8, 0x0f, 0x14];
    let rendered = img.pixels().any(|p| {
        let d = (p.0[0] as i32 - clear[0] as i32).abs()
            + (p.0[1] as i32 - clear[1] as i32).abs()
            + (p.0[2] as i32 - clear[2] as i32).abs();
        d > 30
    });
    assert!(
        rendered,
        "no pixels rendered — span text pipeline produced an empty frame"
    );

    // The first row contains red text: verify that somewhere in the top half
    // of the image (rows 0–60) there is a pixel with R channel clearly dominant.
    let has_red_dominant = (0..60_u32)
        .flat_map(|y| (0..W).map(move |x| (x, y)))
        .any(|(x, y)| {
            let p = img.get_pixel(x, y);
            let r = p.0[0] as i32;
            let g = p.0[1] as i32;
            let b = p.0[2] as i32;
            r > 60 && r > g + 30 && r > b + 30
        });
    assert!(
        has_red_dominant,
        "no red-dominant pixel found in the top rows — colour spans may not be working"
    );

    // The underline row (y ≈ 100–115) should have yellow pixels (R≈G≫B).
    // We look for any pixel with R>100, G>80, B<50 in that band.
    let has_yellow_underline =
        (95..120_u32)
            .flat_map(|y| (0..W).map(move |x| (x, y)))
            .any(|(x, y)| {
                let p = img.get_pixel(x, y);
                p.0[0] > 100 && p.0[1] > 70 && (p.0[2] as i32) < 50
            });
    assert!(
        has_yellow_underline,
        "no yellow underline pixels found — underline may not be rendering"
    );
}

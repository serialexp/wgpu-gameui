//! Headless offscreen render of a focused, *composing* `TextInput` → PNG.
//!
//! Ignored by default (needs a GPU adapter). Run with:
//! ```
//! DISPLAY=:0 cargo test -p wgpu-gameui --test ime_preedit -- --ignored --nocapture
//! ```
//! Writes `test_output/ime_preedit.png`. The field should show the inline
//! preedit string underlined (IME composition convention), with the field's
//! committed value spliced around the insertion point.

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::SrgbTarget;
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{DrawContext, FocusState, InputState, TextInput, Theme};

/// Target clear colour (sRGB-encoded, `#0d0f14`); the pixel checks below
/// compare against the same bytes.
const CLEAR: [f32; 4] = wgpu_gameui::color::hex(0x0d0f14);

const W: u32 = 512;
const H: u32 = 128;

#[test]
#[ignore = "needs a GPU adapter; writes a PNG for manual inspection"]
fn render_focused_composing_text_input() {
    let mut target = SrgbTarget::new();
    let theme = Theme::default();

    // A focused text field that is composing: the IME has delivered the preedit
    // "ンゴ" but it is not yet committed into the value "ab|cd".
    let input = InputState {
        preedit: "ンゴ".to_string(),
        ..Default::default()
    };

    let mut focus = FocusState::new();
    const FIELD_ID: u64 = 0;
    focus.focus(FIELD_ID);
    focus.begin_frame(&input);

    let mut list = target.draw_list();

    // Field rect, leaving margin so the underline band sits well inside the image.
    let field = Rect {
        x: 24.0,
        y: 40.0,
        width: 460.0,
        height: 40.0,
    };
    let mut input_widget =
        TextInput::new(field.x, field.y, field.width, field.height).with_value("abcd");
    // Place the caret between "ab" and "cd" (byte 2) so the preedit splices in
    // the middle: "ab" + preedit(underlined) + "cd".
    input_widget.cursor_pos = 2;
    {
        let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &input, W as f32, H as f32);
        input_widget.draw(FIELD_ID, &mut ctx);
    }

    let pixels = target.capture(&list, (W, H), CLEAR);

    std::fs::create_dir_all("test_output").unwrap();
    let img = image::RgbaImage::from_raw(W, H, pixels).expect("image from raw");
    img.save("test_output/ime_preedit.png").expect("save png");
    eprintln!("wrote test_output/ime_preedit.png");

    // (a) Text actually rendered (some pixels differ from the clear colour).
    let clear = [0x0d_u8, 0x0f, 0x14];
    let rendered = img.pixels().any(|p| {
        let d = (p.0[0] as i32 - clear[0] as i32).abs()
            + (p.0[1] as i32 - clear[1] as i32).abs()
            + (p.0[2] as i32 - clear[2] as i32).abs();
        d > 30
    });
    assert!(
        rendered,
        "no pixels rendered — composing TextInput produced an empty frame"
    );

    // (b) The underline is a thin SOLID horizontal bar beneath the preedit run,
    // unlike the sparse glyph pixels above it. Scan rows in the lower half of
    // the field for the longest contiguous run of near-text-coloured pixels;
    // a real underline produces a run much longer than any glyph stroke.
    //
    // theme.text ≈ [0.9, 0.9, 0.95] → bright, low chroma. Match bright pixels.
    let is_textish = |p: &image::Rgba<u8>| p.0[0] > 150 && p.0[1] > 150 && p.0[2] > 150;

    let field_x0 = field.x as u32;
    let field_x1 = (field.x + field.width).min(W as f32) as u32;
    // Lower portion of the field — the underline sits just below the baseline.
    let y_lo = (field.y + field.height * 0.45) as u32;
    let y_hi = (field.y + field.height).min(H as f32) as u32;

    let mut best_run = 0u32;
    for y in y_lo..y_hi {
        let mut run = 0u32;
        for x in field_x0..field_x1 {
            if is_textish(img.get_pixel(x, y)) {
                run += 1;
                best_run = best_run.max(run);
            } else {
                run = 0;
            }
        }
    }

    // An underline under a two-glyph preedit at ~28px is comfortably > 20px wide
    // of solid colour. Glyph strokes break up far sooner.
    assert!(
        best_run >= 16,
        "no solid horizontal underline run found in the field's lower half \
         (longest run = {best_run}px) — IME preedit underline may not be rendering",
    );
}

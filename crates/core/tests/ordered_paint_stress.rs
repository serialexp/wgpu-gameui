//! Headless regressions for ordered color runs corrupting soup geometry.
//!
//! Each list is drawn on the batched path and on the paint-order path
//! (`UiRenderer::set_paint_order`, `docs/design/draw-call-batching.md`). Draw
//! counts are asserted on the paint-order path, where they are the paint
//! stream's; pixels on both.

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::{BLACK, SrgbTarget};
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{BoxShadow, CornerRadii, DrawList, RenderStats};

const W: u32 = 256;
const H: u32 = 256;

/// Draw `list` in batches, or in paint order when `paint_order`.
fn render(list: &DrawList, paint_order: bool) -> (Vec<u8>, RenderStats) {
    let mut target = SrgbTarget::new();
    target.ui.set_paint_order(paint_order);
    target.ui.set_check_plan(!paint_order);
    let pixels = target.capture(list, (W, H), BLACK);
    (pixels, target.ui.frame_stats())
}

/// A rectangle drawn as soup (vertex) geometry: an ordering barrier between
/// runs of analytic instances. Lines and translated quads are analytic
/// instances themselves, so they don't split a run.
fn soup_rect(list: &mut DrawList, rect: Rect, color: [f32; 4]) {
    let (x0, y0, x1, y1) = (rect.x, rect.y, rect.x + rect.width, rect.y + rect.height);
    list.triangle_strip([(x0, y0), (x1, y0), (x0, y1), (x1, y1)].map(|corner| (corner, color)));
}

fn rgba_at(pixels: &[u8], x: u32, y: u32) -> [u8; 4] {
    let offset = ((y * W + x) * 4) as usize;
    pixels[offset..offset + 4].try_into().unwrap()
}

#[test]
#[ignore = "requires a GPU adapter"]
fn one_draw_preserves_many_overlapping_source_over_operations() {
    const PAIRS: usize = 128;
    const SHADOW: [f32; 4] = [0.9, 0.05, 0.1, 0.02];
    const CHROME: [f32; 4] = [0.05, 0.2, 0.95, 0.015];
    let rect = Rect::new(48.0, 48.0, 96.0, 96.0);
    let mut unified = DrawList::new();
    let mut ordered_draw_reference = DrawList::new();

    for _ in 0..PAIRS {
        // A collapsed inset hole covers the complete element, giving a stable
        // full-coverage center pixel after every source-over operation.
        unified.box_shadow_inset(
            rect,
            CornerRadii::default(),
            BoxShadow {
                spread: 100.0,
                color: SHADOW,
                inset: true,
                ..Default::default()
            },
        );
        unified.chrome_rect(rect, 0.0, 0.0, CHROME, CHROME);
    }
    for pair in 0..PAIRS {
        ordered_draw_reference.box_shadow_inset(
            rect,
            CornerRadii::default(),
            BoxShadow {
                spread: 100.0,
                color: SHADOW,
                inset: true,
                ..Default::default()
            },
        );
        // Off-sample soup is an ordering barrier, forcing the established
        // multi-draw path to serve as the same-GPU compositing oracle.
        let y = 2.0 + (pair % 200) as f32;
        soup_rect(
            &mut ordered_draw_reference,
            Rect::new(220.0, y - 0.5, 4.0, 1.0),
            [0.0; 4],
        );
        ordered_draw_reference.chrome_rect(rect, 0.0, 0.0, CHROME, CHROME);
        soup_rect(
            &mut ordered_draw_reference,
            Rect::new(228.0, y - 0.5, 4.0, 1.0),
            [0.0; 4],
        );
    }

    // The reference keeps its barriers only in paint order: batched, they
    // overlap nothing, and its draws would collapse into the one `unified` makes.
    let (reference_pixels, reference_stats) = render(&ordered_draw_reference, true);
    assert!(reference_stats.draw_calls > PAIRS * 2);
    for paint_order in [true, false] {
        let (unified_pixels, stats) = render(&unified, paint_order);
        assert_eq!(stats.primitives, PAIRS * 2);
        assert_eq!(stats.paint_runs, 1);
        assert_eq!(stats.draw_calls, 1, "paint order {paint_order}");
        assert_eq!(stats.color_runs, 1);
        assert_eq!(stats.render_passes, 1);
        assert_eq!(
            rgba_at(&unified_pixels, 96, 96),
            rgba_at(&reference_pixels, 96, 96),
            "one heterogeneous draw must match explicit ordered source-over draws (paint order {paint_order})"
        );
    }
}

#[test]
#[ignore = "requires a GPU adapter"]
fn many_alternating_runs_do_not_produce_screen_sized_triangle() {
    let fonts = wgpu_gameui::shared_font_system();
    let mut list = DrawList::with_font_system(fonts);
    for row in 0..160 {
        let y = 4.0 + (row % 30) as f32 * 8.0;
        list.chrome_rect(
            Rect::new(8.0, y, 24.0, 5.0),
            1.0,
            1.0,
            [0.2, 0.3, 0.5, 1.0],
            [0.6, 0.7, 0.9, 1.0],
        );
        list.line([38.0, y], [46.0, y + 4.0], 1.0, [0.0, 1.0, 0.0, 1.0]);
        list.text(wgpu_gameui::TextBlock::new("run", 52.0, y).with_size(6.0));
    }

    // Both paths: the upload offsets this guards are the batches'.
    for paint_order in [true, false] {
        let (pixels, _) = render(&list, paint_order);
        let white = pixels
            .as_chunks::<4>()
            .0
            .iter()
            .filter(|p| p[0] > 245 && p[1] > 245 && p[2] > 245)
            .count();
        assert!(
            white < (W * H / 20) as usize,
            "unexpected screen-sized white geometry: {white} white pixels (paint order {paint_order})"
        );
    }
}

#[test]
#[ignore = "requires a GPU adapter"]
fn alternating_shadow_chrome_and_soup_preserves_pixels_and_stats() {
    const ROWS: usize = 10;
    let mut list = DrawList::new();
    for row in 0..ROWS {
        let y = 5.0 + row as f32 * 22.0;
        let shadow_color = if row % 2 == 0 {
            [1.0, 0.0, 0.0, 1.0]
        } else {
            [0.0, 0.2, 1.0, 1.0]
        };
        let chrome_color = if row % 2 == 0 {
            [0.0, 0.8, 0.1, 1.0]
        } else {
            [0.8, 0.7, 0.0, 1.0]
        };
        list.box_shadow_outset(
            Rect::new(8.0, y, 24.0, 9.0),
            CornerRadii::default(),
            BoxShadow {
                offset: [0.0, 7.0],
                spread: 2.0,
                color: shadow_color,
                ..Default::default()
            },
        );
        list.chrome_rect(
            Rect::new(8.0, y, 24.0, 9.0),
            2.0,
            1.0,
            chrome_color,
            [1.0, 1.0, 1.0, 1.0],
        );
        soup_rect(
            &mut list,
            Rect::new(42.0, y + 0.5, 18.0, 8.0),
            [0.0, 1.0, 1.0, 1.0],
        );
    }
    // Flush the final soup run without adding another soup primitive.
    list.chrome_rect(Rect::new(70.0, 5.0, 5.0, 5.0), 0.0, 0.0, [1.0; 4], [1.0; 4]);

    let (_, stats) = render(&list, true);
    assert_eq!(stats.shadow_instances, ROWS);
    assert_eq!(stats.primitives, ROWS * 4 + 1);
    assert_eq!(stats.paint_runs, ROWS * 2 + 1);
    assert_eq!(stats.draw_calls, ROWS * 2 + 1);
    assert_eq!(stats.color_runs, ROWS * 2 + 1);
    assert_eq!(stats.render_passes, 1);

    for paint_order in [true, false] {
        let (pixels, _) = render(&list, paint_order);
        check_rows(&pixels, ROWS);
    }
}

/// Each row's shadow, chrome and soup in their colours, and nothing in the
/// corner.
fn check_rows(pixels: &[u8], rows: usize) {
    for row in 0..rows {
        let y = 5 + row as u32 * 22;
        let shadow = rgba_at(pixels, 20, y + 15);
        if row % 2 == 0 {
            assert!(
                shadow[0] > 240 && shadow[2] < 20,
                "red shadow row {row}: {shadow:?}"
            );
        } else {
            assert!(
                shadow[2] > 240 && shadow[0] < 20,
                "blue shadow row {row}: {shadow:?}"
            );
        }
        let chrome = rgba_at(pixels, 20, y + 4);
        assert!(
            chrome[0] > 20 || chrome[1] > 100,
            "chrome row {row}: {chrome:?}"
        );
        let soup = rgba_at(pixels, 50, y + 4);
        assert!(
            soup[1] > 240 && soup[2] > 240 && soup[0] < 20,
            "soup row {row}: {soup:?}"
        );
    }
    assert_eq!(rgba_at(pixels, 200, 240), [0, 0, 0, 255]);
}

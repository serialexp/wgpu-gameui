//! Headless GPU parity test for the instanced SDF chrome path.
//!
//! `DrawList::chrome_rect` rasterizes a button's rounded background + border
//! from a signed distance field in one instanced draw, instead of tessellating
//! ~80 vertices into the colored soup. One test renders the same grid of
//! buttons two ways — once via `chrome_rect` (one combined instance), once as a
//! separate `rounded_rect` fill + `rounded_rect_outline` — and asserts the
//! images match within a small tolerance (the border's anti-aliased edge
//! blends differently when drawn as its own layer).
//!
//! Rotated and scaled chrome also stays a single SDF instance: the shader
//! applies the affine. `rotated_chrome_uses_the_sdf_path_and_lands_where_the_
//! transform_says` checks every pixel of a rotated shape against the analytic
//! one, including the anti-aliased band just outside the edge.
//!
//! GPU-only, like `widget_gallery` — run with:
//! ```
//! DISPLAY=:0 cargo test --test chrome_instancing -- --ignored
//! ```

#[path = "support/srgb_target.rs"]
mod srgb_target;

use srgb_target::{BLACK, SrgbTarget};
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{
    Background, CornerRadii, DrawList, EdgeWidths, GradientAxis, QuadStyle, write_png,
};

const W: u32 = 480;
const H: u32 = 320;

/// Lay out a 4×3 grid of 90×50 buttons.
fn button_rects() -> Vec<Rect> {
    let mut rects = Vec::new();
    for row in 0..3 {
        for col in 0..4 {
            rects.push(Rect::new(
                20.0 + col as f32 * 110.0,
                20.0 + row as f32 * 90.0,
                90.0,
                50.0,
            ));
        }
    }
    rects
}

const RADIUS: f32 = 8.0;
const THICKNESS: f32 = 2.0;
const BG: [f32; 4] = [0.20, 0.45, 0.75, 1.0];
const BORDER: [f32; 4] = [0.85, 0.85, 0.90, 1.0];

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn instanced_chrome_matches_immediate() {
    let mut target = SrgbTarget::new();

    let rects = button_rects();

    // Instanced path.
    let mut instanced = target.draw_list();
    for r in &rects {
        instanced.chrome_rect(*r, RADIUS, THICKNESS, BG, BORDER);
    }

    // Reference: the same chrome as a separate fill + outline (two SDF
    // instances per button instead of one combined instance).
    let mut immediate = target.draw_list();
    for r in &rects {
        immediate.rounded_rect(*r, RADIUS, BG);
        immediate.rounded_rect_outline(*r, RADIUS, THICKNESS, BORDER);
    }

    let img_inst = target.capture(&instanced, (W, H), BLACK);
    let img_imm = target.capture(&immediate, (W, H), BLACK);

    // Persist for eyeballing.
    write_png("test_output/chrome_instanced.png", &img_inst, (W, H)).expect("save png");
    write_png("test_output/chrome_immediate.png", &img_imm, (W, H)).expect("save png");

    assert_eq!(img_inst.len(), img_imm.len());

    // Count pixels whose RGB differ beyond a tolerance. Edge AA + the 1px SDF
    // border are where the two paths legitimately diverge, so we allow a small
    // fraction. A non-trivial number of pixels must be drawn (sanity).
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
        // "Drawn" = not the black clear color in the immediate reference.
        if a[0] as i32 + a[1] as i32 + a[2] as i32 > 30 {
            drawn += 1;
        }
    }
    let total = (W * H) as usize;
    assert!(drawn > total / 20, "too few pixels drawn ({drawn}/{total})");

    // Differences should be confined to AA edges/borders: well under 6% of all
    // pixels. (Each 90×50 button is ~4500px × 12 = 54k drawn; their ~1px rounded
    // outlines/corners are a few thousand px total.)
    let frac = differing as f64 / total as f64;
    assert!(
        frac < 0.06,
        "instanced vs immediate differ in {:.2}% of pixels (>{:.0}%) — not just AA edges",
        frac * 100.0,
        6.0
    );
}

/// Signed distance from `p` to a rounded rect at the origin with `size` and a
/// uniform corner `radius` (negative inside). Same formula as the shader.
fn rounded_rect_distance(p: [f32; 2], size: [f32; 2], radius: f32) -> f32 {
    let q = [
        (p[0] - size[0] * 0.5).abs() - size[0] * 0.5 + radius,
        (p[1] - size[1] * 0.5).abs() - size[1] * 0.5 + radius,
    ];
    let outside = (q[0].max(0.0).powi(2) + q[1].max(0.0).powi(2)).sqrt();
    outside + q[0].max(q[1]).min(0.0) - radius
}

/// One way of drawing a white rounded rect at `rect` (local space).
type DrawRotated = fn(&mut DrawList, Rect);

/// Render one white rounded rect under `translate(center) · rotate(angle) ·
/// scale(s, s)` and check every pixel against the analytic shape: pixels well
/// inside are full white, pixels well outside are untouched black, and the
/// thin band just *outside* the edge is partly lit — the anti-aliasing ramp
/// reaches past the edge, so the instance quad must be padded to draw it.
/// A transposed matrix (the shape turning the wrong way) fails the inside and
/// outside checks.
fn assert_rotated_shape(
    target: &mut SrgbTarget,
    name: &str,
    draw: DrawRotated,
    angle: f32,
    s: f32,
) {
    let size = [140.0f32, 70.0];
    let center = [W as f32 * 0.5, H as f32 * 0.5];
    let mut list = target.draw_list();
    list.translate(center[0], center[1]);
    list.rotate(angle);
    list.scale(s, s);
    draw(
        &mut list,
        Rect::new(-size[0] * 0.5, -size[1] * 0.5, size[0], size[1]),
    );
    assert_eq!(
        list.chrome_instance_count(),
        1,
        "{name}: a rotated shape should be one SDF instance, not tessellated"
    );
    let image = target.capture(&list, (W, H), BLACK);
    let path = format!("test_output/chrome_rotated_{name}.png");
    write_png(path, &image, (W, H)).expect("save png");

    let (sin, cos) = angle.sin_cos();
    let (mut inside, mut outside, mut fringe) = (0, 0, 0);
    for y in 0..H {
        for x in 0..W {
            // Pixel centre back into the rect's local space (inverse of
            // translate · rotate · scale), measured from the rect's top-left.
            let dx = x as f32 + 0.5 - center[0];
            let dy = y as f32 + 0.5 - center[1];
            let lx = (cos * dx + sin * dy) / s + size[0] * 0.5;
            let ly = (-sin * dx + cos * dy) / s + size[1] * 0.5;
            // Uniform scale: screen distance is local distance times `s`.
            let d = rounded_rect_distance([lx, ly], size, 10.0) * s;
            let v = image[((y * W + x) * 4) as usize];
            if d < -1.5 {
                inside += 1;
                assert!(
                    v >= 250,
                    "{name}: ({x},{y}) is {d:.2}px inside but only {v}"
                );
            } else if d > 1.5 {
                outside += 1;
                assert_eq!(v, 0, "{name}: ({x},{y}) is {d:.2}px outside but lit {v}");
            } else if d > 0.1 && d < 0.45 {
                // A box-filtered edge reaches half a pixel past the edge at
                // least (more when the edge runs diagonally across pixels).
                fringe += 1;
                assert!(
                    v > 0,
                    "{name}: ({x},{y}) is {d:.2}px outside the edge, unlit (AA cut off)"
                );
            }
        }
    }
    assert!(
        inside > 5_000 && outside > 50_000 && fringe > 100,
        "{name}: {inside}/{outside}/{fringe}"
    );
}

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn rotated_chrome_uses_the_sdf_path_and_lands_where_the_transform_says() {
    let mut target = SrgbTarget::new();

    let cases: [(&str, DrawRotated); 5] = [
        ("paint_quad", |list, r| {
            list.paint_quad(
                r,
                QuadStyle {
                    background: Background::Solid([1.0; 4]),
                    border_widths: EdgeWidths::default(),
                    border_color: [1.0; 4],
                    corner_radii: CornerRadii::uniform(10.0),
                },
            )
        }),
        ("rounded_rect", |list, r| {
            list.rounded_rect(r, 10.0, [1.0; 4])
        }),
        ("chrome_rect", |list, r| {
            list.chrome_rect(r, 10.0, 2.0, [1.0; 4], [1.0; 4])
        }),
        ("chrome_rect_gradient", |list, r| {
            list.chrome_rect_gradient(r, 10.0, 2.0, [1.0; 4], [1.0; 4], [1.0; 4])
        }),
        // A 40px border on a 70px-tall rect leaves no inner hole, so the
        // outline covers the whole shape and the same pixel checks apply.
        ("rounded_rect_outline", |list, r| {
            list.rounded_rect_outline(r, 10.0, 40.0, [1.0; 4])
        }),
    ];
    for (name, draw) in cases {
        assert_rotated_shape(&mut target, name, draw, 0.35, 1.0);
        let scaled = format!("{name}_scaled");
        assert_rotated_shape(&mut target, &scaled, draw, -0.6, 1.5);
    }
}

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn composable_quad_renders_affine_unequal_rounded_border_gradient_and_clip() {
    let mut target = SrgbTarget::new();
    let mut list = target.draw_list();
    list.push_clip(Rect::new(80.0, 55.0, 95.0, 85.0));
    list.translate(120.0, 95.0);
    list.rotate(0.35);
    list.set_tint([0.8, 1.0, 0.7, 1.0]);
    list.paint_quad(
        Rect::new(-55.0, -35.0, 130.0, 80.0),
        QuadStyle {
            background: Background::LinearGradient {
                start: [0.9, 0.15, 0.1, 1.0],
                end: [0.1, 0.2, 0.9, 1.0],
                axis: GradientAxis::Horizontal,
            },
            border_widths: EdgeWidths::new(3.0, 12.0, 7.0, 18.0),
            border_color: [0.9, 0.9, 0.2, 1.0],
            corner_radii: CornerRadii::new(24.0, 6.0, 18.0, 10.0),
        },
    );
    let image = target.capture(&list, (W, H), BLACK);
    let pixel = |x: u32, y: u32| -> &[u8] {
        let start = ((y * W + x) * 4) as usize;
        &image[start..start + 4]
    };
    assert!(pixel(110, 90)[3] > 100, "quad interior was not painted");
    assert_eq!(pixel(180, 90), &[0, 0, 0, 255], "clip leaked to the right");
    assert_eq!(pixel(100, 45), &[0, 0, 0, 255], "clip leaked above");
    let colored = image
        .as_chunks::<4>()
        .0
        .iter()
        .filter(|rgba| rgba[0] > 20 || rgba[1] > 20 || rgba[2] > 20)
        .count();
    assert!(colored > 1_000, "too few composable quad pixels: {colored}");
}

/// A quad rounded on one side only (a sheet footer: square top, rounded
/// bottom) must fill evenly. Each half of the shape picks its own corner
/// radii, and the row where the halves meet must not show a seam.
#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn one_side_rounded_quad_has_no_seam_where_its_halves_meet() {
    let mut target = SrgbTarget::new();
    let fill = [0.4, 0.6, 0.8, 1.0];
    // Odd and even heights, and a half-pixel offset: the halves meet on a
    // pixel centre, a pixel edge, or in between.
    let quads = [
        (
            Rect::new(20.0, 20.0, 200.0, 43.0),
            CornerRadii::new(0.0, 0.0, 6.0, 6.0),
        ),
        (
            Rect::new(20.0, 80.0, 200.0, 44.0),
            CornerRadii::new(0.0, 0.0, 6.0, 6.0),
        ),
        (
            Rect::new(20.0, 140.5, 200.0, 43.0),
            CornerRadii::new(6.0, 6.0, 0.0, 0.0),
        ),
        (
            Rect::new(240.0, 20.0, 43.0, 200.0),
            CornerRadii::new(0.0, 6.0, 6.0, 0.0),
        ),
    ];
    let mut list = target.draw_list();
    for (rect, radii) in quads {
        list.paint_quad_background(rect, Background::Solid(fill), radii);
    }
    let image = target.capture(&list, (W, H), BLACK);
    let pixel = |x: u32, y: u32| -> [u8; 4] {
        let start = ((y * W + x) * 4) as usize;
        image[start..start + 4].try_into().unwrap()
    };
    for (rect, _) in quads {
        let (cx, cy) = (rect.x + rect.width / 2.0, rect.y + rect.height / 2.0);
        let expected = pixel(cx as u32 - 12, cy as u32 - 12);
        // Every pixel fully inside the quad, along both centre lines.
        for y in (rect.y.ceil() as u32 + 1)..(rect.bottom().floor() as u32 - 1) {
            let got = pixel(cx as u32, y);
            assert_eq!(got, expected, "{rect:?}: seam at row {y}");
        }
        for x in (rect.x.ceil() as u32 + 1)..(rect.right().floor() as u32 - 1) {
            let got = pixel(x, cy as u32);
            assert_eq!(got, expected, "{rect:?}: seam at column {x}");
        }
    }
}

/// A rounded quad with an angled gradient lands each colour where CSS's
/// `linear-gradient(<angle>, …)` puts it: the shader's ramp matches
/// `GradientAxis::position` inside the quad, for several angles.
#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn an_angled_gradient_lands_where_css_puts_it() {
    let mut target = SrgbTarget::new();
    let rect = Rect::new(40.0, 60.0, 300.0, 120.0);
    for degrees in [0.0, 45.0, 120.0, 200.0, 315.0] {
        let axis = GradientAxis::Angle(degrees);
        let mut list = target.draw_list();
        list.paint_quad(
            rect,
            QuadStyle {
                background: Background::LinearGradient {
                    start: [1.0, 0.0, 0.0, 1.0],
                    end: [0.0, 0.0, 1.0, 1.0],
                    axis,
                },
                corner_radii: CornerRadii::uniform(16.0),
                ..Default::default()
            },
        );
        let image = target.capture(&list, (W, H), BLACK);
        // Points clear of the rounded corners' antialiasing.
        for (fx, fy) in [(0.1, 0.5), (0.5, 0.2), (0.5, 0.5), (0.9, 0.8), (0.3, 0.9)] {
            let local = [rect.width * fx, rect.height * fy];
            let (x, y) = ((rect.x + local[0]) as u32, (rect.y + local[1]) as u32);
            // Sample the pixel's centre.
            let t = axis.position(
                [x as f32 + 0.5 - rect.x, y as f32 + 0.5 - rect.y],
                [rect.width, rect.height],
            );
            let start = ((y * W + x) * 4) as usize;
            let [r, _, b, _] = [0, 1, 2, 3].map(|k| image[start + k] as f32 / 255.0);
            assert!(
                (r - (1.0 - t)).abs() < 0.02 && (b - t).abs() < 0.02,
                "{degrees}° at ({fx}, {fy}): got r {r:.3} b {b:.3}, want t {t:.3}"
            );
        }
    }
}

#[test]
#[ignore = "requires a GPU adapter (DISPLAY=:0)"]
fn whole_pixel_quads_are_solid_to_their_edges_and_fractional_edges_split() {
    let mut target = SrgbTarget::new();
    let mut list = target.draw_list();
    // A 1px rule and a box on whole pixels: every pixel solid, edges and
    // corners alike, and nothing outside.
    list.quad(10.0, 20.0, 30.0, 1.0, [1.0; 4]);
    list.quad(10.0, 40.0, 30.0, 10.0, [1.0; 4]);
    // A 1px rule 0.4px down a row: 60% in the first, 40% in the next.
    list.quad(60.0, 20.4, 30.0, 1.0, [1.0; 4]);
    let image = target.capture(&list, (W, H), BLACK);
    let at = |x: u32, y: u32| image[((y * W + x) * 4) as usize];
    for x in 10..40 {
        assert_eq!(at(x, 20), 255, "rule ({x}, 20)");
        assert_eq!((at(x, 19), at(x, 21)), (0, 0), "beside the rule at x {x}");
        for y in 40..50 {
            assert_eq!(at(x, y), 255, "box ({x}, {y})");
        }
        assert_eq!((at(x, 39), at(x, 50)), (0, 0), "beside the box at x {x}");
    }
    for y in 40..50 {
        assert_eq!((at(9, y), at(40, y)), (0, 0), "beside the box at y {y}");
    }
    // Coverage blends in linear light; the target stores it sRGB-encoded:
    // 0.6 reads back as 203, 0.4 as 170.
    let (first, second) = (at(75, 20), at(75, 21));
    assert!(first.abs_diff(203) <= 4, "first row {first}");
    assert!(second.abs_diff(170) <= 4, "second row {second}");
    assert_eq!((at(75, 19), at(75, 22)), (0, 0));
}

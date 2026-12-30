use crate::affine::Affine2;
use crate::chrome::{Background, Edge, EdgeWidths, GradientAxis, QuadStyle};
use crate::layout::Rect;
use crate::shadow::{BoxShadow, CornerRadii};

use super::{DrawList, PaintCmd, PrimCounts, Stroke, css_spread_radius, normalize_shadow_radii};

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn rounded_rect_emits_chrome_instance() {
    // Translate-only rounded fills record one SDF chrome instance (radius in
    // params[0], thickness 0 = fill), not tessellated soup.
    let mut list = DrawList::new();
    list.rounded_rect(Rect::new(0.0, 0.0, 100.0, 40.0), 6.0, [1.0, 1.0, 1.0, 1.0]);

    assert!(list.vertices.is_empty());
    assert_eq!(list.chrome_instance_count(), 1);
    let inst = list.chrome_instance(0).unwrap();
    assert_eq!(inst.rect, [0.0, 0.0, 100.0, 40.0]);
    assert!(approx(inst.params[0], 6.0)); // radius
    assert!(approx(inst.params[1], 0.0)); // thickness (fill)
}

#[test]
fn rect_outline_emits_stroke_instance() {
    let mut list = DrawList::new();
    list.rect_outline(Rect::new(0.0, 0.0, 100.0, 40.0), 2.0, [1.0; 4]);
    assert!(list.vertices.is_empty());
    assert_eq!(list.chrome_instance_count(), 1);
    let inst = list.chrome_instance(0).unwrap();
    assert!(approx(inst.params[0], 0.0)); // radius (square corners)
    assert!(approx(inst.params[1], 2.0)); // thickness
    assert!(approx(inst.bg[3], 0.0)); // transparent fill: only the border band draws
}

/// Assert `list` holds exactly one chrome instance, no soup, and that the
/// instance carries `translate(tx, ty) · rotate(angle)` with `rect` left in
/// local space — the shader applies the transform, so rotation stays SDF.
fn assert_one_rotated_instance(list: &DrawList, rect: Rect, angle: f32, tx: f32, ty: f32) {
    assert!(
        list.vertices.is_empty(),
        "rotated chrome must not tessellate"
    );
    assert_eq!(list.chrome_instance_count(), 1);
    let inst = list.chrome_instance(0).unwrap();
    let (s, c) = angle.sin_cos();
    // Row-major like `Affine2`: [a, b, c, d] with x' = a·x + b·y + tx.
    for (got, want) in inst.linear.iter().zip([c, -s, s, c]) {
        assert!(approx(*got, want), "linear {:?}", inst.linear);
    }
    assert!(approx(inst.translation[0], tx) && approx(inst.translation[1], ty));
    assert_eq!(inst.rect, [rect.x, rect.y, rect.width, rect.height]);
}

#[test]
fn rotated_rect_outline_is_one_instance_carrying_the_transform() {
    let mut list = DrawList::new();
    list.translate(30.0, 40.0);
    list.rotate(0.4);
    let rect = Rect::new(-50.0, -5.0, 100.0, 10.0);
    list.rect_outline(rect, 3.0, [1.0; 4]);
    assert_one_rotated_instance(&list, rect, 0.4, 30.0, 40.0);
    let inst = list.chrome_instance(0).unwrap();
    assert!(approx(inst.widths[0], 3.0));
    assert!(approx(inst.bg[3], 0.0)); // transparent fill
}

#[test]
fn rotated_rounded_rect_outline_is_one_instance_carrying_the_transform() {
    let mut list = DrawList::new();
    list.translate(30.0, 40.0);
    list.rotate(-0.7);
    let rect = Rect::new(0.0, 0.0, 100.0, 40.0);
    list.rounded_rect_outline(rect, 8.0, 2.0, [1.0; 4]);
    assert_one_rotated_instance(&list, rect, -0.7, 30.0, 40.0);
    assert!(approx(list.chrome_instance(0).unwrap().params[0], 8.0));
}

#[test]
fn rect_outline_zero_thickness_draws_nothing() {
    let mut list = DrawList::new();
    list.rect_outline(Rect::new(0.0, 0.0, 100.0, 40.0), 0.0, [1.0; 4]);
    assert!(list.vertices.is_empty());
    assert!(list.chrome_instance_count() == 0);
}

#[test]
fn rounded_rect_outline_emits_stroke_instance() {
    let mut list = DrawList::new();
    list.rounded_rect_outline(Rect::new(0.0, 0.0, 100.0, 40.0), 8.0, 2.0, [1.0; 4]);
    assert!(list.vertices.is_empty());
    assert_eq!(list.chrome_instance_count(), 1);
    let inst = list.chrome_instance(0).unwrap();
    assert!(approx(inst.params[0], 8.0)); // radius
    assert!(approx(inst.params[1], 2.0)); // thickness
    assert!(approx(inst.bg[3], 0.0)); // transparent fill
}

#[test]
fn rounded_rect_outline_zero_radius_falls_back_to_rect_outline() {
    let mut rounded = DrawList::new();
    rounded.rounded_rect_outline(Rect::new(0.0, 0.0, 100.0, 40.0), 0.0, 2.0, [1.0; 4]);
    let mut plain = DrawList::new();
    plain.rect_outline(Rect::new(0.0, 0.0, 100.0, 40.0), 2.0, [1.0; 4]);
    // Both produce an identical square-cornered stroke instance.
    assert_eq!(rounded.chrome_instance_count(), 1);
    assert_eq!(rounded.analytic_instances, plain.analytic_instances);
}

#[test]
fn circle_emits_instance() {
    // Translate-only circle fills record one SDF circle instance.
    let mut list = DrawList::new();
    list.circle((50.0, 50.0), 20.0, [1.0; 4]);
    assert!(list.vertices.is_empty());
    assert_eq!(list.circle_instances.len(), 1);
    let inst = list.circle_instances[0];
    assert_eq!(inst.center, [50.0, 50.0, 20.0, 0.0]); // cx, cy, radius, thickness(fill)
}

#[test]
fn circle_emits_fan_within_radius_under_rotation() {
    // Under rotation the circle falls back to the soup fan. Centered at the
    // origin (rotation's fixed point) so the within-radius check still holds.
    let mut list = DrawList::new();
    list.rotate(std::f32::consts::FRAC_PI_4);
    let r = 20.0;
    list.circle((0.0, 0.0), r, [1.0; 4]);
    assert!(list.circle_instances.is_empty());
    assert!(!list.vertices.is_empty());
    for v in &list.vertices {
        let d = (v.position[0] * v.position[0] + v.position[1] * v.position[1]).sqrt();
        assert!(d <= r + 1e-3);
    }
}

#[test]
fn circle_outline_band_spans_radius_under_rotation() {
    let mut list = DrawList::new();
    list.rotate(std::f32::consts::FRAC_PI_4);
    let (r, t) = (20.0, 4.0);
    list.circle_outline((0.0, 0.0), r, t, [1.0; 4]);
    // One closed analytic ring carrying the rotation, no tessellation.
    assert!(list.circle_instances.is_empty());
    assert!(list.vertices.is_empty());
    let arcs: Vec<_> = list.arc_instances().collect();
    assert_eq!(arcs.len(), 1);
    let arc = arcs[0];
    assert_eq!(arc.circle, [0.0, 0.0, r, 0.0]);
    assert_eq!(arc.translation[3], t * 0.5);
    assert_eq!(arc.phase[2], 1.0, "a whole turn is closed");
    let rot = Affine2::rotation(std::f32::consts::FRAC_PI_4);
    let expected = [rot.a, rot.b, rot.c, rot.d];
    for (got, want) in arc.linear.iter().zip(expected) {
        assert!((got - want).abs() < 1e-6, "{:?}", arc.linear);
    }
}

#[test]
fn circle_outline_emits_instance() {
    let mut list = DrawList::new();
    list.circle_outline((0.0, 0.0), 20.0, 4.0, [1.0; 4]);
    assert_eq!(list.circle_instances.len(), 1);
    let inst = list.circle_instances[0];
    assert_eq!(inst.center, [0.0, 0.0, 20.0, 4.0]); // thickness carries the band width
}

#[test]
fn circle_zero_radius_draws_nothing() {
    let mut list = DrawList::new();
    list.circle((0.0, 0.0), 0.0, [1.0; 4]);
    list.circle_outline((0.0, 0.0), 0.0, 2.0, [1.0; 4]);
    assert!(list.vertices.is_empty());
    assert!(list.circle_instances.is_empty());
}

#[test]
fn outline_primitives_respect_transform() {
    // Translate-only outlines bake the translated rect into the instance.
    let mut list = DrawList::new();
    list.translate(100.0, 50.0);
    list.rect_outline(Rect::new(0.0, 0.0, 10.0, 10.0), 2.0, [1.0; 4]);
    assert_eq!(
        list.chrome_instance(0).unwrap().rect,
        [100.0, 50.0, 10.0, 10.0]
    );
}

#[test]
fn a_line_is_one_analytic_segment() {
    let mut list = DrawList::new();
    list.set_tint([0.5, 0.5, 0.5, 1.0]);
    list.push_clip(Rect::new(1.0, 2.0, 30.0, 40.0));
    list.line([0.0, 0.0], [10.0, 0.0], 2.0, [1.0, 1.0, 1.0, 1.0]);
    assert!(list.vertices.is_empty() && list.indices.is_empty());
    assert_eq!(list.segment_instance_count(), 1);
    assert_eq!(list.prim_counts().segment_instances, 1);
    let segment = list.segment_instances().next().unwrap();
    assert_eq!(segment.ends, [0.0, 0.0, 10.0, 0.0]);
    assert_eq!(segment.translation, [0.0, 0.0, 1.0, 1.0]);
    assert_eq!(segment.color, [0.5, 0.5, 0.5, 1.0]);
    assert_eq!(segment.clip, [1.0, 2.0, 30.0, 40.0]);
    assert_eq!(
        list.paint_cmds,
        vec![PaintCmd::Analytic { instances: 0..1 }]
    );
}

#[test]
fn strokes_join_the_analytic_run_in_paint_order() {
    let mut list = DrawList::new();
    list.triangle((0.0, 0.0), (4.0, 0.0), (0.0, 4.0), [1.0; 4]);
    list.stroke_polyline(
        &[[0.0, 0.0], [5.0, 3.0], [9.0, 0.0]],
        &Stroke::new(1.5),
        [1.0; 4],
    );
    list.rounded_rect(Rect::new(0.0, 0.0, 8.0, 8.0), 2.0, [1.0; 4]);
    list.stroke_closed(
        &[[1.0, 1.0], [6.0, 1.0], [3.0, 5.0]],
        &Stroke::new(1.5),
        [1.0; 4],
    );
    assert_eq!(
        list.paint_cmds,
        vec![
            PaintCmd::Soup { indices: 0..3 },
            PaintCmd::Analytic { instances: 0..6 },
        ]
    );
    assert_eq!(list.segment_instance_count(), 5);
    assert_eq!(list.chrome_instance_count(), 1);
}

#[test]
fn bad_strokes_count_as_dropped_and_invisible_ones_do_not() {
    let mut list = DrawList::new();
    list.line([1.0, 1.0], [1.0, 1.0], 2.0, [1.0; 4]);
    list.line([0.0, 0.0], [5.0, 0.0], 0.0, [1.0; 4]);
    list.stroke_polyline(&[[0.0, 0.0]], &Stroke::new(1.0), [1.0; 4]);
    assert_eq!(list.dropped_degenerate(), 3);
    list.stroke_line(
        [0.0, 0.0],
        [5.0, 0.0],
        &Stroke::new(1.0).dashed(0.0, 2.0),
        [1.0; 4],
    );
    assert_eq!(list.dropped_degenerate(), 3);
    assert_eq!(list.segment_instance_count(), 0);
    assert!(list.paint_cmds.is_empty());
}

#[test]
fn icon_helper_pushes_one_command() {
    let mut list = DrawList::new();
    list.icon("foo", 1.0, 2.0, 16.0, 16.0);
    assert_eq!(list.icons.len(), 1);
    assert_eq!(list.icons[0].icon_key, "foo");
    assert_eq!(list.icons[0].sprite, None);
    assert_eq!(list.icons[0].tint, [1.0, 1.0, 1.0, 1.0]);
    // TL and BR corners under identity match input rect.
    assert_eq!(list.icons[0].corners[0], [1.0, 2.0]);
    assert_eq!(list.icons[0].corners[2], [17.0, 18.0]);
}

#[test]
fn icon_sprite_helper_resolves_id_and_tint() {
    let mut list = DrawList::new();
    list.icon_sprite(7, 0.0, 0.0, 24.0, 24.0, [0.5, 0.6, 0.7, 1.0]);
    assert_eq!(list.icons.len(), 1);
    assert_eq!(list.icons[0].sprite, Some(7));
    assert_eq!(list.icons[0].tint, [0.5, 0.6, 0.7, 1.0]);
    assert!(list.icons[0].icon_key.is_empty());
    assert_eq!(list.icons[0].src, None);
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn icon_msdf_records_glyph_tint_transform_and_clip() {
    use crate::render::PhosphorIcon;
    let mut list = DrawList::new();
    list.push_transform();
    list.translate(40.0, 60.0);
    list.set_tint([1.0, 1.0, 1.0, 0.5]);
    list.phosphor_icon(
        Rect::new(0.0, 0.0, 20.0, 20.0),
        PhosphorIcon::Plus,
        [1.0, 0.0, 0.0, 1.0],
    );
    assert_eq!(list.icons_msdf.len(), 1);
    let rec = list.icons_msdf[0];
    // Glyph resolved to a real (non-notdef) id in the Phosphor font.
    assert_eq!(rec.glyph.font, crate::render::IconFontId::PHOSPHOR);
    assert_ne!(rec.glyph.glyph_id, 0);
    // Tint is multiplied by the active tint stack (alpha 1.0 * 0.5).
    assert_eq!(rec.tint, [1.0, 0.0, 0.0, 0.5]);
    // The translate transform is carried (origin maps to (40, 60)).
    let o = rec.transform.transform_point([0.0, 0.0]);
    assert!((o[0] - 40.0).abs() < 1e-4 && (o[1] - 60.0).abs() < 1e-4);
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn icon_msdf_skips_zero_rect() {
    use crate::render::PhosphorIcon;
    let mut list = DrawList::new();
    list.phosphor_icon(Rect::new(0.0, 0.0, 0.0, 20.0), PhosphorIcon::X, [1.0; 4]);
    assert!(list.icons_msdf.is_empty());
}

/// The generic verb and the Phosphor convenience wrapper must produce the
/// same record — the wrapper is a resolution shortcut, not a second path.
#[cfg(feature = "phosphor-icons")]
#[test]
fn phosphor_icon_matches_the_generic_verb() {
    use crate::render::PhosphorIcon;
    let glyph = PhosphorIcon::Gear.glyph().expect("gear resolves");
    let rect = Rect::new(3.0, 4.0, 18.0, 18.0);

    let mut a = DrawList::new();
    a.phosphor_icon(rect, PhosphorIcon::Gear, [1.0; 4]);
    let mut b = DrawList::new();
    b.icon_msdf(rect, glyph, [1.0; 4]);
    assert_eq!(a.icons_msdf, b.icons_msdf);
}

#[test]
fn image_and_image_cropped_set_src() {
    let mut list = DrawList::new();
    list.image(3, Rect::new(0.0, 0.0, 32.0, 32.0), [1.0, 1.0, 1.0, 1.0]);
    list.image_cropped(
        4,
        Rect::new(0.0, 0.0, 16.0, 16.0),
        [0.0, 0.0, 0.5, 0.5],
        [1.0, 1.0, 1.0, 1.0],
    );
    assert_eq!(list.icons.len(), 2);
    assert_eq!(list.icons[0].sprite, Some(3));
    assert_eq!(list.icons[0].src, None);
    assert_eq!(list.icons[1].sprite, Some(4));
    assert_eq!(list.icons[1].src, Some([0.0, 0.0, 0.5, 0.5]));
}

#[test]
fn clip_stack_marks_emitted_commands() {
    let mut list = DrawList::new();
    let clip = Rect::new(10.0, 20.0, 30.0, 40.0);

    list.push_clip(clip);
    // Translate-only quads record chrome instances carrying the active clip.
    list.quad(0.0, 0.0, 100.0, 100.0, [1.0, 1.0, 1.0, 1.0]);
    list.text(crate::text::TextBlock::new("clipped", 0.0, 0.0));
    list.icon("icon", 0.0, 0.0, 10.0, 10.0);
    list.pop_clip();
    list.quad(0.0, 0.0, 10.0, 10.0, [1.0, 1.0, 1.0, 1.0]);

    assert_eq!(list.chrome_instance(0).unwrap().params[2], 1.0); // clip_enabled
    assert_eq!(
        list.chrome_instance(0).unwrap().clip,
        [10.0, 20.0, 30.0, 40.0]
    );
    assert_eq!(list.texts[0].clip, Some(Rect::new(10.0, 20.0, 30.0, 40.0)));
    assert_eq!(list.icons[0].clip, Some(clip));
    assert_eq!(list.icons[0].icon_key, "icon");
    assert_eq!(list.icons[0].tint, [1.0, 1.0, 1.0, 1.0]);
    assert_eq!(list.chrome_instance(1).unwrap().params[2], 0.0); // clip disabled
}

#[test]
fn clipped_text_is_cut_only_by_the_clips() {
    let mut list = DrawList::new();
    let clip = Rect::new(10.0, 20.0, 100.0, 40.0);
    list.push_clip(clip);
    // Scrolled left past the clip, and a narrow layout width: the text
    // overflows its max_width (it doesn't wrap), and that overflow is
    // visible where the clip allows.
    list.text(
        crate::text::TextBlock::new("scrolled", -500.0, 20.0)
            .with_max_width(50.0)
            .with_wrap(crate::text::WrapMode::None),
    );
    // Scrolled up by more than any fixed "tall enough" box.
    list.text(crate::text::TextBlock::new("tall", 10.0, -5000.0));
    // A block clip of its own still narrows the active clip.
    list.text(
        crate::text::TextBlock::new("own clip", 0.0, 0.0)
            .with_clip(Rect::new(50.0, 0.0, 500.0, 500.0)),
    );
    list.pop_clip();

    assert_eq!(list.texts[0].clip, Some(clip));
    assert_eq!(list.texts[1].clip, Some(clip));
    assert_eq!(list.texts[2].clip, Some(Rect::new(50.0, 20.0, 60.0, 40.0)));
}

#[test]
fn push_clip_intersects_but_exact_replaces() {
    let mut list = DrawList::new();
    // Parent clip.
    list.push_clip(Rect::new(0.0, 0.0, 50.0, 50.0));
    // Intersecting child: a larger rect is clipped down to the parent.
    list.push_clip(Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(list.current_clip(), Some(Rect::new(0.0, 0.0, 50.0, 50.0)));
    list.pop_clip();
    // Exact child: replaces the parent, even when larger.
    list.push_clip_exact(Rect::new(0.0, 0.0, 100.0, 100.0));
    assert_eq!(list.current_clip(), Some(Rect::new(0.0, 0.0, 100.0, 100.0)));
}

#[test]
fn clip_len_and_truncate_scope() {
    let mut list = DrawList::new();
    assert_eq!(list.clip_len(), 0);
    let base = list.clip_len();
    list.push_clip(Rect::new(0.0, 0.0, 10.0, 10.0));
    list.push_clip_exact(Rect::new(0.0, 0.0, 5.0, 5.0));
    assert_eq!(list.clip_len(), 2);
    list.truncate_clip(base);
    assert_eq!(list.clip_len(), 0);
    assert_eq!(list.current_clip(), None);
}

#[test]
fn byte_range_styles_keep_original_content_and_shared_storage() {
    let ranges = std::sync::Arc::new(vec![crate::TextStyleRange {
        range: 0..5,
        color: Some([1.0, 0.0, 0.0, 1.0]),
        underline: crate::Underline::None,
    }]);
    let mut list = DrawList::new();
    list.text(
        crate::TextBlock::new("local café", 0.0, 0.0).with_shared_style_ranges(ranges.clone()),
    );
    assert_eq!(list.texts[0].content, "local café");
    assert!(std::sync::Arc::ptr_eq(&list.texts[0].style_ranges, &ranges));
}

#[test]
fn underline_inherit_uses_span_then_block_colour() {
    use crate::text::{TextBlock, TextSpan, Underline};

    // Three underlined spans: Inherit-with-span-colour, Inherit-without
    // (falls back to block colour), and an explicit Colour override. Each
    // underline lands as a thin translate-only quad in chrome_instances,
    // carrying its resolved colour in `bg`.
    let span_red = [1.0, 0.0, 0.0, 1.0];
    let override_yellow = [1.0, 0.9, 0.0, 1.0];
    let mut list = DrawList::with_font_system(crate::shared_font_system());
    list.text(
        TextBlock::new("", 18.0, 10.0)
            .with_size(24.0)
            .with_color(0, 200, 0) // block green
            .with_spans(vec![
                TextSpan {
                    text: "red ".into(),
                    color: Some(span_red),
                    underline: Underline::Inherit,
                },
                TextSpan {
                    text: "green ".into(),
                    color: None,
                    underline: Underline::Inherit,
                },
                TextSpan {
                    text: "yellow".into(),
                    color: None,
                    underline: Underline::Color(override_yellow),
                },
            ]),
    );

    let block_green = [0.0, 200.0 / 255.0, 0.0, 1.0];
    let has_colour = |want: [f32; 4]| {
        list.chrome_instances().any(|c| {
            c.bg.iter()
                .zip(want.iter())
                .all(|(a, b)| (a - b).abs() < 1e-3)
        })
    };
    assert!(
        has_colour(span_red),
        "inherit underline should use span colour"
    );
    assert!(
        has_colour(block_green),
        "inherit underline w/o span colour should fall back to block colour"
    );
    assert!(
        has_colour(override_yellow),
        "explicit Colour underline should use the override"
    );
}

#[test]
fn underlines_sit_on_whole_pixels_unless_transformed() {
    use crate::text::{TextBlock, Underline};
    let block = || {
        TextBlock::new("underlined", 3.3, 10.37)
            .with_size(17.0)
            .with_style_ranges(vec![range(0..10, Underline::Color([1.0; 4]))])
    };
    let mut list = DrawList::with_font_system(crate::shared_font_system());
    list.push_transform();
    list.translate(0.0, 0.25);
    list.text(block());
    list.pop_transform();
    let snapped = list.chrome_instances().next().unwrap().rect;
    assert_eq!(
        (snapped[1].fract(), snapped[3].fract()),
        (0.0, 0.0),
        "{snapped:?}"
    );
    assert!(snapped[3] >= 1.0);

    // Turned, there are no whole pixels to keep to.
    list.clear();
    list.push_transform();
    list.rotate(0.3);
    list.text(block());
    list.pop_transform();
    // A turned quad is soup: its first and last corners span the height.
    let [a, d] = [list.vertices[0].position, list.vertices[3].position];
    let thickness = (a[0] - d[0]).hypot(a[1] - d[1]);
    assert!((thickness - 17.0 * 0.07).abs() < 1e-4, "{thickness}");
}

#[test]
fn an_underline_moves_with_a_whole_pixel_translation_even_on_a_tie() {
    use crate::text::{TextBlock, Underline};
    let block = || {
        TextBlock::new("underlined", 3.3, 10.37)
            .with_size(17.0)
            .with_style_ranges(vec![range(0..10, Underline::Color([1.0; 4]))])
    };
    let mut list = DrawList::with_font_system(crate::shared_font_system());
    let mut runs = vec![(0..10, [1.0; 4])];
    let segment_y = list.underline_segments(&block(), &mut runs)[0].y;
    let local = block().y + segment_y;
    // Where the underline lands on a half pixel: exactly, since `local`
    // and the offset share an exponent range.
    let tie = -local - 0.5;
    let mut drawn = Vec::new();
    for k in -7..=7 {
        list.clear();
        list.push_transform();
        list.translate(0.0, tie + k as f32);
        list.text(block());
        list.pop_transform();
        let y = list.chrome_instances().next().unwrap().rect[1];
        drawn.push(y - k as f32);
    }
    // Every whole-pixel move moves the underline by the same amount, on
    // either side of zero.
    assert!(drawn.iter().all(|&y| y == drawn[0]), "{drawn:?}");
}

/// The underline quads `block` emits, as `(x, width, colour)`.
fn underlines(block: crate::text::TextBlock) -> Vec<(f32, f32, [f32; 4])> {
    let mut list = DrawList::with_font_system(crate::shared_font_system());
    list.text(block);
    list.chrome_instances()
        .map(|c| (c.rect[0], c.rect[2], c.bg))
        .collect()
}

fn range(r: std::ops::Range<usize>, underline: crate::Underline) -> crate::TextStyleRange {
    crate::TextStyleRange {
        range: r,
        color: None,
        underline,
    }
}

#[test]
fn style_ranges_draw_their_underlines_under_their_own_bytes() {
    use crate::text::{TextBlock, Underline};
    let block = || TextBlock::new("my-agent-ui", 0.0, 0.0).with_size(20.0);
    let whole = underlines(
        block().with_style_ranges(vec![range(0..11, Underline::Color([1.0, 0.0, 0.0, 1.0]))]),
    );
    let part = underlines(block().with_style_ranges(vec![range(3..8, Underline::Inherit)]));
    assert_eq!(whole.len(), 1, "one underline for the whole label");
    assert_eq!(whole[0].2, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(part.len(), 1);
    let (x, w, _) = part[0];
    assert!(
        x > whole[0].0 && x + w < whole[0].0 + whole[0].1,
        "inside the label"
    );
}

#[cfg(feature = "bundled-font")]
#[test]
fn underlines_are_measured_in_the_blocks_font() {
    use crate::text::{TextBlock, Underline};
    let fs = crate::shared_font_system();
    let mono = crate::bundled_mono_font(&fs);
    assert!(mono.is_some());
    let under = |font| {
        underlines(
            TextBlock::new("illicit", 0.0, 0.0)
                .with_size(20.0)
                .with_font_opt(font)
                .with_style_ranges(vec![range(0..7, Underline::Inherit)]),
        )[0]
        .1
    };
    // Mono gives every letter the same advance; the sans `i`s and `l`s are
    // narrow, so the same word is much wider in mono.
    assert!(under(mono) > under(None) * 1.3);
}

#[test]
fn an_underline_follows_its_text_onto_the_next_line() {
    use crate::text::{TextBlock, Underline};
    let text = "the start of a link that wraps onto a second line";
    let block = TextBlock::new(text, 0.0, 0.0)
        .with_size(16.0)
        .with_max_width(160.0)
        .with_style_ranges(vec![range(13..text.len(), Underline::Inherit)]);
    let mut list = DrawList::with_font_system(crate::shared_font_system());
    list.text(block);
    let tops: Vec<f32> = list.chrome_instances().map(|c| c.rect[1]).collect();
    assert!(tops.len() >= 2, "one per line: {tops:?}");
    assert!(
        tops.windows(2).all(|pair| pair[1] > pair[0] + 10.0),
        "each under its own line: {tops:?}"
    );
}

#[test]
fn an_underline_spans_its_text_in_the_face_it_is_set_in() {
    use crate::text::{TextBlock, Underline};
    let block = || {
        TextBlock::new("bold link", 0.0, 0.0)
            .with_size(20.0)
            .with_style_ranges(vec![range(0..9, Underline::Inherit)])
    };
    let plain = underlines(block())[0].1;
    let bold = underlines(block().with_face_ranges(vec![crate::FaceRange {
        range: 0..9,
        font: None,
        weight: crate::Weight::BOLD,
        style: crate::Style::Normal,
    }]))[0]
        .1;
    assert!(bold > plain, "{bold} > {plain}");
}

#[test]
fn an_ellipsis_ends_the_underline_where_the_text_is_cut() {
    use crate::text::{TextBlock, Underline};
    let text = "a rather long project name that will not fit";
    let full = underlines(
        TextBlock::new(text, 0.0, 0.0)
            .with_size(16.0)
            .with_style_ranges(vec![range(0..text.len(), Underline::Inherit)]),
    );
    let cut = underlines(
        TextBlock::new(text, 0.0, 0.0)
            .with_size(16.0)
            .with_max_width(120.0)
            .with_ellipsis()
            .with_style_ranges(vec![range(0..text.len(), Underline::Inherit)]),
    );
    assert!(full[0].1 > 200.0, "one unwrapped line");
    assert!(cut[0].1 < 120.0, "stops before the ellipsis: {}", cut[0].1);
    // A range entirely past the cut draws nothing.
    let hidden = underlines(
        TextBlock::new(text, 0.0, 0.0)
            .with_size(16.0)
            .with_max_width(120.0)
            .with_ellipsis()
            .with_style_ranges(vec![range(30..40, Underline::Inherit)]),
    );
    assert!(hidden.is_empty());
}

// ---- Transform/tint stack tests ----

#[test]
fn quad_under_translate() {
    // Translate-only quads bake the translated rect into a chrome instance.
    let mut list = DrawList::new();
    list.translate(100.0, 50.0);
    list.quad(0.0, 0.0, 10.0, 20.0, [1.0; 4]);
    assert!(list.vertices.is_empty());
    assert_eq!(
        list.chrome_instance(0).unwrap().rect,
        [100.0, 50.0, 10.0, 20.0]
    );
}

#[test]
fn quad_gradient_assigns_corner_colors() {
    let mut list = DrawList::new();
    let tl = [1.0, 0.0, 0.0, 1.0];
    let tr = [0.0, 1.0, 0.0, 1.0];
    let br = [0.0, 0.0, 1.0, 1.0];
    let bl = [1.0, 1.0, 0.0, 1.0];
    list.quad_gradient(Rect::new(0.0, 0.0, 10.0, 20.0), [tl, tr, br, bl]);
    // Four soup vertices in TL, TR, BR, BL order, each carrying its color.
    assert_eq!(list.vertices.len(), 4);
    assert_eq!(list.vertices[0].position, [0.0, 0.0]);
    assert_eq!(list.vertices[0].color, tl);
    assert_eq!(list.vertices[1].position, [10.0, 0.0]);
    assert_eq!(list.vertices[1].color, tr);
    assert_eq!(list.vertices[2].position, [10.0, 20.0]);
    assert_eq!(list.vertices[2].color, br);
    assert_eq!(list.vertices[3].position, [0.0, 20.0]);
    assert_eq!(list.vertices[3].color, bl);
    // Two triangles → 6 indices.
    assert_eq!(list.indices, vec![0, 1, 2, 2, 3, 0]);
}

#[test]
fn quad_gradient_zero_size_is_noop() {
    let mut list = DrawList::new();
    list.quad_gradient(Rect::new(0.0, 0.0, 0.0, 20.0), [[1.0; 4]; 4]);
    list.quad_gradient(Rect::new(0.0, 0.0, 20.0, 0.0), [[1.0; 4]; 4]);
    assert!(list.vertices.is_empty());
    assert!(list.indices.is_empty());
}

#[test]
fn triangle_gradient_assigns_corner_colors() {
    let mut list = DrawList::new();
    let c0 = [1.0, 0.0, 0.0, 0.3];
    let c1 = [0.0, 1.0, 0.0, 0.3];
    let c2 = [0.0, 0.0, 1.0, 0.05];
    list.triangle_gradient((0.0, 0.0), (10.0, 0.0), (5.0, 8.0), c0, c1, c2);
    // Three soup vertices in argument order, each carrying its color, one
    // triangle of indices.
    assert_eq!(list.vertices.len(), 3);
    assert_eq!(list.vertices[0].position, [0.0, 0.0]);
    assert_eq!(list.vertices[0].color, c0);
    assert_eq!(list.vertices[1].position, [10.0, 0.0]);
    assert_eq!(list.vertices[1].color, c1);
    assert_eq!(list.vertices[2].position, [5.0, 8.0]);
    assert_eq!(list.vertices[2].color, c2);
    assert_eq!(list.indices, vec![0, 1, 2]);
}

#[test]
fn the_earliest_repaint_wins_until_the_list_is_cleared() {
    let mut list = DrawList::new();
    assert_eq!(list.next_repaint(), None);
    list.repaint_after(1.0);
    list.repaint_after(0.25);
    list.repaint_after(3.0);
    assert_eq!(list.next_repaint(), Some(0.25));
    list.animating();
    assert_eq!(list.next_repaint(), Some(0.0));
    list.clear();
    assert_eq!(list.next_repaint(), None);
    // Nonsense asks for a frame now rather than none.
    list.repaint_after(f32::NAN);
    assert_eq!(list.next_repaint(), Some(0.0));
    list.clear();
    list.repaint_after(-2.0);
    assert_eq!(list.next_repaint(), Some(0.0));
}

#[test]
fn a_triangle_strip_shares_each_corner_between_its_triangles() {
    let mut list = DrawList::new();
    let (top, clear) = ([1.0, 0.0, 0.0, 0.3], [1.0, 0.0, 0.0, 0.0]);
    // An area under three points: each point and the baseline under it.
    let corners = [(0.0, 2.0), (10.0, 5.0), (20.0, 1.0)]
        .into_iter()
        .flat_map(|(x, y)| [((x, y), top), ((x, 8.0), clear)]);
    list.triangle_strip(corners);
    assert_eq!(
        list.vertices.len(),
        6,
        "two corners a point, not six a segment"
    );
    assert_eq!(list.vertices[1].position, [0.0, 8.0]);
    assert_eq!(list.vertices[1].color, clear);
    assert_eq!(list.vertices[2].color, top);
    assert_eq!(list.indices, vec![0, 1, 2, 1, 2, 3, 2, 3, 4, 3, 4, 5]);

    // Under two corners there is nothing to draw.
    let mut list = DrawList::new();
    list.triangle_strip([((0.0, 0.0), top), ((1.0, 1.0), top)]);
    assert!(list.vertices.is_empty() && list.indices.is_empty());
}

#[test]
fn triangle_gradient_matches_triangle_for_flat_colors() {
    let mut g = DrawList::new();
    let mut f = DrawList::new();
    let c = [0.2, 0.5, 0.9, 0.5];
    g.triangle_gradient((0.0, 0.0), (9.0, 1.0), (4.0, 7.0), c, c, c);
    f.triangle((0.0, 0.0), (9.0, 1.0), (4.0, 7.0), c);
    assert_eq!(g.vertices, f.vertices);
    assert_eq!(g.indices, f.indices);
}

#[test]
fn horizontal_gradient_sets_left_right_corners() {
    let mut list = DrawList::new();
    let left = [1.0, 0.0, 0.0, 1.0];
    let right = [0.0, 0.0, 1.0, 1.0];
    list.horizontal_gradient(Rect::new(0.0, 0.0, 10.0, 20.0), left, right);
    // TL=left, TR=right, BR=right, BL=left.
    assert_eq!(list.vertices[0].color, left);
    assert_eq!(list.vertices[1].color, right);
    assert_eq!(list.vertices[2].color, right);
    assert_eq!(list.vertices[3].color, left);
}

#[test]
fn vertical_gradient_sets_top_bottom_corners() {
    let mut list = DrawList::new();
    let top = [1.0, 0.0, 0.0, 1.0];
    let bottom = [0.0, 0.0, 1.0, 1.0];
    list.vertical_gradient(Rect::new(0.0, 0.0, 10.0, 20.0), top, bottom);
    // TL=top, TR=top, BR=bottom, BL=bottom.
    assert_eq!(list.vertices[0].color, top);
    assert_eq!(list.vertices[1].color, top);
    assert_eq!(list.vertices[2].color, bottom);
    assert_eq!(list.vertices[3].color, bottom);
}

#[test]
fn linear_gradient_at_90_degrees_matches_horizontal() {
    let start = [1.0, 0.0, 0.0, 1.0];
    let end = [0.0, 1.0, 0.0, 1.0];
    let rect = Rect::new(3.0, 5.0, 10.0, 20.0);

    let mut a = DrawList::new();
    a.linear_gradient(rect, start, end, GradientAxis::Angle(90.0));
    let mut b = DrawList::new();
    b.horizontal_gradient(rect, start, end);

    for (va, vb) in a.vertices.iter().zip(b.vertices.iter()) {
        for k in 0..4 {
            assert!(
                (va.color[k] - vb.color[k]).abs() < 1e-5,
                "90° should equal the horizontal gradient"
            );
        }
    }
}

#[test]
fn linear_gradient_at_180_degrees_matches_vertical() {
    let start = [1.0, 0.0, 0.0, 1.0];
    let end = [0.0, 1.0, 0.0, 1.0];
    let rect = Rect::new(3.0, 5.0, 10.0, 20.0);

    let mut a = DrawList::new();
    a.linear_gradient(rect, start, end, GradientAxis::Angle(180.0));
    let mut b = DrawList::new();
    b.vertical_gradient(rect, start, end);

    for (va, vb) in a.vertices.iter().zip(b.vertices.iter()) {
        for k in 0..4 {
            assert!(
                (va.color[k] - vb.color[k]).abs() < 1e-5,
                "180° should equal the vertical gradient"
            );
        }
    }
}

#[test]
fn linear_gradient_zero_size_is_noop() {
    let mut list = DrawList::new();
    list.linear_gradient(
        Rect::new(0.0, 0.0, 0.0, 20.0),
        [1.0; 4],
        [0.0; 4],
        GradientAxis::Angle(40.0),
    );
    assert!(list.vertices.is_empty());
    assert!(list.indices.is_empty());
}

#[test]
fn radial_gradient_builds_fan_with_center_and_ring() {
    let mut list = DrawList::new();
    let inner = [1.0, 1.0, 1.0, 1.0];
    let outer = [0.0, 0.0, 0.0, 0.0];
    let segments = 8;
    list.radial_gradient(Rect::new(0.0, 0.0, 40.0, 40.0), inner, outer, segments);

    // 1 center vertex + `segments` ring vertices.
    assert_eq!(list.vertices.len() as u32, 1 + segments);
    // Center color = inner; ring colors = outer.
    assert_eq!(list.vertices[0].color, inner);
    for v in &list.vertices[1..] {
        assert_eq!(v.color, outer);
    }
    // One triangle per wedge → 3 * segments indices, every triangle shares
    // the center vertex (index 0).
    assert_eq!(list.indices.len() as u32, 3 * segments);
    for tri in list.indices.chunks(3) {
        assert_eq!(tri[0], 0, "each wedge fans from the center vertex");
    }
}

#[test]
fn radial_gradient_clamps_segments_and_zero_size_is_noop() {
    let mut list = DrawList::new();
    // segments < 3 is clamped up to 3 (a triangle).
    list.radial_gradient(Rect::new(0.0, 0.0, 10.0, 10.0), [1.0; 4], [0.0; 4], 1);
    assert_eq!(list.vertices.len(), 1 + 3);

    let mut empty = DrawList::new();
    empty.radial_gradient(Rect::new(0.0, 0.0, 0.0, 10.0), [1.0; 4], [0.0; 4], 16);
    assert!(empty.vertices.is_empty());
    assert!(empty.indices.is_empty());
}

#[test]
fn quad_under_translate_then_scale() {
    let mut list = DrawList::new();
    list.translate(10.0, 20.0);
    list.scale(2.0, 3.0);
    list.quad(0.0, 0.0, 5.0, 5.0, [1.0; 4]);
    // local (0,0) -> scale -> (0,0) -> translate -> (10,20)
    assert_eq!(list.vertices[0].position, [10.0, 20.0]);
    // local (5,5) -> scale -> (10,15) -> translate -> (20,35)
    assert_eq!(list.vertices[2].position, [20.0, 35.0]);
}

#[test]
fn rotated_rounded_rect_is_one_instance_carrying_the_transform() {
    let mut list = DrawList::new();
    list.rotate(std::f32::consts::FRAC_PI_4);
    let rect = Rect::new(10.0, 10.0, 20.0, 20.0);
    list.rounded_rect(rect, 4.0, [1.0; 4]);
    assert_one_rotated_instance(&list, rect, std::f32::consts::FRAC_PI_4, 0.0, 0.0);
}

#[test]
fn color_multiplies_with_tint() {
    let mut list = DrawList::new();
    list.set_tint([0.5, 0.5, 0.5, 1.0]);
    list.quad(0.0, 0.0, 10.0, 10.0, [0.4, 0.6, 0.8, 1.0]);
    // Tint is baked into the chrome instance's bg color (fill: border == bg).
    let inst = list.chrome_instance(0).unwrap();
    assert!(approx(inst.bg[0], 0.2));
    assert!(approx(inst.bg[1], 0.3));
    assert!(approx(inst.bg[2], 0.4));
    assert!(approx(inst.bg[3], 1.0));
}

#[test]
fn push_pop_restores_transform() {
    let mut list = DrawList::new();
    list.translate(10.0, 20.0);
    list.push_transform();
    list.translate(5.0, 5.0);
    assert_eq!(list.current_transform(), Affine2::translation(15.0, 25.0));
    list.pop_transform();
    assert_eq!(list.current_transform(), Affine2::translation(10.0, 20.0));
}

#[test]
fn push_pop_restores_tint() {
    let mut list = DrawList::new();
    list.set_tint([0.5, 0.5, 0.5, 1.0]);
    list.push_tint();
    list.multiply_tint([0.5, 0.5, 0.5, 1.0]);
    assert_eq!(list.current_tint(), [0.25, 0.25, 0.25, 1.0]);
    list.pop_tint();
    assert_eq!(list.current_tint(), [0.5, 0.5, 0.5, 1.0]);
}

#[test]
fn pop_when_at_base_does_not_underflow() {
    let mut list = DrawList::new();
    list.pop_transform();
    list.pop_transform();
    list.pop_tint();
    list.pop_tint();
    assert_eq!(list.current_transform(), Affine2::IDENTITY);
    assert_eq!(list.current_tint(), [1.0, 1.0, 1.0, 1.0]);
}

#[test]
fn nested_push_pop_balances() {
    let mut list = DrawList::new();
    list.push_transform();
    list.translate(1.0, 0.0);
    list.push_transform();
    list.translate(2.0, 0.0);
    list.push_transform();
    list.translate(4.0, 0.0);
    assert_eq!(list.current_transform(), Affine2::translation(7.0, 0.0));
    list.pop_transform();
    assert_eq!(list.current_transform(), Affine2::translation(3.0, 0.0));
    list.pop_transform();
    assert_eq!(list.current_transform(), Affine2::translation(1.0, 0.0));
    list.pop_transform();
    assert_eq!(list.current_transform(), Affine2::IDENTITY);
}

#[test]
fn icon_corners_transformed_under_scale() {
    let mut list = DrawList::new();
    list.scale(2.0, 2.0);
    list.icon("foo", 5.0, 5.0, 10.0, 10.0);
    let c = list.icons[0].corners;
    assert_eq!(c[0], [10.0, 10.0]);
    assert_eq!(c[2], [30.0, 30.0]);
}

// ---- chrome_rect (instanced SDF) tests ----

#[test]
fn chrome_rect_fast_path_records_one_instance() {
    let mut list = DrawList::new();
    list.chrome_rect(
        Rect::new(10.0, 20.0, 80.0, 30.0),
        6.0,
        2.0,
        [0.1, 0.2, 0.3, 1.0],
        [0.4, 0.5, 0.6, 1.0],
    );
    // One instance, one Chrome command, no soup geometry.
    assert_eq!(list.chrome_instance_count(), 1);
    assert_eq!(
        list.paint_cmds,
        vec![super::PaintCmd::Analytic { instances: 0..1 }]
    );
    assert!(list.vertices.is_empty());
    let inst = list.chrome_instance(0).unwrap();
    assert_eq!(inst.rect, [10.0, 20.0, 80.0, 30.0]);
    assert_eq!(inst.bg, [0.1, 0.2, 0.3, 1.0]);
    assert_eq!(inst.border, [0.4, 0.5, 0.6, 1.0]);
    // Radius, thickness, no clip, and the (vertical) fill direction's y.
    assert_eq!(inst.params, [6.0, 2.0, 0.0, 1.0]);
}

#[test]
fn chrome_rect_bakes_translation_into_world_rect() {
    let mut list = DrawList::new();
    list.translate(100.0, 50.0);
    list.chrome_rect(
        Rect::new(5.0, 5.0, 20.0, 10.0),
        0.0,
        0.0,
        [1.0; 4],
        [0.0; 4],
    );
    assert_eq!(
        list.chrome_instance(0).unwrap().rect,
        [105.0, 55.0, 20.0, 10.0]
    );
}

#[test]
fn chrome_rect_consecutive_calls_batch_into_one_run() {
    let mut list = DrawList::new();
    for i in 0..4 {
        list.chrome_rect(
            Rect::new(i as f32 * 10.0, 0.0, 8.0, 8.0),
            4.0,
            1.0,
            [1.0; 4],
            [0.0; 4],
        );
    }
    assert_eq!(list.chrome_instance_count(), 4);
    // All four collapse into a single contiguous Chrome run.
    assert_eq!(
        list.paint_cmds,
        vec![super::PaintCmd::Analytic { instances: 0..4 }]
    );
}

#[test]
fn chrome_rect_interleaves_with_soup_in_order() {
    let mut list = DrawList::new();
    // soup, chrome, soup, chrome. `triangle` stays in the soup (it is not
    // instanced), so it produces genuine Soup runs to interleave with chrome.
    list.triangle((0.0, 0.0), (10.0, 0.0), (0.0, 10.0), [1.0; 4]); // 3 indices
    list.chrome_rect(Rect::new(0.0, 0.0, 8.0, 8.0), 2.0, 1.0, [1.0; 4], [0.0; 4]);
    list.triangle((0.0, 0.0), (10.0, 0.0), (0.0, 10.0), [1.0; 4]); // 3 more indices
    list.chrome_rect(Rect::new(0.0, 0.0, 8.0, 8.0), 2.0, 1.0, [1.0; 4], [0.0; 4]);
    assert_eq!(
        list.paint_cmds,
        vec![
            super::PaintCmd::Soup { indices: 0..3 },
            super::PaintCmd::Analytic { instances: 0..1 },
            super::PaintCmd::Soup { indices: 3..6 },
            super::PaintCmd::Analytic { instances: 1..2 },
        ]
    );
    // Trailing soup (after the last command) is implicit: committed cursor
    // sits at the last flush, anything past it is the trailing run.
    assert_eq!(list.soup_committed_indices, 6);
    assert_eq!(list.indices.len(), 6);
}

#[test]
fn chrome_rect_trailing_soup_left_uncommitted() {
    let mut list = DrawList::new();
    list.chrome_rect(Rect::new(0.0, 0.0, 8.0, 8.0), 2.0, 1.0, [1.0; 4], [0.0; 4]);
    list.triangle((0.0, 0.0), (10.0, 0.0), (0.0, 10.0), [1.0; 4]); // soup after chrome
    // The trailing triangle is NOT in a command; the renderer draws
    // indices[committed..total] as the trailing run.
    assert_eq!(
        list.paint_cmds,
        vec![super::PaintCmd::Analytic { instances: 0..1 }]
    );
    assert_eq!(list.soup_committed_indices, 0);
    assert_eq!(list.indices.len(), 3);
}

#[test]
fn rotated_chrome_rect_is_one_instance_carrying_the_transform() {
    let mut list = DrawList::new();
    list.translate(5.0, 7.0);
    list.rotate(std::f32::consts::FRAC_PI_4);
    let rect = Rect::new(0.0, 0.0, 40.0, 20.0);
    list.chrome_rect_gradient(rect, 6.0, 2.0, [1.0; 4], [0.2; 4], [0.5; 4]);
    assert_one_rotated_instance(&list, rect, std::f32::consts::FRAC_PI_4, 5.0, 7.0);
    let inst = list.chrome_instance(0).unwrap();
    // The gradient lives inside the rounded shape (one instance), not in a
    // square quad painted over it.
    assert_eq!(inst.bg, [1.0; 4]);
    assert_eq!(inst.bg2, [0.2; 4]);
    assert!(approx(inst.widths[0], 2.0));
}

#[test]
fn chrome_rect_applies_tint() {
    let mut list = DrawList::new();
    list.set_tint([0.5, 0.5, 0.5, 1.0]);
    list.chrome_rect(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        0.0,
        1.0,
        [0.4, 0.6, 0.8, 1.0],
        [0.2, 0.2, 0.2, 1.0],
    );
    let inst = list.chrome_instance(0).unwrap();
    assert!(approx(inst.bg[0], 0.2) && approx(inst.bg[1], 0.3) && approx(inst.bg[2], 0.4));
    assert!(approx(inst.border[0], 0.1));
}

#[test]
fn paint_quad_records_affine_gradient_radii_widths_tint_and_order() {
    let mut list = DrawList::new();
    list.triangle((0.0, 0.0), (4.0, 0.0), (0.0, 4.0), [1.0; 4]);
    list.set_tint([0.5, 0.25, 1.0, 0.5]);
    list.rotate(0.25);
    list.paint_quad(
        Rect::new(2.0, 3.0, 40.0, 20.0),
        QuadStyle {
            background: Background::LinearGradient {
                start: [0.8, 0.4, 0.2, 1.0],
                end: [0.2, 0.4, 0.8, 0.5],
                axis: GradientAxis::Horizontal,
            },
            border_widths: EdgeWidths::new(1.0, 2.0, 3.0, 4.0),
            border_color: [0.6, 0.8, 0.2, 1.0],
            corner_radii: CornerRadii::new(2.0, 4.0, 6.0, 8.0),
        },
    );
    let inst = list.chrome_instance(0).unwrap();
    assert_eq!(inst.rect, [2.0, 3.0, 40.0, 20.0]);
    assert_eq!(inst.widths, [1.0, 2.0, 3.0, 4.0]);
    assert_eq!(inst.radii, [2.0, 4.0, 6.0, 8.0]);
    assert_eq!(inst.translation[3], 1.0);
    assert_eq!(inst.bg, [0.4, 0.1, 0.2, 0.5]);
    assert_eq!(inst.border, [0.3, 0.2, 0.2, 0.5]);
    assert_eq!(
        list.paint_cmds,
        vec![
            PaintCmd::Soup { indices: 0..3 },
            PaintCmd::Analytic { instances: 0..1 },
        ]
    );
}

#[test]
fn an_angled_quad_gradient_records_its_direction() {
    let mut list = DrawList::new();
    let gradient = |axis| QuadStyle {
        background: Background::LinearGradient {
            start: [1.0, 0.0, 0.0, 1.0],
            end: [0.0, 0.0, 1.0, 1.0],
            axis,
        },
        ..Default::default()
    };
    let rect = Rect::new(0.0, 0.0, 40.0, 20.0);
    list.paint_quad(rect, gradient(GradientAxis::Angle(135.0)));
    list.paint_quad(rect, gradient(GradientAxis::Vertical));
    list.paint_quad(rect, QuadStyle::default());
    let direction = |index| {
        let inst = list.chrome_instance(index).unwrap();
        [inst.translation[3], inst.params[3]]
    };
    let diagonal = std::f32::consts::FRAC_1_SQRT_2;
    let [x, y] = direction(0);
    assert!(approx(x, diagonal) && approx(y, diagonal), "{x} {y}");
    assert_eq!(direction(1), [0.0, 1.0]);
    assert_eq!(direction(2), [0.0, 1.0], "a solid fill reads as vertical");
}

#[test]
fn an_opaque_angled_background_matches_linear_gradient() {
    let (start, end) = ([1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 1.0]);
    let rect = Rect::new(3.0, 5.0, 40.0, 20.0);
    let axis = GradientAxis::Angle(45.0);
    let mut a = DrawList::new();
    a.paint_background_opaque(rect, Background::LinearGradient { start, end, axis });
    let mut b = DrawList::new();
    b.linear_gradient(rect, start, end, axis);
    let colors = |list: &DrawList| list.vertices.iter().map(|v| v.color).collect::<Vec<_>>();
    assert_eq!(colors(&a), colors(&b));
    // 45°: bottom left (the fourth corner) starts, top right ends.
    assert_eq!(a.vertices[3].color, start);
    assert_eq!(a.vertices[1].color, end);
}

#[test]
fn paint_quad_helpers_and_edge_line_are_fixed_size() {
    let mut list = DrawList::new();
    list.reserve_analytic_instances(4);
    let retained_capacity = list.analytic_instance_capacity();
    list.paint_quad_background(
        Rect::new(0.0, 0.0, 20.0, 10.0),
        Background::Solid([1.0; 4]),
        CornerRadii::new(1.0, 2.0, 3.0, 4.0),
    );
    list.paint_quad_border(
        Rect::new(0.0, 0.0, 20.0, 10.0),
        EdgeWidths::new(1.0, 2.0, 3.0, 4.0),
        [0.5; 4],
        CornerRadii::uniform(4.0),
    );
    list.edge_line(Rect::new(5.0, 6.0, 20.0, 10.0), Edge::Right, 2.0, [1.0; 4]);
    assert_eq!(list.chrome_instance_count(), 3);
    assert_eq!(list.chrome_instance(0).unwrap().widths, [0.0; 4]);
    assert_eq!(
        list.chrome_instance(1).unwrap().widths,
        [1.0, 2.0, 3.0, 4.0]
    );
    assert_eq!(
        list.chrome_instance(2).unwrap().rect,
        [23.0, 6.0, 2.0, 10.0]
    );
    assert_eq!(list.analytic_instance_capacity(), retained_capacity);
    list.clear();
    assert_eq!(list.analytic_instance_capacity(), retained_capacity);
}

#[test]
fn chrome_rect_records_active_clip() {
    let mut list = DrawList::new();
    list.push_clip(Rect::new(5.0, 6.0, 30.0, 40.0));
    list.chrome_rect(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        0.0,
        0.0,
        [1.0; 4],
        [0.0; 4],
    );
    let inst = list.chrome_instance(0).unwrap();
    assert_eq!(inst.clip, [5.0, 6.0, 30.0, 40.0]);
    assert_eq!(inst.params[2], 1.0); // clip_enabled
}

#[test]
fn chrome_rect_zero_size_draws_nothing() {
    let mut list = DrawList::new();
    list.chrome_rect(Rect::new(0.0, 0.0, 0.0, 10.0), 4.0, 1.0, [1.0; 4], [0.0; 4]);
    assert!(list.chrome_instance_count() == 0);
    assert!(list.paint_cmds.is_empty());
}

#[test]
fn clear_resets_chrome_state() {
    let mut list = DrawList::new();
    list.quad(0.0, 0.0, 10.0, 10.0, [1.0; 4]);
    list.chrome_rect(Rect::new(0.0, 0.0, 8.0, 8.0), 2.0, 1.0, [1.0; 4], [0.0; 4]);
    assert!(list.chrome_instance_count() != 0);
    assert!(!list.paint_cmds.is_empty());
    list.clear();
    assert!(list.chrome_instance_count() == 0);
    assert!(list.paint_cmds.is_empty());
    assert_eq!(list.soup_committed_indices, 0);
}

// ---- Debug scopes ----

#[test]
fn debug_scope_records_span_of_emitted_primitives() {
    let mut list = DrawList::new();
    list.chrome_rect(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        0.0,
        0.0,
        [1.0; 4],
        [0.0; 4],
    );
    list.push_debug_scope("inner");
    list.chrome_rect(Rect::new(0.0, 0.0, 5.0, 5.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);
    list.chrome_rect(Rect::new(5.0, 0.0, 5.0, 5.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);
    list.pop_debug_scope();
    list.chrome_rect(Rect::new(0.0, 0.0, 3.0, 3.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);

    let scopes = list.debug_scopes();
    assert_eq!(scopes.len(), 1);
    let s = &scopes[0];
    assert_eq!(s.name, "inner");
    assert!(s.closed);
    // The scope owns exactly the two chrome rects drawn between push and pop.
    assert_eq!(s.start.chrome_instances, 1);
    assert_eq!(s.end.chrome_instances, 3);
    assert_eq!(s.counts().chrome_instances, 2);
    assert_eq!(s.counts().total(), 2);
}

#[test]
fn debug_scopes_nest_with_parent_and_depth() {
    let mut list = DrawList::new();
    list.push_debug_scope("window");
    list.push_debug_scope("row");
    list.push_debug_scope("button");
    list.pop_debug_scope();
    list.pop_debug_scope();
    list.pop_debug_scope();

    let s = list.debug_scopes();
    assert_eq!(s.len(), 3);
    assert_eq!((s[0].parent, s[0].depth), (None, 0));
    assert_eq!((s[1].parent, s[1].depth), (Some(0), 1));
    assert_eq!((s[2].parent, s[2].depth), (Some(1), 2));
    assert!(s.iter().all(|sc| sc.closed));
    assert_eq!(list.debug_scope_depth(), 0);
}

#[test]
fn sibling_scopes_get_the_same_parent() {
    let mut list = DrawList::new();
    list.push_debug_scope("panel");
    list.push_debug_scope("a");
    list.pop_debug_scope();
    list.push_debug_scope("b");
    list.pop_debug_scope();
    list.pop_debug_scope();

    let s = list.debug_scopes();
    assert_eq!(s[1].parent, Some(0));
    assert_eq!(s[2].parent, Some(0));
    assert_eq!(s[1].depth, 1);
    assert_eq!(s[2].depth, 1);
}

#[test]
fn declared_rect_is_transformed_to_world_space() {
    let mut list = DrawList::new();
    list.push_transform();
    list.translate(100.0, 50.0);
    list.push_debug_scope_rect("moved", Rect::new(10.0, 10.0, 20.0, 20.0));
    list.pop_debug_scope();
    list.pop_transform();

    let declared = list.debug_scopes()[0].declared.expect("declared rect");
    assert_eq!(
        (declared.x, declared.y, declared.width, declared.height),
        (110.0, 60.0, 20.0, 20.0)
    );
}

#[test]
fn scope_records_active_clip() {
    let mut list = DrawList::new();
    list.push_clip(Rect::new(5.0, 6.0, 30.0, 40.0));
    list.push_debug_scope("clipped");
    list.pop_debug_scope();
    list.pop_clip();
    list.push_debug_scope("unclipped");
    list.pop_debug_scope();

    let s = list.debug_scopes();
    assert_eq!(s[0].clip, Some(Rect::new(5.0, 6.0, 30.0, 40.0)));
    assert_eq!(s[1].clip, None);
}

#[test]
fn unpopped_scope_stays_open() {
    let mut list = DrawList::new();
    list.push_debug_scope("leaked");
    list.chrome_rect(Rect::new(0.0, 0.0, 4.0, 4.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);

    let s = &list.debug_scopes()[0];
    assert!(
        !s.closed,
        "an unpopped scope must be flagged, not silently closed"
    );
    assert_eq!(s.end, s.start, "end is only stamped on pop");
    assert_eq!(list.debug_scope_depth(), 1);
}

#[test]
fn pop_without_push_is_a_noop() {
    let mut list = DrawList::new();
    list.pop_debug_scope();
    list.pop_debug_scope();
    assert!(list.debug_scopes().is_empty());
    assert_eq!(list.debug_scope_depth(), 0);
}

#[test]
fn truncate_debug_scopes_closes_back_to_depth() {
    let mut list = DrawList::new();
    list.push_debug_scope("a");
    list.push_debug_scope("b");
    list.push_debug_scope("c");
    list.truncate_debug_scopes(1);

    assert_eq!(list.debug_scope_depth(), 1);
    let s = list.debug_scopes();
    assert!(!s[0].closed, "the scope at the retained depth stays open");
    assert!(s[1].closed);
    assert!(s[2].closed);
}

#[test]
fn clear_resets_debug_scopes() {
    let mut list = DrawList::new();
    list.push_debug_scope("stale");
    list.chrome_rect(Rect::new(0.0, 0.0, 4.0, 4.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);
    list.pop_debug_scope();
    assert_eq!(list.debug_scopes().len(), 1);

    list.clear();
    assert!(list.debug_scopes().is_empty());
    assert_eq!(list.debug_scope_depth(), 0);
}

#[test]
fn scopes_cost_nothing_when_unused() {
    let mut list = DrawList::new();
    list.quad(0.0, 0.0, 10.0, 10.0, [1.0; 4]);
    assert!(list.debug_scopes().is_empty());
    assert_eq!(list.debug_scope_depth(), 0);
}

#[test]
fn adjacent_scopes_own_disjoint_ranges_despite_command_run_merging() {
    // `push_chrome_instance` MERGES consecutive chrome draws into one
    // `PaintCmd::Chrome` run by mutating the last command in place, so
    // `paint_cmds` is NOT append-only and must never be spanned. The
    // instance buffers themselves are, which is what scopes rely on.
    let mut list = DrawList::new();
    list.push_debug_scope("a");
    list.chrome_rect(Rect::new(0.0, 0.0, 5.0, 5.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);
    list.pop_debug_scope();
    list.push_debug_scope("b");
    list.chrome_rect(Rect::new(5.0, 0.0, 5.0, 5.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);
    list.pop_debug_scope();

    // One merged draw command spanning both scopes...
    assert_eq!(
        list.paint_cmds.len(),
        1,
        "runs merge across the scope boundary"
    );
    // ...but the scopes still own disjoint, correct instance ranges.
    let s = list.debug_scopes();
    assert_eq!(
        (s[0].start.chrome_instances, s[0].end.chrome_instances),
        (0, 1)
    );
    assert_eq!(
        (s[1].start.chrome_instances, s[1].end.chrome_instances),
        (1, 2)
    );
}

// ---- Degenerate-drop counter ----

#[test]
fn degenerate_quad_is_counted_not_silently_lost() {
    let mut list = DrawList::new();
    // The classic bug: padding ate the whole width.
    list.quad(10.0, 10.0, -4.0, 20.0, [1.0; 4]);
    assert!(list.vertices.is_empty(), "nothing is drawn");
    assert!(list.chrome_instance_count() == 0);
    assert_eq!(list.dropped_degenerate(), 1, "but the drop is recorded");
}

#[test]
fn degenerate_drops_counted_across_primitive_kinds() {
    let mut list = DrawList::new();
    list.quad(0.0, 0.0, 0.0, 10.0, [1.0; 4]);
    list.chrome_rect(Rect::new(0.0, 0.0, 10.0, 0.0), 0.0, 0.0, [1.0; 4], [0.0; 4]);
    list.rect_outline(Rect::new(0.0, 0.0, 10.0, 10.0), 0.0, [1.0; 4]);
    list.circle((5.0, 5.0), 0.0, [1.0; 4]);
    list.line([0.0, 0.0], [10.0, 0.0], -1.0, [1.0; 4]);
    assert_eq!(list.dropped_degenerate(), 5);
}

#[test]
fn rounded_rect_fallback_counts_the_drop_only_once() {
    // `rounded_rect` delegates a degenerate rect to `quad`; only the
    // delegate may count it, or one mistake reads as two.
    let mut list = DrawList::new();
    list.rounded_rect(Rect::new(0.0, 0.0, -5.0, 10.0), 4.0, [1.0; 4]);
    assert_eq!(list.dropped_degenerate(), 1);
}

#[test]
fn healthy_primitives_do_not_count_as_drops() {
    let mut list = DrawList::new();
    list.quad(0.0, 0.0, 10.0, 10.0, [1.0; 4]);
    list.chrome_rect(Rect::new(0.0, 0.0, 8.0, 8.0), 2.0, 1.0, [1.0; 4], [0.0; 4]);
    list.circle((5.0, 5.0), 3.0, [1.0; 4]);
    assert_eq!(list.dropped_degenerate(), 0);
}

#[test]
fn scope_spans_the_drop_counter() {
    let mut list = DrawList::new();
    list.quad(0.0, 0.0, -1.0, 5.0, [1.0; 4]); // outside any scope
    list.push_debug_scope("toolbar");
    list.quad(0.0, 0.0, -1.0, 5.0, [1.0; 4]);
    list.quad(0.0, 0.0, 5.0, -1.0, [1.0; 4]);
    list.pop_debug_scope();

    let s = &list.debug_scopes()[0];
    assert_eq!(s.counts().dropped_degenerate, 2, "attributed to the scope");
    assert!(
        s.counts().is_empty(),
        "a scope that only dropped draws nothing"
    );
    assert_eq!(
        list.dropped_degenerate(),
        3,
        "list-wide total includes the loose one"
    );
}

#[test]
fn clear_resets_the_drop_counter() {
    let mut list = DrawList::new();
    list.quad(0.0, 0.0, -1.0, 5.0, [1.0; 4]);
    assert_eq!(list.dropped_degenerate(), 1);
    list.clear();
    assert_eq!(list.dropped_degenerate(), 0);
}

#[test]
fn heap_bytes_counts_what_the_buffers_reserved() {
    let mut list = DrawList::new();
    let empty = list.heap_bytes();
    list.reserve_analytic_instances(10);
    assert_eq!(
        list.heap_bytes() - empty,
        list.analytic_instance_capacity() * std::mem::size_of::<crate::AnalyticInstance>()
    );
    let before = list.heap_bytes();
    list.clear();
    assert_eq!(list.heap_bytes(), before, "clear keeps the capacity");
}

#[test]
fn prim_counts_since_saturates_and_totals_triangles() {
    let a = PrimCounts {
        indices: 6,
        texts: 1,
        ..PrimCounts::default()
    };
    let b = PrimCounts {
        indices: 12,
        texts: 3,
        chrome_instances: 2,
        ..PrimCounts::default()
    };
    let d = b.since(a);
    assert_eq!(d.indices, 6);
    assert_eq!(d.texts, 2);
    assert_eq!(d.chrome_instances, 2);
    // 6 indices = 2 triangles, + 2 texts + 2 chrome
    assert_eq!(d.total(), 6);
    // reversed subtraction saturates rather than underflowing
    assert!(a.since(b).is_empty());
}

#[test]
fn nine_slice_carries_transform() {
    let mut list = DrawList::new();
    list.translate(50.0, 60.0);
    list.scale(2.0, 2.0);
    list.nine_slice_id(0, 0.0, 0.0, 10.0, 10.0, [1.0; 4]);
    let n = &list.nine_slices[0];
    // Local (0,0) -> world (50,60); local (10,10) -> (70,80).
    let tl = n.transform.transform_point([0.0, 0.0]);
    let br = n.transform.transform_point([10.0, 10.0]);
    assert!(approx(tl[0], 50.0) && approx(tl[1], 60.0));
    assert!(approx(br[0], 70.0) && approx(br[1], 80.0));
}

#[test]
fn css_spread_radius_matches_positive_and_negative_numeric_cases() {
    assert!(approx(css_spread_radius(12.0, 4.0), 16.0));
    assert!(approx(css_spread_radius(2.0, 4.0), 5.5));
    assert!(approx(css_spread_radius(0.0, 4.0), 0.0));
    assert!(approx(css_spread_radius(12.0, -4.0), 8.0));
    assert!(approx(css_spread_radius(2.0, -4.0), 0.0));
}

#[test]
fn shadow_radius_overlap_normalization_scales_asymmetric_corners() {
    let expanded = [2.0, 12.0, 4.0, 8.0].map(|radius| css_spread_radius(radius, 4.0));
    assert_eq!(expanded, [5.5, 16.0, 8.0, 12.0]);
    assert_eq!(normalize_shadow_radii(expanded, 48.0, 28.0), expanded);

    let radii = normalize_shadow_radii([80.0, 40.0, 20.0, 10.0], 100.0, 40.0);
    // The left-side overlap (80 + 10 over a 40px height) is limiting, so
    // the CSS overlap factor is 4/9 and applies uniformly to every corner.
    let expected = [320.0 / 9.0, 160.0 / 9.0, 80.0 / 9.0, 40.0 / 9.0];
    for (actual, expected) in radii.into_iter().zip(expected) {
        assert!(approx(actual, expected), "{actual} != {expected}");
    }

    let contracted = [
        css_spread_radius(radii[0], -8.0),
        css_spread_radius(radii[1], -8.0),
        css_spread_radius(radii[2], -8.0),
        css_spread_radius(radii[3], -8.0),
    ];
    let contracted = normalize_shadow_radii(contracted, 84.0, 24.0);
    // After -8 spread the left-side sum is limiting; 27/31 overlap scale.
    let expected = [24.0, 264.0 / 31.0, 24.0 / 31.0, 0.0];
    for (actual, expected) in contracted.into_iter().zip(expected) {
        assert!(approx(actual, expected), "{actual} != {expected}");
    }
}

#[test]
fn analytic_shadow_normalizes_geometry_and_affine() {
    let mut dl = DrawList::new();
    dl.push_transform();
    dl.translate(7.0, 9.0);
    dl.rotate(0.25);
    dl.box_shadow_outset(
        Rect::new(10.0, 20.0, 100.0, 40.0),
        CornerRadii::new(80.0, 40.0, 20.0, 10.0),
        BoxShadow {
            offset: [3.0, -2.0],
            blur: 8.0,
            spread: 4.0,
            color: [0.2, 0.3, 0.4, 0.5],
            inset: false,
        },
    );
    let s = dl.shadow_instance(0).unwrap();
    assert_eq!(s.shadow_rect, [9.0, 14.0, 108.0, 48.0]);
    // Rotation preserves an isotropic sigma=blur/2 kernel.
    assert!(approx(s.params[0], 4.0));
    assert!(approx(s.params[2], 4.0));
    assert!(approx(s.params[3], 0.0));
    assert_eq!(s.translation[3], 0.0);
    assert_eq!(
        s.linear,
        [
            0.25_f32.cos(),
            -0.25_f32.sin(),
            0.25_f32.sin(),
            0.25_f32.cos()
        ]
    );
    assert!(s.shadow_radii[0] > s.shadow_radii[3]);
    assert_eq!(dl.prim_counts().shadow_instances, 1);
}

#[test]
fn analytic_shadow_pulls_screen_gaussian_through_nonuniform_scale() {
    let mut dl = DrawList::new();
    dl.scale(2.0, 0.5);
    dl.box_shadow_outset(
        Rect::new(10.0, 20.0, 100.0, 40.0),
        CornerRadii::uniform(4.0),
        BoxShadow {
            blur: 8.0,
            color: [0.0, 0.0, 0.0, 1.0],
            ..Default::default()
        },
    );
    let s = dl.shadow_instance(0).unwrap();
    // A^-1=diag(1/2,2): a screen-isotropic sigma=4 becomes local
    // sigma_x|y=2 and sigma_y=8, with no conditional mean shift.
    assert!(approx(s.params[0], 8.0));
    assert!(approx(s.params[2], 2.0));
    assert!(approx(s.params[3], 0.0));
    // Three local sigmas plus the inverse image of one screen pixel.
    assert_eq!(s.raster_rect, [3.75, -5.0, 112.5, 90.0]);
}

#[test]
fn shadow_ink_rect_covers_what_the_shadow_rasters() {
    let element = Rect::new(10.0, 20.0, 100.0, 40.0);
    let shadow = BoxShadow {
        offset: [3.0, 16.0],
        blur: 40.0,
        spread: 2.0,
        color: [0.0, 0.0, 0.0, 0.7],
        inset: false,
    };
    let mut dl = DrawList::new();
    dl.box_shadow_outset(element, CornerRadii::uniform(4.0), shadow);
    let [x, y, w, h] = dl.shadow_instance(0).unwrap().raster_rect;
    let ink = shadow.ink_rect(element);
    // 2 spread + 3σ (60) out from the offset box; the raster adds half a
    // pixel of coverage on top, which the debug lint's tolerance absorbs.
    assert_eq!(ink, Rect::new(-49.0, -26.0, 224.0, 164.0));
    assert!(ink.inset(-0.5).contains_rect(Rect::new(x, y, w, h), 1e-3));
    // An inset shadow stays inside its element.
    let inset = BoxShadow {
        inset: true,
        ..shadow
    };
    assert_eq!(inset.ink_rect(element), element);
}

#[test]
fn analytic_inset_raster_is_conservatively_inflated() {
    let mut dl = DrawList::new();
    dl.scale(2.0, 0.5);
    dl.box_shadow_inset(
        Rect::new(10.0, 20.0, 100.0, 40.0),
        CornerRadii::uniform(4.0),
        BoxShadow {
            blur: 8.0,
            color: [0.0, 0.0, 0.0, 1.0],
            inset: true,
            ..Default::default()
        },
    );
    // The inverse image of a centered one-screen-pixel square has local
    // half-extents (0.25, 1). Fragment SDF coverage still clips the inset.
    assert_eq!(
        dl.shadow_instance(0).unwrap().raster_rect,
        [9.75, 19.0, 100.5, 42.0]
    );
}

#[test]
fn analytic_shadow_pulls_screen_gaussian_through_shear() {
    let mut dl = DrawList::new();
    dl.compose_top(&Affine2::new(1.0, 0.5, 0.0, 0.0, 1.0, 0.0));
    dl.box_shadow_outset(
        Rect::new(0.0, 0.0, 20.0, 10.0),
        CornerRadii::default(),
        BoxShadow {
            blur: 8.0,
            color: [0.0, 0.0, 0.0, 1.0],
            ..Default::default()
        },
    );
    let params = dl.shadow_instance(0).unwrap().params;
    assert!(approx(params[0], 4.0));
    assert!(approx(params[2], 4.0));
    assert!(approx(params[3], -0.5));
}

#[test]
fn analytic_shadow_inset_collapse_and_css_order() {
    let mut dl = DrawList::new();
    let outset = BoxShadow {
        color: [1.0, 0.0, 0.0, 1.0],
        ..Default::default()
    };
    let inset_a = BoxShadow {
        spread: 100.0,
        color: [0.0, 1.0, 0.0, 1.0],
        inset: true,
        ..Default::default()
    };
    let inset_b = BoxShadow {
        color: [0.0, 0.0, 1.0, 1.0],
        inset: true,
        ..Default::default()
    };
    dl.box_shadows_inset(
        Rect::new(0.0, 0.0, 20.0, 10.0),
        CornerRadii::uniform(2.0),
        &[outset, inset_a, inset_b],
    );
    assert_eq!(dl.shadow_instance_count(), 2);
    assert_eq!(dl.shadow_instance(0).unwrap().color, inset_b.color);
    assert_eq!(dl.shadow_instance(1).unwrap().color, inset_a.color);
    assert_eq!(dl.shadow_instance(1).unwrap().shadow_rect[2..], [0.0, 0.0]);
    assert_eq!(dl.shadow_instance(1).unwrap().params[1], 1.0);
    assert!(matches!(&dl.paint_cmds[0], PaintCmd::Analytic { instances } if instances == &(0..2)));
}

#[test]
fn analytic_shadow_culls_clip_and_diagnoses_invalid() {
    let mut dl = DrawList::new();
    dl.push_clip(Rect::new(200.0, 200.0, 20.0, 20.0));
    let visible = BoxShadow {
        color: [0.0, 0.0, 0.0, 1.0],
        ..Default::default()
    };
    dl.box_shadow_outset(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        CornerRadii::default(),
        visible,
    );
    assert!(dl.shadow_instance_count() == 0);
    dl.pop_clip();
    dl.box_shadow_outset(
        Rect::new(f32::NAN, 0.0, 10.0, 10.0),
        CornerRadii::default(),
        visible,
    );
    assert_eq!(dl.dropped_degenerate(), 1);
}

#[test]
fn clear_retains_shadow_capacity_and_resets_count() {
    let mut dl = DrawList::new();
    dl.reserve_analytic_instances(8);
    let capacity = dl.analytic_instance_capacity();
    dl.box_shadow_outset(
        Rect::new(0.0, 0.0, 10.0, 10.0),
        CornerRadii::default(),
        BoxShadow {
            color: [0.0, 0.0, 0.0, 1.0],
            ..Default::default()
        },
    );
    dl.clear();
    assert!(dl.shadow_instance_count() == 0);
    assert_eq!(dl.analytic_instance_capacity(), capacity);
    assert_eq!(dl.prim_counts().shadow_instances, 0);
}

#[test]
fn alternating_chrome_and_shadow_share_one_ordered_run() {
    let mut d = DrawList::new();
    for i in 0..10_000 {
        d.box_shadow_outset(
            Rect::new(i as f32, 0.0, 1.0, 1.0),
            CornerRadii::default(),
            BoxShadow {
                color: [0.0, 0.0, 0.0, 1.0],
                ..Default::default()
            },
        );
        d.quad(i as f32, 0.0, 1.0, 1.0, [1.0; 4]);
    }
    assert_eq!(d.analytic_instances.len(), 20_000);
    assert_eq!(d.shadow_instance_count(), 10_000);
    assert_eq!(d.chrome_instance_count(), 10_000);
    assert_eq!(
        d.paint_cmds,
        vec![PaintCmd::Analytic {
            instances: 0..20_000
        }]
    );
    for (index, instance) in d.analytic_instances.iter().enumerate() {
        assert_eq!(instance.kind, (index % 2 == 0) as u32);
    }
}

#[test]
fn paint_stream_records_and_coalesces_all_payload_kinds() {
    let mut d = DrawList::new();
    d.nine_slice_id(7, 0.0, 0.0, 10.0, 10.0, [1.0; 4]);
    d.nine_slice_id(7, 10.0, 0.0, 10.0, 10.0, [1.0; 4]);
    d.icon("first", 0.0, 0.0, 8.0, 8.0);
    d.icon("second", 8.0, 0.0, 8.0, 8.0);
    d.triangle((0.0, 0.0), (1.0, 0.0), (0.0, 1.0), [1.0; 4]);
    d.quad(0.0, 0.0, 4.0, 4.0, [1.0; 4]);

    assert!(matches!(&d.paint_cmds[0], PaintCmd::NineSlice { draws } if draws == &(0..2)));
    assert!(matches!(&d.paint_cmds[1], PaintCmd::Icon { draws } if draws == &(0..2)));
    assert!(matches!(&d.paint_cmds[2], PaintCmd::Soup { indices } if indices == &(0..3)));
    assert!(matches!(&d.paint_cmds[3], PaintCmd::Analytic { instances } if instances == &(0..1)));
}

#[test]
fn stripes_are_one_record_drawn_with_the_chrome_around_them() {
    let mut d = DrawList::new();
    d.push_clip(Rect::new(0.0, 0.0, 50.0, 50.0));
    d.push_tint();
    d.multiply_tint([1.0, 1.0, 1.0, 0.5]);
    d.quad(0.0, 0.0, 40.0, 40.0, [1.0; 4]);
    d.stripes(
        Rect::new(2.0, 3.0, 30.0, 20.0),
        super::Stripes {
            normal: [3.0, 4.0],
            period: 5.0,
            width: 2.0,
            offset: 1.0,
            color: [1.0, 0.0, 0.0, 1.0],
            crisp: false,
        },
    );
    d.quad(0.0, 0.0, 4.0, 4.0, [1.0; 4]);
    d.pop_tint();
    d.pop_clip();

    assert_eq!(d.stripe_instance_count(), 1);
    assert_eq!(d.prim_counts().stripe_instances, 1);
    assert!(d.indices.is_empty(), "no soup");
    assert_eq!(
        d.paint_cmds,
        vec![PaintCmd::Analytic { instances: 0..3 }],
        "one draw for the quads and the stripes between them"
    );
    let stripes = d.stripe_instances().next().unwrap();
    assert_eq!(stripes.rect, [2.0, 3.0, 30.0, 20.0]);
    assert_eq!(
        stripes.pattern,
        [0.6, 0.8, 5.0, 2.0],
        "the normal is unit length"
    );
    assert_eq!(stripes.phase[..2], [1.0, 0.0], "offset, smooth");
    assert_eq!(stripes.color, [1.0, 0.0, 0.0, 0.5], "tinted");
    assert_eq!(stripes.clip, [0.0, 0.0, 50.0, 50.0]);
    assert_eq!(stripes.translation[2], 1.0, "clipped");
}

#[test]
fn stripes_with_nothing_to_paint_are_dropped() {
    let mut d = DrawList::new();
    let stripes = super::Stripes {
        normal: [1.0, 0.0],
        period: 5.0,
        width: 2.0,
        offset: 0.0,
        color: [1.0; 4],
        crisp: false,
    };
    let rect = Rect::new(0.0, 0.0, 10.0, 10.0);
    d.stripes(Rect::new(0.0, 0.0, 0.0, 10.0), stripes);
    d.stripes(
        rect,
        super::Stripes {
            period: 0.0,
            ..stripes
        },
    );
    d.stripes(
        rect,
        super::Stripes {
            width: 0.0,
            ..stripes
        },
    );
    d.stripes(
        rect,
        super::Stripes {
            normal: [0.0, 0.0],
            ..stripes
        },
    );
    d.stripes(
        rect,
        super::Stripes {
            offset: f32::NAN,
            ..stripes
        },
    );
    d.stripes(
        rect,
        super::Stripes {
            color: [1.0, f32::INFINITY, 1.0, 1.0],
            ..stripes
        },
    );
    d.push_transform();
    d.translate(f32::NAN, 0.0);
    d.stripes(rect, stripes);
    d.pop_transform();
    d.push_transform();
    d.scale(0.0, 1.0);
    d.stripes(rect, stripes);
    d.pop_transform();
    assert_eq!(d.stripe_instance_count(), 0);
    assert_eq!(d.dropped_degenerate(), 8);
}

#[test]
fn stripes_fold_a_translation_in_and_keep_any_other_transform() {
    let stripes = super::Stripes::hatch(4.0, [1.0; 4]);
    let rect = Rect::new(2.0, 3.0, 30.0, 20.0);
    let mut d = DrawList::new();
    d.push_transform();
    d.translate(10.0, 20.0);
    d.stripes(rect, stripes);
    d.pop_transform();
    let moved = d.stripe_instances().next().unwrap();
    assert_eq!(moved.rect, [12.0, 23.0, 30.0, 20.0]);
    assert_eq!(moved.linear, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(moved.translation[..2], [0.0, 0.0]);
    assert_eq!(moved.phase[1], 1.0, "hatching is crisp");

    d.clear();
    d.push_transform();
    d.translate(10.0, 20.0);
    d.rotate(0.5);
    let turn = d.current_transform();
    d.stripes(rect, stripes);
    d.pop_transform();
    let turned = d.stripe_instances().next().unwrap();
    assert_eq!(turned.rect, [2.0, 3.0, 30.0, 20.0], "the rect stays local");
    assert_eq!(turned.linear, [turn.a, turn.b, turn.c, turn.d]);
    assert_eq!(turned.translation[..2], [turn.tx, turn.ty]);
}

#[test]
fn hatching_and_dashes_are_stripes_however_large() {
    let mut d = DrawList::new();
    d.hatch(Rect::new(0.0, 0.0, 400.0, 300.0), 4.0, [1.0; 4]);
    let hatch = d.stripe_instances().next().unwrap();
    // To the edges, lines 4px apart across the area: 4/√2 across the
    // lines, each band 1px wide, centred on its line, and hard-edged.
    assert_eq!(hatch.rect, [0.0, 0.0, 400.0, 300.0]);
    let across = std::f32::consts::FRAC_1_SQRT_2;
    let expected = [across, across, 4.0 * across, 1.0];
    assert!(
        hatch
            .pattern
            .iter()
            .zip(expected)
            .all(|(&a, b)| approx(a, b)),
        "{:?}",
        hatch.pattern
    );
    // The first line runs through the corner of the box half a pixel in.
    assert!(approx(hatch.phase[0], across - 0.5), "{:?}", hatch.phase);
    assert_eq!(hatch.phase[1], 1.0);

    // A 1 px wide area still hatches: the bands reach its pixels.
    d.clear();
    d.hatch(Rect::new(0.0, 0.0, 1.0, 40.0), 4.0, [1.0; 4]);
    assert_eq!((d.stripe_instance_count(), d.dropped_degenerate()), (1, 0));

    d.clear();
    d.dashed_hline(10.0, 20.0, 300.0, 3.0, 2.0, [1.0; 4]);
    let dashes = d.stripe_instances().next().unwrap();
    assert_eq!(dashes.rect, [10.0, 20.0, 300.0, 1.0]);
    assert_eq!(dashes.pattern, [1.0, 0.0, 5.0, 3.0]);
    assert_eq!(dashes.phase[0], 0.0, "a dash first, at x");

    d.clear();
    d.dashed_rect_outline(Rect::new(0.0, 0.0, 100.0, 50.0), 3.0, [1.0; 4]);
    let sides: Vec<_> = d.stripe_instances().map(|s| s.rect).collect();
    assert_eq!(
        sides,
        vec![
            [0.0, 0.0, 100.0, 1.0],
            [0.0, 49.0, 100.0, 1.0],
            // The sides start a period down, clear of the top's corner.
            [0.0, 6.0, 1.0, 43.0],
            [99.0, 6.0, 1.0, 43.0],
        ]
    );
    assert!(d.indices.is_empty() && d.chrome_instance_count() == 0);
}

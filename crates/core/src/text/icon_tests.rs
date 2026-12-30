use super::*;
use crate::render::{PhosphorIcon, icon_font_data};

#[test]
fn fit_centered_em_full_glyph_maps_to_smaller_dimension() {
    // A full-em glyph in a wide rect: 1 em → height (the smaller dim), so the
    // quad is a height-sized square centered on x.
    let rect = Rect::new(0.0, 0.0, 100.0, 20.0);
    let (x0, y0, x1, y1) = fit_centered(rect, 1.0, 1.0);
    assert!(
        (y0 - 0.0).abs() < 1e-4 && (y1 - 20.0).abs() < 1e-4,
        "fills height"
    );
    assert!(((x1 - x0) - 20.0).abs() < 1e-4, "quad is em(=height)-sized");
    assert!((x0 - 40.0).abs() < 1e-4, "h-centered: left margin {x0}");
    assert!((x1 - 60.0).abs() < 1e-4, "right edge {x1}");
}

#[test]
fn fit_centered_em_full_glyph_in_tall_rect() {
    let rect = Rect::new(0.0, 0.0, 20.0, 100.0);
    let (x0, y0, x1, y1) = fit_centered(rect, 1.0, 1.0);
    assert!(
        (x0 - 0.0).abs() < 1e-4 && (x1 - 20.0).abs() < 1e-4,
        "fills width"
    );
    assert!(((y1 - y0) - 20.0).abs() < 1e-4, "em(=width)-sized");
    assert!(
        (y0 - 40.0).abs() < 1e-4 && (y1 - 60.0).abs() < 1e-4,
        "v-centered"
    );
}

#[test]
fn fit_centered_uses_shared_em_scale_not_per_glyph_fit() {
    // The whole point of the fix: a tall glyph and a short-wide "minus-like"
    // glyph in the SAME cell share one scale (1 em → cell size). The minus
    // stays a short bar — it does NOT stretch to fill the cell width.
    let rect = Rect::new(0.0, 0.0, 40.0, 40.0);
    let (px0, py0, px1, py1) = fit_centered(rect, 0.75, 0.75); // plus-like
    let (mx0, my0, mx1, my1) = fit_centered(rect, 0.75, 0.06); // minus-like
    // Identical em scale → identical width for equal w_em.
    assert!(
        ((px1 - px0) - (mx1 - mx0)).abs() < 1e-4,
        "same width: shared scale"
    );
    assert!((px1 - px0 - 30.0).abs() < 1e-4, "0.75 em * 40 = 30");
    // The minus is short, not stretched to the cell.
    assert!(((my1 - my0) - 2.4).abs() < 1e-4, "minus stays a 0.06em bar");
    // Both centered.
    assert!(
        (px0 - 5.0).abs() < 1e-4 && (mx0 - 5.0).abs() < 1e-4,
        "h-centered"
    );
    assert!(((py0 + py1) * 0.5 - 20.0).abs() < 1e-4, "plus v-centered");
    assert!(((my0 + my1) * 0.5 - 20.0).abs() < 1e-4, "minus v-centered");
}

#[test]
fn icon_atlas_generates_and_caches_a_tile() {
    let mut atlas = MsdfGlyphAtlas::with_params(ICON_REF_PX, DEFAULT_PX_RANGE);
    let g = PhosphorIcon::Plus.glyph().expect("Plus resolves");
    let data = icon_font_data(g.font).expect("registered");
    let key = g.font.index() as u64;

    let t1 = atlas
        .glyph(key, g.glyph_id, GlyphSizing::Scalable, data)
        .expect("Plus generates a tile");
    assert!(t1.region.w > 0 && t1.region.h > 0);
    // A real icon has horizontal and vertical extent.
    assert!(t1.metrics.right_em > t1.metrics.left_em);
    assert!(t1.metrics.top_em > t1.metrics.bottom_em);

    // Cached: same tile, no new packing.
    let t2 = atlas
        .glyph(key, g.glyph_id, GlyphSizing::Scalable, data)
        .expect("cached");
    assert_eq!(t1, t2);
}

/// Two icon fonts share one atlas, so the resolution `render_icons` performs
/// — index the font snapshot by `IconGlyph::font`, key the atlas by the same
/// id — must give the *same glyph index* in different fonts different tiles.
/// Getting this wrong would silently draw font A's art for font B's icon.
#[cfg(all(feature = "phosphor-icons", feature = "bundled-font"))]
#[test]
fn two_icon_fonts_resolve_to_distinct_tiles_for_the_same_glyph_index() {
    use crate::render::register_icon_font;

    let other = register_icon_font(
        "text-icons-under-test",
        include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-Regular.ttf"),
    )
    .expect("IBM Plex Sans parses as a face");
    let phosphor = PhosphorIcon::Gear.glyph().expect("gear resolves");
    // Deliberately the *same* glyph index in the other font — the font id is
    // the only thing that may distinguish these two.
    let twin = IconGlyph {
        font: other,
        glyph_id: phosphor.glyph_id,
    };

    let mut fonts = Vec::new();
    icon_font_snapshot(&mut fonts);
    let mut atlas = MsdfGlyphAtlas::with_params(ICON_REF_PX, DEFAULT_PX_RANGE);
    let a = atlas
        .glyph(
            phosphor.font.index() as u64,
            phosphor.glyph_id,
            GlyphSizing::Scalable,
            fonts[phosphor.font.index() as usize],
        )
        .expect("phosphor tile");
    let b = atlas
        .glyph(
            twin.font.index() as u64,
            twin.glyph_id,
            GlyphSizing::Scalable,
            fonts[twin.font.index() as usize],
        )
        .expect("other-font tile");
    assert_ne!(
        a.region, b.region,
        "same glyph index in two fonts must pack to two tiles"
    );
}

#[test]
fn push_icon_quad_emits_one_instance_with_tint_and_clip() {
    use crate::affine::Affine2;
    let mut atlas = MsdfGlyphAtlas::with_params(ICON_REF_PX, DEFAULT_PX_RANGE);
    let g = PhosphorIcon::Check.glyph().unwrap();
    let data = icon_font_data(g.font).expect("registered");
    let tile = atlas
        .glyph(
            g.font.index() as u64,
            g.glyph_id,
            GlyphSizing::Scalable,
            data,
        )
        .unwrap();

    let icon = IconMsdf {
        local: Rect::new(0.0, 0.0, 32.0, 32.0),
        transform: Affine2::translation(100.0, 50.0),
        glyph: g,
        tint: [0.2, 0.4, 0.6, 1.0],
        clip: Some(Rect::new(0.0, 0.0, 200.0, 200.0)),
    };
    let mut out = Vec::new();
    push_icon_quad(&mut out, &tile, &icon, atlas.px_range());
    assert_eq!(out.len(), 1, "one quad");
    assert_eq!(out[0].fill, [51, 102, 153, 255]);
    assert!(out[0].clip_enabled());
    // The translate transform shifts the whole quad by (100, 50). The icon is
    // centred in its 32x32 local rect (centre (16,16)), so the quad centroid
    // lands at (116, 66) in world space regardless of the glyph's tile size.
    let corners = out[0].corners();
    let cx = corners.iter().map(|c| c[0]).sum::<f32>() / 4.0;
    let cy = corners.iter().map(|c| c[1]).sum::<f32>() / 4.0;
    assert!((cx - 116.0).abs() < 1e-2, "centroid x {cx}");
    assert!((cy - 66.0).abs() < 1e-2, "centroid y {cy}");
}

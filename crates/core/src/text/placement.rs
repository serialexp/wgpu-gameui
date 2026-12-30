//! From laid-out glyphs to quads: snapping to the pixel grid, finding each
//! glyph's tile, and its colour and effects.

use super::*;

/// Convert a cosmic-text `Color` (sRGB-encoded u8 RGBA) to a normalized
/// `[f32; 4]`. No decode: the renderer blends in sRGB space, exactly like the
/// colored-quad pipeline's pass-through `Vertex` colors, so a hex text colour
/// renders as that hex.
pub(super) fn color_to_rgba(c: Color) -> [f32; 4] {
    [
        c.r() as f32 / 255.0,
        c.g() as f32 / 255.0,
        c.b() as f32 / 255.0,
        c.a() as f32 / 255.0,
    ]
}

/// Lay a string out for **vertical (stacked) text** by putting each grapheme
/// cluster on its own line, so cosmic-text — which has no writing-mode API and
/// only ever stacks *buffer lines* top-to-bottom — renders the clusters in a
/// single descending column. Grapheme clusters (not `char`s) keep combining
/// marks (e.g. dakuten) and ZWJ emoji sequences intact on one row.
///
/// Each inserted `'\n'` is one byte. A glyph's offset is per-buffer-line, so the
/// caller's content byte is recovered as `line_start[line_i] + glyph.start -
/// line_i` — the shaped line base, minus the `line_i` separators that precede the
/// cluster (the correction applied when its glyphs are placed). See
/// [`TextBlock::with_vertical`].
pub(crate) fn vertical_stack_string(s: &str) -> String {
    s.graphemes(true).collect::<Vec<_>>().join("\n")
}

/// Stable discriminant for a cosmic-text [`Style`] so it can sit in a `Hash + Eq`
/// cache key: `Normal = 0`, `Italic = 1`, `Oblique = 2`.
pub(crate) fn style_disc(style: Style) -> u8 {
    match style {
        Style::Normal => 0,
        Style::Italic => 1,
        Style::Oblique => 2,
    }
}

/// Map a cosmic-text `fontdb::ID` to a stable atlas font key, assigning a fresh
/// one on first sighting. Free function (rather than a `&mut self` method) so the
/// `font_keys`/`next_font_key` fields can be borrowed disjointly from the rest of
/// the renderer during shaping.
pub(super) fn resolve_font_key(
    font_keys: &mut HashMap<fontdb::ID, u64, rustc_hash::FxBuildHasher>,
    next_font_key: &mut u64,
    id: fontdb::ID,
) -> u64 {
    if let Some(k) = font_keys.get(&id) {
        return *k;
    }
    let k = *next_font_key;
    *next_font_key += 1;
    font_keys.insert(id, k);
    k
}

/// Resolve the fill colour for a single glyph given a set of [`TextSpan`]s.
///
/// Iterates the spans in order, tracking their cumulative byte position in the
/// concatenated text, and returns the `color` of the first span that contains
/// `byte_start`. Returns `None` when `spans` is empty or all spans have
/// `color: None` (caller should fall back to the block's global colour).
pub fn resolve_span_color(byte_start: u32, spans: &[TextSpan]) -> Option<[f32; 4]> {
    let mut offset = 0usize;
    for span in spans {
        let end = offset + span.text.len();
        if (byte_start as usize) < end {
            return span.color;
        }
        offset = end;
    }
    None
}

/// Resolve a glyph colour from sorted byte-range styles in logarithmic time.
pub fn resolve_range_color(byte_start: u32, ranges: &[TextStyleRange]) -> Option<[f32; 4]> {
    let byte = byte_start as usize;
    let candidate = ranges.partition_point(|range| range.range.start <= byte);
    candidate.checked_sub(1).and_then(|index| {
        let range = &ranges[index];
        (byte < range.range.end).then_some(range.color).flatten()
    })
}

/// How far glyph origins are pulled onto whole device pixels before their quads
/// are emitted — our equivalent of a rasterizer's grid fitting.
///
/// A distance field is positioned in continuous space, so a stem that lands
/// between two pixel columns is antialiased across both: correct coverage, but
/// visibly softer than the same stem landing on a boundary. Since two glyphs in
/// one word rarely share a fractional offset, some come out crisp and some grey,
/// and that *inconsistency* is what reads as fuzzy text.
///
/// Snapping can only translate a glyph, never reshape its outline the way a
/// TrueType hinting program does, so this recovers the cheap half of hinting and
/// none of the expensive half.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GlyphSnap {
    /// Place glyphs exactly where layout puts them. Spacing is ideal, stem
    /// sharpness is luck of the draw.
    Off,
    /// Round each glyph's baseline to a whole device pixel, leaving horizontal
    /// position untouched. Baselines, x-height tops and crossbars land on pixel
    /// rows, so horizontal strokes come out crisp.
    ///
    /// This is what FreeType's `hintslight` (the common Linux default, and what
    /// browsers there render with) does: grid-fit vertically, keep horizontal
    /// positions fractional.
    #[default]
    Baseline,
    /// [`Baseline`](Self::Baseline), plus shift each glyph horizontally so its
    /// **ink** starts on a whole device pixel.
    ///
    /// Most letters begin with a vertical stem (`l i n h m b k r P B D E F H K
    /// L M N R` …), so aligning the outline's left edge — not the pen, which
    /// sits an arbitrary sidebearing away — puts that stem on the pixel grid
    /// instead of straddling two columns. It is the same trick FreeType's
    /// autohinter plays on the left sidebearing, and it is the only lever short
    /// of subpixel antialiasing that sharpens vertical stems: no curve applied
    /// to coverage can merge a stem that spans two pixels back into one.
    ///
    /// The cost is spacing. Each glyph moves up to half a pixel independently,
    /// so advances quantise and letter spacing visibly bunches — most at small
    /// sizes, where the half pixel is the largest fraction of an advance.
    BaselineAndStem,
}

/// The device-pixel grid glyph origins are rounded onto, in the canvas
/// coordinates the layout works in.
///
/// Rounding has to happen in *device* pixels, so it composes with the view
/// origin and the DPI scale: a canvas point is `(p - view_origin) * scale`
/// device pixels from the target's top-left corner. Snapping in canvas space
/// instead would land off-grid on any HiDPI output or scrolled view.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PixelGrid {
    pub(super) snap: GlyphSnap,
    pub(super) scale: f32,
    pub(super) view_origin: [f32; 2],
    /// Generate each glyph's field from an outline hinted for the size it will
    /// be drawn at, rather than from one shared scalable field.
    pub(super) hint: bool,
    /// The target's size in logical px (its physical size over `scale`), when
    /// known: glyphs wholly outside it are not placed. `None` places every
    /// glyph.
    pub(super) target: Option<[f32; 2]>,
}

impl PixelGrid {
    pub(crate) fn new(snap: GlyphSnap, scale: f32, view_origin: [f32; 2], hint: bool) -> Self {
        Self {
            snap,
            scale,
            view_origin,
            hint,
            target: None,
        }
    }

    /// This grid, for a target of `width` by `height` logical px.
    pub(crate) fn with_target(mut self, width: f32, height: f32) -> Self {
        self.target = Some([width, height]);
        self
    }

    /// The canvas rect the target shows, `[left, top, right, bottom]` in
    /// logical px, if the target's size is known.
    pub(crate) fn viewport(&self) -> Option<[f32; 4]> {
        let [w, h] = self.target?;
        let [x, y] = self.view_origin;
        Some([x, y, x + w, y + h])
    }

    /// Round `v` — a canvas coordinate along `axis` (0 = x, 1 = y) — to the
    /// nearest whole device pixel.
    fn round(&self, v: f32, axis: usize) -> f32 {
        let origin = self.view_origin[axis];
        round_half_away((v - origin) * self.scale) / self.scale + origin
    }

    /// The pen x a glyph should be placed at, given where its ink starts
    /// relative to the pen (`ink_left`, in the same units as `x`).
    ///
    /// Rounds the *ink* edge onto the grid and returns the pen that puts it
    /// there, so the glyph's leading stem lands on a pixel boundary.
    pub(super) fn pen_x(&self, x: f32, ink_left: f32) -> f32 {
        match self.snap {
            GlyphSnap::BaselineAndStem => self.round(x + ink_left, 0) - ink_left,
            _ => x,
        }
    }

    /// The baseline y a glyph should be placed at.
    pub(super) fn baseline_y(&self, y: f32) -> f32 {
        match self.snap {
            GlyphSnap::Off => y,
            _ => self.round(y, 1),
        }
    }

    /// Which field to draw a glyph of `font_size` from.
    ///
    /// Hinting grid-fits the outline to one pixel grid, so it only pays off when
    /// the glyph is actually placed on that grid — with [`GlyphSnap::Off`] the
    /// baseline lands wherever layout put it and a hinted field would be fitted
    /// to a grid the glyph misses. In that case, and above
    /// [`MAX_HINTED_PX`] device pixels, the shared scalable field is used
    /// instead, which also keeps the atlas from filling with entries that buy
    /// nothing.
    pub(super) fn sizing(&self, font_size: f32) -> GlyphSizing {
        if !self.hint || self.snap == GlyphSnap::Off {
            return GlyphSizing::Scalable;
        }
        // Hinting targets *device* pixels, so the DPI scale is part of the size.
        let device_px = round_half_away(font_size * self.scale);
        if !(device_px >= 1.0 && device_px <= MAX_HINTED_PX as f32) {
            return GlyphSizing::Scalable;
        }
        GlyphSizing::Hinted(device_px as u16)
    }
}

/// `v.round()`, without the library call that is without SSE4.1: halves round
/// away from zero. Every placed glyph rounds twice, so this is hot.
pub(super) fn round_half_away(v: f32) -> f32 {
    // Below 2^23 every f32 has a fractional part, and `v - trunc(v)` is exact.
    if v.abs() < 8_388_608.0 {
        let t = v as i32 as f32;
        let f = v - t;
        if f >= 0.5 {
            t + 1.0
        } else if f <= -0.5 {
            t - 1.0
        } else if t == 0.0 {
            // Keep the sign of a zero, as `round` does (`-0.3` rounds to `-0.0`).
            0.0f32.copysign(v)
        } else {
            t
        }
    } else {
        // Whole numbers already, or not numbers at all.
        v.round()
    }
}

/// Turn a block's relative glyph layout into `GlyphPlacement`s, applying the
/// block's position, color, clip and effects. Takes the atlas / font-key fields
/// by `&mut` (not `&mut self`) so the caller can hold a borrow into the shared
/// layouts simultaneously. A glyph the atlas hasn't seen — a layout shaped by a
/// measurer, or a new font — is generated from its face in `font_system`;
/// outline-less glyphs (whitespace) are skipped.
///
/// `spans` may be empty (plain mode); in that case all glyphs use the block's
/// global colour. When non-empty, per-glyph colour is resolved via
/// [`resolve_span_color`] and falls back to the block colour for spans with
/// `color: None`.
/// Max hinted MSDF upgrades generated per frame when a glyph already has a
/// usable MSDF tile in the atlas (e.g. a `Scalable` tile from a scale-in
/// animation). Keeps landing at `scale = 1.0` inside a 240 Hz (~4 ms) budget
/// instead of hitching for 100+ ms to regenerate every glyph at once.
pub(super) const HINT_UPGRADE_BUDGET_PER_PASS: usize = 2;

#[allow(clippy::too_many_arguments)]
pub(super) fn append_placements(
    atlas: &mut MsdfGlyphAtlas,
    font_keys: &mut HashMap<fontdb::ID, u64, rustc_hash::FxBuildHasher>,
    next_font_key: &mut u64,
    font_system: &mut FontSystem,
    block: &TextBlock,
    spans: &[TextSpan],
    shaped: &[ShapedGlyph],
    bounds: Option<[f32; 4]>,
    grid: PixelGrid,
    hint_upgrade_budget: &mut usize,
    hint_upgrades_pending: &mut bool,
    out: &mut Vec<GlyphPlacement>,
) {
    let block_fill = color_to_rgba(block.color);
    let mut last: Option<(fontdb::ID, f32, u64, GlyphSizing)> = None;

    for g in shaped {
        // A glyph that can't reach into the clip isn't placed (see
        // `text_prep::cull_bounds`): a line in view of a long one, say.
        if let Some([left, top, right, bottom]) = bounds {
            let (x, y) = (block.x + g.rel_x, block.y + g.rel_y);
            if x + g.advance < left || x > right || y < top || y > bottom {
                continue;
            }
        }
        // A run of glyphs is nearly always one face at one size.
        let (font_key, sizing) = match last {
            Some((id, size, key, sizing)) if id == g.font_id && size == g.font_size => {
                (key, sizing)
            }
            _ => {
                let key = resolve_font_key(font_keys, next_font_key, g.font_id);
                let sizing = if block.hinting {
                    grid.sizing(g.font_size)
                } else {
                    GlyphSizing::Scalable
                };
                last = Some((g.font_id, g.font_size, key, sizing));
                (key, sizing)
            }
        };
        let tile = match atlas.cached(font_key, g.glyph_id, sizing) {
            Some(tile) => tile,
            None if !block.hinting => match atlas.cached_any(font_key, g.glyph_id) {
                Some(tile) => tile,
                None => font_system
                    .get_font(g.font_id, g.font_weight)
                    .and_then(|font| {
                        atlas.glyph(font_key, g.glyph_id, GlyphSizing::Scalable, font.data())
                    }),
            },
            None => {
                // If this glyph already has a Scalable MSDF tile in the atlas
                // (e.g. cached during a scale-in animation with hinting disabled),
                // amortize upgrading it to a hinted tile across frames instead
                // of stalling one landing frame for 100+ ms. Do not match other
                // Hinted sizes here: normal multi-size UIs and DPI changes must
                // generate their exact hinted tiles deterministically.
                if sizing != GlyphSizing::Scalable {
                    if let Some(fallback) =
                        atlas.cached(font_key, g.glyph_id, GlyphSizing::Scalable)
                    {
                        if *hint_upgrade_budget > 0 {
                            *hint_upgrade_budget -= 1;
                            font_system
                                .get_font(g.font_id, g.font_weight)
                                .and_then(|font| {
                                    atlas.glyph(font_key, g.glyph_id, sizing, font.data())
                                })
                        } else {
                            *hint_upgrades_pending = true;
                            fallback
                        }
                    } else {
                        font_system
                            .get_font(g.font_id, g.font_weight)
                            .and_then(|font| atlas.glyph(font_key, g.glyph_id, sizing, font.data()))
                    }
                } else {
                    font_system
                        .get_font(g.font_id, g.font_weight)
                        .and_then(|font| atlas.glyph(font_key, g.glyph_id, sizing, font.data()))
                }
            }
        };
        let Some(tile) = tile else {
            continue; // whitespace / outline-less
        };
        // Byte ranges are searched logarithmically, avoiding the old
        // glyphs-times-tokens scan. Legacy owned spans remain supported.
        let fill = if !block.style_ranges.is_empty() {
            resolve_range_color(g.byte_start, &block.style_ranges)
                .map(|mut color| {
                    for (channel, tint) in color.iter_mut().zip(block.style_range_tint) {
                        *channel = (*channel * tint).clamp(0.0, 1.0);
                    }
                    color
                })
                .unwrap_or(block_fill)
        } else if !spans.is_empty() {
            resolve_span_color(g.byte_start, spans).unwrap_or(block_fill)
        } else {
            block_fill
        };
        let ink_left = tile.metrics.ink_left_em * g.font_size;
        out.push(GlyphPlacement {
            pen_x: grid.pen_x(block.x + g.rel_x, ink_left),
            baseline_y: grid.baseline_y(block.y + g.rel_y),
            tile,
            font_size: g.font_size,
            fill,
        });
    }
}

/// A glyph ready to be turned into quads, captured before uv resolution. What
/// the whole block shares (clip and effects) is in its [`BlockEffects`], not
/// repeated in every glyph.
#[derive(Clone, Copy)]
pub(super) struct GlyphPlacement {
    pub(super) tile: GlyphTile,
    pen_x: f32,
    baseline_y: f32,
    pub(super) font_size: f32,
    pub(super) fill: [f32; 4],
}

/// The parameters every glyph of one block shares: its clip and resolved
/// effects. The emit sweeps build shadow / glow / fill quads from a glyph's
/// [`GlyphPlacement`] and these.
#[derive(Default)]
pub(super) struct BlockEffects {
    pub(super) clip: Option<[f32; 4]>,
    /// (color, width_px)
    pub(super) outline: Option<([f32; 4], f32)>,
    /// (color, offset, softness)
    pub(super) shadow: Option<([f32; 4], [f32; 2], f32)>,
    /// (color, radius_px)
    pub(super) glow: Option<([f32; 4], f32)>,
}

impl BlockEffects {
    pub(super) fn of(block: &TextBlock) -> Self {
        Self {
            clip: block.clip.map(|c| [c.x, c.y, c.width, c.height]),
            outline: block
                .outline
                .as_ref()
                .map(|o| (color_to_rgba(o.color), o.width_px)),
            shadow: block
                .shadow
                .as_ref()
                .map(|s| (color_to_rgba(s.color), s.offset, s.softness)),
            glow: block
                .glow
                .as_ref()
                .map(|g| (color_to_rgba(g.color), g.radius_px)),
        }
    }
}

/// Maximum effect reach (screen px) a glyph's distance field supports at a given
/// font size, leaving 0.5px AA headroom. Effects (outline width, shadow/glow blur)
/// clamped to this never read past the field's valid range, so they follow the
/// glyph shape instead of filling the tile rectangle.
///
/// The field is valid for `±(px_range/2)` tile texels around the edge; one tile
/// texel maps to `font_size / ref_px` screen px.
pub(super) fn field_reach(font_size: f32, px_range: f32, ref_px: f32) -> f32 {
    (0.5 * px_range * font_size / ref_px - 0.5).max(0.0)
}

/// Per-quad appearance for one emit sweep.
pub(super) struct QuadStyle {
    pub(super) fill: [f32; 4],
    pub(super) outline: [f32; 4],
    pub(super) outline_width: f32,
    pub(super) softness: f32,
    /// Screen-space translation applied to the quad (drop-shadow offset).
    pub(super) offset: [f32; 2],
}

/// Emit one glyph's MSDF tile with the given style.
pub(super) fn push_glyph_quad(
    out: &mut Vec<MsdfInstance>,
    p: &GlyphPlacement,
    clip: Option<[f32; 4]>,
    px_range: f32,
    style: &QuadStyle,
    memo: &mut QuadMemo,
) {
    let m = &p.tile.metrics;
    let font_size = p.font_size;
    let (ox, oy) = (style.offset[0], style.offset[1]);
    // Screen rect (y-down): top_em is above the baseline (positive), bottom_em below.
    let x0 = p.pen_x + m.left_em * font_size + ox;
    let x1 = p.pen_x + m.right_em * font_size + ox;
    let y0 = p.baseline_y - m.top_em * font_size + oy;
    let y1 = p.baseline_y - m.bottom_em * font_size + oy;

    out.push(MsdfInstance::new_memo(
        [[x0, y0], [x1, y0], [x0, y1]],
        &p.tile.region,
        style.fill,
        style.outline,
        clip,
        [px_range, style.outline_width, style.softness],
        memo,
    ));
}

/// Place a glyph tile of EM extent `w_em` x `h_em`, centered inside `rect`,
/// returning the local-space quad corners `(x0, y0, x1, y1)` (top-left,
/// bottom-right; y-down).
///
/// The scale is driven by the font **em** (1.0 em → the smaller rect dimension),
/// NOT by per-glyph contain-fit. This is the crucial difference: every icon in a
/// set shares one scale, so a short-and-wide glyph (a minus: ~0.75 x 0.06 em) and
/// a square one (a plus: ~0.75 x 0.75 em) render at consistent proportions — the
/// minus stays a short bar the width of the plus's arm span, instead of being
/// stretched to fill the cell. Contain-fitting each glyph to its own ink box (the
/// old behavior) made the minus blow out to full width in non-square cells.
///
/// The tile extent includes symmetric SDF padding, so centering the tile centers
/// the ink. Padding that overflows the rect is transparent (and clipped if a clip
/// is set), and the *visible* ink size is `ink_em * min(rect dims)` regardless of
/// padding. Pure function, unit-tested headlessly.
#[cfg(feature = "phosphor-icons")]
pub(super) fn fit_centered(rect: Rect, w_em: f32, h_em: f32) -> (f32, f32, f32, f32) {
    // 1 em maps to the smaller rect dimension — a fixed reference shared by all
    // icons, so their relative sizes follow the font design.
    let em_px = rect.width.min(rect.height);
    let quad_w = w_em * em_px;
    let quad_h = h_em * em_px;
    let cx = rect.x + rect.width * 0.5;
    let cy = rect.y + rect.height * 0.5;
    (
        cx - quad_w * 0.5,
        cy - quad_h * 0.5,
        cx + quad_w * 0.5,
        cy + quad_h * 0.5,
    )
}

/// Emit one icon, fitting-and-centering its glyph tile into the icon's local
/// rect and transforming the resulting corners by the icon's affine (so
/// rotation/scale work — unlike the axis-aligned text path).
#[cfg(feature = "phosphor-icons")]
pub(super) fn push_icon_quad(
    out: &mut Vec<MsdfInstance>,
    tile: &GlyphTile,
    icon: &IconMsdf,
    px_range: f32,
) {
    let m = &tile.metrics;
    let w_em = m.right_em - m.left_em;
    let h_em = m.top_em - m.bottom_em;
    if w_em <= 0.0 || h_em <= 0.0 {
        return;
    }
    let (x0, y0, x1, y1) = fit_centered(icon.local, w_em, h_em);

    let t = &icon.transform;
    out.push(MsdfInstance::new(
        [[x0, y0], [x1, y0], [x0, y1]].map(|c| t.transform_point(c)),
        &tile.region,
        icon.tint,
        [0.0; 4],
        icon.clip.map(|c| [c.x, c.y, c.width, c.height]),
        [px_range, 0.0, 0.0],
    ));
}

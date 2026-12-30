//! Measuring text, and the vertical metrics it is centred by.

use super::*;

/// Reference size (px) at which per-font vertical metrics are sampled, then stored
/// as ratios and scaled to the actual `font_size`. Large enough that hinting /
/// rounding noise in the sampled baseline is negligible.
const VMETRICS_REF_PX: f32 = 100.0;

/// Per-font vertical metrics for **optical** vertical centring, expressed as
/// ratios of `font_size` so they apply at any size.
///
/// - `baseline_ratio` — the first baseline's offset below the text block's top
///   (`TextBlock::y`), i.e. `baseline_y / font_size` when the block top is 0. For
///   the default line box this is a touch over `1.0` (the line box leads the
///   baseline slightly).
/// - `x_ratio` — the font's **x-height** (lowercase body height) as a fraction of
///   `font_size` (`~0.5`). Used to centre labels that contain lowercase letters:
///   the lowercase body carries the visual mass of mixed-case text, so centring it
///   reads as "centred".
/// - `cap_ratio` — the font's **cap height** (`~0.7`). Used to centre labels with no
///   lowercase letters (all-caps, digits, symbols), whose mass reaches cap height —
///   centring those on the x-band would sit them low.
/// - `cjk_baseline_ratio` — the baseline offset below the block top for a **CJK**
///   line, as a fraction of `font_size`. CJK glyphs ride a taller baseline than
///   roman text, so this differs from `baseline_ratio`; it is read from the same
///   shaping pass as `cjk_center_ratio` so the two stay consistent.
/// - `cjk_center_ratio` — the **ideographic ink centre** above the *CJK* baseline
///   as a fraction of `font_size` (`~0.4`). CJK glyphs fill the em square and dip
///   slightly below the baseline, so labels containing CJK centre on this band.
///   Both CJK fields degrade to the roman baseline + cap-band centre when no CJK
///   face is available, so non-CJK setups are unchanged.
///
/// `DrawList::vcentered_text_y` picks the centre per label via
/// [`Self::visual_center_ratio`]. See [`vcentered_line_y`] for the em-box
/// (font-metric-agnostic) counterpart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FontVMetrics {
    /// First baseline's offset below the block top, as a fraction of `font_size`
    /// (a touch over `1.0` for the default line box).
    pub baseline_ratio: f32,
    /// Font x-height (lowercase body height) as a fraction of `font_size` (`~0.5`).
    pub x_ratio: f32,
    /// Font cap height as a fraction of `font_size` (`~0.7`).
    pub cap_ratio: f32,
    /// Baseline offset below the block top for a CJK line, as a fraction of
    /// `font_size` (CJK rides a taller baseline than roman text).
    pub cjk_baseline_ratio: f32,
    /// Ideographic ink centre above the CJK baseline, as a fraction of `font_size`
    /// (`~0.4`).
    pub cjk_center_ratio: f32,
}

impl FontVMetrics {
    /// The optical centring band height (as a fraction of `font_size`) for a label,
    /// chosen by whether the label contains lowercase letters. Roman scripts only —
    /// CJK uses [`Self::visual_center_ratio`] directly.
    ///
    /// Lowercase roman bodies are the only glyphs whose visual mass sits at
    /// x-height; capitals, digits and symbols all reach (roughly) cap height. So a
    /// label with any lowercase letter centres on the **x-height** band, and one
    /// with none (all-caps, `"100%"`, `"OK"`) centres on the **cap-height** band.
    pub fn band_ratio(&self, has_lowercase: bool) -> f32 {
        if has_lowercase {
            self.x_ratio
        } else {
            self.cap_ratio
        }
    }

    /// How far **below the text block's top** the label's optical centre sits, as a
    /// fraction of `font_size` — the quantity `DrawList::vcentered_text_y` aligns to
    /// the span centre (`block_top + font_size · this == span_centre`). Chosen from
    /// the text:
    ///
    /// - contains **CJK** → the ideographic ink centre, measured on the CJK
    ///   baseline (`cjk_baseline_ratio − cjk_center_ratio`);
    /// - else contains **lowercase** → the x-height band centre
    ///   (`baseline_ratio − x_ratio/2`);
    /// - else (all-caps / numeric) → the cap-height band centre
    ///   (`baseline_ratio − cap_ratio/2`).
    ///
    /// CJK takes precedence over case because, when ideographs are present, their
    /// em-filling mass dominates the line's vertical placement. CJK uses its own
    /// baseline (taller than roman) so the glyph is centred where it actually
    /// renders, not where roman text would.
    pub fn visual_center_ratio(&self, text: &str) -> f32 {
        if has_cjk(text) {
            self.cjk_baseline_ratio - self.cjk_center_ratio
        } else if has_lowercase(text) {
            self.baseline_ratio - self.x_ratio / 2.0
        } else {
            self.baseline_ratio - self.cap_ratio / 2.0
        }
    }
}

/// Whether `text` contains any CJK / full-width ideographic character — the signal
/// [`FontVMetrics::visual_center_ratio`] uses to switch to ideographic centring.
///
/// These scripts (Han, Kana, Hangul, CJK punctuation, full-width forms) fill and
/// slightly overhang the em square rather than sitting in the roman x/cap band, so
/// they centre a little higher and dip below the baseline.
pub fn has_cjk(text: &str) -> bool {
    text.chars().any(|c| {
        matches!(c as u32,
            0x3000..=0x303F |    // CJK symbols & punctuation
            0x3040..=0x30FF |    // Hiragana + Katakana
            0x3400..=0x4DBF |    // CJK Unified Ideographs Ext A
            0x4E00..=0x9FFF |    // CJK Unified Ideographs
            0xAC00..=0xD7AF |    // Hangul syllables
            0xF900..=0xFAFF |    // CJK compatibility ideographs
            0xFF00..=0xFFEF |    // Halfwidth & fullwidth forms
            0x20000..=0x2A6DF |  // CJK Unified Ideographs Ext B
            0x2A700..=0x2EBEF    // CJK Unified Ideographs Ext C–F
        )
    })
}

/// Whether `text` contains any lowercase letter — the signal
/// [`FontVMetrics::band_ratio`] uses to pick the x-height vs cap-height band.
///
/// Scripts without case (digits, symbols, CJK) report `false`, so they centre on
/// the taller cap-height band where their visual mass actually sits.
pub fn has_lowercase(text: &str) -> bool {
    text.chars().any(|c| c.is_lowercase())
}

/// Text measurement front-end: shapes through cosmic-text to report `(width,
/// height)` for layout, and the optical vertical metrics per font.
///
/// Both are kept in the font system it shares with a `TextRenderer`
/// ([`SharedFontSystem`]), so measured widths match rendered glyphs, measuring
/// the same string again is a hash lookup, a block measured for layout and
/// then drawn is shaped once, and a new measurer on the same font system
/// starts warm.
pub struct TextMeasurer {
    font_system: FontSystemHandle,
}

impl TextMeasurer {
    /// Create a measurer with its own private `FontSystem`.
    ///
    /// Prefer [`TextMeasurer::with_font_system`] when a `TextRenderer` already exists,
    /// so measured widths match rendered glyphs.
    pub fn new() -> Self {
        Self::with_font_system(shared_font_system())
    }

    /// Create a measurer that shares its `FontSystem` with another component (typically
    /// a `TextRenderer`).
    pub fn with_font_system(font_system: FontSystemHandle) -> Self {
        Self { font_system }
    }

    /// Get a clone of the shared font system handle.
    pub fn font_system_handle(&self) -> FontSystemHandle {
        Arc::clone(&self.font_system)
    }

    /// The shared font system, locked.
    pub(crate) fn shared(&self) -> std::sync::MutexGuard<'_, SharedFontSystem> {
        self.font_system.lock().expect("FontSystem poisoned")
    }

    /// Shape `block` once, as [`DrawList::text`](crate::DrawList::text)
    /// records it, to measure and lay it out at any width without shaping it
    /// again: see [`PreparedText`](crate::PreparedText).
    pub fn prepare(&mut self, block: &TextBlock) -> crate::PreparedText {
        crate::PreparedText::new(&mut self.shared(), block)
    }

    /// Whether `block` carries a [`PreparedLayout`](crate::PreparedLayout)
    /// ([`TextBlock::with_prepared`]) that drawing or measuring it will use:
    /// one made for its content and layout, with the fonts as they are now.
    /// A block that carries none, or one that no longer holds, is looked up
    /// in the shared cache instead.
    pub fn prepared_holds(&self, block: &TextBlock) -> bool {
        block.prepared.as_ref().is_some_and(|prepared| {
            prepared.is_for(
                &LayoutSpec::of_block(block),
                &block.drawn_content(),
                &self.shared(),
            )
        })
    }

    /// Drop all cached measurements: the layouts and font metrics kept in the
    /// shared font system ([`SharedFontSystem::clear_caches`]). Loading a font
    /// through this crate already does this.
    pub fn clear_cache(&mut self) {
        self.font_system
            .lock()
            .expect("FontSystem poisoned")
            .clear_caches();
    }

    /// Resolve [`FontVMetrics`] for `(font, weight, style)` for optical vertical
    /// centring, kept in the shared font system. On a hit this is a hash lookup;
    /// on a miss it shapes one glyph to read the font's baseline placement and
    /// parses the resolved face for its cap height.
    ///
    /// If the face can't be resolved or parsed, the returned metrics reduce
    /// optical centring to the em-box result of [`vcentered_line_y`], so callers
    /// degrade gracefully rather than mis-centre.
    pub fn vmetrics(
        &mut self,
        font: Option<&FontHandle>,
        weight: Weight,
        style: Style,
    ) -> FontVMetrics {
        self.font_system
            .lock()
            .expect("FontSystem poisoned")
            .vmetrics(font, weight, style)
    }

    /// Measure text using glyphon's shaping/layout path, with a result cache.
    ///
    /// `max_width` constrains the shaping width; pass `None` for unconstrained
    /// single-line measurement, or `Some(w)` to let glyphon wrap the text and report
    /// the resulting multi-line height.
    ///
    /// On a cache hit this performs only a hash lookup and does not lock the
    /// `FontSystem`. On a miss it shapes the text (mutating glyphon's font system cache)
    /// and stores the result; it never touches any GPU renderer, atlas, or swash state.
    pub fn measure(&mut self, text: &str, font_size: f32, max_width: Option<f32>) -> (f32, f32) {
        self.measure_with_font(text, font_size, max_width, None)
    }

    /// Like [`measure`](Self::measure), but shapes `text` in a specific font.
    ///
    /// Pass `None` for the default (system sans-serif). Different fonts have
    /// different glyph advances, so the font is part of the cache key — measuring
    /// the same string under two fonts caches two results.
    pub fn measure_with_font(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        font: Option<&FontHandle>,
    ) -> (f32, f32) {
        self.measure_styled(
            text,
            font_size,
            max_width,
            font,
            Weight::NORMAL,
            Style::Normal,
            WrapMode::default(),
        )
    }

    /// Like [`measure_with_font`](Self::measure_with_font), but also selects a
    /// font `weight`, `style`, and wrap policy. Bold/italic faces have different
    /// advances and the wrap policy changes line breaks, so each
    /// `(font, weight, style, wrap)` combination is a distinct cache entry — a
    /// measurement under this path matches a [`TextBlock`] rendered with the same
    /// font/weight/style/wrap.
    #[allow(clippy::too_many_arguments)]
    pub fn measure_styled(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        font: Option<&FontHandle>,
        weight: Weight,
        style: Style,
        wrap: WrapMode,
    ) -> (f32, f32) {
        self.measure_styled_with_letter_spacing(
            text, font_size, max_width, font, weight, style, wrap, 0.0,
        )
    }

    /// Like [`measure_styled`](Self::measure_styled), with additional spacing in
    /// pixels applied by cosmic-text between shaped glyphs.
    #[allow(clippy::too_many_arguments)]
    pub fn measure_styled_with_letter_spacing(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        font: Option<&FontHandle>,
        weight: Weight,
        style: Style,
        wrap: WrapMode,
        letter_spacing: f32,
    ) -> (f32, f32) {
        self.measure_keyed(
            text,
            font_size,
            max_width,
            font,
            weight,
            style,
            wrap,
            false,
            letter_spacing,
        )
    }

    /// Measure `text` laid out as **vertical (stacked) text** — one grapheme
    /// cluster per row, top-to-bottom — returning `(column_width, stacked_height)`.
    /// Matches a [`TextBlock`] rendered with [`with_vertical`](TextBlock::with_vertical)
    /// at the same `font_size` in the default font. The result is tall-and-narrow,
    /// the transpose of the horizontal measurement of the same string.
    pub fn measure_vertical(&mut self, text: &str, font_size: f32) -> (f32, f32) {
        self.measure_keyed(
            text,
            font_size,
            None,
            None,
            Weight::NORMAL,
            Style::Normal,
            WrapMode::default(),
            true,
            0.0,
        )
    }

    /// Measure a [`TextBlock`] **exactly as it will be laid out**, honouring its
    /// font, weight, style, wrap policy, `max_width`, and `vertical` flag.
    ///
    /// The narrower `measure*` methods above each hard-code some of those
    /// (`measure_styled` cannot do vertical text; everything below it assumes
    /// the default font at `Weight::NORMAL`/`Style::Normal`), so measuring a
    /// bold, italic, custom-font, or stacked block through them reports the
    /// wrong size. Prefer this when you have the block itself — as debug
    /// tooling and layout inspection do.
    ///
    /// An [`ellipsize`](TextBlock::ellipsize) block is measured **unwrapped on
    /// one line**: the width the content *wants* before truncation. Compare it
    /// against `max_width` to tell whether the ellipsis actually engaged.
    pub fn measure_block(&mut self, block: &TextBlock) -> (f32, f32) {
        let mut spec = LayoutSpec::of_block(block);
        if block.ellipsize && !block.vertical {
            spec = spec.natural();
        }
        self.measure_spec(&block.drawn_content(), &spec)
    }

    /// The band of real glyph **ink** a block paints, as `(top, bottom)` offsets
    /// below the block's top edge ([`TextBlock::y`]). `None` when the block inks
    /// nothing — empty or whitespace-only content.
    ///
    /// [`measure_block`](Self::measure_block) reports the *slot*: advance width
    /// by line-box height, which is what layout reserves. This reports what
    /// actually lands on screen, and the two differ by design. A line box always
    /// carries leading above the ascent and below the descent, and
    /// `DrawList::vcentered_text_y` slides that whole slot upward so the glyphs'
    /// optical centre — not the slot's — sits on the row centre. Comparing the
    /// slot against the row therefore reports a correctly centred label as
    /// overflowing by a pixel or two; comparing the ink does not.
    ///
    /// Intended for layout inspection (see [`crate::debug`]): the band is kept
    /// with the block's layout, but worked out only when asked for, never on
    /// the drawing path.
    pub fn measure_block_ink(&mut self, block: &TextBlock) -> Option<(f32, f32)> {
        let content = block.drawn_content();
        if content.is_empty() {
            return None;
        }
        let mut shared = self.font_system.lock().expect("FontSystem poisoned");
        let (layout, fs) = shared.resolve(
            &LayoutSpec::of_block(block),
            &content,
            block.prepared.as_ref(),
        );
        *layout.ink.get_or_init(|| ink_band(fs, &layout.glyphs))
    }

    /// Measurement backing [`measure_styled`](Self::measure_styled)
    /// (horizontal) and [`measure_vertical`](Self::measure_vertical): plain
    /// text in `font` at the default line height.
    #[allow(clippy::too_many_arguments)]
    fn measure_keyed(
        &mut self,
        text: &str,
        font_size: f32,
        max_width: Option<f32>,
        font: Option<&FontHandle>,
        weight: Weight,
        style: Style,
        wrap: WrapMode,
        vertical: bool,
        letter_spacing: f32,
    ) -> (f32, f32) {
        let spec = LayoutSpec {
            font,
            weight,
            style,
            wrap,
            vertical,
            letter_spacing,
            ..LayoutSpec::plain(font_size, max_width)
        };
        self.measure_spec(text, &spec)
    }

    /// The size layout reserves for `text` laid out under `spec`.
    pub(crate) fn measure_spec(&mut self, text: &str, spec: &LayoutSpec<'_>) -> (f32, f32) {
        if text.is_empty() {
            return (0.0, spec.line_height);
        }
        let mut shared = self.font_system.lock().expect("FontSystem poisoned");
        shared.layout(spec, text).size
    }
}

impl Default for TextMeasurer {
    fn default() -> Self {
        Self::new()
    }
}

/// Hash a font handle into the `TextMeasurer` cache key. `None` (the default
/// font) hashes to 0; a named font hashes its family. Two different family names
/// colliding on a 64-bit hash is astronomically unlikely and only the cost is a
/// rare stale measurement, so a plain `DefaultHasher` is fine here.
pub(crate) fn family_hash(font: Option<&FontHandle>) -> u64 {
    use std::hash::{Hash, Hasher};
    match font {
        None => 0,
        Some(h) => {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            h.0.hash(&mut hasher);
            hasher.finish()
        }
    }
}

/// Map our [`TextAlign`] to cosmic-text's `Align`, returning `None` for the
/// default (`Left`) so callers can skip the per-line override.
pub(crate) fn cosmic_align(align: TextAlign) -> Option<CosmicAlign> {
    match align {
        // cosmic-text's default layout already flushes to the reading start
        // (left for LTR, right for RTL), so `Start` is "no override".
        TextAlign::Start => None,
        TextAlign::Center => Some(CosmicAlign::Center),
        // `End` is cosmic-text's direction-relative end alignment.
        TextAlign::End => Some(CosmicAlign::End),
        TextAlign::Left => Some(CosmicAlign::Left),
        TextAlign::Right => Some(CosmicAlign::Right),
    }
}

/// The vertical band of real glyph **ink**, as offsets below the block's top
/// edge, or `None` when the string inks nothing (empty or whitespace-only).
///
/// This is deliberately *not* the line box. A line box is a typographic slot
/// that always has leading above the ascent and below the descent, and
/// `DrawList::vcentered_text_y` shifts that whole slot upward on purpose so the
/// glyphs' optical centre — not the slot's centre — lands on the row's centre.
/// A correctly centred label therefore has a line box poking out of its row by
/// a pixel or two, which is exactly the false alarm layout inspection must not
/// raise. Measuring the ink itself is what makes "did this text paint outside
/// its box?" answerable.
///
/// Per glyph the band is `baseline − y_max` … `baseline − y_min` of the glyph's
/// outline bounding box, scaled from font units. Whitespace and other
/// outline-less glyphs have no bounding box and contribute nothing, matching the
/// renderer, which skips exactly those.
fn ink_band(font_system: &mut FontSystem, glyphs: &[ShapedGlyph]) -> Option<(f32, f32)> {
    // Group by face first: parsing a face is far more expensive than reading a
    // glyph box out of one, and a label is almost always a single face.
    let mut by_font: HashMap<(fontdb::ID, fontdb::Weight), Vec<&ShapedGlyph>> = HashMap::new();
    for glyph in glyphs {
        by_font
            .entry((glyph.font_id, glyph.font_weight))
            .or_default()
            .push(glyph);
    }

    let mut top = f32::INFINITY;
    let mut bottom = f32::NEG_INFINITY;
    for ((font_id, font_weight), glyphs) in by_font {
        let Some(font) = font_system.get_font(font_id, font_weight) else {
            continue;
        };
        let Ok(face) = ttf_parser::Face::parse(font.data(), 0) else {
            continue;
        };
        let upem = face.units_per_em() as f32;
        if upem <= 0.0 {
            continue;
        }
        for glyph in glyphs {
            let Some(bb) = face.glyph_bounding_box(ttf_parser::GlyphId(glyph.glyph_id)) else {
                continue; // whitespace / outline-less
            };
            // `rel_y` is the baseline the renderer places the quad on.
            top = top.min(glyph.rel_y - bb.y_max as f32 / upem * glyph.font_size);
            bottom = bottom.max(glyph.rel_y - bb.y_min as f32 / upem * glyph.font_size);
        }
    }

    (top <= bottom).then_some((top, bottom))
}

/// Sample a font's vertical metrics ([`FontVMetrics`]) for optical centring.
///
/// Shapes a single `'H'` at [`VMETRICS_REF_PX`] to read the first baseline's
/// offset from cosmic-text's *own* layout (so it matches how text is actually
/// shaped — no hhea-vs-OS/2 ambiguity), then resolves the shaped face and reads
/// its cap height via ttf-parser. Falls back so that, when cap height is
/// unavailable, optical centring equals em-box centring.
pub(crate) fn resolve_vmetrics(
    font_system: &mut FontSystem,
    family_name: Option<&str>,
    weight: Weight,
    style: Style,
) -> FontVMetrics {
    let ref_px = VMETRICS_REF_PX;
    let line_height = ref_px * LINE_HEIGHT_RATIO;
    let mut buffer = Buffer::new(font_system, Metrics::new(ref_px, line_height));
    buffer.set_size(Some(f32::MAX / 4.0), None);
    let family = family_name.map(Family::Name).unwrap_or(Family::SansSerif);
    buffer.set_text(
        "H",
        &Attrs::new().family(family).weight(weight).style(style),
        Shaping::Advanced,
        None,
    );
    shape_buffer(&mut buffer, font_system);

    // First baseline offset, from cosmic-text's layout of the reference line.
    let mut baseline_ratio = LINE_HEIGHT_RATIO / 2.0;
    let mut font_id: Option<(fontdb::ID, fontdb::Weight)> = None;
    if let Some(run) = buffer.layout_runs().next() {
        baseline_ratio = run.line_y / ref_px;
        font_id = run.glyphs.first().map(|g| (g.font_id, g.font_weight));
    }

    // x-height (centring target) and cap height (reference) from the resolved
    // face. The em-box equivalent is the fallback so optical centring degrades to
    // line-box centring when the metrics are unavailable.
    let embox_ratio = 2.0 * (baseline_ratio - LINE_HEIGHT_RATIO / 2.0);
    let face_metrics = font_id
        .and_then(|(id, weight)| font_system.get_font(id, weight))
        .and_then(|f| face_vratios(f.data()));
    let (x_ratio, cap_ratio) = match face_metrics {
        Some((x, cap)) => (x, cap),
        None => (embox_ratio, embox_ratio),
    };

    // CJK ideographic centre. Ideographs are laid out on the CJK font's *own*
    // baseline — taller than the roman one — and overhang the em square, so we
    // read BOTH the baseline and the ink centre from this same shaping pass:
    // mixing the roman baseline with CJK ink units mis-centres the glyph. Shapes a
    // representative ideograph, resolves the face cosmic-text picked for it
    // (commonly a fallback distinct from the roman face), and reads its ink centre
    // above that baseline. Falls back to the roman baseline + cap-band centre when
    // no CJK face/glyph is available, so setups without a CJK font are unchanged.
    let mut cjk_buffer = Buffer::new(font_system, Metrics::new(ref_px, line_height));
    cjk_buffer.set_size(Some(f32::MAX / 4.0), None);
    cjk_buffer.set_text(
        CJK_PROBE,
        &Attrs::new().family(family).weight(weight).style(style),
        Shaping::Advanced,
        None,
    );
    shape_buffer(&mut cjk_buffer, font_system);
    let mut cjk_line_y = None;
    let mut cjk_font_id = None;
    if let Some(run) = cjk_buffer.layout_runs().next() {
        cjk_line_y = Some(run.line_y);
        cjk_font_id = run.glyphs.first().map(|g| (g.font_id, g.font_weight));
    }
    let cjk_face_center = cjk_font_id
        .and_then(|(id, weight)| font_system.get_font(id, weight))
        .and_then(|f| face_cjk_center(f.data()));
    let (cjk_baseline_ratio, cjk_center_ratio) = match (cjk_line_y, cjk_face_center) {
        (Some(line_y), Some(center)) => (line_y / ref_px, center),
        // No CJK face/glyph: degrade to roman baseline + cap-band centring.
        _ => (baseline_ratio, cap_ratio / 2.0),
    };

    FontVMetrics {
        baseline_ratio,
        x_ratio,
        cap_ratio,
        cjk_baseline_ratio,
        cjk_center_ratio,
    }
}

/// Representative ideograph used to probe a CJK face's ink centre. U+4E2D (中) is
/// present in every CJK font and roughly fills the ideographic square.
const CJK_PROBE: &str = "中";

/// The ideographic ink centre above the baseline, as a fraction of em, from raw
/// font bytes: `(y_max + y_min) / (2·upem)` of the probe glyph's bounding box
/// (`y_min` is negative for the part below the baseline). `None` when the face
/// can't be parsed or lacks the probe glyph.
fn face_cjk_center(data: &[u8]) -> Option<f32> {
    let face = ttf_parser::Face::parse(data, 0).ok()?;
    let upem = face.units_per_em() as f32;
    if upem <= 0.0 {
        return None;
    }
    let probe = CJK_PROBE.chars().next()?;
    let gid = face.glyph_index(probe)?;
    let bb = face.glyph_bounding_box(gid)?;
    Some((bb.y_max as f32 + bb.y_min as f32) / (2.0 * upem))
}

/// `(x_height, cap_height)` as fractions of em, from raw font bytes.
///
/// x-height: OS/2 `sxHeight` → `'x'` glyph bbox height → `0.5 × cap`.
/// cap height: OS/2 `sCapHeight` → `'H'` glyph bbox height → `0.7 × ascender`.
/// Returns `None` only if the face can't be parsed at all.
fn face_vratios(data: &[u8]) -> Option<(f32, f32)> {
    let face = ttf_parser::Face::parse(data, 0).ok()?;
    let upem = face.units_per_em() as f32;
    if upem <= 0.0 {
        return None;
    }
    let glyph_top = |c: char| -> Option<f32> {
        let gid = face.glyph_index(c)?;
        let bb = face.glyph_bounding_box(gid)?;
        (bb.y_max > 0).then_some(bb.y_max as f32 / upem)
    };

    let cap_ratio = face
        .capital_height()
        .filter(|&c| c > 0)
        .map(|c| c as f32 / upem)
        .or_else(|| glyph_top('H'))
        .or_else(|| {
            let asc = face.ascender();
            (asc > 0).then_some(0.7 * asc as f32 / upem)
        })
        .unwrap_or(0.7);

    let x_ratio = face
        .x_height()
        .filter(|&x| x > 0)
        .map(|x| x as f32 / upem)
        .or_else(|| glyph_top('x'))
        .unwrap_or(0.5 * cap_ratio);

    Some((x_ratio, cap_ratio))
}

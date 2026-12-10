//! Text shaping shared by measuring and drawing.
//!
//! Measuring a [`TextBlock`] and drawing it need the same thing from
//! cosmic-text: the block's glyphs, laid out. [`SharedFontSystem`] keeps that
//! layout, so a block measured for layout and then drawn in the same frame is
//! shaped once, not twice. It sits next to the `FontSystem` behind the one
//! [`FontSystemHandle`](crate::FontSystemHandle), because a layout is only
//! valid for the fonts it was shaped with: changing the font database through
//! [`SharedFontSystem::db_mut`] drops them all.

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

use cosmic_text::{
    Attrs, AttrsList, Buffer, BufferLine, Family, FontSystem, LineEnding, LineIter, Metrics,
    Shaping, Style, Weight, Wrap, fontdb,
};

use crate::text::{
    CaretPos, FaceRange, FontHandle, FontVMetrics, LINE_HEIGHT_RATIO, TextAlign, TextBlock,
    TextDirection, VisualGlyph, WrapMode, cosmic_align, direction_prefix, face_runs, family_hash,
    letter_spacing_em, resolve_vmetrics, style_disc, vertical_stack_string,
};

/// Roughly how many bytes of layouts [`SharedFontSystem`] keeps before it
/// drops the least recently used, down to three quarters of it (so eviction
/// runs rarely rather than on every new layout). About 16,000 short labels,
/// or 380,000 glyphs of long text: many screens of dense text, measured and
/// drawn, with room for scrolling back. Large layouts, over a quarter of it each, are kept apart
/// under a budget of the same size, so one long text can only push out other
/// long ones, never every label and row on screen.
const LAYOUT_BUDGET: usize = 16 << 20;

/// What a kept layout costs the cache's tables, counted on top of its text
/// (the key its map holds) and its glyphs and lines: its slot and its map
/// entry (the key, the slot number, a control byte), times the room the
/// tables keep spare on average. A vector grown by doubling is between half
/// full and full, a hash map between seven sixteenths and seven eighths, so
/// half again over what they hold: 10,000 labels count within a few percent
/// of what they take (`tests/kept_shaping_bytes.rs`). Evicting a layout
/// frees its share, so the count follows the layouts kept, not the tables'
/// most.
const LAYOUT_OVERHEAD: usize = (LAYOUT_SLOT + LAYOUT_ENTRY) * 3 / 2;
const LAYOUT_SLOT: usize = std::mem::size_of::<Option<CachedLayout>>();
const LAYOUT_ENTRY: usize = std::mem::size_of::<(String, usize)>() + 1;

/// What a derived array kept beside a layout costs on top of its items: the
/// `Arc`'s counts.
const DERIVED_OVERHEAD: usize = 2 * std::mem::size_of::<usize>();

/// Most per-font vertical metrics kept before starting over. Each is one font
/// at one weight and style, so only an application that cycles through fonts
/// reaches it.
const VMETRICS_CACHE_CAP: usize = 256;

/// The font system that measuring and drawing share, with the text layouts
/// they share. Reached through a [`FontSystemHandle`](crate::FontSystemHandle).
/// A renderer holds its lock for the whole of a draw list's text, glyph
/// generation included (see `MsdfCpu::prepare_texts`).
pub struct SharedFontSystem {
    font_system: FontSystem,
    layouts: LayoutCache,
    /// Per-font vertical metrics for optical centring, keyed by
    /// `(family_hash, weight, style_disc)`. Sampled once per font (a one-glyph
    /// shaping pass + a ttf-parser metric read), then reused every frame.
    vmetrics: HashMap<(u64, u16, u8), FontVMetrics>,
    /// Counts the times the fonts may have changed (every
    /// [`clear_caches`](Self::clear_caches)): anything derived from a layout
    /// is stale once it has moved on. Evicting a layout to stay in budget does
    /// not count, since shaping it again gives the same layout.
    generation: u64,
    /// Which font system this is, unique in the process: a prepared text
    /// ([`PreparedText`]) is only used with the one it was shaped by.
    id: u64,
}

impl SharedFontSystem {
    /// Wrap a cosmic-text `FontSystem`.
    pub fn new(font_system: FontSystem) -> Self {
        static NEXT_ID: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        Self {
            font_system,
            layouts: LayoutCache::default(),
            vmetrics: HashMap::new(),
            generation: 0,
            id: NEXT_ID.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
        }
    }

    /// How many times the fonts, or what resolves to them, may have changed
    /// (see [`db_mut`](Self::db_mut)). Text prepared at another generation may
    /// have been shaped with other faces.
    pub(crate) fn generation(&self) -> u64 {
        self.generation
    }

    /// The font system, for shaping. Change its fonts through
    /// [`db_mut`](Self::db_mut) instead, so no layout outlives the fonts it
    /// was shaped with.
    pub fn font_system(&mut self) -> &mut FontSystem {
        &mut self.font_system
    }

    /// The font database, to look fonts up.
    pub fn db(&self) -> &fontdb::Database {
        self.font_system.db()
    }

    /// The font database, to load fonts or change the default families. Drops
    /// every kept layout and font metric, since any of them may now resolve to
    /// other faces.
    pub fn db_mut(&mut self) -> &mut fontdb::Database {
        self.clear_caches();
        self.font_system.db_mut()
    }

    /// Drop every kept layout and font metric, so each block is shaped again
    /// when next measured or drawn.
    pub fn clear_caches(&mut self) {
        self.generation += 1;
        self.layouts.clear();
        self.vmetrics.clear();
    }

    /// The optical vertical metrics of `font` at `weight` and `style`
    /// ([`TextMeasurer::vmetrics`](crate::TextMeasurer::vmetrics)).
    pub(crate) fn vmetrics(
        &mut self,
        font: Option<&FontHandle>,
        weight: Weight,
        style: Style,
    ) -> FontVMetrics {
        let key = (family_hash(font), weight.0, style_disc(style));
        if let Some(&metrics) = self.vmetrics.get(&key) {
            return metrics;
        }
        let metrics = resolve_vmetrics(
            &mut self.font_system,
            font.map(FontHandle::family),
            weight,
            style,
        );
        if self.vmetrics.len() >= VMETRICS_CACHE_CAP {
            self.vmetrics.clear();
        }
        self.vmetrics.insert(key, metrics);
        metrics
    }

    /// Keep about `bytes` of layouts (16 MiB by default), dropping the least
    /// recently used now if more are kept. `0` keeps only the layout just
    /// measured or drawn: for a font system that measures text once, such as
    /// one on a background thread working out heights, where keeping layouts
    /// would only cost memory.
    pub fn set_layout_budget(&mut self, bytes: usize) {
        self.layouts.set_budget(bytes);
    }

    /// How the kept layouts are doing: hits, shapes, and what is kept.
    pub fn layout_stats(&self) -> LayoutStats {
        LayoutStats {
            hits: self.layouts.hits,
            shaped: self.layouts.shaped,
            reshaped: self.layouts.reshaped,
            laid_out: self.layouts.laid_out,
            layouts: self.layouts.len,
            bytes: self.layouts.bytes(),
        }
    }

    /// Every kept layout of `content`, whatever its spec.
    #[cfg(test)]
    pub(crate) fn kept_layouts<'s>(
        &'s self,
        content: &'s str,
    ) -> impl Iterator<Item = &'s ShapedLayout> + 's {
        let cache = &self.layouts;
        cache
            .map
            .values()
            .filter_map(move |inner| inner.get(content))
            .filter_map(move |&slot| cache.slots[slot].as_ref())
            .map(|entry| &entry.layout)
    }

    /// The layout of `content` under `spec`, shaped now if it isn't kept.
    pub(crate) fn layout(&mut self, spec: &LayoutSpec<'_>, content: &str) -> &ShapedLayout {
        self.layout_and_fonts(spec, content).0
    }

    /// Where carets stand in `content` laid out under `spec`: one per cluster
    /// boundary, relative to the block's origin. Kept with the layout.
    pub(crate) fn caret_layout(&mut self, spec: &LayoutSpec<'_>, content: &str) -> Arc<[CaretPos]> {
        if spec.vertical {
            return Arc::from([]);
        }
        self.layouts.derived(
            spec,
            content,
            &mut self.font_system,
            |entry| &mut entry.carets,
            crate::text_carets::caret_positions,
        )
    }

    /// `content`'s glyphs laid out under `spec`, in visual order, for
    /// selections and moving the caret through right-to-left text. Kept with
    /// the layout.
    pub(crate) fn visual_layout(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
    ) -> Arc<[VisualGlyph]> {
        if spec.vertical {
            return Arc::from([]);
        }
        self.layouts.derived(
            spec,
            content,
            &mut self.font_system,
            |entry| &mut entry.visual,
            crate::text_carets::visual_glyphs,
        )
    }

    /// The layout of `content` under `spec` for a recorded block: `prepared`'s
    /// when it was made for exactly that spec, content and these fonts, else
    /// the shared cache's. Every lookup of a block's layout goes through
    /// this, with the spec and content the site would look up, so a block
    /// changed after its layout was attached, or drawn under a scale, is laid
    /// out as it is now.
    pub(crate) fn resolve<'a>(
        &'a mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        prepared: Option<&'a PreparedLayout>,
    ) -> (&'a ShapedLayout, &'a mut FontSystem) {
        if let Some(prepared) = prepared
            && prepared.is_for(spec, content, self)
        {
            return (prepared.layout(), &mut self.font_system);
        }
        self.layout_and_fonts(spec, content)
    }

    /// [`caret_layout`](Self::caret_layout) of the layout
    /// [`resolve`](Self::resolve) gives.
    pub(crate) fn resolve_carets(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        prepared: Option<&PreparedLayout>,
    ) -> Arc<[CaretPos]> {
        match prepared.filter(|prepared| !spec.vertical && prepared.is_for(spec, content, self)) {
            Some(prepared) => prepared.carets(),
            None => self.caret_layout(spec, content),
        }
    }

    /// [`visual_layout`](Self::visual_layout) of the layout
    /// [`resolve`](Self::resolve) gives.
    pub(crate) fn resolve_visual(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        prepared: Option<&PreparedLayout>,
    ) -> Arc<[VisualGlyph]> {
        match prepared.filter(|prepared| !spec.vertical && prepared.is_for(spec, content, self)) {
            Some(prepared) => prepared.visual(),
            None => self.visual_layout(spec, content),
        }
    }

    /// [`layout`](Self::layout), with the font system still at hand for the
    /// glyph outlines the layout refers to.
    pub(crate) fn layout_and_fonts(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
    ) -> (&ShapedLayout, &mut FontSystem) {
        let layout = self
            .layouts
            .get_or_shape(spec, content, &mut self.font_system);
        (layout, &mut self.font_system)
    }
}

/// A snapshot of [`SharedFontSystem`]'s layout cache.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LayoutStats {
    /// Layouts served without shaping, since the font system was made.
    pub hits: u64,
    /// Layouts that shaped text through cosmic-text, since the font system
    /// was made: a layout built only from paragraphs already shaped does not
    /// count (see [`shaping_passes`](crate::shaping_passes)).
    pub shaped: u64,
    /// Of those, the long texts laid out from the paragraphs of another
    /// layout, shaping only the paragraphs it didn't have.
    pub reshaped: u64,
    /// Layouts made from shaping kept in a buffer, shaping nothing: by a
    /// [`PreparedText`], or by the cache for an ellipsized text that fits.
    pub laid_out: u64,
    /// Layouts kept now.
    pub layouts: usize,
    /// Roughly how many bytes the kept layouts take, with their share of
    /// the cache's tables.
    pub bytes: usize,
}

/// Everything that decides how a string is laid out, apart from the string.
/// Built from a [`TextBlock`] by [`of_block`](Self::of_block), or from a
/// measuring call's arguments.
#[derive(Clone, Copy)]
pub(crate) struct LayoutSpec<'a> {
    pub font_size: f32,
    pub line_height: f32,
    /// The width lines wrap at; `None` never wraps. Vertical text places its
    /// column within it.
    pub max_width: Option<f32>,
    pub letter_spacing: f32,
    pub font: Option<&'a FontHandle>,
    pub weight: Weight,
    pub style: Style,
    /// How digits are spaced ([`TextBlock::figures`]).
    pub figures: crate::Figures,
    /// Byte ranges in other faces ([`TextBlock::face_ranges`]).
    pub faces: &'a [FaceRange],
    pub wrap: WrapMode,
    pub align: TextAlign,
    pub direction: TextDirection,
    pub vertical: bool,
    /// One line, cut to `max_width` with a trailing '…'.
    pub ellipsize: bool,
    /// Line breaks are shaped as spaces, so the text is one line: an
    /// ellipsized block's, kept by [`natural`](Self::natural) so it measures
    /// and is cut as the one line it draws.
    pub single_line: bool,
    /// The most lines it shows, the last ending in a '…' when text is cut
    /// ([`TextBlock::max_lines`]). Applies only where it is wrapped text
    /// ([`clamp`](Self::clamp)).
    pub max_lines: Option<u32>,
}

impl<'a> LayoutSpec<'a> {
    /// The layout a block is drawn with.
    pub fn of_block(block: &'a TextBlock) -> Self {
        Self {
            font_size: block.font_size,
            line_height: block.line_height,
            max_width: Some(block.max_width),
            letter_spacing: block.letter_spacing,
            font: block.font.as_ref(),
            weight: block.weight,
            style: block.style,
            figures: block.figures,
            faces: &block.face_ranges,
            wrap: block.wrap,
            align: block.align,
            direction: block.direction,
            vertical: block.vertical,
            ellipsize: block.ellipsize,
            single_line: block.ellipsize && !block.vertical,
            max_lines: block.max_lines,
        }
    }

    /// Plain text at `font_size` in the default face, with the default line
    /// height: what the measuring calls without a block describe.
    pub fn plain(font_size: f32, max_width: Option<f32>) -> Self {
        Self {
            font_size,
            line_height: font_size * LINE_HEIGHT_RATIO,
            max_width,
            letter_spacing: 0.0,
            font: None,
            weight: Weight::NORMAL,
            style: Style::Normal,
            figures: crate::Figures::Default,
            faces: &[],
            wrap: WrapMode::default(),
            align: TextAlign::default(),
            direction: TextDirection::default(),
            vertical: false,
            ellipsize: false,
            single_line: false,
            max_lines: None,
        }
    }

    /// The width an ellipsized line is cut to, if this spec cuts one.
    fn cut_width(&self) -> Option<f32> {
        self.max_width.filter(|_| self.ellipsize && !self.vertical)
    }

    /// The most lines it shows, if it clamps them: only text that is laid
    /// out in lines, neither ellipsized (one line already) nor vertical.
    /// `0` is one line.
    fn clamp(&self) -> Option<usize> {
        self.max_lines
            .filter(|_| !self.ellipsize && !self.vertical)
            .map(|lines| lines.max(1) as usize)
    }

    /// The text laid out with all its lines, as it would be without a
    /// clamp: where a clamped text's cut is read from.
    fn unclamped(&self) -> Self {
        Self {
            max_lines: None,
            ..*self
        }
    }

    /// The text laid out unwrapped, as it would be without an ellipsis: what
    /// an ellipsized block measures as, and where its cut is read from.
    pub fn natural(&self) -> Self {
        Self {
            ellipsize: false,
            max_width: None,
            align: TextAlign::Start,
            max_lines: None,
            ..*self
        }
    }

    /// The spec the '…' that ends a cut text is measured in: its face, not
    /// one of its ranges', unwrapped.
    fn mark(&self) -> Self {
        Self {
            faces: &[],
            ..self.natural()
        }
    }

    /// The face ranges shaping uses: none for vertical text, which stacks
    /// its clusters in a string of its own.
    fn shaped_faces(&self) -> &'a [FaceRange] {
        if self.vertical { &[] } else { self.faces }
    }

    fn key(&self) -> LayoutKey {
        LayoutKey {
            font_size: self.font_size.to_bits(),
            line_height: self.line_height.to_bits(),
            max_width: self.max_width.map(f32::to_bits),
            letter_spacing: self.letter_spacing.to_bits(),
            family: family_hash(self.font),
            weight: self.weight.0,
            style: style_disc(self.style),
            figures: self.figures,
            faces: faces_hash(self.shaped_faces()),
            wrap: self.wrap,
            align: self.align,
            direction: self.direction,
            vertical: self.vertical,
            // Vertical text is never cut, so its layout doesn't depend on it.
            ellipsize: self.ellipsize && !self.vertical,
            single_line: self.single_line && !self.vertical,
            max_lines: self.clamp().map(|lines| lines as u32),
        }
    }

    fn family(&self) -> Family<'a> {
        self.font
            .map(|font| Family::Name(font.family()))
            .unwrap_or(Family::SansSerif)
    }
}

/// [`LayoutSpec`] as a hashable key: floats as their bits, the font as a hash
/// of its family name.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct LayoutKey {
    font_size: u32,
    line_height: u32,
    max_width: Option<u32>,
    letter_spacing: u32,
    family: u64,
    weight: u16,
    style: u8,
    figures: crate::Figures,
    /// A hash of the face ranges; `0` for none.
    faces: u64,
    wrap: WrapMode,
    align: TextAlign,
    direction: TextDirection,
    vertical: bool,
    ellipsize: bool,
    single_line: bool,
    /// Only where it clamps ([`LayoutSpec::clamp`]), so a clamp that doesn't
    /// apply shares the unclamped layout.
    max_lines: Option<u32>,
}

/// A hash of `faces` for [`LayoutKey`]: `0` when there are none, so plain
/// text costs nothing.
fn faces_hash(faces: &[FaceRange]) -> u64 {
    use std::hash::{Hash, Hasher};
    if faces.is_empty() {
        return 0;
    }
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    for face in faces {
        face.range.hash(&mut hasher);
        family_hash(face.font.as_ref()).hash(&mut hasher);
        face.weight.0.hash(&mut hasher);
        style_disc(face.style).hash(&mut hasher);
    }
    hasher.finish()
}

/// One shaped glyph, **relative to the block origin**. A block's position,
/// colour, clip and effects are applied when it is drawn, so one layout serves
/// every block with the same content and [`LayoutSpec`].
#[derive(Clone, Copy, Debug)]
pub(crate) struct ShapedGlyph {
    pub font_id: fontdb::ID,
    /// The weight cosmic-text resolved the face at; with `font_id`, what
    /// `FontSystem::get_font` needs for the glyph's outline.
    pub font_weight: fontdb::Weight,
    pub glyph_id: u16,
    /// Pen x relative to the block's `x`.
    pub rel_x: f32,
    /// The cell's left edge relative to the block's `x`: `rel_x` without the
    /// glyph's pen offset, which moves a combining mark off its cell. Where a
    /// caret before the glyph stands.
    pub cell_x: f32,
    /// Baseline y relative to the block's `y`.
    pub rel_y: f32,
    /// Per-glyph font size (usually the block's; cosmic-text reports it per
    /// glyph, so it is kept).
    pub font_size: f32,
    /// Byte offset of the glyph's source character in the block's content, for
    /// span and style-range colours.
    pub byte_start: u32,
    /// Where the glyph's cluster ends in the content: with `byte_start`, the
    /// bytes selecting the glyph selects.
    pub byte_end: u32,
    /// The glyph's advance: its cell spans `cell_x..cell_x + advance`.
    pub advance: f32,
    /// Whether the glyph runs right to left, so its cell's left edge is its
    /// end rather than its start.
    pub rtl: bool,
}

/// One laid-out line of a [`ShapedLayout`], relative to the block origin.
#[derive(Clone, Debug)]
pub(crate) struct ShapedLine {
    /// The line box's top.
    pub top: f32,
    pub height: f32,
    /// The baseline, below the block's top.
    pub baseline: f32,
    /// Its glyphs, as indices into [`ShapedLayout::glyphs`].
    pub glyphs: std::ops::Range<u32>,
    /// Where the line starts in the content; all an empty line has.
    pub byte_start: u32,
    /// The line's left and right edges relative to the block's `x`, its
    /// alignment included. An empty line's are both where its alignment puts
    /// a caret.
    pub left: f32,
    pub right: f32,
    /// The line's advance, as cosmic-text reports it: what the layout's
    /// width is the widest of.
    pub width: f32,
    /// Its paragraph reads right to left: where `Start` and `End` put it.
    pub rtl: bool,
}

/// A laid-out string: its glyphs, including outline-less ones such as spaces,
/// and the size layout reserves for it.
#[derive(Clone)]
pub(crate) struct ShapedLayout {
    pub glyphs: Vec<ShapedGlyph>,
    /// The lines, top to bottom, including empty ones.
    pub lines: Vec<ShapedLine>,
    /// How many bytes of the content it shows: all of them, unless an
    /// ellipsis cut the rest off. Glyphs from here on are the ellipsis.
    pub shown: u32,
    /// The widest line's advance and the lines' total height: what
    /// [`TextMeasurer`](crate::TextMeasurer) reports.
    pub size: (f32, f32),
    /// The band the glyphs ink, once
    /// [`TextMeasurer::measure_block_ink`](crate::TextMeasurer::measure_block_ink)
    /// asked for it.
    pub ink: OnceLock<Option<(f32, f32)>>,
}

impl ShapedLayout {
    /// The heap bytes its glyphs and lines were given.
    pub(crate) fn heap_bytes(&self) -> usize {
        self.glyphs.capacity() * std::mem::size_of::<ShapedGlyph>()
            + self.lines.capacity() * std::mem::size_of::<ShapedLine>()
    }
}

struct CachedLayout {
    layout: ShapedLayout,
    /// Where carets stand in it, and its glyphs in visual order, worked out
    /// the first time they're asked for (`text_carets.rs`).
    carets: Option<Arc<[CaretPos]>>,
    visual: Option<Arc<[VisualGlyph]>>,
    /// [`LayoutCache::uses`] when this layout was last looked up.
    last_used: u64,
    /// The layout's bytes and those of what was worked out from it.
    bytes: usize,
    /// Kept with the large layouts: it took over a quarter of the budget
    /// when it was laid out.
    large: bool,
}

/// Layouts keyed by spec, then content, so a lookup borrows the content as
/// `&str` and allocates nothing. Every text block of every frame looks up
/// here, so both levels hash with Fx rather than SipHash (the key is a few
/// plain integers and the keys are not attacker-chosen). The maps hold slot
/// numbers into `slots`, so a hit is one lookup per level whose result no
/// borrow of the maps outlives.
///
/// Small and large layouts (over a quarter of the budget) share the map but
/// are budgeted apart, each kind to `budget`, and eviction drops only layouts
/// of the kind that went over it.
struct LayoutCache {
    map: HashMap<
        LayoutKey,
        HashMap<String, usize, rustc_hash::FxBuildHasher>,
        rustc_hash::FxBuildHasher,
    >,
    /// The kept layouts, by the slot numbers `map` holds; evicted ones leave
    /// `None` and their number in `free`.
    slots: Vec<Option<CachedLayout>>,
    free: Vec<usize>,
    /// The bytes kept of each kind before its least recently used layouts go
    /// ([`LAYOUT_BUDGET`]), and what eviction trims down to.
    budget: usize,
    low_water: usize,
    /// Lookups so far: the clock least-recently-used eviction goes by.
    uses: u64,
    len: usize,
    /// The bytes kept of small layouts, then of large ones.
    bytes: [usize; 2],
    hits: u64,
    shaped: u64,
    reshaped: u64,
    /// Layouts made from a buffer's kept shaping ([`LayoutStats::laid_out`]).
    laid_out: u64,
}

impl Default for LayoutCache {
    fn default() -> Self {
        Self::with_budget(LAYOUT_BUDGET)
    }
}

impl LayoutCache {
    fn with_budget(budget: usize) -> Self {
        Self {
            map: HashMap::default(),
            slots: Vec::new(),
            free: Vec::new(),
            budget,
            low_water: low_water(budget),
            uses: 0,
            len: 0,
            bytes: [0; 2],
            hits: 0,
            shaped: 0,
            reshaped: 0,
            laid_out: 0,
        }
    }

    fn set_budget(&mut self, budget: usize) {
        self.budget = budget;
        self.low_water = low_water(budget);
        for large in [false, true] {
            if self.bytes[usize::from(large)] > budget {
                self.evict(large, None);
            }
        }
    }

    fn clear(&mut self) {
        self.map.clear();
        self.slots.clear();
        self.free.clear();
        self.len = 0;
        self.bytes = [0; 2];
    }

    /// The bytes kept, of both kinds.
    fn bytes(&self) -> usize {
        self.bytes[0] + self.bytes[1]
    }

    fn get_or_shape(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        font_system: &mut FontSystem,
    ) -> &ShapedLayout {
        &self.entry(spec, content, font_system).layout
    }

    /// The entry for `content` under `spec`, its layout shaped now if it
    /// isn't kept, marked as just used.
    fn entry(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        font_system: &mut FontSystem,
    ) -> &mut CachedLayout {
        let key = spec.key();
        self.uses += 1;
        let slot = if let Some(slot) = self.find(&key, content) {
            self.hits += 1;
            slot
        } else {
            let layout = match (spec.cut_width(), spec.clamp()) {
                (Some(max_width), _) => self.ellipsized(spec, content, max_width, font_system),
                (None, Some(lines)) => self.clamped(spec, content, lines, font_system),
                (None, None) => {
                    // Counted where shaping happens, so a layout built from
                    // kept paragraphs alone shapes nothing.
                    let before = crate::text::shaping_passes();
                    let layout = match self.reshaped(&key, spec, content, font_system) {
                        Some(layout) => {
                            self.reshaped += 1;
                            layout
                        }
                        None => shape_layout(font_system, spec, content),
                    };
                    self.shaped += crate::text::shaping_passes() - before;
                    layout
                }
            };
            self.insert(key, content, layout)
        };
        let entry = self.slots[slot]
            .as_mut()
            .expect("the slot is kept or just filled");
        entry.last_used = self.uses;
        entry
    }

    /// Keep `layout` as `content`'s under `key`, which has none, making room
    /// for it within the budget; its slot.
    fn insert(&mut self, key: LayoutKey, content: &str, layout: ShapedLayout) -> usize {
        let bytes = content.len() + layout.heap_bytes() + LAYOUT_OVERHEAD;
        let large = bytes > self.budget / 4;
        if self.bytes[usize::from(large)] + bytes > self.budget {
            self.evict(large, None);
        }
        self.len += 1;
        self.bytes[usize::from(large)] += bytes;
        let cached = CachedLayout {
            layout,
            carets: None,
            visual: None,
            last_used: self.uses,
            bytes,
            large,
        };
        let slot = match self.free.pop() {
            Some(slot) => {
                self.slots[slot] = Some(cached);
                slot
            }
            None => {
                self.slots.push(Some(cached));
                self.slots.len() - 1
            }
        };
        self.map
            .entry(key)
            .or_default()
            .insert(content.to_owned(), slot);
        slot
    }

    /// `content` laid out ellipsized under `spec` within `max_width`.
    ///
    /// Whether it fits is read from the text laid out unwrapped
    /// ([`LayoutSpec::natural`]), which measuring the block looks up too.
    /// When that is not kept, the text is shaped unwrapped once, that layout
    /// kept, and, when it fits, the same buffer laid out again within the
    /// width as the block's layout: a label only drawn is shaped once, and
    /// measuring it afterwards finds its size. A label that does not fit is
    /// cut where [`ellipsis_cut`](Self::ellipsis_cut) says and the cut shaped,
    /// so the glyphs at the cut are exact.
    fn ellipsized(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        max_width: f32,
        font_system: &mut FontSystem,
    ) -> ShapedLayout {
        let natural = spec.natural();
        let cuttable = !content.is_empty() && max_width.is_finite() && max_width > 0.0;
        if cuttable && self.find(&natural.key(), content).is_none() {
            let (mut buffer, source) = set_buffer(&natural, content, None);
            set_layout(&mut buffer, &natural);
            let before = crate::text::shaping_passes();
            crate::text::shape_buffer(&mut buffer, font_system);
            self.shaped += crate::text::shaping_passes() - before;
            let whole = extract(&buffer, &natural, &source);
            let fits = whole.size.0 <= max_width;
            self.insert(natural.key(), content, whole);
            if fits {
                set_layout(&mut buffer, spec);
                crate::text::lay_out_buffer(&mut buffer, font_system);
                self.laid_out += 1;
                return extract(&buffer, spec, &source);
            }
        }
        // The cut's own lookups count themselves.
        let cut = self.ellipsis_cut(spec, content, max_width, font_system);
        let before = crate::text::shaping_passes();
        let layout = shape_cut_layout(font_system, spec, content, cut);
        self.shaped += crate::text::shaping_passes() - before;
        layout
    }

    /// The slot of the layout of `content` under `key`, if it is kept: one
    /// hash of the key and one of the content, whichever way it goes.
    fn find(&self, key: &LayoutKey, content: &str) -> Option<usize> {
        self.map.get(key)?.get(content).copied()
    }

    /// Where `content`, ellipsized under `spec`, is cut to fit `max_width`
    /// with a '…' after it: `None` when it fits, else the bytes kept. Read
    /// from the text laid out unwrapped ([`LayoutSpec::natural`], which is
    /// also what measuring the block looks up) and the ellipsis's width, both
    /// kept, so cutting a label shapes nothing but the cut line.
    fn ellipsis_cut(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        max_width: f32,
        font_system: &mut FontSystem,
    ) -> Option<usize> {
        if content.is_empty() || !max_width.is_finite() || max_width <= 0.0 {
            return None;
        }
        let natural = spec.natural();
        if ellipsis::fits(
            self.get_or_shape(&natural, content, font_system).size.0,
            max_width,
        ) {
            return None;
        }
        let budget = max_width - self.ellipsis_width(spec, font_system);
        if budget <= 0.0 {
            return Some(0);
        }
        let whole = self.get_or_shape(&natural, content, font_system);
        Some(ellipsis::cut(whole, content, budget))
    }

    /// The width of the '…' that ends a text cut under `spec`, kept.
    fn ellipsis_width(&mut self, spec: &LayoutSpec<'_>, font_system: &mut FontSystem) -> f32 {
        self.get_or_shape(&spec.mark(), "…", font_system).size.0
    }

    /// `content` laid out under `spec`, clamped to `lines` lines.
    ///
    /// Laid out whole first ([`LayoutSpec::unclamped`], kept, as measuring
    /// the text without its clamp looks it up): when that has no more lines
    /// than the clamp allows it is the layout, else the last line allowed is
    /// cut where [`ellipsis::clamp`] says and the cut shaped, so the glyphs
    /// at the cut are exact.
    fn clamped(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        lines: usize,
        font_system: &mut FontSystem,
    ) -> ShapedLayout {
        let whole = spec.unclamped();
        let width = spec.max_width.unwrap_or(f32::INFINITY);
        let budget = width - self.ellipsis_width(spec, font_system);
        let layout = self.get_or_shape(&whole, content, font_system);
        let Some(cut) = ellipsis::clamp(layout, content, lines, budget) else {
            return layout.clone();
        };
        let before = crate::text::shaping_passes();
        let layout = shape_cut_layout(font_system, &whole, content, Some(cut));
        self.shaped += crate::text::shaping_passes() - before;
        layout
    }

    /// `content` laid out under `spec` from the paragraphs of the long layout
    /// under the same spec used last, shaping only the paragraphs it doesn't
    /// have: typing in a long field reshapes the paragraph typed in. `None`
    /// where that doesn't apply (see [`paragraphs::reshape`]): text
    /// too short to be worth it, set vertically, ellipsized or in faces of
    /// its own, or no long layout to take paragraphs from.
    fn reshaped(
        &self,
        key: &LayoutKey,
        spec: &LayoutSpec<'_>,
        content: &str,
        font_system: &mut FontSystem,
    ) -> Option<ShapedLayout> {
        if !paragraphs::reusable(spec, content) {
            return None;
        }
        let (donor, entry) = self
            .map
            .get(key)?
            .iter()
            .filter(|(donor, _)| paragraphs::is_long(donor))
            .filter_map(|(donor, &slot)| Some((donor, self.slots[slot].as_ref()?)))
            .max_by_key(|(_, entry)| entry.last_used)?;
        paragraphs::reshape(font_system, spec, content, donor, &entry.layout)
    }

    /// What `slot` of the entry for `content` under `spec` holds, worked out
    /// by `make` from its layout (shaped now if it isn't kept) the first time
    /// it's asked for, and counted in the entry's bytes from then on.
    fn derived<T>(
        &mut self,
        spec: &LayoutSpec<'_>,
        content: &str,
        font_system: &mut FontSystem,
        slot: fn(&mut CachedLayout) -> &mut Option<Arc<[T]>>,
        make: fn(&ShapedLayout) -> Vec<T>,
    ) -> Arc<[T]> {
        let entry = self.entry(spec, content, font_system);
        if let Some(kept) = slot(entry) {
            return Arc::clone(kept);
        }
        let made: Arc<[T]> = make(&entry.layout).into();
        let bytes = made.len() * std::mem::size_of::<T>() + DERIVED_OVERHEAD;
        entry.bytes += bytes;
        *slot(entry) = Some(Arc::clone(&made));
        let large = entry.large;
        self.bytes[usize::from(large)] += bytes;
        if self.bytes[usize::from(large)] > self.budget {
            self.evict(large, Some(self.uses));
        }
        made
    }

    /// Drop the least recently used `large` layouts (or small ones) down to
    /// the low-water mark, leaving the other kind alone. The one last used at
    /// `in_use`, if any, stays, as a new layout does when it alone is over.
    fn evict(&mut self, large: bool, in_use: Option<u64>) {
        let mut uses: Vec<(u64, usize)> = self
            .slots
            .iter()
            .flatten()
            .filter(|entry| entry.large == large)
            .map(|entry| (entry.last_used, entry.bytes))
            .collect();
        uses.sort_unstable_by_key(|&(last_used, _)| std::cmp::Reverse(last_used));
        // Keep the most recently used layouts while they fit under the
        // low-water mark; the first that doesn't, and everything older, goes.
        let mut kept = 0;
        let Some(cutoff) = uses.into_iter().find_map(|(last_used, bytes)| {
            kept += bytes;
            (kept > self.low_water).then_some(last_used)
        }) else {
            return;
        };
        let (mut len, mut total) = (0, 0);
        for inner in self.map.values_mut() {
            inner.retain(|_, &mut slot| {
                let entry = self.slots[slot].as_ref().expect("a mapped slot is filled");
                let keep = entry.large != large
                    || entry.last_used > cutoff
                    || Some(entry.last_used) == in_use;
                if keep {
                    len += 1;
                    if entry.large == large {
                        total += entry.bytes;
                    }
                } else {
                    self.slots[slot] = None;
                    self.free.push(slot);
                }
                keep
            });
        }
        self.map.retain(|_, inner| !inner.is_empty());
        self.len = len;
        self.bytes[usize::from(large)] = total;
    }
}

/// What eviction trims a cache with `budget` down to: three quarters of it,
/// so eviction runs rarely rather than on every new layout.
fn low_water(budget: usize) -> usize {
    budget / 4 * 3
}

/// Shape `content` under `spec` through cosmic-text, uncut: an ellipsized
/// spec lays it out on one line as it is. The cache finds an ellipsized
/// line's cut ([`LayoutCache::ellipsis_cut`]) and shapes it with
/// [`shape_cut_layout`].
pub(crate) fn shape_layout(
    font_system: &mut FontSystem,
    spec: &LayoutSpec<'_>,
    content: &str,
) -> ShapedLayout {
    shape_cut_layout(font_system, spec, content, None)
}

/// [`shape_layout`], with the first `cut` bytes of `content` shown and a '…'
/// after them, when `cut` is given: an ellipsized line that doesn't fit.
fn shape_cut_layout(
    font_system: &mut FontSystem,
    spec: &LayoutSpec<'_>,
    content: &str,
    cut: Option<usize>,
) -> ShapedLayout {
    let (mut buffer, source) = set_buffer(spec, content, cut);
    set_layout(&mut buffer, spec);
    crate::text::shape_buffer(&mut buffer, font_system);
    extract(&buffer, spec, &source)
}

/// What a buffer's text was made from, to read its glyphs back as the
/// content's ([`extract`]).
#[derive(Default)]
pub(crate) struct BufferSource {
    /// The direction mark's length at the head of the shaped text.
    prefix_len: usize,
    /// Where each of the buffer's lines starts in the shaped text.
    line_starts: Vec<usize>,
    /// How many bytes of the content the buffer shows.
    shown: usize,
    /// Whether the shown text is empty.
    empty: bool,
}

/// A buffer holding `content`, or its first `cut` bytes and a '…' when `cut`
/// is given, set to be shaped under `spec`: the shaping half of the spec
/// (font, size, weight, style, letter spacing, faces, direction, vertical).
/// Nothing is shaped or laid out yet, and the layout half is
/// [`set_layout`]'s.
pub(crate) fn set_buffer(
    spec: &LayoutSpec<'_>,
    content: &str,
    cut: Option<usize>,
) -> (Buffer, BufferSource) {
    // Empty, so nothing is shaped before the text is set.
    let mut buffer = Buffer::new_empty(Metrics::new(spec.font_size, spec.line_height));
    let mut source = BufferSource::default();
    set_buffer_text(&mut buffer, &mut source, spec, content, cut);
    (buffer, source)
}

/// Set `content` into `buffer`, as [`set_buffer`] sets it into a new one,
/// and describe it in `source`: cosmic-text reuses the buffer's lines, their
/// text, attributes and shaping, so a kept buffer given new text allocates
/// little. Every line is left to be shaped again.
pub(crate) fn set_buffer_text(
    buffer: &mut Buffer,
    source: &mut BufferSource,
    spec: &LayoutSpec<'_>,
    content: &str,
    cut: Option<usize>,
) {
    let faces = spec.shaped_faces();
    let shaped = ShapedText::of(spec, content, cut);
    let attrs = shaping_attrs(spec);
    // Alignment is the layout's: `set_layout` sets it on every line.
    if faces.is_empty() {
        buffer.set_text(&shaped.text, &attrs, Shaping::Advanced, None);
    } else {
        // The ranges address the content: past the direction prefix, and
        // not into an ellipsis.
        let runs = face_runs(&shaped.text, shaped.prefix_len, shaped.shown, faces, &attrs);
        buffer.set_rich_text(runs, &attrs, Shaping::Advanced, None);
    }
    shaped.describe(source);
}

/// Whether a buffer set under `spec` can take a new content by
/// [`splice_buffer_text`]: its lines are each one paragraph of the content,
/// with the same attributes throughout. Face ranges address the whole
/// content, so an edit moves every line's, and vertical text stacks its
/// clusters in a string of its own.
pub(crate) fn splices(spec: &LayoutSpec<'_>) -> bool {
    !spec.vertical && spec.shaped_faces().is_empty()
}

/// Set `content` into `buffer` as [`set_buffer_text`] sets it, line for
/// line, keeping the run of lines at the start and the run at the end that
/// hold the same text and line break as before, with their shaping and
/// layout: an edit shapes only the paragraphs it changed. cosmic-text shapes
/// and lays out each line from its own text, attributes and the buffer's
/// layout settings alone, so a kept line is what setting it afresh would
/// make. For a buffer set before under the same shaping half of `spec`, for
/// which [`splices`] holds.
pub(crate) fn splice_buffer_text(
    buffer: &mut Buffer,
    source: &mut BufferSource,
    spec: &LayoutSpec<'_>,
    content: &str,
) {
    debug_assert!(splices(spec), "only a plain horizontal text is spliced");
    let shaped = ShapedText::of(spec, content, None);
    let text = &*shaped.text;
    let attrs = shaping_attrs(spec);
    // The lines `Buffer::set_text` makes: one per line `LineIter` finds, and
    // an empty one without a break after a last line break, or for no text.
    let mut lines: Vec<(std::ops::Range<usize>, LineEnding)> = LineIter::new(text).collect();
    if lines
        .last()
        .is_none_or(|(_, ending)| *ending != LineEnding::None)
    {
        lines.push((text.len()..text.len(), LineEnding::None));
    }
    let same = |line: &BufferLine, (range, ending): &(std::ops::Range<usize>, LineEnding)| {
        line.ending() == *ending && line.text() == &text[range.clone()]
    };
    let old = buffer.lines.len();
    let common = old.min(lines.len());
    let head = (0..common)
        .take_while(|&i| same(&buffer.lines[i], &lines[i]))
        .count();
    let tail = (0..common - head)
        .take_while(|&i| same(&buffer.lines[old - 1 - i], &lines[lines.len() - 1 - i]))
        .count();
    // Between them, the lines there are take the new text (keeping their
    // allocations, and their shaping when the text is the same), and the
    // rest are added or dropped.
    let changed = head..lines.len() - tail;
    let replaced = old - tail - head;
    let reused = replaced.min(changed.len());
    for (line, (range, ending)) in buffer.lines[head..head + reused]
        .iter_mut()
        .zip(&lines[head..head + reused])
    {
        line.set_text(&text[range.clone()], *ending, AttrsList::new(&attrs));
    }
    let at = head + reused;
    if changed.len() > reused {
        let added = lines[at..changed.end].iter().map(|(range, ending)| {
            BufferLine::new(
                &text[range.clone()],
                *ending,
                AttrsList::new(&attrs),
                Shaping::Advanced,
            )
        });
        buffer.lines.splice(at..at, added);
    } else {
        buffer.lines.drain(at..head + replaced);
    }
    shaped.describe(source);
}

/// The text a buffer is given for `content`: its first `cut` bytes and a
/// '…' when `cut` is given, with a forced direction's mark ahead of it, or
/// stacked one cluster to a line for vertical text.
struct ShapedText<'c> {
    text: Cow<'c, str>,
    prefix_len: usize,
    /// How many bytes of the content it shows.
    shown: usize,
    /// Whether what it shows is empty.
    empty: bool,
}

impl<'c> ShapedText<'c> {
    fn of(spec: &LayoutSpec<'_>, content: &'c str, cut: Option<usize>) -> Self {
        let (content, shown): (Cow<'c, str>, usize) = match cut {
            Some(cut) => (Cow::Owned(format!("{}…", &content[..cut])), cut),
            None => (Cow::Borrowed(content), content.len()),
        };
        // cosmic-text breaks lines at `\r` and `\n` alone, each one byte, as
        // a space is: every glyph keeps its byte offset into the content.
        let content = if spec.single_line && !spec.vertical && content.contains(['\r', '\n']) {
            Cow::Owned(content.replace(['\r', '\n'], " "))
        } else {
            content
        };
        let empty = content.is_empty();
        // Force the base paragraph direction (if requested) by prepending a
        // zero-width strong mark; cosmic-text has no base-direction API. The
        // mark shifts every glyph's byte offset by its UTF-8 length, undone
        // in `extract` via `prefix_len`. Vertical text skips this — base
        // direction is meaningless for a one-glyph-per-row column — and
        // instead stacks each grapheme cluster on its own line (see
        // `vertical_stack_string`).
        let prefix = if spec.vertical {
            ""
        } else {
            direction_prefix(spec.direction)
        };
        let text = if spec.vertical {
            Cow::Owned(vertical_stack_string(&content))
        } else if prefix.is_empty() {
            content
        } else {
            Cow::Owned(format!("{prefix}{content}"))
        };
        Self {
            text,
            prefix_len: prefix.len(),
            shown,
            empty,
        }
    }

    /// Say in `source` where the buffer's lines stand: cosmic-text reports
    /// `glyph.start` relative to the glyph's own buffer line, and span
    /// colours address the whole content, so each shaped line's start byte
    /// is added back. Vertical text also subtracts the `line_i` separators
    /// `vertical_stack_string` inserted.
    fn describe(&self, source: &mut BufferSource) {
        source.prefix_len = self.prefix_len;
        crate::text::line_starts_into(&self.text, &mut source.line_starts);
        source.shown = self.shown;
        source.empty = self.empty;
    }
}

/// The attributes every line of a text is shaped with under `spec`.
fn shaping_attrs<'a>(spec: &LayoutSpec<'a>) -> Attrs<'a> {
    let attrs = Attrs::new()
        .family(spec.family())
        .weight(spec.weight)
        .style(spec.style)
        .letter_spacing(letter_spacing_em(spec.letter_spacing, spec.font_size));
    match spec.figures.feature() {
        // Only text that asks for figures pays for the feature list; an
        // empty one doesn't allocate.
        Some(tag) => {
            let mut features = cosmic_text::FontFeatures::new();
            features.enable(cosmic_text::FeatureTag::new(tag));
            attrs.font_features(features)
        }
        None => attrs,
    }
}

/// Set the layout half of `spec` on `buffer`: the line height, the width
/// and wrapping, and every line's alignment, each set whatever it was, so a
/// buffer laid out under one spec and then another lays out as one set
/// under the second would. cosmic-text lays out again only what these
/// change, and shapes nothing.
pub(crate) fn set_layout(buffer: &mut Buffer, spec: &LayoutSpec<'_>) {
    buffer.set_metrics(Metrics::new(spec.font_size, spec.line_height));
    if spec.vertical {
        // One cluster per line, no wrapping; shrink to the content so the
        // centring in `extract` governs horizontal placement.
        buffer.set_wrap(Wrap::None);
        buffer.set_size(None, None);
    } else if spec.ellipsize {
        // The cut line, never wrapped, but still aligned within `max_width`:
        // a centred, ellipsized button label sits in the middle of its key.
        buffer.set_wrap(Wrap::None);
        buffer.set_size(spec.max_width, None);
    } else {
        // Without a width nothing wraps, and cosmic-text lines each
        // paragraph up within its own width, at the origin: `align_unwrapped`
        // aligns them within the block's.
        buffer.set_wrap(spec.wrap.into());
        buffer.set_size(spec.max_width, None);
    }
    // `None` is cosmic-text's start of the line. Vertical text never sets a
    // cosmic align: `extract` centres each row within the column itself,
    // whatever the shrink-to-content width.
    let align = cosmic_align(spec.align).filter(|_| !spec.vertical);
    for line in &mut buffer.lines {
        line.set_align(align);
    }
}

/// What a laid-out buffer's runs add up to.
pub(crate) struct RunTotals {
    /// The widest run's width.
    widest: f32,
    /// The runs' heights, summed.
    height: f32,
    /// How many glyphs and runs there are.
    glyphs: usize,
    runs: usize,
}

impl RunTotals {
    pub(crate) fn of(buffer: &Buffer) -> Self {
        let mut totals = Self {
            widest: 0.0,
            height: 0.0,
            glyphs: 0,
            runs: 0,
        };
        for run in buffer.layout_runs() {
            totals.widest = totals.widest.max(run.line_w);
            totals.height += run.line_height;
            totals.glyphs += run.glyphs.len();
            totals.runs += 1;
        }
        totals
    }

    /// The size of the layout [`extract`] reads from the buffer: what
    /// measuring the text gives.
    pub(crate) fn size(&self, spec: &LayoutSpec<'_>, source: &BufferSource) -> (f32, f32) {
        if source.empty {
            (0.0, spec.line_height)
        } else {
            (self.widest, self.height.max(spec.line_height))
        }
    }
}

/// The layout of `buffer`, shaped and laid out under `spec`, as gameui
/// reads it: glyphs and lines relative to the block's origin, with byte
/// offsets into the content.
pub(crate) fn extract(
    buffer: &Buffer,
    spec: &LayoutSpec<'_>,
    source: &BufferSource,
) -> ShapedLayout {
    let prefix_len = source.prefix_len;
    let line_starts = &source.line_starts;
    let totals = RunTotals::of(buffer);

    // Vertical: the column is as wide as the widest cluster row; each row is
    // centred within it by shifting its glyphs right by half the slack.
    let column_w = if spec.vertical { totals.widest } else { 0.0 };

    // Vertical: the whole column sits within `max_width` per `align`, as
    // horizontal text does — `Start`/`Left` flush left, `Center` centres,
    // `End`/`Right` flush right. A column wider than `max_width` stays at the
    // origin rather than shifting off the left edge. (Vertical text has no
    // bidi, so `Start`/`End` are left/right.)
    let column_off_x = if spec.vertical {
        let slack = (spec.max_width.unwrap_or(0.0) - column_w).max(0.0);
        match spec.align {
            TextAlign::Center => slack / 2.0,
            TextAlign::End | TextAlign::Right => slack,
            TextAlign::Start | TextAlign::Left => 0.0,
        }
    } else {
        0.0
    };

    // Where a caret on an empty line stands: where its alignment would start
    // a line.
    let empty_line_x = match (spec.align, spec.max_width) {
        (TextAlign::Center, Some(width)) if !spec.vertical => width / 2.0,
        (TextAlign::End | TextAlign::Right, Some(width)) if !spec.vertical => width,
        _ => column_off_x,
    };

    // Sized up front: the direction mark, if any, is one glyph too many.
    let mut glyphs = Vec::with_capacity(totals.glyphs);
    let mut lines = Vec::with_capacity(totals.runs);
    for run in buffer.layout_runs() {
        let line_off_x = if spec.vertical {
            column_off_x + (column_w - run.line_w) / 2.0
        } else {
            0.0
        };
        let line_base = line_starts.get(run.line_i).copied().unwrap_or(0);
        // The direction prefix sits once at the head of the shaped string
        // (never inside later lines), so it comes off the absolute byte once,
        // not off the line base.
        let content_byte = |shaped: usize| {
            if spec.vertical {
                (line_base + shaped).saturating_sub(run.line_i)
            } else {
                (line_base + shaped).saturating_sub(prefix_len)
            }
        };
        let first = glyphs.len() as u32;
        for glyph in run.glyphs {
            // The direction mark is no glyph of the content: nothing draws it
            // and no caret stands at it.
            if !spec.vertical && line_base + glyph.start < prefix_len {
                continue;
            }
            let font_size = glyph.font_size;
            glyphs.push(ShapedGlyph {
                font_id: glyph.font_id,
                font_weight: glyph.font_weight,
                glyph_id: glyph.glyph_id,
                rel_x: glyph.x + font_size * glyph.x_offset + line_off_x,
                cell_x: glyph.x + line_off_x,
                rel_y: run.line_y + glyph.y - font_size * glyph.y_offset,
                font_size,
                byte_start: content_byte(glyph.start) as u32,
                byte_end: content_byte(glyph.end) as u32,
                advance: glyph.w,
                rtl: glyph.level.is_rtl(),
            });
        }
        let left = glyphs[first as usize..]
            .iter()
            .map(|g| g.cell_x)
            .reduce(f32::min)
            .unwrap_or(empty_line_x);
        let right = if glyphs.len() as u32 > first {
            left + run.line_w
        } else {
            left
        };
        lines.push(ShapedLine {
            top: run.line_top,
            height: run.line_height,
            baseline: run.line_y,
            glyphs: first..glyphs.len() as u32,
            byte_start: content_byte(0) as u32,
            left,
            right,
            width: run.line_w,
            rtl: run.rtl,
        });
    }

    let mut layout = ShapedLayout {
        glyphs,
        lines,
        shown: source.shown as u32,
        size: totals.size(spec, source),
        ink: OnceLock::new(),
    };
    align_unwrapped(&mut layout, spec);
    layout
}

/// Align the lines of horizontal text laid out without a width within the
/// block, which is as wide as its widest line: each line moved to where its
/// alignment (and, for `Start` and `End`, its paragraph's direction) puts
/// it, wherever it stood. cosmic-text, given no width, lines each paragraph
/// up within its own; a layout stacked from other layouts' paragraphs has
/// them where those layouts' widths put them.
pub(crate) fn align_unwrapped(layout: &mut ShapedLayout, spec: &LayoutSpec<'_>) {
    if spec.max_width.is_some() || spec.vertical {
        return;
    }
    let block = layout.size.0;
    for line in &mut layout.lines {
        // How far along the slack the line sits: 0 flush left, 1 flush right.
        let along = match (spec.align, line.rtl) {
            (TextAlign::Left, _) | (TextAlign::Start, false) | (TextAlign::End, true) => 0.0,
            (TextAlign::Right, _) | (TextAlign::Start, true) | (TextAlign::End, false) => 1.0,
            (TextAlign::Center, _) => 0.5,
        };
        let empty = line.glyphs.is_empty();
        let width = if empty { 0.0 } else { line.width };
        let shift = (block - width).max(0.0) * along - line.left;
        if shift == 0.0 {
            continue;
        }
        for glyph in &mut layout.glyphs[line.glyphs.start as usize..line.glyphs.end as usize] {
            glyph.rel_x += shift;
            glyph.cell_x += shift;
        }
        line.left += shift;
        line.right += shift;
    }
}

// Kept beside the cache, which takes a long layout's paragraphs from it, and
// a child of it for the fields of the layouts it builds.
mod paragraphs;

// Where the cache cuts an ellipsized line, from the layouts it keeps.
mod ellipsis;
pub(crate) use ellipsis::fits;

// Text shaped once and laid out at any width: a child of the cache for the
// buffer it keeps and the counters it adds to.
mod prepared;
pub use prepared::{PreparedLayout, PreparedText};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::shared_font_system;

    fn bytes_of(cache: &LayoutCache, content: &str) -> usize {
        cache
            .map
            .values()
            .find_map(|inner| inner.get(content))
            .and_then(|&slot| cache.slots[slot].as_ref())
            .map_or(0, |entry| entry.bytes)
    }

    #[test]
    fn an_ellipsized_line_keeps_its_alignment_within_its_width() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let spec = |align: TextAlign| LayoutSpec {
            align,
            ellipsize: true,
            ..LayoutSpec::plain(12.0, Some(200.0))
        };
        let start = shape_layout(shared.font_system(), &spec(TextAlign::Start), "Send");
        let center = shape_layout(shared.font_system(), &spec(TextAlign::Center), "Send");
        let end = shape_layout(shared.font_system(), &spec(TextAlign::End), "Send");
        let w = start.size.0;
        assert_eq!(center.size, start.size, "the measured size is the text's");
        assert!(start.glyphs[0].rel_x.abs() < 0.01);
        assert!(
            (center.glyphs[0].rel_x - (200.0 - w) / 2.0).abs() < 0.5,
            "centred: {} of {w}",
            center.glyphs[0].rel_x
        );
        assert!((end.glyphs[0].rel_x - (200.0 - w)).abs() < 0.5);

        // Too long: cut to one line that still fits, from the left edge.
        let long = "a label far too long for the two hundred pixels it is given here";
        let cut = shared.layout(&spec(TextAlign::Center), long);
        assert!(cut.size.0 <= 200.0 && cut.size.1 < 20.0, "{:?}", cut.size);
        assert!(cut.glyphs[0].rel_x >= 0.0);
    }

    #[test]
    fn the_generation_moves_when_fonts_may_have_changed() {
        let mut shared = SharedFontSystem::new(FontSystem::new());
        let start = shared.generation();
        shared.font_system();
        shared.db();
        assert_eq!(shared.generation(), start, "reading changes nothing");
        shared.db_mut();
        assert_ne!(shared.generation(), start, "the database may be edited");
        let loaded = shared.generation();
        shared.clear_caches();
        assert_ne!(shared.generation(), loaded);
    }

    #[test]
    fn a_layout_is_shaped_once_per_spec_and_content() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let plain = LayoutSpec::plain(16.0, Some(200.0));
        let wide = LayoutSpec::plain(16.0, Some(400.0));
        let first = shared.layout(&plain, "one line of text").size;
        assert_eq!(shared.layout(&plain, "one line of text").size, first);
        shared.layout(&wide, "one line of text");
        shared.layout(&plain, "another line");
        let stats = shared.layout_stats();
        assert_eq!((stats.shaped, stats.hits, stats.layouts), (3, 1, 3));
        assert!(stats.bytes > 0);
    }

    #[test]
    fn vertical_text_shares_a_layout_whether_or_not_it_asks_for_an_ellipsis() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let vertical = LayoutSpec {
            vertical: true,
            ..LayoutSpec::plain(16.0, Some(40.0))
        };
        let cut = LayoutSpec {
            ellipsize: true,
            ..vertical
        };
        let size = shared.layout(&vertical, "縦書き").size;
        assert_eq!(shared.layout(&cut, "縦書き").size, size);
        let stats = shared.layout_stats();
        assert_eq!((stats.shaped, stats.hits), (1, 1));
    }

    #[test]
    fn with_no_layout_budget_only_the_last_layout_is_kept() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let spec = LayoutSpec::plain(16.0, Some(200.0));
        shared.layout(&spec, "first");
        shared.layout(&spec, "second");
        shared.set_layout_budget(0);
        assert_eq!(
            shared.layout_stats().layouts,
            0,
            "lowering it trims at once"
        );
        let size = shared.layout(&spec, "third").size;
        assert!(size.0 > 0.0, "the layout is still there to be read");
        shared.layout(&spec, "fourth");
        let stats = shared.layout_stats();
        assert_eq!((stats.layouts, stats.shaped), (1, 4));
        assert_eq!(shared.kept_layouts("fourth").count(), 1);
    }

    #[test]
    fn carets_that_push_the_cache_over_its_budget_evict_older_layouts() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let spec = LayoutSpec::plain(16.0, Some(200.0));
        shared.layout(&spec, "an older layout");
        shared.layout(&spec, "the layout in use");
        let bytes = shared.layout_stats().bytes;
        shared.set_layout_budget(bytes + 8);
        let carets = shared.caret_layout(&spec, "the layout in use");
        let stats = shared.layout_stats();
        assert_eq!(stats.layouts, 1, "the older one made room");
        assert_eq!(shared.kept_layouts("the layout in use").count(), 1);
        assert!(Arc::ptr_eq(
            &carets,
            &shared.caret_layout(&spec, "the layout in use")
        ));
        assert_eq!(shared.layout_stats().shaped, 2, "and no shaping again");
    }

    #[test]
    fn changing_the_fonts_drops_every_layout() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        shared.layout(&LayoutSpec::plain(16.0, None), "text");
        assert_eq!(shared.layout_stats().layouts, 1);
        shared.db_mut();
        let stats = shared.layout_stats();
        assert_eq!((stats.layouts, stats.bytes), (0, 0));
        shared.layout(&LayoutSpec::plain(16.0, None), "text");
        assert_eq!(shared.layout_stats().shaped, 2, "shaped again");
    }

    #[test]
    fn over_budget_the_least_recently_used_go() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let fonts = shared.font_system();
        let spec = LayoutSpec::plain(16.0, None);
        // Size the budget to about ten layouts of this shape.
        let mut probe = LayoutCache::default();
        probe.get_or_shape(&spec, "row 00", fonts);
        let one = bytes_of(&probe, "row 00");
        let mut cache = LayoutCache::with_budget(one * 10);

        for row in 0..16 {
            cache.get_or_shape(&spec, &format!("row {row:02}"), fonts);
            assert!(
                cache.bytes() <= one * 10,
                "{} > {}",
                cache.bytes(),
                one * 10
            );
        }
        let kept: Vec<_> = (0..16)
            .filter(|row| bytes_of(&cache, &format!("row {row:02}")) > 0)
            .collect();
        assert_eq!(kept.last(), Some(&15), "the newest stays: {kept:?}");
        assert!(!kept.contains(&0), "the oldest went first: {kept:?}");
        assert!(
            kept.windows(2).all(|pair| pair[1] == pair[0] + 1),
            "what stays is the most recent run: {kept:?}"
        );
        let counted: usize = cache.map.values().map(HashMap::len).sum();
        assert_eq!(cache.len, counted);
    }

    fn face(range: std::ops::Range<usize>, weight: Weight, font: Option<FontHandle>) -> FaceRange {
        FaceRange {
            range,
            font,
            weight,
            style: Style::Normal,
        }
    }

    /// The advance of the glyphs whose bytes are in `range`.
    fn advance_of(layout: &ShapedLayout, range: std::ops::Range<usize>) -> f32 {
        layout
            .glyphs
            .iter()
            .filter(|glyph| range.contains(&(glyph.byte_start as usize)))
            .map(|glyph| glyph.advance)
            .sum()
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_face_range_sets_its_bytes_in_its_own_face() {
        let handle = shared_font_system();
        let mono = crate::bundled_mono_font(&handle);
        let mut shared = handle.lock().unwrap();
        let text = "plain bold illicit plain";
        let plain = shape_layout(shared.font_system(), &LayoutSpec::plain(16.0, None), text);
        let faces = [
            face(6..10, Weight::BOLD, None),
            face(11..18, Weight::NORMAL, mono),
        ];
        let spec = LayoutSpec {
            faces: &faces,
            ..LayoutSpec::plain(16.0, None)
        };
        let faced = shape_layout(shared.font_system(), &spec, text);

        assert!(
            advance_of(&faced, 6..10) > advance_of(&plain, 6..10),
            "bold is wider"
        );
        assert!(
            advance_of(&faced, 11..18) > advance_of(&plain, 11..18) * 1.3,
            "mono gives the narrow letters a full cell"
        );
        // The words around them keep the block's face.
        assert_eq!(advance_of(&faced, 0..5), advance_of(&plain, 0..5));
        let font_of = |layout: &ShapedLayout, byte: u32| {
            layout
                .glyphs
                .iter()
                .find(|g| g.byte_start == byte)
                .unwrap()
                .font_id
        };
        assert_ne!(font_of(&faced, 6), font_of(&plain, 6));
        assert_eq!(font_of(&faced, 19), font_of(&plain, 19));
    }

    #[test]
    fn face_ranges_are_part_of_the_layout_key() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let plain = LayoutSpec::plain(16.0, None);
        let faces = [face(0..4, Weight::BOLD, None)];
        let bold = LayoutSpec {
            faces: &faces,
            ..plain
        };
        let plain_w = shared.layout(&plain, "bold words").size.0;
        let bold_w = shared.layout(&bold, "bold words").size.0;
        assert!(bold_w > plain_w);
        assert_eq!(
            shared.layout_stats().shaped,
            2,
            "not served from the plain layout"
        );
    }

    #[test]
    fn a_face_range_that_does_not_fit_is_skipped() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let text = "café au lait";
        let plain = shape_layout(shared.font_system(), &LayoutSpec::plain(16.0, None), text);
        // From inside the `é` (bytes 3..5), empty, and one starting before
        // the one ahead of it ends.
        let faces = [
            face(4..9, Weight::BOLD, None),
            face(9..9, Weight::BOLD, None),
            face(6..8, Weight::BOLD, None),
            face(7..10, Weight::BOLD, None),
        ];
        let spec = LayoutSpec {
            faces: &faces,
            ..LayoutSpec::plain(16.0, None)
        };
        let faced = shape_layout(shared.font_system(), &spec, text);
        assert_eq!(advance_of(&faced, 0..6), advance_of(&plain, 0..6));
        assert!(
            advance_of(&faced, 6..8) > advance_of(&plain, 6..8),
            "`au` fits"
        );
        assert_eq!(
            advance_of(&faced, 8..13),
            advance_of(&plain, 8..13),
            "the overlap doesn't"
        );
        // One running past the end is cut at it.
        let past = [face(9..99, Weight::BOLD, None)];
        let spec = LayoutSpec {
            faces: &past,
            ..LayoutSpec::plain(16.0, None)
        };
        let faced = shape_layout(shared.font_system(), &spec, text);
        assert!(advance_of(&faced, 9..13) > advance_of(&plain, 9..13));
    }

    #[test]
    fn a_face_range_counts_from_the_content_past_a_direction_prefix() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let text = "bold then plain";
        let faces = [face(0..4, Weight::BOLD, None)];
        let ltr = LayoutSpec {
            faces: &faces,
            direction: TextDirection::Ltr,
            ..LayoutSpec::plain(16.0, None)
        };
        let auto = LayoutSpec {
            faces: &faces,
            ..LayoutSpec::plain(16.0, None)
        };
        let with_prefix = shape_layout(shared.font_system(), &ltr, text);
        let without = shape_layout(shared.font_system(), &auto, text);
        assert_eq!(advance_of(&with_prefix, 0..4), advance_of(&without, 0..4));
        assert_eq!(advance_of(&with_prefix, 5..15), advance_of(&without, 5..15));
    }

    #[test]
    fn an_ellipsis_cuts_faced_text_by_its_faced_width() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let text = "a rather long project name that will not fit";
        let faces = [face(0..text.len(), Weight::BOLD, None)];
        let cut = |faces: &[FaceRange], shared: &mut SharedFontSystem| {
            let spec = LayoutSpec {
                faces,
                ellipsize: true,
                ..LayoutSpec::plain(16.0, Some(150.0))
            };
            let layout = shared.layout(&spec, text);
            (layout.shown, layout.size.0)
        };
        let (plain_shown, plain_w) = cut(&[], &mut shared);
        let (bold_shown, bold_w) = cut(&faces, &mut shared);
        assert!(plain_shown < text.len() as u32);
        assert!(
            bold_shown < plain_shown,
            "bold letters are wider, so fewer fit"
        );
        assert!(plain_w <= 150.0 && bold_w <= 150.0, "{plain_w} {bold_w}");
    }

    #[test]
    fn a_large_layout_pushes_out_only_large_ones() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let fonts = shared.font_system();
        let spec = LayoutSpec::plain(16.0, None);
        let long = |n: usize| format!("{n} {}", "long text ".repeat(400));
        let mut probe = LayoutCache::default();
        probe.get_or_shape(&spec, &long(0), fonts);
        // Each long text takes a third of the budget: large, and three of
        // them don't fit.
        let mut cache = LayoutCache::with_budget(bytes_of(&probe, &long(0)) * 3);
        for row in 0..5 {
            cache.get_or_shape(&spec, &format!("row {row}"), fonts);
        }
        for n in 0..4 {
            cache.get_or_shape(&spec, &long(n), fonts);
        }
        for row in 0..5 {
            assert!(
                bytes_of(&cache, &format!("row {row}")) > 0,
                "row {row} stays"
            );
        }
        assert_eq!(bytes_of(&cache, &long(0)), 0, "the oldest long text went");
        assert!(bytes_of(&cache, &long(3)) > 0, "the newest stays");
        assert!(cache.bytes[1] <= cache.budget);
    }

    #[test]
    fn small_layouts_push_out_only_small_ones() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let fonts = shared.font_system();
        let spec = LayoutSpec::plain(16.0, None);
        let long = "long text ".repeat(400);
        let mut probe = LayoutCache::default();
        probe.get_or_shape(&spec, &long, fonts);
        let mut cache = LayoutCache::with_budget(bytes_of(&probe, &long) * 2);
        cache.get_or_shape(&spec, &long, fonts);
        for row in 0..2_000 {
            cache.get_or_shape(&spec, &format!("row {row}"), fonts);
        }
        assert!(bytes_of(&cache, &long) > 0, "the long text stays");
        assert_eq!(bytes_of(&cache, "row 0"), 0, "the oldest row went");
        assert!(cache.bytes[0] <= cache.budget);
    }

    #[test]
    fn a_hit_counts_as_use() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let fonts = shared.font_system();
        let spec = LayoutSpec::plain(16.0, None);
        let mut probe = LayoutCache::default();
        probe.get_or_shape(&spec, "row 0", fonts);
        let one = bytes_of(&probe, "row 0");
        let mut cache = LayoutCache::with_budget(one * 4);
        for row in 0..3 {
            cache.get_or_shape(&spec, &format!("row {row}"), fonts);
        }
        // "row 0" is used again, then new rows push past budget: "row 1" is
        // now the least recently used, though "row 0" is older.
        cache.get_or_shape(&spec, "row 0", fonts);
        cache.get_or_shape(&spec, "row 3", fonts);
        cache.get_or_shape(&spec, "row 4", fonts);
        assert!(bytes_of(&cache, "row 0") > 0, "used again");
        assert_eq!(bytes_of(&cache, "row 1"), 0);
        assert!(bytes_of(&cache, "row 4") > 0);
    }

    #[test]
    fn a_shaping_pass_is_counted_for_a_miss_and_not_for_a_hit() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let spec = LayoutSpec::plain(16.0, None);
        let before = crate::text::shaping_passes();
        shared.layout(&spec, "counted once");
        assert_eq!(crate::text::shaping_passes(), before + 1);
        shared.layout(&spec, "counted once");
        assert_eq!(crate::text::shaping_passes(), before + 1, "kept: no pass");
    }

    #[test]
    fn glyphs_after_any_line_break_cosmic_text_knows_keep_their_bytes() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        // LF, CRLF, CR and LFCR each end a line; the "b" after each is the
        // last byte of the content.
        for text in ["a\nb", "a\r\nb", "a\rb", "a\n\rb", "a\r\n\nb"] {
            let layout = shape_layout(shared.font_system(), &LayoutSpec::plain(16.0, None), text);
            let b = layout.glyphs.last().expect("a glyph for b");
            assert_eq!(b.byte_start as usize, text.len() - 1, "{text:?}");
            let last = layout.lines.last().unwrap();
            assert_eq!(last.byte_start as usize, text.len() - 1, "{text:?}");
        }
    }

    /// A block without a width is as wide as its widest line, and its
    /// lines are aligned within that: laid out as it would be given that
    /// width, whatever the direction of each paragraph. (Right-to-left
    /// paragraphs once started at `f32::MAX / 4`, x ≈ 8.5e37.)
    #[test]
    fn text_without_a_width_is_aligned_within_its_widest_line() {
        let handle = shared_font_system();
        let mut shared = handle.lock().unwrap();
        let near = |a: f32, b: f32| (a - b).abs() < 1e-3;
        let texts = [
            "שלום עולם",
            "שלום\nעולם רחב מאוד",
            "short\na much longer line\n\nmid",
            "abc אבג\nשלום עולם, ומילים נוספות\nmixed אב cd",
        ];
        let aligns = [
            TextAlign::Start,
            TextAlign::End,
            TextAlign::Left,
            TextAlign::Right,
            TextAlign::Center,
        ];
        let directions = [TextDirection::Auto, TextDirection::Rtl, TextDirection::Ltr];
        for text in texts {
            for align in aligns {
                for direction in directions {
                    let spec = LayoutSpec {
                        align,
                        direction,
                        wrap: WrapMode::None,
                        ..LayoutSpec::plain(16.0, None)
                    };
                    let what = format!("{text:?} {align:?} {direction:?}");
                    let got = shape_layout(shared.font_system(), &spec, text);
                    let at_width = LayoutSpec {
                        max_width: Some(got.size.0),
                        ..spec
                    };
                    let want = shape_layout(shared.font_system(), &at_width, text);
                    assert_eq!(got.glyphs.len(), want.glyphs.len(), "{what}");
                    for (g, w) in got.glyphs.iter().zip(&want.glyphs) {
                        assert!(
                            near(g.rel_x, w.rel_x) && near(g.cell_x, w.cell_x),
                            "{what}: {g:?} against {w:?}"
                        );
                        assert!((0.0..=got.size.0 + 1e-3).contains(&g.cell_x), "{what}");
                    }
                    for (l, w) in got.lines.iter().zip(&want.lines) {
                        assert!(
                            near(l.left, w.left) && near(l.right, w.right),
                            "{what}: {l:?} against {w:?}"
                        );
                    }
                }
            }
        }
    }
}

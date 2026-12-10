//! Text shaped once and laid out at any width (`docs/design/prepared-text.md`).
//!
//! The shared cache keeps finished layouts, keyed by everything a layout
//! depends on, width included, and drops the cosmic-text buffer each was
//! shaped in: a block measured at one width and drawn at another is shaped
//! twice. A [`PreparedText`] keeps the buffer, whose paragraphs cosmic-text
//! keeps shaped across a change of width, alignment or wrapping, and lays it
//! out again for each; a [`PreparedLayout`] carries one of those layouts on
//! the [`TextBlock`] it was made for, to where the block is drawn.

use std::sync::{Arc, OnceLock};

use cosmic_text::{Buffer, Metrics};

use super::{
    BufferSource, LayoutKey, LayoutSpec, RunTotals, ShapedLayout, SharedFontSystem, ellipsis,
    extract, faces_hash, set_buffer_text, set_layout, shape_cut_layout, splice_buffer_text,
    splices,
};
use crate::text::{
    CaretPos, TextBlock, TextContent, TextDirection, VisualGlyph, family_hash, style_disc,
};

/// The font system a text was shaped by, and its generation then: shaping
/// is only valid while both are the same.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct FontStamp {
    system: u64,
    generation: u64,
}

impl FontStamp {
    fn of(shared: &SharedFontSystem) -> Self {
        Self {
            system: shared.id,
            generation: shared.generation,
        }
    }
}

/// The half of a [`LayoutSpec`] shaping depends on. The rest (width,
/// alignment, wrapping, ellipsis, line height) only lays it out.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct ShapingKey {
    font_size: u32,
    letter_spacing: u32,
    family: u64,
    weight: u16,
    style: u8,
    figures: crate::Figures,
    faces: u64,
    direction: TextDirection,
    vertical: bool,
    /// Its line breaks were shaped as spaces ([`LayoutSpec::single_line`]):
    /// only when it has any, so a text without one shapes alike either way.
    flattened: bool,
}

impl ShapingKey {
    fn of(spec: &LayoutSpec<'_>, content: &str) -> Self {
        Self {
            font_size: spec.font_size.to_bits(),
            letter_spacing: spec.letter_spacing.to_bits(),
            family: family_hash(spec.font),
            weight: spec.weight.0,
            style: style_disc(spec.style),
            figures: spec.figures,
            faces: faces_hash(spec.shaped_faces()),
            direction: spec.direction,
            vertical: spec.vertical,
            flattened: spec.single_line && !spec.vertical && content.contains(['\r', '\n']),
        }
    }
}

/// A text shaped once, to be laid out at any width without shaping it
/// again: measure a block at the width it is offered, then draw it at the
/// width it was given, for one shape where the shared cache would make two.
///
/// Made by [`TextMeasurer::prepare`](crate::TextMeasurer::prepare) from a
/// block, with the block's content as [`DrawList::text`](crate::DrawList::text)
/// records it (spans joined). [`measure`](Self::measure) and
/// [`layout`](Self::layout) take a block too: when what its shaping depends
/// on differs from what was prepared (its content, font, size, weight,
/// style, letter spacing, faces, direction or vertical setting), or the font
/// system is another or its fonts have changed, the text is prepared again,
/// shaping it, so the result is always the block's. When only the content
/// differs, the paragraphs at its start and end that are the same as before
/// keep their shaping, and only those between are shaped: an edit to a long
/// text shapes the paragraphs it changed. A text with face ranges, or
/// vertical, is shaped whole.
///
/// An ellipsized line that has to be cut is shaped afresh as its shown
/// bytes and a '…', as the shared cache does, so the glyphs at the cut are
/// exact; one that fits is laid out from the kept shaping. So is a text
/// clamped to fewer lines than it wraps to ([`TextBlock::max_lines`]).
///
/// It keeps its last two layouts and the last two sizes it measured, so
/// asking again for the measured size or the drawn layout lays nothing out.
/// Measuring reads the size off the laid-out buffer: a text measured at one
/// width and drawn at another makes one layout, the drawn one.
pub struct PreparedText {
    buffer: Buffer,
    source: BufferSource,
    content: TextContent,
    shaping: ShapingKey,
    fonts: FontStamp,
    /// The spec the buffer is laid out under now.
    laid_out: LayoutKey,
    /// The last two layouts made, the latest first.
    kept: [Option<PreparedLayout>; 2],
    /// The last two sizes measured, the latest first.
    sizes: [Option<(LayoutKey, (f32, f32))>; 2],
    /// Roughly the heap bytes it holds (`heap_bytes`), counted whenever the
    /// buffer is shaped or laid out.
    bytes: usize,
}

impl std::fmt::Debug for PreparedText {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedText")
            .field("content", &self.content)
            .field("kept", &self.kept.iter().flatten().count())
            .finish_non_exhaustive()
    }
}

/// The spec a block is measured with: unwrapped when it is ellipsized
/// horizontally, as [`TextMeasurer::measure_block`](crate::TextMeasurer::measure_block)
/// measures it.
fn measured_spec(block: &TextBlock) -> LayoutSpec<'_> {
    let spec = LayoutSpec::of_block(block);
    if block.ellipsize && !block.vertical {
        spec.natural()
    } else {
        spec
    }
}

/// `block`'s content as it is drawn: its spans joined when it has any.
fn drawn_content(block: &TextBlock) -> TextContent {
    match block.drawn_content() {
        std::borrow::Cow::Borrowed(_) => block.content.clone(),
        std::borrow::Cow::Owned(joined) => joined.into(),
    }
}

fn same_content(a: &TextContent, b: &str) -> bool {
    std::ptr::eq(a.as_str(), b) || a.as_str() == b
}

impl PreparedText {
    /// Shape `block` and lay it out as it is measured.
    pub(crate) fn new(shared: &mut SharedFontSystem, block: &TextBlock) -> Self {
        Self::shape(shared, &measured_spec(block), drawn_content(block))
    }

    /// Shape `content` under `spec`'s shaping half, laid out under all of it.
    fn shape(shared: &mut SharedFontSystem, spec: &LayoutSpec<'_>, content: TextContent) -> Self {
        let mut prepared = Self {
            // Empty, so nothing is shaped before the text is set.
            buffer: Buffer::new_empty(Metrics::new(spec.font_size, spec.line_height)),
            source: BufferSource::default(),
            content: content.clone(),
            shaping: ShapingKey::of(spec, &content),
            fonts: FontStamp::of(shared),
            laid_out: spec.key(),
            kept: [None, None],
            sizes: [None, None],
            bytes: 0,
        };
        prepared.reshape(shared, spec, content, false);
        prepared
    }

    /// Set `content` into the kept buffer, reusing what its lines hold, and
    /// shape it under `spec`'s shaping half, laid out under all of it: the
    /// layouts and sizes kept before are dropped. With `splice`, the buffer
    /// was shaped under the same shaping half, and the lines whose text is
    /// unchanged keep their shaping ([`splice_buffer_text`]); else every
    /// line is shaped again.
    fn reshape(
        &mut self,
        shared: &mut SharedFontSystem,
        spec: &LayoutSpec<'_>,
        content: TextContent,
        splice: bool,
    ) {
        if splice {
            splice_buffer_text(&mut self.buffer, &mut self.source, spec, &content);
        } else {
            set_buffer_text(&mut self.buffer, &mut self.source, spec, &content, None);
        }
        set_layout(&mut self.buffer, spec);
        let before = crate::text::shaping_passes();
        crate::text::shape_buffer(&mut self.buffer, &mut shared.font_system);
        shared.layouts.shaped += crate::text::shaping_passes() - before;
        self.fonts = FontStamp::of(shared);
        self.shaping = ShapingKey::of(spec, &content);
        self.content = content;
        self.laid_out = spec.key();
        self.kept = [None, None];
        self.sizes = [None, None];
        self.recount();
    }

    /// Lay the kept shaping out under `spec`, unless it is laid out so now.
    fn lay_out(&mut self, shared: &mut SharedFontSystem, spec: &LayoutSpec<'_>) {
        let key = spec.key();
        if self.laid_out == key {
            return;
        }
        set_layout(&mut self.buffer, spec);
        crate::text::lay_out_buffer(&mut self.buffer, &mut shared.font_system);
        shared.layouts.laid_out += 1;
        self.laid_out = key;
    }

    /// Roughly the heap bytes it holds: its buffer's lines, as set, shaped
    /// and laid out, and its two kept layouts (a layout shared with a block
    /// is counted here, once). Read from the capacities of what it holds, so
    /// it is what the allocator handed out, not what is in use; counted when
    /// it is shaped or laid out, so asking costs nothing.
    pub fn heap_bytes(&self) -> usize {
        self.bytes
    }

    fn recount(&mut self) {
        let kept: usize = self
            .kept
            .iter()
            .flatten()
            .map(|kept| std::mem::size_of::<Made>() + kept.layout().heap_bytes())
            .sum();
        self.bytes = buffer_bytes(&self.buffer)
            + self.source.line_starts.capacity() * std::mem::size_of::<usize>()
            + kept;
    }

    /// `block`'s size as [`TextMeasurer::measure_block`](crate::TextMeasurer::measure_block)
    /// gives it: unwrapped when it is ellipsized horizontally, else at its
    /// `max_width`. Lays the kept shaping out, shaping nothing unless the
    /// block's shaping differs from what was prepared.
    pub fn measure(&mut self, measurer: &mut crate::TextMeasurer, block: &TextBlock) -> (f32, f32) {
        let content = drawn_content(block);
        if content.is_empty() {
            return (0.0, block.line_height);
        }
        let mut shared = measurer.shared();
        let spec = measured_spec(block);
        match spec.clamp() {
            // A clamped text measures as the lines it draws, which only its
            // cut layout knows.
            Some(lines) => self.clamped(&mut shared, &spec, &content, lines).size(),
            None => self.size_at(&mut shared, &spec, &content),
        }
    }

    /// `content`'s size laid out under `spec` from the kept shaping: a kept
    /// layout's or size, else read off the buffer laid out under it, with no
    /// layout made.
    fn size_at(
        &mut self,
        shared: &mut SharedFontSystem,
        spec: &LayoutSpec<'_>,
        content: &TextContent,
    ) -> (f32, f32) {
        self.refresh(shared, spec, content);
        let key = spec.key();
        let known = self.kept.iter().flatten().find(|kept| kept.0.key == key);
        if let Some(kept) = known {
            return kept.size();
        }
        if let Some(at) = self
            .sizes
            .iter()
            .position(|s| s.is_some_and(|(k, _)| k == key))
        {
            self.sizes.swap(0, at);
            return self.sizes[0].expect("found").1;
        }
        self.lay_out(shared, spec);
        let size = RunTotals::of(&self.buffer).size(spec, &self.source);
        self.sizes[1] = self.sizes[0].replace((key, size));
        size
    }

    /// The layout `block` is drawn with, to attach to it with
    /// [`TextBlock::with_prepared`]. Lays the kept shaping out, shaping
    /// nothing unless the block's shaping differs from what was prepared or
    /// an ellipsis cuts it.
    pub fn layout(
        &mut self,
        measurer: &mut crate::TextMeasurer,
        block: &TextBlock,
    ) -> PreparedLayout {
        let content = drawn_content(block);
        let mut shared = measurer.shared();
        let spec = LayoutSpec::of_block(block);
        match (spec.cut_width(), spec.clamp()) {
            (Some(max_width), _) => self.ellipsized(&mut shared, &spec, &content, max_width),
            (None, Some(lines)) => self.clamped(&mut shared, &spec, &content, lines),
            (None, None) => self.layout_at(&mut shared, &spec, &content),
        }
    }

    /// Shape again, into the kept buffer, if `spec`'s shaping half,
    /// `content` or the fonts differ from what was shaped.
    fn refresh(
        &mut self,
        shared: &mut SharedFontSystem,
        spec: &LayoutSpec<'_>,
        content: &TextContent,
    ) {
        let shaped_alike =
            self.fonts == FontStamp::of(shared) && self.shaping == ShapingKey::of(spec, content);
        if !shaped_alike || !same_content(&self.content, content) {
            // Only the content changed: keep the paragraphs that didn't.
            self.reshape(shared, spec, content.clone(), shaped_alike && splices(spec));
        }
    }

    /// The layout kept under `key`, made the latest.
    fn kept(&mut self, key: &LayoutKey) -> Option<PreparedLayout> {
        let at = self
            .kept
            .iter()
            .position(|kept| kept.as_ref().is_some_and(|kept| kept.0.key == *key))?;
        self.kept.swap(0, at);
        self.kept[0].clone()
    }

    fn keep(&mut self, layout: PreparedLayout) -> PreparedLayout {
        self.kept[1] = self.kept[0].replace(layout.clone());
        self.recount();
        layout
    }

    /// `content` laid out under `spec` from the kept shaping, uncut.
    fn layout_at(
        &mut self,
        shared: &mut SharedFontSystem,
        spec: &LayoutSpec<'_>,
        content: &TextContent,
    ) -> PreparedLayout {
        self.refresh(shared, spec, content);
        let key = spec.key();
        if let Some(kept) = self.kept(&key) {
            return kept;
        }
        self.lay_out(shared, spec);
        let layout = PreparedLayout::new(
            extract(&self.buffer, spec, &self.source),
            key,
            self.content.clone(),
            self.fonts,
        );
        self.keep(layout)
    }

    /// An ellipsized line within `max_width`: laid out from the kept shaping
    /// when it fits, else cut where the shared cache would cut it, read from
    /// the unwrapped layout, and the cut shaped as the cache shapes it.
    fn ellipsized(
        &mut self,
        shared: &mut SharedFontSystem,
        spec: &LayoutSpec<'_>,
        content: &TextContent,
        max_width: f32,
    ) -> PreparedLayout {
        if content.is_empty() || !max_width.is_finite() || max_width <= 0.0 {
            return self.layout_at(shared, spec, content);
        }
        let natural = self.layout_at(shared, &spec.natural(), content);
        if ellipsis::fits(natural.layout().size.0, max_width) {
            return self.layout_at(shared, spec, content);
        }
        let key = spec.key();
        if let Some(kept) = self.kept(&key) {
            return kept;
        }
        // The ellipsis's width is the cache's, as the cache's own cut reads it.
        let budget = max_width - shared.layout(&spec.mark(), "…").size.0;
        let cut = if budget <= 0.0 {
            0
        } else {
            ellipsis::cut(natural.layout(), content, budget)
        };
        let before = crate::text::shaping_passes();
        let layout = shape_cut_layout(&mut shared.font_system, spec, content, Some(cut));
        shared.layouts.shaped += crate::text::shaping_passes() - before;
        let layout = PreparedLayout::new(layout, key, self.content.clone(), self.fonts);
        self.keep(layout)
    }

    /// A wrapped text clamped to `lines` lines: laid out whole from the kept
    /// shaping, and, when that has more lines, cut where the shared cache
    /// would cut it and the cut shaped as the cache shapes it.
    fn clamped(
        &mut self,
        shared: &mut SharedFontSystem,
        spec: &LayoutSpec<'_>,
        content: &TextContent,
        lines: usize,
    ) -> PreparedLayout {
        let whole_spec = spec.unclamped();
        let whole = self.layout_at(shared, &whole_spec, content);
        let key = spec.key();
        if let Some(kept) = self.kept(&key) {
            return kept;
        }
        let width = spec.max_width.unwrap_or(f32::INFINITY);
        // The ellipsis's width is the cache's, as the cache's own cut reads it.
        let budget = width - shared.layout(&spec.mark(), "…").size.0;
        let layout = match ellipsis::clamp(whole.layout(), content, lines, budget) {
            None => whole.layout().clone(),
            Some(cut) => {
                let before = crate::text::shaping_passes();
                let layout =
                    shape_cut_layout(&mut shared.font_system, &whole_spec, content, Some(cut));
                shared.layouts.shaped += crate::text::shaping_passes() - before;
                layout
            }
        };
        let layout = PreparedLayout::new(layout, key, self.content.clone(), self.fonts);
        self.keep(layout)
    }
}

/// Roughly the heap bytes `buffer`'s lines hold, from their capacities: the
/// line table, each line's text and attribute spans, its shaping (spans,
/// words, glyphs) and its layout (lines, glyphs).
fn buffer_bytes(buffer: &Buffer) -> usize {
    use cosmic_text::{
        AttrsOwned, BufferLine, DecorationSpan, LayoutGlyph, LayoutLine, ShapeGlyph, ShapeSpan,
        ShapeWord,
    };
    use std::mem::size_of;
    let mut bytes = buffer.lines.capacity() * size_of::<BufferLine>();
    for line in &buffer.lines {
        bytes += line.text().len();
        bytes += line.attrs_list().spans_iter().count()
            * size_of::<(std::ops::Range<usize>, AttrsOwned)>();
        if let Some(shape) = line.shape_opt() {
            bytes += shape.spans.capacity() * size_of::<ShapeSpan>();
            for span in &shape.spans {
                bytes += span.words.capacity() * size_of::<ShapeWord>()
                    + span.decoration_spans.capacity()
                        * size_of::<(std::ops::Range<usize>, cosmic_text::GlyphDecorationData)>();
                for word in &span.words {
                    bytes += word.glyphs.capacity() * size_of::<ShapeGlyph>();
                }
            }
        }
        if let Some(lines) = line.layout_opt() {
            bytes += lines.capacity() * size_of::<LayoutLine>();
            for laid in lines {
                bytes += laid.glyphs.capacity() * size_of::<LayoutGlyph>()
                    + laid.decorations.capacity() * size_of::<DecorationSpan>();
            }
        }
    }
    bytes
}

/// One layout of a [`PreparedText`], carried on the [`TextBlock`] it was
/// made for ([`TextBlock::with_prepared`]) to where the block is drawn, so
/// drawing it shapes nothing. It is used only where it is exactly what would
/// be looked up: the same spec, content and fonts. A block changed after it
/// was attached, or drawn under a scale, falls back to the shared cache.
///
/// Cheap to clone: a reference count.
#[derive(Clone)]
pub struct PreparedLayout(Arc<Made>);

struct Made {
    layout: ShapedLayout,
    key: LayoutKey,
    content: TextContent,
    fonts: FontStamp,
    /// Where carets stand in it, and its glyphs in visual order, worked out
    /// the first time they're asked for, as the cache keeps them.
    carets: OnceLock<Arc<[CaretPos]>>,
    visual: OnceLock<Arc<[VisualGlyph]>>,
}

impl std::fmt::Debug for PreparedLayout {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PreparedLayout")
            .field("content", &self.0.content)
            .field("size", &self.0.layout.size)
            .finish_non_exhaustive()
    }
}

impl PreparedLayout {
    fn new(layout: ShapedLayout, key: LayoutKey, content: TextContent, fonts: FontStamp) -> Self {
        Self(Arc::new(Made {
            layout,
            key,
            content,
            fonts,
            carets: OnceLock::new(),
            visual: OnceLock::new(),
        }))
    }

    /// Its width and height, as measuring the block it was made for gives.
    pub fn size(&self) -> (f32, f32) {
        self.0.layout.size
    }

    pub(crate) fn layout(&self) -> &ShapedLayout {
        &self.0.layout
    }

    /// Whether it is the layout of `content` under `spec` with `shared`'s
    /// fonts as they are now.
    pub(crate) fn is_for(
        &self,
        spec: &LayoutSpec<'_>,
        content: &str,
        shared: &SharedFontSystem,
    ) -> bool {
        self.0.fonts == FontStamp::of(shared)
            && self.0.key == spec.key()
            && same_content(&self.0.content, content)
    }

    /// Where carets stand in it, worked out once.
    pub(crate) fn carets(&self) -> Arc<[CaretPos]> {
        Arc::clone(
            self.0
                .carets
                .get_or_init(|| crate::text_carets::caret_positions(&self.0.layout).into()),
        )
    }

    /// Its glyphs in visual order, worked out once.
    pub(crate) fn visual(&self) -> Arc<[VisualGlyph]> {
        Arc::clone(
            self.0
                .visual
                .get_or_init(|| crate::text_carets::visual_glyphs(&self.0.layout).into()),
        )
    }
}

#[cfg(test)]
#[path = "prepared_tests.rs"]
mod tests;

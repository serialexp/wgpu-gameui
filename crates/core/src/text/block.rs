//! What a caller asks to be drawn: a [`TextBlock`], its content, spans, faces
//! and effects.

use super::*;

/// How a [`TextSpan`] is underlined.
///
/// The underline rect is emitted as a coloured soup quad at
/// [`DrawList::text`](crate::DrawList::text) time so it renders beneath the MSDF
/// glyphs.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Underline {
    /// No underline (default).
    #[default]
    None,
    /// Underline using the span's text colour — its [`color`](TextSpan::color),
    /// or the block colour when the span sets none. The common case: an
    /// underline that tracks whatever colour the text is.
    Inherit,
    /// Underline with an explicit `[r, g, b, a]` colour (`0.0..=1.0`), regardless
    /// of the glyph colour — for a contrasting underline rule.
    Color([f32; 4]),
}

impl From<[f32; 4]> for Underline {
    /// An explicit `[r, g, b, a]` colour becomes [`Underline::Color`].
    fn from(c: [f32; 4]) -> Self {
        Underline::Color(c)
    }
}

/// A colour/underline override over a half-open byte range of a [`TextBlock`]'s
/// existing [`TextBlock::content`]. Ranges avoid copying text into one `String`
/// per token and should be sorted, non-overlapping, and on UTF-8 boundaries.
#[derive(Debug, Clone, PartialEq)]
pub struct TextStyleRange {
    /// Half-open byte range in [`TextBlock::content`].
    pub range: std::ops::Range<usize>,
    /// Per-range fill colour, or `None` to inherit the block colour.
    pub color: Option<[f32; 4]>,
    /// Underline style for this range.
    pub underline: Underline,
}

/// A face over a half-open byte range of a [`TextBlock`]'s
/// [`content`](TextBlock::content): the bold word, the italic aside, the
/// inline code in a paragraph. Unlike [`TextStyleRange`], it changes how the
/// text is shaped, so a block's face ranges are part of its layout.
///
/// Ranges should be sorted, non-overlapping and on UTF-8 boundaries; one that
/// isn't is ignored, and one running past the end is cut at it. Bytes no range
/// covers keep the block's own face. Size and
/// line height stay the block's. Vertical text ignores face ranges.
#[derive(Debug, Clone, PartialEq)]
pub struct FaceRange {
    /// Half-open byte range in [`TextBlock::content`].
    pub range: std::ops::Range<usize>,
    /// The family, or `None` for the default sans-serif.
    pub font: Option<FontHandle>,
    /// The weight, as [`TextBlock::weight`].
    pub weight: Weight,
    /// The style, as [`TextBlock::style`].
    pub style: Style,
}

/// How a block's digits are spaced, through the OpenType figure features.
/// Fonts differ in which they use by default (IBM Plex and Spectral set
/// tabular figures, Fira Sans proportional ones), and a font without the
/// feature asked for draws its own.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Figures {
    /// The font's own figures.
    #[default]
    Default,
    /// Every digit takes one advance (`tnum`), so a changing number keeps
    /// its width: clocks, counters, columns of figures.
    Tabular,
    /// Each digit takes its own advance (`pnum`), as running text reads best.
    Proportional,
}

impl Figures {
    /// The OpenType feature that asks for these figures, if any.
    pub(crate) fn feature(self) -> Option<&'static [u8; 4]> {
        match self {
            Figures::Default => None,
            Figures::Tabular => Some(b"tnum"),
            Figures::Proportional => Some(b"pnum"),
        }
    }
}

/// A run of text within a [`TextBlock`] with optional per-span colour and
/// underline overrides.
///
/// **V1 constraint**: spans must share the block's global font attributes
/// (size, weight, style, family) — only colour and underline may vary. Mixed
/// font-size / weight spans require a `set_rich_text` shaping path and are
/// deferred to a future version.
#[derive(Debug, Clone, Default)]
pub struct TextSpan {
    /// The text content of this span.
    pub text: String,
    /// Per-span fill colour as `[r, g, b, a]` in `0.0..=1.0`. `None` →
    /// inherit the block's colour.
    pub color: Option<[f32; 4]>,
    /// Underline style. [`Underline::None`] (default) draws nothing;
    /// [`Underline::Inherit`] tracks the text colour; [`Underline::Color`]
    /// overrides it.
    pub underline: Underline,
}

/// Crisp outline drawn around glyphs, composited under the fill. Maps to
/// Teardown's `UiTextOutline(r, g, b, a, thickness)`.
#[derive(Clone, Copy, Debug)]
pub struct TextOutline {
    /// Outline colour.
    pub color: Color,
    /// Outline thickness in screen pixels.
    pub width_px: f32,
}

/// Drop shadow drawn offset behind the text. Maps to Teardown's
/// `UiTextShadow(r, g, b, a, distance, blur)`.
#[derive(Clone, Copy, Debug)]
pub struct TextShadow {
    /// Shadow colour.
    pub color: Color,
    /// Screen-space offset `[dx, dy]`.
    pub offset: [f32; 2],
    /// Edge softness (blur) in screen pixels.
    pub softness: f32,
}

/// Soft colored halo around glyphs (a wide, soft, fill-less outline).
#[derive(Clone, Copy, Debug)]
pub struct TextGlow {
    /// Halo colour.
    pub color: Color,
    /// Halo radius in screen pixels.
    pub radius_px: f32,
}

/// Line-box-height multiple applied to `font_size` by [`TextBlock::with_size`]
/// (and the text measurer). A single line of text is shaped into a box this tall,
/// so any vertical centring must centre *this* height — not `font_size` — or the
/// glyphs drift toward the bottom of the container.
pub const LINE_HEIGHT_RATIO: f32 = 1.25;

/// Top `y` for a single-line text block of `font_size` (shaped with the default
/// `LINE_HEIGHT_RATIO` line box, as [`TextBlock::with_size`] / `Theme::text`
/// do) so its line box is vertically centred over the span `[top, top + height]`.
///
/// Centring by `font_size` alone leaves the line box sitting low, so the visible
/// glyphs drift to the bottom on short containers (tab bars, drag-handle title
/// bars, table rows). The text is shaped into the full `font_size * LINE_HEIGHT_RATIO`
/// box, and cosmic-text centres the glyph (ascent+descent) box within that line
/// box, so centring the line box centres the glyphs exactly — no per-font metrics
/// needed.
pub fn vcentered_line_y(top: f32, height: f32, font_size: f32) -> f32 {
    top + (height - font_size * LINE_HEIGHT_RATIO) / 2.0
}

/// The text of a [`TextBlock`]: a string shared by reference count, so a label
/// kept from frame to frame is handed to every block drawing it without being
/// copied (`TextBlock::new(label.clone(), ..)` on a `TextContent` or `Arc<str>`
/// allocates nothing); a `&str` or `String` is copied once, as before.
///
/// It reads like a `str`: it derefs to one and compares equal to strings.
#[derive(Clone, Default, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TextContent(std::sync::Arc<str>);

impl TextContent {
    /// The text.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl std::ops::Deref for TextContent {
    type Target = str;
    fn deref(&self) -> &str {
        &self.0
    }
}

impl std::borrow::Borrow<str> for TextContent {
    fn borrow(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for TextContent {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl std::fmt::Display for TextContent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Display::fmt(&*self.0, f)
    }
}

impl std::fmt::Debug for TextContent {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        std::fmt::Debug::fmt(&*self.0, f)
    }
}

impl From<&str> for TextContent {
    fn from(s: &str) -> Self {
        Self(s.into())
    }
}

impl From<String> for TextContent {
    fn from(s: String) -> Self {
        Self(s.into())
    }
}

impl From<&String> for TextContent {
    fn from(s: &String) -> Self {
        Self(s.as_str().into())
    }
}

impl From<Box<str>> for TextContent {
    fn from(s: Box<str>) -> Self {
        Self(s.into())
    }
}

impl From<std::borrow::Cow<'_, str>> for TextContent {
    fn from(s: std::borrow::Cow<'_, str>) -> Self {
        Self(s.into())
    }
}

impl From<std::sync::Arc<str>> for TextContent {
    fn from(s: std::sync::Arc<str>) -> Self {
        Self(s)
    }
}

impl From<&std::sync::Arc<str>> for TextContent {
    fn from(s: &std::sync::Arc<str>) -> Self {
        Self(std::sync::Arc::clone(s))
    }
}

impl From<&TextContent> for TextContent {
    fn from(c: &TextContent) -> Self {
        c.clone()
    }
}

impl From<TextContent> for std::sync::Arc<str> {
    fn from(c: TextContent) -> Self {
        c.0
    }
}

impl From<TextContent> for String {
    fn from(c: TextContent) -> Self {
        c.0.to_string()
    }
}

impl PartialEq<str> for TextContent {
    fn eq(&self, other: &str) -> bool {
        &*self.0 == other
    }
}

impl PartialEq<&str> for TextContent {
    fn eq(&self, other: &&str) -> bool {
        &*self.0 == *other
    }
}

impl PartialEq<String> for TextContent {
    fn eq(&self, other: &String) -> bool {
        &*self.0 == other.as_str()
    }
}

impl PartialEq<TextContent> for str {
    fn eq(&self, other: &TextContent) -> bool {
        self == &*other.0
    }
}

impl PartialEq<TextContent> for &str {
    fn eq(&self, other: &TextContent) -> bool {
        *self == &*other.0
    }
}

impl PartialEq<TextContent> for String {
    fn eq(&self, other: &TextContent) -> bool {
        self.as_str() == &*other.0
    }
}

/// The empty range lists every plain block starts with: one shared allocation
/// handed out by reference count, so a block with no styled ranges (nearly
/// all of them) allocates nothing for them.
fn no_style_ranges() -> std::sync::Arc<Vec<TextStyleRange>> {
    static EMPTY: OnceLock<std::sync::Arc<Vec<TextStyleRange>>> = OnceLock::new();
    std::sync::Arc::clone(EMPTY.get_or_init(Default::default))
}

fn no_face_ranges() -> std::sync::Arc<Vec<FaceRange>> {
    static EMPTY: OnceLock<std::sync::Arc<Vec<FaceRange>>> = OnceLock::new();
    std::sync::Arc::clone(EMPTY.get_or_init(Default::default))
}

/// A block of text to render.
#[derive(Clone)]
pub struct TextBlock {
    /// The text to render. When [`spans`](Self::spans) is non-empty, this is
    /// derived from the concatenated span texts at draw time.
    pub content: TextContent,
    /// Left edge of the block (the pen origin, in screen pixels).
    pub x: f32,
    /// Top edge of the block (in screen pixels).
    pub y: f32,
    /// Font size in pixels.
    pub font_size: f32,
    /// Line-box height in pixels (usually `font_size * LINE_HEIGHT_RATIO`).
    pub line_height: f32,
    /// Layout box width in pixels; wrapping and alignment are relative to this.
    pub max_width: f32,
    /// Additional spacing between glyphs in pixels (default `0.0`).
    pub letter_spacing: f32,
    /// Global fill colour (overridden per-run by coloured [`spans`](Self::spans)).
    pub color: Color,
    /// Optional clip rectangle; glyphs outside it are not drawn.
    pub clip: Option<Rect>,
    /// Optional crisp outline (off by default).
    pub outline: Option<TextOutline>,
    /// Optional drop shadow (off by default).
    pub shadow: Option<TextShadow>,
    /// Optional soft glow halo (off by default).
    pub glow: Option<TextGlow>,
    /// Font to shape this block in. `None` = the default system sans-serif.
    pub font: Option<FontHandle>,
    /// Horizontal alignment within `max_width` (default
    /// [`Start`](TextAlign::Start), i.e. the reading start).
    pub align: TextAlign,
    /// Base paragraph direction (default [`Auto`](TextDirection::Auto)). Bidi
    /// reordering of mixed scripts is automatic regardless; this only forces the
    /// base direction for direction-neutral content.
    pub direction: TextDirection,
    /// Single-line ellipsis mode: when `true`, the block is laid out on one line
    /// (no wrapping) and truncated with a trailing `'…'` if it would exceed
    /// `max_width`. A hard line break in the content is shown as a space, so
    /// the block is one line tall whatever it holds. When `false` (default)
    /// the block wraps at `max_width`.
    pub ellipsize: bool,
    /// The most lines a wrapped block shows (default `None`: all of them).
    /// Text past the last one is cut and the last line ends in a `'…'`
    /// within `max_width`; the block measures as the lines it shows. Does
    /// not apply to an [`ellipsize`](Self::ellipsize) block, which is one
    /// line already, or to [`vertical`](Self::vertical) text. `Some(0)` is
    /// one line. See [`with_max_lines`](Self::with_max_lines).
    pub max_lines: Option<u32>,
    /// Font weight selector (default [`Weight::NORMAL`]). Picks the matching face
    /// (e.g. [`Weight::BOLD`]) from the block's family during shaping; cosmic-text
    /// selects a real face and does **not** synthesize faux-bold when absent.
    pub weight: Weight,
    /// Font style selector (default [`Style::Normal`]). [`Style::Italic`] /
    /// [`Style::Oblique`] pick the matching face from the family when present.
    pub style: Style,
    /// How digits are spaced (default [`Figures::Default`], the font's own).
    pub figures: Figures,
    /// Inline text spans for per-run colour and underline overrides. When
    /// non-empty, `content` is derived from the concatenation of span texts at
    /// draw time and need not be set by the caller. All spans must share the
    /// block's global font attributes (see [`TextSpan`]).
    pub spans: Vec<TextSpan>,
    /// Sorted byte-range style overrides over `content`. Unlike `spans`, these
    /// retain the original content and allocate no string per styled token.
    pub style_ranges: std::sync::Arc<Vec<TextStyleRange>>,
    /// Draw-list tint applied lazily to range colours during glyph placement.
    /// Keeping it separate preserves shared range storage under tinted scopes.
    pub style_range_tint: [f32; 4],
    /// Sorted byte ranges set in a face other than the block's own (see
    /// [`FaceRange`]). Shared, so a retained caller hands the same ranges
    /// over every frame without copying them.
    pub face_ranges: std::sync::Arc<Vec<FaceRange>>,
    /// Line-wrapping policy when the content exceeds `max_width` (default
    /// [`WrapMode::WordOrGlyph`], matching the historical implicit behaviour).
    /// Ignored in `ellipsize` mode, which always lays out on a single line.
    pub wrap: WrapMode,
    /// Vertical (stacked) text mode (default `false`). When `true`, each grapheme
    /// cluster is laid out on its own row so the label reads top-to-bottom, with
    /// glyphs centered within the column — the casual look used for Japanese game
    /// labels. This is upright stacking, **not** true CJK `vertical-rl` (no
    /// vertical glyph variants, rotated kana/punctuation, or right-to-left
    /// columns). `direction`, `wrap`, and `ellipsize` do not apply in this mode,
    /// but [`align`](Self::with_align) still positions the whole column
    /// horizontally within [`max_width`](Self::with_max_width) (`Start`/`Left`,
    /// `Center`, `End`/`Right`). See [`with_vertical`](Self::with_vertical).
    pub vertical: bool,
    /// Where the block sits in selectable text, if it can be selected with the
    /// pointer (default `None`: it can't). See [`selectable`](Self::selectable).
    pub selectable: Option<crate::TextKey>,
    /// The block's layout made in advance by a [`PreparedText`](crate::PreparedText), so drawing
    /// it shapes nothing (default `None`). Used only where it is exactly the
    /// layout the block would be looked up as: a block changed after it was
    /// attached, or drawn under a scale, is laid out through the shared
    /// cache. See [`with_prepared`](Self::with_prepared).
    pub prepared: Option<crate::PreparedLayout>,
    /// Allow size-specific hinted MSDF tiles when renderer hinting is enabled
    /// (default `true`). Set to `false` while actively animating scale so the
    /// renderer reuses already-cached MSDF tiles instead of generating
    /// throwaway per-pixel-size hinted entries.
    pub hinting: bool,
}

impl TextBlock {
    /// A white block at `(x, y)` with default metrics (16px, 1.25× line height,
    /// 800px max width) and no effects. Use the `with_*` builders to customize.
    pub fn new(content: impl Into<TextContent>, x: f32, y: f32) -> Self {
        Self {
            content: content.into(),
            x,
            y,
            font_size: 16.0,
            line_height: 20.0,
            max_width: 800.0,
            letter_spacing: 0.0,
            color: Color::rgb(255, 255, 255),
            clip: None,
            outline: None,
            shadow: None,
            glow: None,
            font: None,
            align: TextAlign::default(),
            direction: TextDirection::default(),
            ellipsize: false,
            max_lines: None,
            weight: Weight::NORMAL,
            style: Style::Normal,
            figures: Figures::Default,
            spans: Vec::new(),
            style_ranges: no_style_ranges(),
            style_range_tint: [1.0; 4],
            face_ranges: no_face_ranges(),
            wrap: WrapMode::default(),
            vertical: false,
            selectable: None,
            prepared: None,
            hinting: true,
        }
    }

    /// Control whether this block may use per-size hinted MSDF tiles (default
    /// `true`). Disabling hinting during scale animations reuses already-cached
    /// MSDF tiles instead of regenerating the glyph atlas at every intermediate
    /// size.
    pub fn with_hinting(mut self, hinting: bool) -> Self {
        self.hinting = hinting;
        self
    }

    /// Set the font size (px); `line_height` is derived as `size *
    /// LINE_HEIGHT_RATIO`.
    pub fn with_size(mut self, size: f32) -> Self {
        self.font_size = size;
        self.line_height = size * LINE_HEIGHT_RATIO;
        self
    }

    /// Set the line-box height in pixels (call after
    /// [`with_size`](Self::with_size), which resets it to
    /// `size × LINE_HEIGHT_RATIO`).
    pub fn with_line_height(mut self, line_height: f32) -> Self {
        self.line_height = line_height;
        self
    }

    /// Set the layout box width (px) that wrapping and alignment are relative to.
    pub fn with_max_width(mut self, width: f32) -> Self {
        self.max_width = width;
        self
    }

    /// Set additional spacing between glyphs in pixels.
    pub fn with_letter_spacing(mut self, letter_spacing: f32) -> Self {
        self.letter_spacing = letter_spacing;
        self
    }

    /// Set the opaque fill colour from 8-bit RGB components.
    pub fn with_color(mut self, r: u8, g: u8, b: u8) -> Self {
        self.color = Color::rgb(r, g, b);
        self
    }

    /// Set the fill colour from 8-bit RGBA components (with alpha).
    pub fn with_rgba(mut self, r: u8, g: u8, b: u8, a: u8) -> Self {
        self.color = Color::rgba(r, g, b, a);
        self
    }

    /// Set the fill colour from a straight sRGB-encoded `[r, g, b, a]` in
    /// `0.0..=1.0` — the same convention as every other colour in the crate
    /// (see [`crate::color`]), so theme/[`StyleKey`](crate::StyleKey) colours
    /// pass straight through. Channels are clamped and rounded to 8 bits;
    /// alpha is kept.
    pub fn with_color_f32(mut self, color: [f32; 4]) -> Self {
        self.color = crate::color::text_color(color);
        self
    }

    /// Clip glyphs to `clip`; anything outside the rectangle is not drawn.
    pub fn with_clip(mut self, clip: Rect) -> Self {
        self.clip = Some(clip);
        self
    }

    /// Add a crisp outline of `width_px` screen pixels in the given color.
    pub fn with_outline(mut self, r: u8, g: u8, b: u8, a: u8, width_px: f32) -> Self {
        self.outline = Some(TextOutline {
            color: Color::rgba(r, g, b, a),
            width_px,
        });
        self
    }

    /// Add a drop shadow offset by `(dx, dy)` screen px with `softness` px blur.
    ///
    /// The `(r, g, b, a, dx, dy, softness)` shape mirrors Teardown's
    /// `UiTextShadow(r, g, b, a, distance, blur)` for a direct binding mapping.
    #[allow(clippy::too_many_arguments)]
    pub fn with_shadow(
        mut self,
        r: u8,
        g: u8,
        b: u8,
        a: u8,
        dx: f32,
        dy: f32,
        softness: f32,
    ) -> Self {
        self.shadow = Some(TextShadow {
            color: Color::rgba(r, g, b, a),
            offset: [dx, dy],
            softness,
        });
        self
    }

    /// Add a soft glow halo of `radius_px` screen pixels.
    pub fn with_glow(mut self, r: u8, g: u8, b: u8, a: u8, radius_px: f32) -> Self {
        self.glow = Some(TextGlow {
            color: Color::rgba(r, g, b, a),
            radius_px,
        });
        self
    }

    /// Shape this block in `font` (from [`load_font_file`] / [`load_font_bytes`])
    /// instead of the default system sans-serif.
    pub fn with_font(mut self, font: FontHandle) -> Self {
        self.font = Some(font);
        self
    }

    /// Set the horizontal alignment within `max_width`. `Center`/`Right` only
    /// shift visibly when `max_width` exceeds the longest line.
    pub fn with_align(mut self, align: TextAlign) -> Self {
        self.align = align;
        self
    }

    /// Force the base paragraph direction. Bidi reordering of mixed scripts is
    /// automatic regardless; this only pins the base direction for
    /// direction-neutral content (digits, punctuation, leading Latin in an RTL UI).
    pub fn with_direction(mut self, direction: TextDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Lay this block out as **vertical (stacked) text**: each grapheme cluster
    /// on its own row, top-to-bottom, glyphs centered within the column. This is
    /// the casual upright stacking used for Japanese game labels — *not* true CJK
    /// `vertical-rl` (no vertical glyph variants, rotated kana/punctuation, or
    /// right-to-left columns); embedded Latin stacks per-letter too.
    ///
    /// The row pitch is the block's `line_height` (set via [`with_size`](Self::with_size));
    /// a tighter `line_height` reads better for full-width kana/kanji. `direction`,
    /// `wrap`, and ellipsis do not apply in this mode, but [`with_align`](Self::with_align)
    /// still places the column horizontally within [`with_max_width`](Self::with_max_width)
    /// (e.g. `Center` to center a stacked label in a fixed-width slot).
    pub fn with_vertical(mut self) -> Self {
        self.vertical = true;
        self
    }

    /// Let the pointer select this block's text, as the block `key` of its
    /// scope: a selection can span it and the blocks keyed around it in the
    /// same scope. Vertical text can't be selected. See
    /// [`TextSelection`](crate::TextSelection).
    pub fn selectable(mut self, key: crate::TextKey) -> Self {
        self.selectable = Some(key);
        self
    }

    /// Draw the block with `layout`, made for it by
    /// [`PreparedText::layout`](crate::PreparedText::layout), instead of
    /// looking it up in the shared cache.
    pub fn with_prepared(mut self, layout: crate::PreparedLayout) -> Self {
        self.prepared = Some(layout);
        self
    }

    /// Enable single-line ellipsis: lay the text out on one line and truncate it
    /// with a trailing `'…'` if it would exceed [`Self::max_width`]. Use this for
    /// labels that must stay inside a fixed-width box (set `max_width` to that
    /// box's inner width).
    pub fn with_ellipsis(mut self) -> Self {
        self.ellipsize = true;
        self
    }

    /// Show at most `lines` wrapped lines: text past them is cut and the
    /// last line ends in a `'…'` within [`Self::max_width`], so a clamped
    /// paragraph never hides text without saying so. The block measures as
    /// the lines it shows. `0` is one line.
    pub fn with_max_lines(mut self, lines: u32) -> Self {
        self.max_lines = Some(lines);
        self
    }

    /// Shape this block in `font` when `font` is `Some`, leaving the current font
    /// unchanged on `None`. Lets callers thread an optional theme font through
    /// without a branch at every call site.
    pub fn with_font_opt(mut self, font: Option<FontHandle>) -> Self {
        if let Some(f) = font {
            self.font = Some(f);
        }
        self
    }

    /// Render this block bold (shorthand for `with_weight(Weight::BOLD)`).
    pub fn bold(mut self) -> Self {
        self.weight = Weight::BOLD;
        self
    }

    /// Render this block italic (shorthand for `with_style(Style::Italic)`).
    pub fn italic(mut self) -> Self {
        self.style = Style::Italic;
        self
    }

    /// Select a specific font weight (e.g. `Weight::BOLD`, `Weight(500)`).
    pub fn with_weight(mut self, weight: Weight) -> Self {
        self.weight = weight;
        self
    }

    /// Select a specific font style (`Style::Normal`/`Italic`/`Oblique`).
    pub fn with_style(mut self, style: Style) -> Self {
        self.style = style;
        self
    }

    /// Space the digits as `figures` asks (see [`Figures`]).
    pub fn with_figures(mut self, figures: Figures) -> Self {
        self.figures = figures;
        self
    }

    /// Replace the block's text with the given inline spans. The display
    /// `content` is derived automatically as the concatenation of all span
    /// texts at draw time. See [`TextSpan`] for the V1 constraint (all spans
    /// must share the block's global font attributes).
    pub fn with_spans(mut self, spans: Vec<TextSpan>) -> Self {
        self.spans = spans;
        self.style_ranges = no_style_ranges();
        self
    }

    /// The text the block draws: its spans' texts joined when it has spans,
    /// else its content. Measuring goes by this, so a block in span mode
    /// measures as what it shows.
    pub fn drawn_content(&self) -> std::borrow::Cow<'_, str> {
        match self.spans.is_empty() {
            true => std::borrow::Cow::Borrowed(&self.content),
            false => {
                std::borrow::Cow::Owned(self.spans.iter().map(|span| span.text.as_str()).collect())
            }
        }
    }

    /// Apply sorted byte-range styles without replacing or copying `content`.
    /// Invalid/out-of-order ranges are ignored defensively by colour resolution;
    /// callers should produce non-overlapping ranges on UTF-8 boundaries.
    pub fn with_style_ranges(mut self, ranges: Vec<TextStyleRange>) -> Self {
        self.style_ranges = std::sync::Arc::new(ranges);
        self.spans.clear();
        self
    }

    /// Apply shared sorted byte-range styles. Cloning the `Arc` is constant time,
    /// making this suitable for retained editor caches submitted every frame.
    pub fn with_shared_style_ranges(mut self, ranges: std::sync::Arc<Vec<TextStyleRange>>) -> Self {
        self.style_ranges = ranges;
        self.spans.clear();
        self
    }

    /// Set byte ranges of `content` in faces other than the block's own:
    /// bold, italic or another family within one block (see [`FaceRange`]).
    pub fn with_face_ranges(mut self, ranges: Vec<FaceRange>) -> Self {
        self.face_ranges = std::sync::Arc::new(ranges);
        self
    }

    /// [`with_face_ranges`](Self::with_face_ranges) with shared ranges, for a
    /// retained caller that draws the same text every frame.
    pub fn with_shared_face_ranges(mut self, ranges: std::sync::Arc<Vec<FaceRange>>) -> Self {
        self.face_ranges = ranges;
        self
    }

    /// Set the line-wrapping policy (default [`WrapMode::WordOrGlyph`]). Use
    /// [`WrapMode::None`] to keep the text on one line and overflow `max_width`
    /// (pair with [`with_clip`](Self::with_clip) to hide the overflow).
    pub fn with_wrap(mut self, wrap: WrapMode) -> Self {
        self.wrap = wrap;
        self
    }
}

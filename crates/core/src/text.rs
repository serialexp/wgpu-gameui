//! MSDF text rendering.
//!
//! Shaping and layout go through **cosmic-text** (`crate::shaping`), whose
//! layouts [`TextMeasurer`] and [`TextRenderer`] share through the font system,
//! so a block is shaped once for measuring and drawing. The glyphs are not
//! rasterised by cosmic-text: each is rendered from a **multi-channel
//! signed distance field** ([`crate::render::MsdfGlyphAtlas`]). This gives crisp
//! fill at any size and is the foundation for outline/shadow/glow effects
//! (Teardown `UiTextOutline`/`UiTextShadow` parity) added in later phases.
//!
//! [`TextRenderer`] is self-contained: it owns the MSDF atlas, a linear-sampled
//! `Rgba8Unorm` (NOT sRGB — the texels are distances, not colors) GPU texture, the
//! MSDF pipeline, and its own ortho uniform. [`TextRenderer::render`] lays out each
//! [`TextBlock`], emits one quad per glyph, lazily generates any unseen glyph into
//! the atlas, uploads the atlas if it changed, and draws — all in one call.

use std::collections::HashMap;
use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

use bytemuck::{Pod, Zeroable};
use unicode_segmentation::UnicodeSegmentation;
use wgpu::util::DeviceExt;

use crate::RenderStats;
use crate::layout::Rect;
use crate::render::{AtlasRegion, QUAD_ATTRIBS, QUAD_INDICES, QUAD_VERTS};
#[cfg(feature = "phosphor-icons")]
use crate::render::{DEFAULT_PX_RANGE, IconGlyph, icon_font_snapshot};
use crate::render::{
    FrameArena, GlyphSizing, GlyphTile, MAX_HINTED_PX, MsdfGlyphAtlas, TextContrast, UniformArena,
    ortho_matrix,
};
use crate::shaping::{LayoutSpec, ShapedGlyph, SharedFontSystem};
#[cfg(feature = "phosphor-icons")]
use crate::widgets::IconMsdf;

use cosmic_text::{
    Align as CosmicAlign, Attrs, Buffer, Color, Family, FontSystem, Metrics, Shaping, Style,
    Weight, Wrap, fontdb,
};

#[path = "text_prep.rs"]
mod prep;
#[cfg(all(test, feature = "bundled-font"))]
pub(crate) use prep::PrepareWork;
pub(crate) use prep::{MsdfCpu, MsdfPrepared};

const MSDF_SHADER: &str = include_str!("render/ui_msdf.wgsl");

/// Reference EM size (pixels) the icon distance fields are generated at. Higher
/// than the text default (icons are square and may render large in galleries)
/// for crisp scale-up headroom, at a modest atlas cost for the small curated set.
#[cfg(feature = "phosphor-icons")]
const ICON_REF_PX: f32 = 64.0;

/// The MSDF pipeline's per-pass uniform (`Uniforms` in `ui_msdf.wgsl`).
#[repr(C)]
#[derive(Copy, Clone, bytemuck::Pod, bytemuck::Zeroable)]
struct MsdfUniforms {
    view_proj: [[f32; 4]; 4],
    /// [`TextContrast::gamma_ratios`].
    gamma_ratios: [f32; 4],
    /// `x`: [`TextContrast::enhanced_contrast`]; the rest is padding.
    contrast: [f32; 4],
}

/// Size of one [`MsdfUniforms`] — one dynamic-offset arena slot.
const UNIFORM_SIZE: u64 = std::mem::size_of::<MsdfUniforms>() as u64;

/// Shared handle to the font system.
///
/// Both `TextRenderer` and `TextMeasurer` hold the same handle, so measured text
/// (used for layout) matches rendered glyphs (used for output) — including any
/// custom fonts loaded into the system later — and a block measured and then
/// drawn is shaped once: they share its layout (see [`SharedFontSystem`]).
pub type FontSystemHandle = Arc<Mutex<SharedFontSystem>>;

/// Create a new shared `FontSystem` handle.
///
/// It knows the host's system fonts (used for broad script / emoji fallback).
/// With the default `bundled-font` feature on, IBM Plex Sans is embedded and
/// registered as the default sans-serif; IBM Plex Mono is registered as the
/// companion technical face (see [`register_bundled_fonts`] and
/// [`bundled_mono_font`]). Thus unstyled text renders identically on every
/// machine rather than depending on which system font happens to be installed.
///
/// Each call returns a font system of its own (fonts loaded into one, and its
/// shaping cache, are not seen by another), but the host's font folders are
/// read once per process and the database shared.
pub fn shared_font_system() -> FontSystemHandle {
    let (locale, db) = system_font_db();
    let fs = FontSystem::new_with_locale_and_db(locale.clone(), db.clone());
    let handle = Arc::new(Mutex::new(SharedFontSystem::new(fs)));
    register_bundled_fonts(&handle);
    handle
}

/// The host's locale and system fonts, read on first use and kept for the
/// process.
///
/// Reading the font folders is what made `FontSystem::new()` slow (most of a
/// second in a release build, several in a debug one), and every
/// `DrawList::new()` / `TextMeasurer::new()` used to pay it. Copying the
/// database is cheap: each face's data is mapped once, here, and the copies
/// share the mapping. Without that, choosing a font for a new text style
/// opened every system font file whose weight differed from the style's (to
/// read its weight axis), once per font system and style.
/// Fonts installed while the process runs are not seen, as before for any
/// font system already made.
fn system_font_db() -> &'static (String, fontdb::Database) {
    static DB: OnceLock<(String, fontdb::Database)> = OnceLock::new();
    DB.get_or_init(|| {
        SYSTEM_FONT_SCANS.fetch_add(1, Ordering::Relaxed);
        // The same as `FontSystem::new()`, kept rather than rebuilt.
        let (locale, mut db) = FontSystem::new().into_locale_and_db();
        // One call per file: it shares the mapping with the file's other faces.
        let mut seen = std::collections::HashSet::new();
        let firsts: Vec<fontdb::ID> = db
            .faces()
            .filter(|face| match &face.source {
                fontdb::Source::File(path) => seen.insert(path.clone()),
                _ => false,
            })
            .map(|face| face.id)
            .collect();
        for id in firsts {
            // SAFETY: a font file changed on disk while mapped can show the
            // change, or fault. cosmic-text maps every font it shapes with in
            // the same way (`FontSystem::get_font`), so this takes no risk the
            // shaping didn't already take.
            unsafe {
                db.make_shared_face_data(id);
            }
        }
        (locale, db)
    })
}

/// How many times this process has read the host's font folders: at most
/// once. Read by the tests.
static SYSTEM_FONT_SCANS: AtomicUsize = AtomicUsize::new(0);

/// Embed IBM Plex Sans (regular/bold/italic/bold-italic) into `fs` and register
/// it as the default sans-serif, so `Family::SansSerif` — and any [`TextBlock`]
/// without an explicit font — resolves to it deterministically on every machine
/// instead of an OS-dependent system font. The bold/italic faces share the family
/// name, so [`TextBlock::bold`] / [`TextBlock::italic`] select them by default.
///
/// This also registers IBM Plex Mono's matching four faces, returned by
/// [`bundled_mono_font`] for applications' technical UI (coordinates, shortcuts,
/// status readouts, and other data-dense text).
///
/// Returns the IBM Plex Sans family [`FontHandle`] (also usable directly via
/// [`TextBlock::with_font`]). With the `bundled-font` feature **disabled** this is
/// a no-op that returns `None` and the default stays the system sans-serif.
/// [`shared_font_system`] calls this for you; call it yourself only when you
/// construct a `FontSystem` by other means.
pub fn register_bundled_fonts(fs: &FontSystemHandle) -> Option<FontHandle> {
    #[cfg(feature = "bundled-font")]
    {
        let sans = load_font_family(
            fs,
            IBM_PLEX_SANS_REGULAR_TTF,
            IBM_PLEX_SANS_BOLD_TTF,
            IBM_PLEX_SANS_ITALIC_TTF,
            IBM_PLEX_SANS_BOLD_ITALIC_TTF,
        )
        .ok()?;
        let _mono = load_font_family(
            fs,
            IBM_PLEX_MONO_REGULAR_TTF,
            IBM_PLEX_MONO_BOLD_TTF,
            IBM_PLEX_MONO_ITALIC_TTF,
            IBM_PLEX_MONO_BOLD_ITALIC_TTF,
        )
        .ok()?;
        {
            let mut guard = fs.lock().expect("FontSystem poisoned");
            guard
                .db_mut()
                .set_sans_serif_family(sans.family().to_string());
        }
        Some(sans)
    }
    #[cfg(not(feature = "bundled-font"))]
    {
        let _ = fs;
        None
    }
}

/// Returns the bundled IBM Plex Mono family handle after registering the bundled
/// faces into `fs`. Use it with [`TextBlock::with_font`] for technical UI such as
/// coordinates, shortcuts, status readouts, or compact all-caps labels.
///
/// With the `bundled-font` feature disabled this returns `None` and does not load
/// a font. [`shared_font_system`] already registers the family, so there this
/// only returns the handle; the faces are loaded only into a font system that
/// doesn't have them yet. The default [`Theme::mono_font`](crate::Theme::mono_font)
/// names the same family.
pub fn bundled_mono_font(fs: &FontSystemHandle) -> Option<FontHandle> {
    #[cfg(feature = "bundled-font")]
    {
        let registered = {
            let guard = fs.lock().expect("FontSystem poisoned");
            guard.db().faces().any(|face| {
                face.families
                    .iter()
                    .any(|(name, _)| name == BUNDLED_MONO_FAMILY)
            })
        };
        if registered {
            return Some(FontHandle(BUNDLED_MONO_FAMILY.into()));
        }
        load_font_family(
            fs,
            IBM_PLEX_MONO_REGULAR_TTF,
            IBM_PLEX_MONO_BOLD_TTF,
            IBM_PLEX_MONO_ITALIC_TTF,
            IBM_PLEX_MONO_BOLD_ITALIC_TTF,
        )
        .ok()
    }
    #[cfg(not(feature = "bundled-font"))]
    {
        let _ = fs;
        None
    }
}

thread_local! {
    static SHAPING_PASSES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

#[cfg(test)]
thread_local! {
    static PARAGRAPHS_SHAPED: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many paragraphs (buffer lines) this thread has shaped through
/// cosmic-text: what a test counts to see that an edit shaped only the
/// paragraphs it changed.
#[cfg(test)]
pub(crate) fn paragraphs_shaped() -> u64 {
    PARAGRAPHS_SHAPED.with(std::cell::Cell::get)
}

/// How many times this thread has shaped text through cosmic-text, for the
/// layout cache or any other reason: each pass over a buffer that had at
/// least one paragraph to shape counts once, and a pass that only laid out
/// paragraphs already shaped does not count. What tests and benches count to
/// see how much text work a frame did. Per thread, because widgets measure and
/// the renderer prepares text on the thread that draws, and so tests running
/// side by side don't count each other's.
pub fn shaping_passes() -> u64 {
    SHAPING_PASSES.with(std::cell::Cell::get)
}

/// Where each of cosmic-text's buffer lines starts in `text`, which its
/// glyphs' byte offsets are relative to (see [`paragraphs`]).
#[cfg(test)]
pub(crate) fn line_starts(text: &str) -> Vec<usize> {
    let mut starts = Vec::new();
    line_starts_into(text, &mut starts);
    starts
}

/// [`line_starts`] into `starts`, replacing what it held and reusing its
/// allocation: the same lines [`paragraphs`] finds.
pub(crate) fn line_starts_into(text: &str, starts: &mut Vec<usize>) {
    starts.clear();
    let mut ends_in_break = true;
    for (range, ending) in cosmic_text::LineIter::new(text) {
        starts.push(range.start);
        ends_in_break = ending != cosmic_text::LineEnding::None;
    }
    if ends_in_break {
        starts.push(text.len());
    }
}

/// Each of cosmic-text's buffer lines in `text`, without its line break: the
/// paragraphs it lays out one by one. Lines end where cosmic-text's
/// `LineIter` ends them: at LF, CRLF, CR or LFCR. Text that ends in a line
/// break has an empty line after it, as the buffer does.
pub(crate) fn paragraphs(text: &str) -> Vec<std::ops::Range<usize>> {
    let mut out = Vec::new();
    let mut ends_in_break = true;
    for (range, ending) in cosmic_text::LineIter::new(text) {
        out.push(range);
        ends_in_break = ending != cosmic_text::LineEnding::None;
    }
    if ends_in_break {
        out.push(text.len()..text.len());
    }
    out
}

/// Shape `buffer` as every caller here does, counted in [`shaping_passes`]
/// when a paragraph of it had not been shaped yet. Gameui never sets a tab
/// width, the one buffer change cosmic-text reshapes shaped paragraphs for,
/// so a paragraph without shaping now is exactly one this pass shapes.
pub(crate) fn shape_buffer(buffer: &mut Buffer, font_system: &mut FontSystem) {
    let unshaped = buffer
        .lines
        .iter()
        .filter(|line| line.shape_opt().is_none())
        .count();
    if unshaped > 0 {
        SHAPING_PASSES.with(|passes| passes.set(passes.get() + 1));
        #[cfg(test)]
        PARAGRAPHS_SHAPED.with(|shaped| shaped.set(shaped.get() + unshaped as u64));
    }
    buffer.shape_until_scroll(font_system, false);
}

/// Lay `buffer` out again from the shaping it keeps, after its layout
/// settings changed ([`crate::shaping::set_layout`]): shapes nothing, which
/// debug builds check.
pub(crate) fn lay_out_buffer(buffer: &mut Buffer, font_system: &mut FontSystem) {
    debug_assert!(
        buffer.lines.iter().all(|line| line.shape_opt().is_some()),
        "laying a buffer out again shapes nothing"
    );
    buffer.shape_until_scroll(font_system, false);
}

/// Convert gameui's letter spacing (pixels) to cosmic-text's (em of the font size).
pub(crate) fn letter_spacing_em(pixels: f32, font_size: f32) -> f32 {
    if font_size > 0.0 {
        pixels / font_size
    } else {
        0.0
    }
}

/// Family name of the bundled mono faces (IBM Plex Mono).
#[cfg(feature = "bundled-font")]
pub(crate) const BUNDLED_MONO_FAMILY: &str = "IBM Plex Mono";

#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_REGULAR_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexSans-Regular.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_BOLD_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexSans-Bold.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_ITALIC_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexSans-Italic.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_BOLD_ITALIC_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexSans-BoldItalic.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_REGULAR_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexMono-Regular.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_BOLD_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexMono-Bold.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_ITALIC_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexMono-Italic.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_BOLD_ITALIC_TTF: &[u8] =
    include_bytes!("../assets/fonts/ibm-plex/IBMPlexMono-BoldItalic.ttf");

#[cfg(feature = "bundled-font")]
fn load_font_family(
    fs: &FontSystemHandle,
    regular: &'static [u8],
    bold: &'static [u8],
    italic: &'static [u8],
    bold_italic: &'static [u8],
) -> Result<FontHandle, String> {
    let regular = load_font_bytes(fs, regular)?;
    let _ = load_font_bytes(fs, bold)?;
    let _ = load_font_bytes(fs, italic)?;
    let _ = load_font_bytes(fs, bold_italic)?;
    Ok(regular)
}

/// Handle to a font loaded into the shared [`FontSystem`], identified by its
/// family name.
///
/// cosmic-text's shaping selects fonts by family name only (`Family::Name`), so
/// a handle is just the family string. Obtain one from [`load_font_file`] /
/// [`load_font_bytes`] and pass it to [`TextBlock::with_font`] to shape a block
/// in that font. If two faces share a family name, the most recently loaded one
/// wins.
///
/// Every block of text carries one, so the name is shared: a clone allocates
/// nothing.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct FontHandle(pub Arc<str>);

impl FontHandle {
    /// The font's family name (the cosmic-text selector).
    pub fn family(&self) -> &str {
        &self.0
    }
}

/// Horizontal alignment of multi-line text within its `max_width` layout box.
///
/// Alignment is relative to [`TextBlock::max_width`]; `Center`/`Right` only
/// produce a visible shift when `max_width` is wider than the longest line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextAlign {
    /// Lines flush to the **reading start** of the box — the left edge for
    /// left-to-right text, the right edge for right-to-left text (default).
    /// Follows the block's resolved [base direction](TextBlock::direction).
    #[default]
    Start,
    /// Lines are centered within `max_width`.
    Center,
    /// Lines flush to the **reading end** of the box — the right edge for
    /// left-to-right text, the left edge for right-to-left text. The
    /// direction-relative mirror of [`Start`](TextAlign::Start).
    End,
    /// Lines flush to the left edge of `max_width`, regardless of text
    /// direction (absolute).
    Left,
    /// Lines flush to the right edge of `max_width`, regardless of text
    /// direction (absolute).
    Right,
}

/// How a [`TextBlock`] breaks lines when its content is wider than
/// [`max_width`](TextBlock::max_width).
///
/// The default, [`WordOrGlyph`](WrapMode::WordOrGlyph), is exactly the implicit
/// behaviour every block had before this knob existed (cosmic-text's `Buffer`
/// default), so leaving it unset changes nothing. Use [`None`](WrapMode::None)
/// for single-line fields that should overflow (and be clipped) rather than
/// wrap.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum WrapMode {
    /// Never wrap; the text stays on one line and overflows `max_width`
    /// (combine with [`TextBlock::with_clip`] to hide the overflow).
    None,
    /// Break between words; a single word too long to fit still overflows.
    Word,
    /// Break anywhere between glyphs.
    Glyph,
    /// Break between words, falling back to glyph breaks for a word too long to
    /// fit on a line by itself. Matches the pre-existing implicit behaviour.
    #[default]
    WordOrGlyph,
}

impl From<WrapMode> for Wrap {
    fn from(mode: WrapMode) -> Self {
        match mode {
            WrapMode::None => Wrap::None,
            WrapMode::Word => Wrap::Word,
            WrapMode::Glyph => Wrap::Glyph,
            WrapMode::WordOrGlyph => Wrap::WordOrGlyph,
        }
    }
}

/// Base paragraph direction for a [`TextBlock`] / text field.
///
/// Bidi *reordering* of mixed-script runs is automatic in every case (cosmic-text
/// runs the Unicode bidi algorithm during shaping); this only fixes the **base**
/// direction — which edge lines start from, and how direction-neutral content
/// (digits, punctuation, an empty string, a leading Latin word in an otherwise
/// RTL UI) resolves. The default, [`Auto`](TextDirection::Auto), matches the
/// pre-existing behaviour, so leaving it unset changes nothing.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum TextDirection {
    /// Auto-detect from the first strong character of each line (cosmic-text's
    /// default). Neutral-only content resolves left-to-right.
    #[default]
    Auto,
    /// Force a left-to-right base direction.
    Ltr,
    /// Force a right-to-left base direction.
    Rtl,
}

/// The zero-width strong directional mark that pins the paragraph base level when
/// prepended to a shaped string, or `""` for [`Auto`](TextDirection::Auto).
///
/// cosmic-text 0.12 exposes no API to set the base/paragraph direction — it always
/// auto-detects from the first strong character (`BidiInfo::new(line, None)`). The
/// only lever is to make that first strong character ours: U+200E LEFT-TO-RIGHT
/// MARK / U+200F RIGHT-TO-LEFT MARK. Both are zero-width and non-joining, so they
/// set the base level without altering shaping of the real runs that follow.
pub(crate) fn direction_prefix(dir: TextDirection) -> &'static str {
    match dir {
        TextDirection::Auto => "",
        TextDirection::Ltr => "\u{200E}", // LRM
        TextDirection::Rtl => "\u{200F}", // RLM
    }
}

/// Load a font from a TTF/OTF file into the shared `FontSystem`, returning a
/// [`FontHandle`] that selects it for [`TextBlock::with_font`].
///
/// After loading, drop any cached measurements ([`TextMeasurer::clear_cache`])
/// if the same family name replaced an earlier face.
pub fn load_font_file(
    fs: &FontSystemHandle,
    path: impl AsRef<Path>,
) -> std::io::Result<FontHandle> {
    let bytes = std::fs::read(path)?;
    load_font_bytes(fs, &bytes).map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))
}

/// Load a font from in-memory TTF/OTF bytes into the shared `FontSystem`.
///
/// Returns the family-name [`FontHandle`], or an error string if the bytes do
/// not parse into a face that exposes a family name. The family name is read
/// from the same `fontdb` that cosmic-text shapes against, so the returned
/// handle is guaranteed to resolve.
pub fn load_font_bytes(fs: &FontSystemHandle, bytes: &[u8]) -> Result<FontHandle, String> {
    let mut guard = fs.lock().expect("FontSystem poisoned");
    let db = guard.db_mut();
    let before = db.len();
    db.load_font_data(bytes.to_vec());
    // `load_font_data` appends one face per font in the data (one for a plain
    // TTF/OTF). Take the first newly added face's primary family name.
    db.faces()
        .nth(before)
        .and_then(|f| f.families.first().map(|(name, _)| name.clone()))
        .map(|family| FontHandle(family.into()))
        .ok_or_else(|| "loaded font exposes no family name".to_string())
}

/// One MSDF quad, a glyph or an icon — matches `vs_msdf` in `ui_msdf.wgsl`.
/// Drawn as an instance of the shared unit quad, like the other instanced
/// pipelines: the vertex shader places the quad's corner and its atlas texel,
/// so a glyph uploads one record rather than six vertices repeating the same
/// colour, clip and effect. Packed to 64 bytes: only positions and the clip
/// need full floats.
#[repr(C)]
#[derive(Copy, Clone, Debug, PartialEq, Pod, Zeroable)]
pub(crate) struct MsdfInstance {
    /// The quad's top-left corner in world space.
    origin: [f32; 2],
    /// From the top-left corner to the top-right one, and to the bottom-left
    /// one: a parallelogram, so an icon's transform can rotate or shear it.
    axis_x: [f32; 2],
    axis_y: [f32; 2],
    /// Clip rect `[x, y, w, h]` (ignored unless the clip flag in `params` is
    /// set).
    pub(crate) clip: [f32; 4],
    /// The tile's atlas rect in texels, `[x0, y0, x1, y1]`. Texels rather than
    /// a fraction of the atlas, so the quad doesn't depend on the atlas's size:
    /// growing it never moves a tile.
    texels: [u16; 4],
    /// Fill colour, sRGB-encoded, 8 bits a channel.
    fill: [u8; 4],
    /// Outline/glow color composited under the fill (a == 0 disables).
    outline: [u8; 4],
    /// `[clip_enabled, px_range, outline_width, softness]` as f16 bits:
    /// whether `clip` applies; the field's distance-ramp width in atlas
    /// texels (constant per atlas); the outline width in screen px (the glyph
    /// grown outward by this much); extra AA spread in screen px (soft
    /// shadows / glow, 0 is crisp).
    params: [u16; 4],
}

impl MsdfInstance {
    /// A quad over `corners` (top-left, top-right, bottom-left; the fourth
    /// completes the parallelogram) showing `tile`. Only icons draw one quad
    /// at a time.
    #[cfg(feature = "phosphor-icons")]
    fn new(
        corners: [[f32; 2]; 3],
        tile: &AtlasRegion,
        fill: [f32; 4],
        outline: [f32; 4],
        clip: Option<[f32; 4]>,
        shape: [f32; 3],
    ) -> Self {
        Self::new_memo(
            corners,
            tile,
            fill,
            outline,
            clip,
            shape,
            &mut QuadMemo::default(),
        )
    }

    /// A quad over `[tl, tr, bl]` (the fourth corner completes the
    /// parallelogram) showing `tile`, converting the colours and parameters
    /// through `memo`, which a run of quads that share them (a block's
    /// glyphs) reuses.
    fn new_memo(
        [tl, tr, bl]: [[f32; 2]; 3],
        tile: &AtlasRegion,
        fill: [f32; 4],
        outline: [f32; 4],
        clip: Option<[f32; 4]>,
        [px_range, outline_width, softness]: [f32; 3],
        memo: &mut QuadMemo,
    ) -> Self {
        let texel = |v: u32| u16::try_from(v).expect("MSDF atlas is at most 4096 px");
        let clip_on = if clip.is_some() { 1.0 } else { 0.0 };
        Self {
            origin: tl,
            axis_x: [tr[0] - tl[0], tr[1] - tl[1]],
            axis_y: [bl[0] - tl[0], bl[1] - tl[1]],
            clip: clip.unwrap_or_default(),
            texels: [
                texel(tile.x),
                texel(tile.y),
                texel(tile.x + tile.w),
                texel(tile.y + tile.h),
            ],
            fill: memo.fill.convert(fill),
            outline: memo.outline.convert(outline),
            params: memo.params(clip_on, px_range, outline_width, softness),
        }
    }

    /// A quad over `corners` (as in [`new`](Self::new)) with an optional
    /// clip and nothing else set, for tests of what is drawn where.
    #[cfg(test)]
    pub(crate) fn placed(corners: [[f32; 2]; 3], clip: Option<[f32; 4]>) -> Self {
        let [tl, tr, bl] = corners;
        Self {
            origin: tl,
            axis_x: [tr[0] - tl[0], tr[1] - tl[1]],
            axis_y: [bl[0] - tl[0], bl[1] - tl[1]],
            clip: clip.unwrap_or_default(),
            texels: [0; 4],
            fill: [255; 4],
            outline: [0; 4],
            params: [if clip.is_some() { 1.0 } else { 0.0 }, 0.0, 0.0, 0.0]
                .map(|v| half::f16::from_f32(v).to_bits()),
        }
    }

    /// The quad's world-space corners: top-left, top-right, bottom-right,
    /// bottom-left.
    pub(crate) fn corners(&self) -> [[f32; 2]; 4] {
        let [ox, oy] = self.origin;
        let ([xx, xy], [yx, yy]) = (self.axis_x, self.axis_y);
        [
            [ox, oy],
            [ox + xx, oy + xy],
            [ox + xx + yx, oy + xy + yy],
            [ox + yx, oy + yy],
        ]
    }

    /// The origin and the two extents when the quad's sides lie along the
    /// axes (no rotation or shear), as a glyph's do: `corners` is then
    /// `origin`, `origin + (w, 0)`, `origin + (w, h)` and `origin + (0, h)`,
    /// to the last bit.
    pub(crate) fn upright(&self) -> Option<([f32; 2], f32, f32)> {
        (self.axis_x[1] == 0.0 && self.axis_y[0] == 0.0).then_some((
            self.origin,
            self.axis_x[0],
            self.axis_y[1],
        ))
    }

    /// The bits [`clip_enabled`](Self::clip_enabled) is read from: equal bits,
    /// equal answer.
    pub(crate) fn clip_flag_bits(&self) -> u16 {
        self.params[0]
    }

    /// Whether [`clip`](Self::clip) applies.
    pub(crate) fn clip_enabled(&self) -> bool {
        half::f16::from_bits(self.params[0]).to_f32() > 0.5
    }
}

/// The last colour and parameter conversions an [`MsdfInstance`] needed, kept
/// so the next quad with the same inputs (every glyph of a block shares its
/// colours and, nearly always, its parameters) doesn't convert them again:
/// rounding eight channels and narrowing four floats to half precision cost
/// more than the rest of building the quad. Keyed on the exact bits, so a hit
/// returns what the conversion would.
#[derive(Default)]
pub(crate) struct QuadMemo {
    fill: ColorMemo,
    outline: ColorMemo,
    params: Option<([u32; 4], [u16; 4])>,
}

#[derive(Default)]
struct ColorMemo(Option<([u32; 4], [u8; 4])>);

impl ColorMemo {
    fn convert(&mut self, color: [f32; 4]) -> [u8; 4] {
        let key = color.map(f32::to_bits);
        match self.0 {
            Some((k, v)) if k == key => v,
            _ => {
                let v = srgb8(color);
                self.0 = Some((key, v));
                v
            }
        }
    }
}

impl QuadMemo {
    fn params(
        &mut self,
        clip_on: f32,
        px_range: f32,
        outline_width: f32,
        softness: f32,
    ) -> [u16; 4] {
        let values = [clip_on, px_range, outline_width, softness];
        let key = values.map(f32::to_bits);
        match self.params {
            Some((k, v)) if k == key => v,
            _ => {
                let v = values.map(|v| half::f16::from_f32(v).to_bits());
                self.params = Some((key, v));
                v
            }
        }
    }
}

/// `color` (sRGB-encoded, 0 to 1 a channel) at 8 bits a channel, as an
/// [`MsdfInstance`] carries it.
fn srgb8(color: [f32; 4]) -> [u8; 4] {
    color.map(|v| (v.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// Per-instance MSDF attributes — matches [`MsdfInstance`] / `vs_msdf`
/// (location 0 is the base-mesh corner).
const MSDF_INSTANCE_ATTRIBS: [wgpu::VertexAttribute; 8] = wgpu::vertex_attr_array![
    1 => Float32x2, // origin
    2 => Float32x2, // axis_x
    3 => Float32x2, // axis_y
    4 => Float32x4, // clip
    5 => Uint16x4,  // texels
    6 => Unorm8x4,  // fill
    7 => Unorm8x4,  // outline
    8 => Float16x4, // params
];

/// Which atlas an MSDF upload samples.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MsdfAtlas {
    Glyphs,
    #[cfg(feature = "phosphor-icons")]
    Icons,
}

/// One MSDF run (text or icons) uploaded for drawing: its instances sit in
/// `instances` at `offset`, and the bind groups it samples were captured at
/// upload. Drawn with [`TextRenderer::draw_prepared`] inside a render pass the
/// caller owns, so a whole paint stream can share one pass.
pub(crate) struct PreparedMsdf {
    buffer: wgpu::Buffer,
    offset: u64,
    instances: u32,
    atlas: wgpu::BindGroup,
    uniform: wgpu::BindGroup,
    uniform_offset: u32,
}

/// GPU text renderer: owns the MSDF glyph atlas (and optional Phosphor icon
/// atlas), the shaping font system, and the wgpu pipeline/buffers that draw
/// shaped glyph quads. One instance is created per [`crate::UiRenderer`].
pub struct TextRenderer {
    /// The glyph and icon atlases' pixels (the source of truth their GPU
    /// mirrors copy), the font keys and the font system.
    cpu: MsdfCpu,
    /// Lists' text and icons, prepared and waiting to be uploaded: the first
    /// for lists with no place in the renderer's frame comparison, then one
    /// per place, kept so the next list there can reuse what did not change
    /// (see [`select_prepared`](Self::select_prepared)).
    prepared: Vec<MsdfPrepared>,
    /// The one of `prepared` the next list is prepared into and uploaded from.
    current: usize,

    // The glyph atlas's GPU mirror.
    atlas_bgl: wgpu::BindGroupLayout,
    glyph_gpu: MsdfTextureGpu,

    // The icon atlas's GPU mirror (the icon atlas has its own ref_px). Shares the atlas bind-group layout and the MSDF pipeline
    // with text; only the bound texture (and instance slice) differ.
    #[cfg(feature = "phosphor-icons")]
    icon_gpu: MsdfTextureGpu,

    // Ortho projection (owned, sized from `resize`), one slot per pass: the
    // projection is per pass and `Queue::write_buffer` lands at submit, so passes
    // sharing a slot would all draw with the last pass's matrix. `begin_frame`
    // resets the arena; see `render::uniform_arena`.
    uniform: UniformArena,
    /// The slot `resize` handed this pass. Bound as the dynamic offset.
    uniform_offset: u64,
    /// Logical canvas point projected onto the target's top-left corner; see
    /// [`set_view_origin`](Self::set_view_origin).
    view_origin: [f32; 2],

    pipeline: wgpu::RenderPipeline,
    /// The unit quad every MSDF instance is drawn as (see [`MsdfInstance`]).
    quad_vbo: wgpu::Buffer,
    quad_ibo: wgpu::Buffer,

    /// This frame's instances, run after run, so the text passes of one
    /// submit (e.g. base layer + tooltip layer) read their own and not the
    /// last written. Reset by [`begin_frame`](Self::begin_frame).
    instances: FrameArena,
    /// Buffers `instances` replaced as it grew, kept for the renderer's
    /// lifetime: encoded or submitted passes may still read them.
    retired_buffers: Vec<wgpu::Buffer>,
    /// Buffer writes and growth since [`take_upload_stats`](Self::take_upload_stats)
    /// last asked: only the buffer counters are used.
    upload_stats: RenderStats,

    /// The logical size projected onto the target, exactly as the geometry
    /// pipelines project it: not rounded, so text lands where chrome does at a
    /// size that doesn't divide by the scale factor.
    width: f32,
    height: f32,
    /// Logical → physical ratio, kept from the last [`resize`](Self::resize) so
    /// glyph snapping can round onto the *device* pixel grid rather than the
    /// logical one.
    scale_factor: f32,
    /// How hard glyph origins are pulled onto that grid. See [`GlyphSnap`].
    snap: GlyphSnap,
    /// Generate small text from hinted, size-specific fields. See
    /// [`set_glyph_hinting`](Self::set_glyph_hinting).
    hint: bool,
    /// Coverage correction for the text's colour. See
    /// [`set_text_contrast`](Self::set_text_contrast).
    contrast: TextContrast,
}

impl TextRenderer {
    /// Construct a `TextRenderer` with a fresh shared `FontSystem` (loads system +
    /// bundled fonts). Use [`with_font_system`](Self::with_font_system) to share an
    /// existing one. `format` is the render target's color format.
    ///
    /// Text colours are sRGB-encoded (see [`crate::color`]) and blend in the
    /// target's storage space, so a non-sRGB `format` gives browser-matching
    /// text. [`UiRenderer`](crate::UiRenderer) arranges that for any host
    /// target; a standalone `TextRenderer` on an `*Srgb` target blends in
    /// linear light instead.
    pub fn new(device: &wgpu::Device, queue: &wgpu::Queue, format: wgpu::TextureFormat) -> Self {
        let font_system = shared_font_system();
        Self::with_font_system(device, queue, format, font_system)
    }

    /// Construct a `TextRenderer` reusing an existing shared `FontSystem`.
    pub fn with_font_system(
        device: &wgpu::Device,
        _queue: &wgpu::Queue,
        format: wgpu::TextureFormat,
        font_system: FontSystemHandle,
    ) -> Self {
        let cpu = MsdfCpu::new(font_system);

        // Uniform (group 0): ortho projection, matching the main UI pipelines,
        // plus the text contrast the fragment shader applies. One arena slot per
        // pass, for the same reason as the instance buffer below: several passes
        // share one submit, and a shared slot would let a later pass's values
        // reach the GPU first.
        let uniform = UniformArena::new(
            device,
            "msdf text uniform",
            UNIFORM_SIZE,
            wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT,
        );
        let uniform_bgl = uniform.layout();

        // Atlas texture (group 1): linear filtering, linear (non-sRGB) format.
        // The layout is shared by the text and icon atlas mirrors and the pipeline.
        let atlas_bgl = create_msdf_atlas_bgl(device);
        let glyph_gpu = MsdfTextureGpu::new(device, &atlas_bgl, &cpu.atlas);
        #[cfg(feature = "phosphor-icons")]
        let icon_gpu = MsdfTextureGpu::new(device, &atlas_bgl, &cpu.icon_atlas);

        let shader = device.create_shader_module(wgpu::ShaderModuleDescriptor {
            label: Some("msdf text shader"),
            source: wgpu::ShaderSource::Wgsl(MSDF_SHADER.into()),
        });
        let pipeline_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor {
            label: Some("msdf text pipeline layout"),
            bind_group_layouts: &[Some(uniform_bgl), Some(&atlas_bgl)],
            immediate_size: 0,
        });
        let pipeline = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("msdf text pipeline"),
            layout: Some(&pipeline_layout),
            vertex: wgpu::VertexState {
                module: &shader,
                entry_point: Some("vs_msdf"),
                buffers: &[
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<[f32; 2]>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Vertex,
                        attributes: &QUAD_ATTRIBS,
                    }),
                    Some(wgpu::VertexBufferLayout {
                        array_stride: std::mem::size_of::<MsdfInstance>() as wgpu::BufferAddress,
                        step_mode: wgpu::VertexStepMode::Instance,
                        attributes: &MSDF_INSTANCE_ATTRIBS,
                    }),
                ],
                compilation_options: Default::default(),
            },
            fragment: Some(wgpu::FragmentState {
                module: &shader,
                entry_point: Some("fs_msdf"),
                targets: &[Some(wgpu::ColorTargetState {
                    format,
                    blend: Some(wgpu::BlendState::ALPHA_BLENDING),
                    write_mask: wgpu::ColorWrites::ALL,
                })],
                compilation_options: Default::default(),
            }),
            primitive: wgpu::PrimitiveState::default(),
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview_mask: None,
            cache: None,
        });

        let quad_vbo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("msdf quad vbo"),
            contents: bytemuck::cast_slice(&QUAD_VERTS),
            usage: wgpu::BufferUsages::VERTEX,
        });
        let quad_ibo = device.create_buffer_init(&wgpu::util::BufferInitDescriptor {
            label: Some("msdf quad ibo"),
            contents: bytemuck::cast_slice(&QUAD_INDICES),
            usage: wgpu::BufferUsages::INDEX,
        });
        let instances = FrameArena::new(
            device,
            "msdf instances",
            wgpu::BufferUsages::VERTEX,
            (1024 * std::mem::size_of::<MsdfInstance>()) as u64,
        );

        Self {
            cpu,
            prepared: vec![MsdfPrepared::default()],
            current: 0,
            atlas_bgl,
            glyph_gpu,
            #[cfg(feature = "phosphor-icons")]
            icon_gpu,
            uniform,
            uniform_offset: 0,
            view_origin: [0.0, 0.0],
            pipeline,
            quad_vbo,
            quad_ibo,
            instances,
            retired_buffers: Vec::new(),
            upload_stats: RenderStats::default(),
            width: 1.0,
            height: 1.0,
            scale_factor: 1.0,
            snap: GlyphSnap::default(),
            hint: true,
            contrast: TextContrast::default(),
        }
    }

    /// Get a clone of the shared font system handle.
    ///
    /// Use this to construct a `DrawList` / `TextMeasurer` that shares font state with
    /// this renderer.
    pub fn font_system_handle(&self) -> FontSystemHandle {
        Arc::clone(&self.cpu.font_system)
    }

    /// Update the viewport size used to build the ortho projection, and give this
    /// pass its own uniform slot.
    ///
    /// `width`/`height` are the **physical** render-target pixels; `scale_factor`
    /// is the logical → physical ratio (e.g. 2.0 on Retina). The ortho matrix is
    /// built from the *logical* dimensions (`physical / scale`) so text lands at
    /// the same coordinates as the geometry pipeline, which also projects in
    /// logical space.
    ///
    /// Call this once per pass, before that pass's [`render`](Self::render) /
    /// [`render_icons`](Self::render_icons): the projection is per pass, because two
    /// passes submitted together can target differently sized views and a shared
    /// uniform slot would hand both of them the last matrix written: the
    /// renderer's per-frame uniform arena keeps them apart. `begin_frame` — called once
    /// per frame by [`UiRenderer::begin_frame`](crate::UiRenderer::begin_frame) —
    /// releases the slots for reuse.
    pub fn resize(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        width: u32,
        height: u32,
        scale_factor: f32,
    ) {
        let scale = if scale_factor > 0.0 {
            scale_factor
        } else {
            1.0
        };
        // Store the logical dimensions — ortho_matrix needs these, not physical.
        self.width = width as f32 / scale;
        self.height = height as f32 / scale;
        // Glyph snapping rounds onto device pixels, so it needs the ratio too.
        self.scale_factor = scale;
        let (slot, grew) = self.uniform.allocate(device);
        let uniforms = MsdfUniforms {
            view_proj: ortho_matrix(self.view_origin, self.width, self.height),
            gamma_ratios: self.contrast.gamma_ratios(),
            contrast: [self.contrast.contrast(), 0.0, 0.0, 0.0],
        };
        let bytes = bytemuck::bytes_of(&uniforms);
        queue.write_buffer(self.uniform.buffer(), slot, bytes);
        self.upload_stats.buffer_reallocations += usize::from(grew);
        self.upload_stats.buffer_write_calls += 1;
        self.upload_stats.buffer_bytes_uploaded += bytes.len() as u64;
        self.uniform_offset = slot;
    }

    /// Project the logical point `(x, y)` onto the target's top-left corner
    /// from the next [`resize`](Self::resize) on, so the pass draws a window of
    /// a larger canvas. [`UiRenderer::set_view_origin`](crate::UiRenderer::set_view_origin)
    /// calls this; set it there rather than here.
    pub fn set_view_origin(&mut self, x: f32, y: f32) {
        self.view_origin = [x, y];
    }

    /// How hard glyph origins are pulled onto the device pixel grid. See
    /// [`GlyphSnap`]; defaults to [`GlyphSnap::Baseline`].
    ///
    /// [`UiRenderer::set_glyph_snap`](crate::UiRenderer::set_glyph_snap) forwards
    /// here; set it there rather than here.
    pub fn set_glyph_snap(&mut self, snap: GlyphSnap) {
        self.snap = snap;
    }

    /// The current glyph snapping mode.
    pub fn glyph_snap(&self) -> GlyphSnap {
        self.snap
    }

    /// The device-pixel grid glyph origins round onto, from the view origin and
    /// the scale factor of the last [`resize`](Self::resize).
    pub(crate) fn pixel_grid(&self) -> PixelGrid {
        PixelGrid::new(self.snap, self.scale_factor, self.view_origin, self.hint)
            .with_target(self.width, self.height)
    }

    /// The font system's generation: it moves on when fonts load or default
    /// families change, which is when shaped text goes stale.
    pub(crate) fn font_generation(&self) -> u64 {
        self.cpu.font_generation()
    }

    /// Generate small text from outlines **hinted** for the size they are drawn
    /// at, instead of from one shared size-independent field. On by default.
    ///
    /// A distance field scales to any size; hinting does not, because it moves
    /// control points onto one pixel grid. So this trades atlas space — one entry
    /// per glyph per distinct device size, up to
    /// [`MAX_HINTED_PX`](crate::render::MAX_HINTED_PX) — for baselines,
    /// x-heights and cap-heights that land on whole pixels instead of near them.
    ///
    /// It needs [`set_glyph_snap`](Self::set_glyph_snap) to be anything but
    /// [`GlyphSnap::Off`]: hinting fits the outline to a grid, and the glyph has
    /// to be placed on that grid for the fit to mean anything. With snapping off
    /// this does nothing.
    pub fn set_glyph_hinting(&mut self, hint: bool) {
        self.hint = hint;
    }

    /// Whether small text is generated from hinted outlines (see
    /// [`set_glyph_hinting`](Self::set_glyph_hinting)).
    pub fn glyph_hinting(&self) -> bool {
        self.hint
    }

    /// How text and icon coverage is corrected for its colour, from the next
    /// [`resize`](Self::resize) on. See [`TextContrast`]; defaults to
    /// [`TextContrast::GPUI`].
    ///
    /// [`UiRenderer::set_text_contrast`](crate::UiRenderer::set_text_contrast)
    /// forwards here; set it there rather than here.
    pub fn set_text_contrast(&mut self, contrast: TextContrast) {
        self.contrast = contrast;
    }

    /// The current text contrast (see
    /// [`set_text_contrast`](Self::set_text_contrast)).
    pub fn text_contrast(&self) -> TextContrast {
        self.contrast
    }

    /// The text glyph atlas's dimensions in pixels, as `(width, height)`: what
    /// the MSDF glyph cache occupies on the GPU (four bytes a pixel).
    pub fn glyph_atlas_size(&self) -> (u32, u32) {
        (self.cpu.atlas.width(), self.cpu.atlas.height())
    }

    /// Reset this frame's bump cursors — the instance buffer and the uniform slots.
    /// Called once per frame (from [`UiRenderer::begin_frame`](crate::UiRenderer::begin_frame)),
    /// *not* once per pass: passes within one submission must keep their own regions,
    /// and only the frame boundary makes those regions reusable.
    pub fn begin_frame(&mut self) {
        self.instances.reset();
        self.upload_stats = RenderStats::default();
        self.uniform.reset();
        self.uniform_offset = 0;
        self.cpu.begin_frame();
        self.glyph_gpu.retired.clear();
        #[cfg(feature = "phosphor-icons")]
        self.icon_gpu.retired.clear();
    }

    /// Let neither atlas grow past `size` square, so a test can fill one with a
    /// few glyphs. Only before anything is drawn.
    #[cfg(all(test, feature = "headless"))]
    pub(crate) fn cap_atlases(&mut self, size: u32) {
        self.cpu.atlas = MsdfGlyphAtlas::new().capped_at(size);
        #[cfg(feature = "phosphor-icons")]
        {
            self.cpu.icon_atlas =
                MsdfGlyphAtlas::with_params(ICON_REF_PX, DEFAULT_PX_RANGE).capped_at(size);
        }
    }

    /// Bytes of per-frame GPU scratch this renderer is holding: instances plus
    /// uniform slots. Part of `UiRenderer`'s frame-arena accounting.
    pub(crate) fn frame_arena_bytes(&self) -> u64 {
        self.instances.used() + self.uniform.bytes_used()
    }

    /// Drop the text layouts and font metrics shared with the measurers,
    /// forcing every block to be shaped again when next drawn
    /// ([`SharedFontSystem::clear_caches`]). Loading a font through this crate
    /// already does this.
    pub fn clear_shape_cache(&mut self) {
        self.cpu
            .font_system
            .lock()
            .expect("FontSystem poisoned")
            .clear_caches();
    }

    /// Measure text using cosmic-text's shaping/layout path without touching GPU
    /// state: the default face on one line, as
    /// [`TextMeasurer::measure`] with no `max_width` reports it.
    pub fn measure(&mut self, text: &str, font_size: f32) -> (f32, f32) {
        let spec = LayoutSpec::plain(font_size, None);
        if text.is_empty() {
            return (0.0, spec.line_height);
        }
        let mut shared = self.cpu.font_system.lock().expect("FontSystem poisoned");
        shared.layout(&spec, text).size
    }

    /// Pre-generate the printable-ASCII glyph set into the atlas so the first
    /// frame that displays them doesn't hitch. Call once after construction.
    ///
    /// `sizes` are the **logical** font sizes the UI draws at — typically the
    /// handful in your `Theme`. Each is warmed at the current scale factor, so
    /// call this after [`resize`](Self::resize). With hinting on, a glyph has a
    /// separate field per device size (see
    /// [`set_glyph_hinting`](Self::set_glyph_hinting)), which is exactly the
    /// cost this call exists to move off the first frame; pass `&[]` to warm only
    /// the shared scalable field.
    pub fn prewarm_ascii(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, sizes: &[f32]) {
        let ascii: String = (0x20u8..=0x7e).map(|c| c as char).collect();
        // Clone the handle so the guard borrows a local, not `self` (frees `self`
        // for `self.font_key`/`self.cpu.atlas`).
        let fs_handle = Arc::clone(&self.cpu.font_system);
        let mut shared = fs_handle.lock().expect("FontSystem poisoned");
        let fs = shared.font_system();
        let mut buffer = Buffer::new(
            fs,
            Metrics::new(self.cpu.atlas.ref_px(), self.cpu.atlas.ref_px()),
        );
        buffer.set_text(
            &ascii,
            &Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
            None,
        );
        shape_buffer(&mut buffer, fs);
        // Glyph ids don't depend on size, so one shaping pass feeds every size.
        let grid = self.pixel_grid();
        let sizings: Vec<GlyphSizing> = std::iter::once(GlyphSizing::Scalable)
            .chain(sizes.iter().map(|&size| grid.sizing(size)))
            .collect::<std::collections::BTreeSet<_>>()
            .into_iter()
            .collect();
        for run in buffer.layout_runs() {
            for glyph in run.glyphs {
                let font_key = self.cpu.font_key(glyph.font_id);
                if let Some(font) = fs.get_font(glyph.font_id, glyph.font_weight) {
                    for &sizing in &sizings {
                        self.cpu
                            .atlas
                            .glyph(font_key, glyph.glyph_id, sizing, font.data());
                    }
                }
            }
        }
        drop(shared);
        self.upload_atlas(device, queue);
    }

    /// Pre-generate an explicit set of icon glyphs so the first frame that
    /// shows one doesn't hitch; glyphs are otherwise generated lazily. Pass the
    /// icons the app actually shows — [`PhosphorIcon::glyph`](crate::render::PhosphorIcon::glyph) for built-in
    /// ones, or glyphs of a font registered with
    /// [`register_icon_font`](crate::render::register_icon_font). Never the
    /// whole Phosphor set: that is ~1,500 MSDF tiles.
    ///
    /// Unresolvable glyphs (unregistered font, or a font id past the end of the
    /// registry) are skipped rather than panicking.
    #[cfg(feature = "phosphor-icons")]
    pub fn prewarm_icon_glyphs(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        glyphs: &[IconGlyph],
    ) {
        let mut fonts = Vec::new();
        icon_font_snapshot(&mut fonts);
        for g in glyphs {
            let Some(data) = fonts.get(g.font.index() as usize) else {
                continue;
            };
            self.cpu.icon_atlas.glyph(
                g.font.index() as u64,
                g.glyph_id,
                GlyphSizing::Scalable,
                data,
            );
        }
        self.icon_gpu
            .upload(device, queue, &self.atlas_bgl, &mut self.cpu.icon_atlas);
    }

    /// Prepare a list's text for drawing as `commands`, each a range of
    /// `texts` drawn as one paint command, and upload the glyph atlas it grew.
    /// Every glyph is placed before any quad is built, so the uploaded atlas
    /// holds every glyph the commands draw; each command is then uploaded with
    /// [`upload_text_command`](Self::upload_text_command).
    ///
    /// `kept` is `Some` when the selected place holds the last list prepared
    /// there and `texts` keeps every record's place against it; it then says
    /// how each block changed, and only the blocks that did are prepared again
    /// ([`MsdfCpu::refresh_texts`]).
    pub(crate) fn prepare_texts(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        texts: &[TextBlock],
        commands: impl IntoIterator<Item = std::ops::Range<u32>>,
        kept: Option<&[crate::render::Change]>,
    ) -> bool {
        let grid = self.pixel_grid();
        let out = &mut self.prepared[self.current];
        let refreshed =
            kept.is_some_and(|changes| self.cpu.refresh_texts(out, grid, texts, changes));
        if !refreshed {
            self.cpu.prepare_texts(out, grid, texts, commands);
        }
        self.upload_atlas(device, queue);
        refreshed
    }

    /// Prepare and upload the next list's text and icons in place `slot` of
    /// the renderer's frame comparison, or, with none, in the one shared by
    /// every list without a place. A place keeps what was prepared in it
    /// until a list is prepared there again.
    pub(crate) fn select_prepared(&mut self, slot: Option<usize>) {
        let index = slot.map_or(0, |slot| slot + 1);
        if self.prepared.len() <= index {
            self.prepared.resize_with(index + 1, MsdfPrepared::default);
        }
        self.current = index;
    }

    /// Prepare a list's MSDF icons for drawing, and upload the icon atlas they
    /// grew; for the same reason as [`prepare_texts`](Self::prepare_texts),
    /// before any quad is built.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) fn prepare_icons(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        icons: &[IconMsdf],
    ) {
        self.cpu
            .prepare_icons(&mut self.prepared[self.current], icons);
        self.icon_gpu
            .upload(device, queue, &self.atlas_bgl, &mut self.cpu.icon_atlas);
    }

    /// The text and icons last prepared.
    pub(crate) fn prepared(&self) -> &MsdfPrepared {
        &self.prepared[self.current]
    }

    /// Prepare and render a batch of MSDF icons in a pass of their own. Mirrors
    /// [`render`](Self::render) but builds each quad by fitting-and-centering the
    /// icon's glyph tile into its rect (see `fit_centered`), and binds the icon
    /// atlas instead of the glyph atlas. Shares the pipeline, ortho uniform, and
    /// instance buffer (bump-allocated) with text.
    #[cfg(feature = "phosphor-icons")]
    pub fn render_icons(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        icons: &[IconMsdf],
    ) {
        self.select_prepared(None);
        self.prepare_icons(device, queue, icons);
        if let Some(run) = self.upload_icon_command(device, queue, 0..icons.len() as u32) {
            let mut pass = crate::render::load_pass(encoder, view, "msdf icon pass");
            self.draw_prepared(&mut pass, &run);
        }
    }

    /// Upload the prepared icons `icons` (a range of the list's MSDF icons),
    /// ready for [`draw_prepared`](Self::draw_prepared). `None` when nothing
    /// draws.
    #[cfg(feature = "phosphor-icons")]
    pub(crate) fn upload_icon_command(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        icons: std::ops::Range<u32>,
    ) -> Option<PreparedMsdf> {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_icon_render").entered();
        let prepared = &self.prepared[self.current];
        let range = prepared.icon_range(icons);
        let instances = &prepared.icon_instances[range.start as usize..range.end as usize];
        let offset = Self::write_instances(
            &mut self.instances,
            &mut self.retired_buffers,
            &mut self.upload_stats,
            device,
            queue,
            instances,
        );
        self.run(offset, range.len(), MsdfAtlas::Icons)
    }

    /// Upload the prepared text command `index` (in paint order), ready for
    /// [`draw_prepared`](Self::draw_prepared). `None` when nothing draws.
    pub(crate) fn upload_text_command(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        index: usize,
    ) -> Option<PreparedMsdf> {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_text_render").entered();
        let prepared = &self.prepared[self.current];
        let range = prepared.text_commands[index].clone();
        let instances = &prepared.text_instances[range.start as usize..range.end as usize];
        let offset = Self::write_instances(
            &mut self.instances,
            &mut self.retired_buffers,
            &mut self.upload_stats,
            device,
            queue,
            instances,
        );
        self.run(offset, range.len(), MsdfAtlas::Glyphs)
    }

    /// Upload `instances`, a list's text or icon quads in the order its
    /// batches draw them, sampling `atlas`. `None` when there are none.
    pub(crate) fn upload_instances(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[MsdfInstance],
        atlas: MsdfAtlas,
    ) -> Option<PreparedMsdf> {
        let offset = Self::write_instances(
            &mut self.instances,
            &mut self.retired_buffers,
            &mut self.upload_stats,
            device,
            queue,
            instances,
        );
        self.run(offset, instances.len(), atlas)
    }

    /// Write `instances` into `buffer` after this frame's earlier runs (so a
    /// run doesn't alias one uploaded earlier in the same submit, which would
    /// read the last write at draw time), returning where they went; nothing
    /// when empty. Takes the fields it writes rather than `self`, so instances
    /// kept in `prepared` can be written without a copy.
    fn write_instances(
        buffer: &mut FrameArena,
        retired: &mut Vec<wgpu::Buffer>,
        stats: &mut RenderStats,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        instances: &[MsdfInstance],
    ) -> Option<u64> {
        (!instances.is_empty()).then(|| {
            buffer.write(
                device,
                queue,
                bytemuck::cast_slice(instances),
                retired,
                stats,
            )
        })
    }

    /// The run of `instances` instances written at `offset`, sampling `atlas`.
    fn run(&self, offset: Option<u64>, instances: usize, atlas: MsdfAtlas) -> Option<PreparedMsdf> {
        let atlas = match atlas {
            MsdfAtlas::Glyphs => &self.glyph_gpu.bind_group,
            #[cfg(feature = "phosphor-icons")]
            MsdfAtlas::Icons => &self.icon_gpu.bind_group,
        };
        Some(PreparedMsdf {
            buffer: self.instances.buffer().clone(),
            offset: offset?,
            instances: instances as u32,
            atlas: atlas.clone(),
            uniform: self.uniform.bind_group().clone(),
            uniform_offset: self.uniform_offset as u32,
        })
    }

    /// The run of the first `instances` instances of `buffer`, a buffer the
    /// caller keeps, sampling `atlas` under this pass's uniform: nothing is
    /// captured from an earlier frame. `None` when there are none.
    pub(crate) fn run_over(
        &self,
        buffer: &wgpu::Buffer,
        instances: usize,
        atlas: MsdfAtlas,
    ) -> Option<PreparedMsdf> {
        let atlas = match atlas {
            MsdfAtlas::Glyphs => &self.glyph_gpu.bind_group,
            #[cfg(feature = "phosphor-icons")]
            MsdfAtlas::Icons => &self.icon_gpu.bind_group,
        };
        (instances > 0).then(|| PreparedMsdf {
            buffer: buffer.clone(),
            offset: 0,
            instances: instances as u32,
            atlas: atlas.clone(),
            uniform: self.uniform.bind_group().clone(),
            uniform_offset: self.uniform_offset as u32,
        })
    }

    /// Draw instances `instances` of an uploaded run into `pass`.
    pub(crate) fn draw_prepared_range(
        &self,
        pass: &mut wgpu::RenderPass<'_>,
        run: &PreparedMsdf,
        instances: std::ops::Range<u32>,
    ) {
        debug_assert!(instances.end <= run.instances, "{instances:?} past the run");
        pass.set_pipeline(&self.pipeline);
        pass.set_bind_group(0, &run.uniform, &[run.uniform_offset]);
        pass.set_bind_group(1, &run.atlas, &[]);
        pass.set_vertex_buffer(0, self.quad_vbo.slice(..));
        pass.set_vertex_buffer(1, run.buffer.slice(run.offset..));
        pass.set_index_buffer(self.quad_ibo.slice(..), wgpu::IndexFormat::Uint16);
        pass.draw_indexed(0..QUAD_INDICES.len() as u32, 0, instances);
    }

    /// The buffer writes made, and how often a buffer grew, since this was
    /// last asked (or since [`begin_frame`](Self::begin_frame)): only the
    /// `buffer_*` counters are set.
    pub(crate) fn take_upload_stats(&mut self) -> RenderStats {
        std::mem::take(&mut self.upload_stats)
    }

    /// Draw an uploaded run into `pass`. Everything it binds was captured at
    /// upload, so runs uploaded earlier in the frame stay drawable after the
    /// instance buffer grows.
    pub(crate) fn draw_prepared(&self, pass: &mut wgpu::RenderPass<'_>, run: &PreparedMsdf) {
        self.draw_prepared_range(pass, run, 0..run.instances);
    }

    /// (Re)upload the atlas pixels to the GPU if the CPU atlas changed. Recreates
    /// the texture + bind group when the atlas has grown.
    fn upload_atlas(&mut self, device: &wgpu::Device, queue: &wgpu::Queue) {
        #[cfg(feature = "tracy")]
        let _span = tracing::info_span!("gameui_text_atlas_upload").entered();
        self.glyph_gpu
            .upload(device, queue, &self.atlas_bgl, &mut self.cpu.atlas);
    }

    /// Prepare and render text in a pass of its own, its blocks drawn as one
    /// command (every shadow, then every glow, then every fill).
    pub fn render(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &wgpu::TextureView,
        texts: &[TextBlock],
    ) {
        self.select_prepared(None);
        self.prepare_texts(
            device,
            queue,
            texts,
            std::iter::once(0..texts.len() as u32),
            None,
        );
        if let Some(run) = self.upload_text_command(device, queue, 0) {
            let mut pass = crate::render::load_pass(encoder, view, "msdf text pass");
            self.draw_prepared(&mut pass, &run);
        }
    }
}

/// Convert a cosmic-text `Color` (sRGB-encoded u8 RGBA) to a normalized
/// `[f32; 4]`. No decode: the renderer blends in sRGB space, exactly like the
/// colored-quad pipeline's pass-through `Vertex` colors, so a hex text colour
/// renders as that hex.
fn color_to_rgba(c: Color) -> [f32; 4] {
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
fn resolve_font_key(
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
    snap: GlyphSnap,
    scale: f32,
    view_origin: [f32; 2],
    /// Generate each glyph's field from an outline hinted for the size it will
    /// be drawn at, rather than from one shared scalable field.
    hint: bool,
    /// The target's size in logical px (its physical size over `scale`), when
    /// known: glyphs wholly outside it are not placed. `None` places every
    /// glyph.
    target: Option<[f32; 2]>,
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
    fn pen_x(&self, x: f32, ink_left: f32) -> f32 {
        match self.snap {
            GlyphSnap::BaselineAndStem => self.round(x + ink_left, 0) - ink_left,
            _ => x,
        }
    }

    /// The baseline y a glyph should be placed at.
    fn baseline_y(&self, y: f32) -> f32 {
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
    fn sizing(&self, font_size: f32) -> GlyphSizing {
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
fn round_half_away(v: f32) -> f32 {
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
const HINT_UPGRADE_BUDGET_PER_PASS: usize = 2;

#[allow(clippy::too_many_arguments)]
fn append_placements(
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
struct GlyphPlacement {
    tile: GlyphTile,
    pen_x: f32,
    baseline_y: f32,
    font_size: f32,
    fill: [f32; 4],
}

/// The parameters every glyph of one block shares: its clip and resolved
/// effects. The emit sweeps build shadow / glow / fill quads from a glyph's
/// [`GlyphPlacement`] and these.
#[derive(Default)]
struct BlockEffects {
    clip: Option<[f32; 4]>,
    /// (color, width_px)
    outline: Option<([f32; 4], f32)>,
    /// (color, offset, softness)
    shadow: Option<([f32; 4], [f32; 2], f32)>,
    /// (color, radius_px)
    glow: Option<([f32; 4], f32)>,
}

impl BlockEffects {
    fn of(block: &TextBlock) -> Self {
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
fn field_reach(font_size: f32, px_range: f32, ref_px: f32) -> f32 {
    (0.5 * px_range * font_size / ref_px - 0.5).max(0.0)
}

/// Per-quad appearance for one emit sweep.
struct QuadStyle {
    fill: [f32; 4],
    outline: [f32; 4],
    outline_width: f32,
    softness: f32,
    /// Screen-space translation applied to the quad (drop-shadow offset).
    offset: [f32; 2],
}

/// Emit one glyph's MSDF tile with the given style.
fn push_glyph_quad(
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
fn fit_centered(rect: Rect, w_em: f32, h_em: f32) -> (f32, f32, f32, f32) {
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
fn push_icon_quad(out: &mut Vec<MsdfInstance>, tile: &GlyphTile, icon: &IconMsdf, px_range: f32) {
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

/// The bind-group layout (group 1) for an MSDF atlas: a filterable 2D texture +
/// a filtering sampler. Identical for the text glyph atlas and the icon atlas,
/// so one layout is shared across both `MsdfTextureGpu` instances and the
/// pipeline.
fn create_msdf_atlas_bgl(device: &wgpu::Device) -> wgpu::BindGroupLayout {
    device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
        label: Some("msdf atlas bgl"),
        entries: &[
            wgpu::BindGroupLayoutEntry {
                binding: 0,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Texture {
                    multisampled: false,
                    view_dimension: wgpu::TextureViewDimension::D2,
                    sample_type: wgpu::TextureSampleType::Float { filterable: true },
                },
                count: None,
            },
            wgpu::BindGroupLayoutEntry {
                binding: 1,
                visibility: wgpu::ShaderStages::FRAGMENT,
                ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering),
                count: None,
            },
        ],
    })
}

/// GPU mirror of an [`MsdfGlyphAtlas`]: the `Rgba8Unorm` (linear) atlas texture,
/// its filtering sampler, and the group-1 bind group consumed by the shared MSDF
/// pipeline. Extracting this keeps the (fragile) grow/upload/resize dance in one
/// place — the text glyph atlas and the Phosphor icon atlas each own one.
struct MsdfTextureGpu {
    texture: wgpu::Texture,
    /// Held only to keep it alive for `bind_group`.
    #[allow(dead_code)]
    sampler: wgpu::Sampler,
    bind_group: wgpu::BindGroup,
    /// Atlas resources replaced while encoding the current frame. A newly seen
    /// glyph may grow the atlas between ordered text runs; earlier render passes
    /// still reference the previous bind group and texture until submission.
    retired: Vec<(wgpu::Texture, wgpu::Sampler, wgpu::BindGroup)>,
    /// Atlas width last uploaded to the GPU. Starts at 0 so the first `upload`
    /// always writes pixels (the texture is created empty).
    current_size: u32,
    /// Number of packed tiles already uploaded into `texture`. When the atlas
    /// did not grow, only tiles from `uploaded_glyphs..` are sub-rect uploaded.
    uploaded_glyphs: usize,
    /// The atlas [`generation`](MsdfGlyphAtlas::generation) uploaded.
    uploaded_generation: u64,
}

impl MsdfTextureGpu {
    fn new(device: &wgpu::Device, bgl: &wgpu::BindGroupLayout, atlas: &MsdfGlyphAtlas) -> Self {
        let (texture, sampler, _bgl, bind_group) =
            create_msdf_texture_with_bgl(device, bgl, atlas.width(), atlas.height());
        Self {
            texture,
            sampler,
            bind_group,
            retired: Vec::new(),
            current_size: 0,
            uploaded_glyphs: 0,
            uploaded_generation: 0,
        }
    }

    /// (Re)upload the atlas pixels if the CPU atlas changed. Recreates the texture
    /// and bind group when the atlas has grown or moved its tiles (lists already
    /// encoded this frame still draw from the texture they were prepared for);
    /// otherwise uploads only newly packed tile sub-rects to avoid reallocating
    /// and transferring the whole atlas.
    fn upload(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        bgl: &wgpu::BindGroupLayout,
        atlas: &mut MsdfGlyphAtlas,
    ) {
        if atlas.width() != self.current_size || atlas.generation() != self.uploaded_generation {
            let (texture, sampler, _bgl, bind_group) =
                create_msdf_texture_with_bgl(device, bgl, atlas.width(), atlas.height());
            let old_texture = std::mem::replace(&mut self.texture, texture);
            let old_sampler = std::mem::replace(&mut self.sampler, sampler);
            let old_bind_group = std::mem::replace(&mut self.bind_group, bind_group);
            self.retired
                .push((old_texture, old_sampler, old_bind_group));
            self.current_size = atlas.width();
            let _ = atlas.take_dirty();
            self.write_pixels(queue, atlas);
            self.uploaded_glyphs = atlas.glyph_count();
            self.uploaded_generation = atlas.generation();
        } else if atlas.take_dirty() {
            if self.uploaded_glyphs <= atlas.glyph_count() {
                for g in atlas.glyphs_from(self.uploaded_glyphs) {
                    let r = g.region;
                    if r.w == 0 || r.h == 0 {
                        continue;
                    }
                    queue.write_texture(
                        wgpu::TexelCopyTextureInfo {
                            texture: &self.texture,
                            mip_level: 0,
                            origin: wgpu::Origin3d {
                                x: r.x,
                                y: r.y,
                                z: 0,
                            },
                            aspect: wgpu::TextureAspect::All,
                        },
                        &g.rgba,
                        wgpu::TexelCopyBufferLayout {
                            offset: 0,
                            bytes_per_row: Some(4 * r.w),
                            rows_per_image: Some(r.h),
                        },
                        wgpu::Extent3d {
                            width: r.w,
                            height: r.h,
                            depth_or_array_layers: 1,
                        },
                    );
                }
                self.uploaded_glyphs = atlas.glyph_count();
            } else {
                self.write_pixels(queue, atlas);
                self.uploaded_glyphs = atlas.glyph_count();
            }
        }
    }

    fn write_pixels(&self, queue: &wgpu::Queue, atlas: &MsdfGlyphAtlas) {
        let pixels = atlas.build_pixel_buffer();
        let w = atlas.width();
        let h = atlas.height();
        queue.write_texture(
            wgpu::TexelCopyTextureInfo {
                texture: &self.texture,
                mip_level: 0,
                origin: wgpu::Origin3d::ZERO,
                aspect: wgpu::TextureAspect::All,
            },
            &pixels,
            wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(4 * w),
                rows_per_image: Some(h),
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 1,
            },
        );
    }
}

fn create_msdf_texture_with_bgl(
    device: &wgpu::Device,
    bgl: &wgpu::BindGroupLayout,
    width: u32,
    height: u32,
) -> (wgpu::Texture, wgpu::Sampler, (), wgpu::BindGroup) {
    let texture = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("msdf atlas texture"),
        size: wgpu::Extent3d {
            width,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        // Linear (NOT sRGB): MSDF texels are distances, not colors.
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
        view_formats: &[],
    });
    let view = texture.create_view(&wgpu::TextureViewDescriptor::default());
    let sampler = device.create_sampler(&wgpu::SamplerDescriptor {
        mag_filter: wgpu::FilterMode::Linear,
        min_filter: wgpu::FilterMode::Linear,
        ..Default::default()
    });
    let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
        label: Some("msdf atlas bg"),
        layout: bgl,
        entries: &[
            wgpu::BindGroupEntry {
                binding: 0,
                resource: wgpu::BindingResource::TextureView(&view),
            },
            wgpu::BindGroupEntry {
                binding: 1,
                resource: wgpu::BindingResource::Sampler(&sampler),
            },
        ],
    });
    (texture, sampler, (), bg)
}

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

/// A place the caret can stand in laid-out text, with its line's geometry:
/// what click-to-place hit testing, vertical navigation, line-relative
/// Home/End and per-line selection rectangles read.
/// [`DrawList::caret_layout`](crate::DrawList::caret_layout) gives one per
/// cluster boundary of a block, from the layout it is drawn with.
///
/// `byte` is an **absolute** byte offset into the whole text. `x` is the caret
/// x from the block's left edge. `line` is the **visual** line ordinal (a soft
/// wrap produces a new visual line even without a `\n`), top-to-bottom.
/// `line_top` is the y of the top of that visual line; `line_height` its
/// height.
///
/// Where a wrap breaks a word, the byte it breaks at ends one line and starts
/// the next; [`caret_for_byte`] returns the first (end-of-line) one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaretPos {
    /// Absolute byte offset into the whole text (buffer-line base pre-added).
    pub byte: usize,
    /// Caret x from the block's left edge.
    pub x: f32,
    /// Visual line ordinal, top-to-bottom (a soft wrap starts a new visual line).
    pub line: usize,
    /// Y of the top of this visual line.
    pub line_top: f32,
    /// Height of this visual line.
    pub line_height: f32,
}

/// The entries of `layout` on visual line `line`, given each entry's line: a
/// caret or visual layout keeps its entries line by line, top to bottom.
pub(crate) fn on_line<T>(layout: &[T], line: usize, line_of: fn(&T) -> usize) -> &[T] {
    let start = layout.partition_point(|e| line_of(e) < line);
    let len = layout[start..].partition_point(|e| line_of(e) == line);
    &layout[start..start + len]
}

/// The caret position at (or just after) `byte`: the first entry whose byte is
/// `>= byte`, falling back to the last entry. Valid cursor positions always have
/// an exact match because every cluster boundary is recorded.
pub fn caret_for_byte(layout: &[CaretPos], byte: usize) -> CaretPos {
    // A layout keeps its lines in order, and they hold ascending runs of the
    // text, so every caret of a line before the first one reaching `byte` is
    // before it. Only within a line, where right-to-left text keeps its
    // carets in visual order, are the bytes out of order: find that line,
    // then the caret on it.
    let reaches = |p: &CaretPos| {
        on_line(layout, p.line, |q| q.line)
            .iter()
            .any(|q| q.byte >= byte)
    };
    let line_start = layout.partition_point(|p| !reaches(p));
    layout[line_start..]
        .iter()
        .copied()
        .find(|p| p.byte >= byte)
        .or_else(|| layout.last().copied())
        .unwrap_or(CaretPos {
            byte: 0,
            x: 0.0,
            line: 0,
            line_top: 0.0,
            line_height: 0.0,
        })
}

/// Hit-test a point (relative to the text block's top-left origin) to a byte
/// offset: pick the visual line whose `[line_top, line_top+line_height)` band
/// brackets `y` (clamping above the first / below the last line), then the
/// nearest caret `x` on that line.
pub fn byte_at_point(layout: &[CaretPos], x: f32, y: f32) -> usize {
    let Some(target_line) = line_at(layout, y) else {
        return 0;
    };

    let mut best_byte = 0usize;
    let mut best_dx = f32::MAX;
    for p in on_line(layout, target_line, |p| p.line) {
        let dx = (p.x - x).abs();
        if dx < best_dx {
            best_dx = dx;
            best_byte = p.byte;
        }
    }
    best_byte
}

/// The visual line whose `[line_top, line_top+line_height)` band brackets
/// `y`, clamping above the first line and below the last; `None` for no
/// carets.
fn line_at(layout: &[CaretPos], y: f32) -> Option<usize> {
    let first = layout.first()?;
    let last = layout.last()?;
    Some(if y < first.line_top {
        first.line
    } else if y >= last.line_top + last.line_height {
        last.line
    } else {
        // Lines are kept top to bottom, so the first caret whose line ends
        // below `y` is on the line holding it, if any does.
        layout
            .get(layout.partition_point(|p| p.line_top + p.line_height <= y))
            .filter(|p| y >= p.line_top)
            .map_or(last.line, |p| p.line)
    })
}

/// Hit-test a point (relative to the text block's top-left origin) to the
/// character **under** it rather than the caret nearest it: on the visual
/// line [`byte_at_point`] picks from `carets`, the start byte of the glyph
/// whose cell holds `x`, so either half of a character is that character,
/// whichever way it reads. Left or right of the line, the glyph at that end;
/// on an empty line, where the line starts. What a double-click picks its
/// word around.
///
/// `carets` and `glyphs` are one block's
/// [`caret_layout`](crate::DrawList::caret_layout) and
/// [`visual_layout`](crate::DrawList::visual_layout). The lines come from the
/// carets, which an empty line has too; the character from the glyphs, since
/// in right-to-left text a character's start stop is on its right edge, and
/// where two runs meet two stops share an x, so the stops alone don't say
/// which character a point is over.
pub fn byte_under_point(carets: &[CaretPos], glyphs: &[VisualGlyph], x: f32, y: f32) -> usize {
    let Some(line) = line_at(carets, y) else {
        return 0;
    };
    visual_hit(on_line(glyphs, line, |g| g.line), x).map_or_else(
        || {
            on_line(carets, line, |p| p.line)
                .first()
                .map_or(0, |p| p.byte)
        },
        |hit| hit.under,
    )
}

/// Move the caret to the visual line `dir` steps away (`-1` up, `+1` down),
/// landing at the caret nearest `desired_x` on that line (sticky-column vertical
/// navigation). Returns `byte` unchanged when already at the top/bottom line.
pub fn byte_on_adjacent_line(layout: &[CaretPos], byte: usize, dir: i32, desired_x: f32) -> usize {
    if layout.is_empty() {
        return byte;
    }
    let cur = caret_for_byte(layout, byte);
    let min_line = layout.first().unwrap().line as i32;
    let max_line = layout.last().unwrap().line as i32;
    let target = cur.line as i32 + dir;
    if target < min_line || target > max_line {
        return byte;
    }
    let target = target as usize;

    let mut best_byte = byte;
    let mut best_dx = f32::MAX;
    for p in on_line(layout, target, |p| p.line) {
        let dx = (p.x - desired_x).abs();
        if dx < best_dx {
            best_dx = dx;
            best_byte = p.byte;
        }
    }
    best_byte
}

/// One laid-out glyph cell in **visual** order, the primitive bidi-aware editing
/// builds on. cosmic-text lays glyphs out left-to-right on screen after bidi
/// reordering, so `[x, x + w]` is always the visual cell (positive `w`) regardless
/// of direction; `byte_start`/`byte_end` are the **logical** (ascending) byte range
/// the cell covers in the caller's text (the direction-mark prefix, if any, is
/// already subtracted out). `rtl` is the glyph's own bidi level parity — it can
/// differ from neighbours within one visual line (mixed bidi).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualGlyph {
    /// Logical (ascending) start byte of the cell in the caller's text.
    pub byte_start: usize,
    /// Logical (ascending) end byte of the cell in the caller's text.
    pub byte_end: usize,
    /// Visual left edge of the cell, from the block's left edge.
    pub x: f32,
    /// Visual cell width (always positive, after bidi reordering).
    pub w: f32,
    /// Visual line ordinal the cell sits on, top-to-bottom.
    pub line: usize,
    /// Y of the top of this visual line.
    pub line_top: f32,
    /// Height of this visual line.
    pub line_height: f32,
    /// Whether this glyph's own bidi level is right-to-left (may differ from
    /// neighbours within a mixed-bidi line).
    pub rtl: bool,
}

/// A selection-highlight rectangle, relative to the text block's top-left origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelRect {
    /// Left edge, relative to the text block's top-left origin.
    pub x: f32,
    /// Top edge, relative to the text block's top-left origin.
    pub y: f32,
    /// Width of the highlight rectangle.
    pub w: f32,
    /// Height of the highlight rectangle.
    pub h: f32,
}

/// Selection-highlight rectangles for the logical byte range `[sel_start, sel_end)`
/// over a block's [`visual_layout`](crate::DrawList::visual_layout). Per visual line, the glyphs whose logical range
/// overlaps the selection are taken at their visual extents `[x, x+w]`, sorted, and
/// merged into contiguous spans — so a selection that straddles an LTR↔RTL boundary
/// yields the several disjoint rectangles it visually occupies, not one bogus span.
pub fn selection_rects(glyphs: &[VisualGlyph], sel_start: usize, sel_end: usize) -> Vec<SelRect> {
    let mut out: Vec<SelRect> = Vec::new();
    if sel_start >= sel_end || glyphs.is_empty() {
        return out;
    }
    const EPS: f32 = 0.5; // merge near-touching advances into one rect
    // The glyphs are kept line by line.
    for line in glyphs.chunk_by(|a, b| a.line == b.line) {
        let mut spans: Vec<(f32, f32, f32, f32)> = line
            .iter()
            .filter(|g| g.byte_start < sel_end && g.byte_end > sel_start)
            .map(|g| (g.x, g.x + g.w, g.line_top, g.line_height))
            .collect();
        if spans.is_empty() {
            continue;
        }
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (lt, lh) = (spans[0].2, spans[0].3);
        let mut cur = (spans[0].0, spans[0].1);
        for &(s, e, _, _) in &spans[1..] {
            if s <= cur.1 + EPS {
                cur.1 = cur.1.max(e);
            } else {
                out.push(SelRect {
                    x: cur.0,
                    y: lt,
                    w: cur.1 - cur.0,
                    h: lh,
                });
                cur = (s, e);
            }
        }
        out.push(SelRect {
            x: cur.0,
            y: lt,
            w: cur.1 - cur.0,
            h: lh,
        });
    }
    out
}

/// The byte offset the caret lands on when moved one step in the **visual**
/// direction (`dir < 0` = screen-left, `dir > 0` = screen-right) from `cursor_byte`,
/// over a block's [`visual_layout`](crate::DrawList::visual_layout). Caret stops are the visual edges of each glyph
/// cell, mapped to a byte by the glyph's own bidi level (LTR: `start` at the left
/// edge, `end` at the right; RTL: the reverse), so Left/Right always move the caret
/// the way it moves on screen even across direction runs. Wraps to the adjacent
/// visual line's extreme at a line end. Returns `cursor_byte` unchanged when there
/// is nowhere to go.
///
/// Where a direction boundary gives a byte two stops (the end of one run, the
/// start of the other), the move starts from the one at `at`, the x the caret
/// is drawn at, when given; otherwise from the leftmost for a left move and
/// the rightmost for a right move. Returns the byte and the x of the stop
/// moved to, which the caret is drawn at ([`visual_caret_pos`]); `None` for
/// the x when there is nowhere to go.
pub fn visual_caret_neighbor(
    glyphs: &[VisualGlyph],
    cursor_byte: usize,
    dir: i32,
    at: Option<f32>,
) -> (usize, Option<f32>) {
    if glyphs.is_empty() || dir == 0 {
        return (cursor_byte, None);
    }
    let stops = caret_stops(glyphs);

    let of_byte = || stops.iter().filter(|s| s.byte == cursor_byte);
    let cur = match at {
        Some(at) => of_byte().min_by(|a, b| (a.x - at).abs().total_cmp(&(b.x - at).abs())),
        None if dir < 0 => of_byte().min_by(|a, b| a.x.total_cmp(&b.x)),
        None => of_byte().max_by(|a, b| a.x.total_cmp(&b.x)),
    };
    let Some(&CaretStop { x: cur_x, line, .. }) = cur else {
        return (cursor_byte, None);
    };
    const EPS: f32 = 0.01;

    // Nearest stop strictly in the visual direction on the same line.
    let same_line = if dir < 0 {
        stops
            .iter()
            .filter(|s| s.line == line && s.x < cur_x - EPS)
            .max_by(|a, b| a.x.total_cmp(&b.x))
    } else {
        stops
            .iter()
            .filter(|s| s.line == line && s.x > cur_x + EPS)
            .min_by(|a, b| a.x.total_cmp(&b.x))
    };
    if let Some(s) = same_line {
        return (s.byte, Some(s.x));
    }

    // Off the end of the line: wrap to the adjacent visual line's extreme.
    let target = line as i32 + dir.signum();
    if target < 0 {
        return (cursor_byte, None);
    }
    let target = target as usize;
    let wrapped = if dir < 0 {
        stops
            .iter()
            .filter(|s| s.line == target)
            .max_by(|a, b| a.x.total_cmp(&b.x))
    } else {
        stops
            .iter()
            .filter(|s| s.line == target)
            .min_by(|a, b| a.x.total_cmp(&b.x))
    };
    wrapped.map_or((cursor_byte, None), |s| (s.byte, Some(s.x)))
}

/// A direction-aware caret stop: the byte that begins at visual position `x` on
/// visual line `line`. Each glyph cell contributes two stops (its two visual
/// edges); for an RTL cell the logical-start byte is the *right* edge and the
/// logical-end byte the *left* edge (the reverse of an LTR cell).
#[derive(Debug, Clone, Copy)]
struct CaretStop {
    byte: usize,
    x: f32,
    line: usize,
    line_top: f32,
    line_height: f32,
}

/// Build the level-aware caret stops for a visual glyph layout — the shared
/// basis for [`visual_caret_neighbor`] (visual cursor movement) and
/// [`visual_caret_pos`] (edge-correct caret rendering).
fn caret_stops(glyphs: &[VisualGlyph]) -> Vec<CaretStop> {
    let mut stops = Vec::with_capacity(glyphs.len() * 2);
    for g in glyphs {
        let (left_byte, right_byte) = if g.rtl {
            (g.byte_end, g.byte_start)
        } else {
            (g.byte_start, g.byte_end)
        };
        stops.push(CaretStop {
            byte: left_byte,
            x: g.x,
            line: g.line,
            line_top: g.line_top,
            line_height: g.line_height,
        });
        stops.push(CaretStop {
            byte: right_byte,
            x: g.x + g.w,
            line: g.line,
            line_top: g.line_top,
            line_height: g.line_height,
        });
    }
    stops
}

/// Edge-correct caret geometry for laid-out text.
///
/// [`CaretPos`] places every caret at a glyph cell's **left** edge
/// (`byte = glyph.start → x = glyph.x`), which is wrong for RTL glyphs —
/// there the logical-start byte sits at the cell's *right* edge. A
/// caret drawn from those tables would land on the wrong side in RTL/bidi text.
/// This returns the visual position where `byte` *logically begins*, honouring
/// each glyph's resolved direction, so a rendered caret matches the visual
/// movement produced by [`visual_caret_neighbor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualCaret {
    /// Visual x where the byte logically begins, from the block's left edge,
    /// edge-corrected for the glyph's direction.
    pub x: f32,
    /// Visual line ordinal the caret sits on, top-to-bottom.
    pub line: usize,
    /// Y of the top of this visual line.
    pub line_top: f32,
    /// Height of this visual line.
    pub line_height: f32,
}

/// Hit-test `x` against the first visual line of `glyphs`: the byte of the
/// caret stop nearest `x`, each glyph's edges mapped to bytes by its direction
/// as [`visual_caret_pos`] maps them, and the byte of the character under `x`
/// (the nearest end's, beyond the text), with the x of that stop. `None` for
/// no glyphs. What a single-line field picks a click's byte from.
pub(crate) fn visual_hit(glyphs: &[VisualGlyph], x: f32) -> Option<VisualHit> {
    let line = glyphs.first()?.line;
    let on_line = || glyphs.iter().filter(move |g| g.line == line);
    let edges = |g: &VisualGlyph| {
        if g.rtl {
            (g.byte_end, g.byte_start)
        } else {
            (g.byte_start, g.byte_end)
        }
    };
    let leftmost = on_line().min_by(|a, b| a.x.total_cmp(&b.x))?;
    let rightmost = on_line().max_by(|a, b| (a.x + a.w).total_cmp(&(b.x + b.w)))?;
    if x < leftmost.x {
        return Some(VisualHit {
            caret: edges(leftmost).0,
            caret_x: leftmost.x,
            under: leftmost.byte_start,
        });
    }
    let over = on_line()
        .find(|g| x >= g.x && x < g.x + g.w)
        .unwrap_or(rightmost);
    let (left, right) = edges(over);
    let (caret, caret_x) = if x < over.x + over.w / 2.0 {
        (left, over.x)
    } else {
        (right, over.x + over.w)
    };
    Some(VisualHit {
        caret,
        caret_x,
        under: over.byte_start,
    })
}

/// What [`visual_hit`] found under a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct VisualHit {
    /// The byte of the caret stop nearest the point.
    pub caret: usize,
    /// That stop's x: where the caret is drawn, which a byte at a direction
    /// boundary doesn't say alone.
    pub caret_x: f32,
    /// The byte of the character under the point.
    pub under: usize,
}

/// Resolve the edge-correct caret geometry for `byte` against a visual glyph
/// layout. Returns `None` when the layout is empty or no glyph boundary matches
/// `byte` (the caller should fall back to a line-start position). When a byte
/// has two stops (a direction boundary), the one nearest `near` is chosen:
/// the x a click or an arrow put the caret at. Without it, the leftmost.
pub fn visual_caret_pos(
    glyphs: &[VisualGlyph],
    byte: usize,
    near: Option<f32>,
) -> Option<VisualCaret> {
    if glyphs.is_empty() {
        return None;
    }
    let stops = caret_stops(glyphs);
    let of_byte = stops.iter().filter(|s| s.byte == byte);
    match near {
        Some(near) => of_byte.min_by(|a, b| (a.x - near).abs().total_cmp(&(b.x - near).abs())),
        None => of_byte.min_by(|a, b| a.x.total_cmp(&b.x)),
    }
    .map(|s| VisualCaret {
        x: s.x,
        line: s.line,
        line_top: s.line_top,
        line_height: s.line_height,
    })
}

/// The runs `text` is shaped in when parts of it are in other faces: each of
/// `faces` in its own face, the bytes between them in `base`. The ranges
/// address content that starts `offset` bytes into `text` (after a direction
/// prefix) and is `shown` bytes long (what an ellipsis left of it); a range is
/// cut at `shown`, and one that is out of order, empty, or off a character
/// boundary is skipped.
pub(crate) fn face_runs<'s, 'a>(
    text: &'s str,
    offset: usize,
    shown: usize,
    faces: &'a [FaceRange],
    base: &Attrs<'a>,
) -> Vec<(&'s str, Attrs<'a>)> {
    // Positions in `text`; the gaps between faces, the prefix and an ellipsis
    // included, are in the block's face.
    let mut runs = Vec::with_capacity(faces.len() * 2 + 1);
    let mut at = 0;
    for face in faces {
        let start = offset + face.range.start;
        let end = offset + face.range.end.min(shown);
        let fits = at <= start
            && start < end
            && text.is_char_boundary(start)
            && text.is_char_boundary(end);
        if !fits {
            continue;
        }
        if at < start {
            runs.push((&text[at..start], base.clone()));
        }
        let family = face
            .font
            .as_ref()
            .map_or(Family::SansSerif, |font| Family::Name(font.family()));
        let attrs = base
            .clone()
            .family(family)
            .weight(face.weight)
            .style(face.style);
        runs.push((&text[start..end], attrs));
        at = end;
    }
    if at < text.len() {
        runs.push((&text[at..], base.clone()));
    }
    runs
}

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

#[cfg(test)]
#[path = "text_lookup_tests.rs"]
mod lookup_tests;

#[cfg(test)]
#[path = "text_figures_tests.rs"]
mod figures_tests;

#[cfg(test)]
mod tests {
    use super::{
        CaretPos, FontHandle, FontVMetrics, GlyphSnap, LINE_HEIGHT_RATIO, PixelGrid, SelRect,
        TextAlign, TextBlock, TextDirection, TextMeasurer, TextSpan, Underline, VisualGlyph,
        WrapMode, byte_at_point, byte_on_adjacent_line, caret_for_byte, color_to_rgba,
        cosmic_align, direction_prefix, field_reach, has_cjk, has_lowercase, line_starts,
        load_font_bytes, resolve_range_color, resolve_span_color, selection_rects,
        shared_font_system, vcentered_line_y, vertical_stack_string, visual_caret_neighbor,
    };
    #[cfg(feature = "bundled-font")]
    use super::{MsdfInstance, TextStyleRange, srgb8};
    use crate::render::{GlyphSizing, MAX_HINTED_PX};
    use crate::shaping::{LayoutSpec, LayoutStats, shape_layout};
    use cosmic_text::{Attrs, Buffer, Color, Family, Metrics, Shaping, Style, Weight};

    #[test]
    fn a_shared_label_is_handed_to_blocks_without_copying_and_reads_like_a_str() {
        let label: super::TextContent = "42".into();
        let (a, b) = (
            TextBlock::new(label.clone(), 0.0, 0.0),
            TextBlock::new(&label, 0.0, 0.0),
        );
        assert!(std::ptr::eq(a.content.as_ptr(), label.as_ptr()));
        assert!(std::ptr::eq(b.content.as_ptr(), label.as_ptr()));

        let owned = String::from("42");
        assert_eq!(a.content, "42");
        assert_eq!(a.content, owned);
        assert_eq!("42", a.content);
        assert_eq!(a.content.len(), 2);
        assert_eq!(a.content.to_string(), "42");
        assert_eq!(format!("{:?}", a.content), "\"42\"");
        // Text given by value or by reference is copied once.
        let copied = TextBlock::new(&owned, 0.0, 0.0);
        assert!(!std::ptr::eq(copied.content.as_ptr(), owned.as_ptr()));
        assert_eq!(copied.content, owned);
    }

    #[test]
    fn plain_blocks_share_their_empty_range_lists_and_styled_ones_do_not() {
        let (a, b) = (TextBlock::new("a", 0.0, 0.0), TextBlock::new("b", 0.0, 0.0));
        assert!(std::sync::Arc::ptr_eq(&a.style_ranges, &b.style_ranges));
        assert!(std::sync::Arc::ptr_eq(&a.face_ranges, &b.face_ranges));
        assert!(a.style_ranges.is_empty() && a.face_ranges.is_empty());

        let styled = TextBlock::new("c", 0.0, 0.0).with_face_ranges(vec![super::FaceRange {
            range: 0..1,
            font: None,
            weight: Weight::BOLD,
            style: Style::Normal,
        }]);
        assert_eq!(styled.face_ranges.len(), 1);
        assert!(a.face_ranges.is_empty(), "the shared list is untouched");
    }

    #[test]
    fn a_block_in_a_font_is_built_from_shared_text_without_allocating() {
        use crate::counting_alloc::count_allocations;
        let theme_font = Some(FontHandle("IBM Plex Sans".into()));
        let content = TextBlock::new("Label", 0.0, 0.0).content;
        // The empty range lists are made at the first block.
        let (block, allocations) = count_allocations(|| {
            TextBlock::new(&content, 4.0, 8.0)
                .with_size(13.0)
                .with_font_opt(theme_font.clone())
        });
        assert_eq!(allocations, 0);
        assert_eq!(block.font, theme_font);
    }

    /// A grid at `scale` device pixels per logical pixel, viewing the canvas
    /// from `origin`.
    fn grid(snap: GlyphSnap, scale: f32, origin: f32) -> PixelGrid {
        PixelGrid {
            snap,
            scale,
            view_origin: [origin, origin],
            hint: true,
            target: None,
        }
    }

    #[test]
    fn rounding_without_the_library_call_matches_round_bit_for_bit() {
        let mut values = vec![
            f32::NAN,
            f32::INFINITY,
            f32::NEG_INFINITY,
            0.0,
            -0.0,
            0.5,
            -0.5,
            0.49999997,
            -0.49999997,
            1.5,
            -1.5,
            2.5,
            -2.5,
            8_388_607.5,
            -8_388_607.5,
            8_388_608.0,
            16_777_216.0,
            1e30,
            -1e30,
            f32::MAX,
            f32::MIN,
            f32::MIN_POSITIVE,
        ];
        let mut v = -40.0f32;
        while v < 40.0 {
            values.push(v);
            v += 0.03125;
        }
        for v in values {
            let (a, b) = (super::round_half_away(v), v.round());
            assert!(
                a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()),
                "{v}: {a} vs {b}"
            );
        }
    }

    #[test]
    fn snapping_off_places_glyphs_exactly_where_layout_put_them() {
        let g = grid(GlyphSnap::Off, 1.0, 0.0);
        assert_eq!(g.pen_x(10.4, 0.7), 10.4);
        assert_eq!(g.baseline_y(33.62), 33.62);
    }

    #[test]
    fn baseline_snapping_rounds_the_baseline_and_leaves_x_alone() {
        let g = grid(GlyphSnap::Baseline, 1.0, 0.0);
        assert_eq!(g.baseline_y(33.62), 34.0);
        assert_eq!(g.baseline_y(33.2), 33.0);
        // Horizontal position is deliberately untouched — this mirrors
        // FreeType's `hintslight`, which grid-fits vertically only.
        assert_eq!(g.pen_x(10.4, 0.7), 10.4);
    }

    #[test]
    fn stem_snapping_lands_the_glyphs_ink_on_a_whole_pixel() {
        let g = grid(GlyphSnap::BaselineAndStem, 1.0, 0.0);
        // Pen at 10.4 with the outline starting 0.7px further right puts the
        // ink at 11.1; it should be pulled back to 11.0, so the pen moves to
        // 10.3 — the offset between pen and ink is preserved exactly.
        let pen = g.pen_x(10.4, 0.7);
        assert!((pen + 0.7 - 11.0).abs() < 1e-5, "ink edge at {}", pen + 0.7);
        assert!((pen - 10.3).abs() < 1e-5, "pen at {pen}");
    }

    #[test]
    fn a_glyph_never_moves_more_than_half_a_device_pixel() {
        // The whole trade-off — sharper stems for quantised advances — rests on
        // the shift being bounded by half a pixel, so spacing error stays sub-pixel.
        let g = grid(GlyphSnap::BaselineAndStem, 1.0, 0.0);
        for i in 0..100 {
            let x = i as f32 * 0.137;
            let ink = 0.31;
            assert!(
                (g.pen_x(x, ink) - x).abs() <= 0.5 + 1e-5,
                "pen moved {} at x={x}",
                g.pen_x(x, ink) - x
            );
            assert!((g.baseline_y(x) - x).abs() <= 0.5 + 1e-5);
        }
    }

    #[test]
    fn snapping_targets_device_pixels_not_logical_ones() {
        // At 2x DPI a logical half-pixel *is* a whole device pixel, so it is
        // already on the grid and must not be rounded away — snapping in logical
        // space would blur every glyph on a HiDPI display.
        let g = grid(GlyphSnap::BaselineAndStem, 2.0, 0.0);
        assert_eq!(g.baseline_y(33.5), 33.5);
        assert_eq!(g.baseline_y(33.6), 33.5);
        assert_eq!(g.baseline_y(33.8), 34.0);
    }

    #[test]
    fn snapping_is_measured_from_the_view_origin() {
        // A scrolled view puts canvas point `origin` on the target's top-left
        // corner. The grid that matters is the target's, so a fractional origin
        // shifts where the whole-pixel positions fall.
        let g = grid(GlyphSnap::BaselineAndStem, 1.0, 0.25);
        assert_eq!(g.baseline_y(33.25), 33.25);
        assert_eq!(g.baseline_y(33.3), 33.25);
        assert_eq!(g.baseline_y(33.8), 34.25);
    }

    #[test]
    fn ui_sizes_are_hinted_and_large_text_is_not() {
        let g = grid(GlyphSnap::Baseline, 1.0, 0.0);
        assert_eq!(g.sizing(11.0), GlyphSizing::Hinted(11));
        assert_eq!(
            g.sizing(MAX_HINTED_PX as f32),
            GlyphSizing::Hinted(MAX_HINTED_PX)
        );
        // Past the cap a stem is several pixels wide, so a half-pixel of
        // misalignment no longer shows and the per-size tiles stop paying off.
        assert_eq!(g.sizing(MAX_HINTED_PX as f32 + 1.0), GlyphSizing::Scalable);
        assert_eq!(g.sizing(64.0), GlyphSizing::Scalable);
    }

    #[test]
    fn hinting_targets_device_pixels_so_dpi_picks_a_different_field() {
        // 11 logical px on a 2x display is a 22px glyph, which is past the cap —
        // and if it weren't, it would still need the 22px fit, not the 11px one.
        let one_x = grid(GlyphSnap::Baseline, 1.0, 0.0);
        let two_x = grid(GlyphSnap::Baseline, 2.0, 0.0);
        assert_eq!(one_x.sizing(9.0), GlyphSizing::Hinted(9));
        assert_eq!(two_x.sizing(9.0), GlyphSizing::Hinted(18));
    }

    #[test]
    fn snapping_off_also_turns_hinting_off() {
        // A hinted outline is fitted to a pixel grid; with the baseline left
        // wherever layout put it the glyph misses that grid, so the entry would
        // cost atlas space and generation time to buy nothing.
        let g = grid(GlyphSnap::Off, 1.0, 0.0);
        assert_eq!(g.sizing(11.0), GlyphSizing::Scalable);
    }

    #[test]
    fn hinting_can_be_turned_off_on_its_own() {
        let mut g = grid(GlyphSnap::Baseline, 1.0, 0.0);
        g.hint = false;
        assert_eq!(g.sizing(11.0), GlyphSizing::Scalable);
        // Snapping still applies — the two are independent.
        assert_eq!(g.baseline_y(33.62), 34.0);
    }

    #[test]
    fn degenerate_font_sizes_never_ask_for_a_hinted_field() {
        let g = grid(GlyphSnap::Baseline, 1.0, 0.0);
        for size in [0.0, -3.0, f32::NAN, f32::INFINITY, 0.4] {
            assert_eq!(
                g.sizing(size),
                GlyphSizing::Scalable,
                "size {size} must not reach the hinter"
            );
        }
    }

    #[test]
    fn snapping_defaults_to_baseline_only() {
        // The conservative default: it sharpens horizontal strokes and cannot
        // disturb letter spacing. `BaselineAndStem` sharpens vertical stems too
        // but quantises advances, which is a look worth opting into rather than
        // getting by surprise.
        assert_eq!(GlyphSnap::default(), GlyphSnap::Baseline);
    }

    /// The shared layout cache behind a measurer.
    fn layout_stats(measurer: &TextMeasurer) -> LayoutStats {
        measurer.font_system_handle().lock().unwrap().layout_stats()
    }

    // ---- TextSpan / resolve_span_color ----

    fn red() -> [f32; 4] {
        [1.0, 0.0, 0.0, 1.0]
    }
    fn green() -> [f32; 4] {
        [0.0, 1.0, 0.0, 1.0]
    }
    fn blue() -> [f32; 4] {
        [0.0, 0.0, 1.0, 1.0]
    }

    #[test]
    fn resolve_span_color_picks_correct_span_for_each_byte() {
        // Spans: "Hello" (red) | " " (no color) | "World" (blue)
        // Bytes: 0..5            5..6              6..11
        let spans = vec![
            TextSpan {
                text: "Hello".into(),
                color: Some(red()),
                underline: Underline::None,
            },
            TextSpan {
                text: " ".into(),
                color: None,
                underline: Underline::None,
            },
            TextSpan {
                text: "World".into(),
                color: Some(blue()),
                underline: Underline::None,
            },
        ];
        // First span: bytes 0–4
        assert_eq!(resolve_span_color(0, &spans), Some(red()));
        assert_eq!(resolve_span_color(4, &spans), Some(red()));
        // Second span: byte 5, color None
        assert_eq!(resolve_span_color(5, &spans), None);
        // Third span: bytes 6–10
        assert_eq!(resolve_span_color(6, &spans), Some(blue()));
        assert_eq!(resolve_span_color(10, &spans), Some(blue()));
    }

    #[test]
    fn resolve_span_color_empty_spans_returns_none() {
        assert_eq!(resolve_span_color(0, &[]), None);
    }

    #[test]
    fn resolve_range_color_binary_searches_sorted_ranges() {
        let ranges = vec![
            super::TextStyleRange {
                range: 0..5,
                color: Some(red()),
                underline: Underline::None,
            },
            super::TextStyleRange {
                range: 8..12,
                color: Some(blue()),
                underline: Underline::None,
            },
        ];
        assert_eq!(resolve_range_color(4, &ranges), Some(red()));
        assert_eq!(resolve_range_color(5, &ranges), None);
        assert_eq!(resolve_range_color(9, &ranges), Some(blue()));
        assert_eq!(resolve_range_color(12, &ranges), None);
    }

    #[test]
    fn resolve_span_color_all_no_color_returns_none() {
        let spans = vec![
            TextSpan {
                text: "abc".into(),
                color: None,
                underline: Underline::None,
            },
            TextSpan {
                text: "def".into(),
                color: None,
                underline: Underline::None,
            },
        ];
        assert_eq!(resolve_span_color(0, &spans), None);
        assert_eq!(resolve_span_color(3, &spans), None);
    }

    #[test]
    fn resolve_span_color_multibyte_utf8_boundary() {
        // "café" is 5 bytes (c-a-f-é where é = 2 bytes)
        let spans = vec![
            TextSpan {
                text: "café".into(),
                color: Some(red()),
                underline: Underline::None,
            },
            TextSpan {
                text: "!".into(),
                color: Some(green()),
                underline: Underline::None,
            },
        ];
        // 'é' is at byte offset 3 (0xc3 0xa9), so byte 3 and 4 are in first span
        assert_eq!(resolve_span_color(3, &spans), Some(red()));
        assert_eq!(resolve_span_color(4, &spans), Some(red()));
        // '!' is at byte offset 5
        assert_eq!(resolve_span_color(5, &spans), Some(green()));
    }

    // ---- TextBlock::with_spans ----

    #[test]
    fn with_spans_derives_content_from_span_texts() {
        let block = TextBlock::new("", 0.0, 0.0).with_spans(vec![
            TextSpan {
                text: "Hello".into(),
                color: None,
                underline: Underline::None,
            },
            TextSpan {
                text: " ".into(),
                color: None,
                underline: Underline::None,
            },
            TextSpan {
                text: "World".into(),
                color: None,
                underline: Underline::None,
            },
        ]);
        // Content is derived by DrawList::text at draw time, not in the builder.
        // The builder just stores the spans; the content field is the caller's
        // responsibility or derived from spans at draw time.
        assert_eq!(block.spans.len(), 3);
        assert_eq!(block.spans[0].text, "Hello");
        assert_eq!(block.spans[2].text, "World");
    }

    #[test]
    fn with_spans_empty_vec_is_plain_mode() {
        let block = TextBlock::new("Hello", 0.0, 0.0).with_spans(vec![]);
        assert!(block.spans.is_empty());
        assert_eq!(block.content, "Hello");
    }

    #[test]
    fn color_to_rgba_normalizes_channels() {
        let c = Color::rgba(255, 128, 0, 64);
        let v = color_to_rgba(c);
        assert!((v[0] - 1.0).abs() < 1e-6);
        assert!((v[1] - 128.0 / 255.0).abs() < 1e-6);
        assert!((v[2] - 0.0).abs() < 1e-6);
        assert!((v[3] - 64.0 / 255.0).abs() < 1e-6);
    }

    #[test]
    fn with_color_f32_round_trips_hex_and_keeps_alpha() {
        // A hex colour survives the f32 round-trip exactly (rounding, not the
        // truncation `as u8` would do: 0xbf/255*255 can land just below 191).
        let block = TextBlock::new("x", 0.0, 0.0)
            .with_color_f32(crate::color::rgba8([0x3e, 0xbf, 0xc6], 0.5));
        assert_eq!(block.color, Color::rgba(0x3e, 0xbf, 0xc6, 128));
        // Out-of-range channels clamp instead of wrapping.
        let block = TextBlock::new("x", 0.0, 0.0).with_color_f32([1.5, -0.2, 0.5, 1.0]);
        assert_eq!(block.color, Color::rgba(255, 0, 128, 255));
    }

    #[test]
    fn field_reach_scales_with_font_size() {
        // Reach grows linearly with font size and is zero (clamped) for tiny fonts.
        let small = field_reach(8.0, 12.0, 40.0);
        let large = field_reach(40.0, 12.0, 40.0);
        assert!(large > small);
        // At 40px with px_range 12 / ref 40: 0.5*12*40/40 - 0.5 = 5.5 px.
        assert!((large - 5.5).abs() < 1e-4);
        // Never negative.
        assert_eq!(
            field_reach(0.5, 12.0, 40.0).max(0.0),
            field_reach(0.5, 12.0, 40.0)
        );
        assert!(field_reach(0.1, 12.0, 40.0) >= 0.0);
    }

    #[test]
    fn effect_builders_are_opt_in_and_set_fields() {
        let plain = TextBlock::new("x", 0.0, 0.0);
        assert!(plain.outline.is_none() && plain.shadow.is_none() && plain.glow.is_none());

        let styled = TextBlock::new("x", 0.0, 0.0)
            .with_outline(0, 0, 0, 255, 2.0)
            .with_shadow(10, 20, 30, 200, 1.0, 2.0, 1.5)
            .with_glow(80, 180, 255, 255, 3.0);
        let o = styled.outline.unwrap();
        assert_eq!(o.width_px, 2.0);
        let s = styled.shadow.unwrap();
        assert_eq!(s.offset, [1.0, 2.0]);
        assert_eq!(s.softness, 1.5);
        let g = styled.glow.unwrap();
        assert_eq!(g.radius_px, 3.0);
    }

    #[test]
    fn measures_text_with_glyphon_layout() {
        let mut measurer = TextMeasurer::new();
        let (hello_width, hello_height) = measurer.measure("Hello", 16.0, None);
        assert!(hello_width > 0.0);
        assert!(hello_height > 0.0);

        let font_size = 16.0;
        let (m_width, _) = measurer.measure("M", font_size, None);
        let approximate_width = "M".len() as f32 * font_size * 0.5;
        assert!((m_width - approximate_width).abs() > f32::EPSILON);
    }

    #[test]
    fn measure_with_max_width_wraps_to_multiple_lines() {
        let mut measurer = TextMeasurer::new();
        let long = "The quick brown fox jumps over the lazy dog repeatedly each morning.";
        let (_, h_unwrapped) = measurer.measure(long, 14.0, None);
        let (_, h_wrapped) = measurer.measure(long, 14.0, Some(80.0));
        assert!(h_wrapped > h_unwrapped);
    }

    /// Helper: number of laid-out lines = height / line_height (font_size*1.25).
    fn line_count(
        measurer: &mut TextMeasurer,
        text: &str,
        size: f32,
        w: f32,
        wrap: WrapMode,
    ) -> u32 {
        let (_, h) = measurer.measure_styled(
            text,
            size,
            Some(w),
            None,
            Weight::NORMAL,
            Style::Normal,
            wrap,
        );
        (h / (size * 1.25)).round() as u32
    }

    #[test]
    fn wrap_mode_controls_line_count() {
        let mut m = TextMeasurer::new();
        let size = 14.0;
        let w = 70.0;

        // A multi-word string narrower than its natural width: every wrapping
        // mode breaks it; `None` keeps it on one line. (Word- vs glyph-packing
        // line *counts* are font-dependent, so we don't compare those two here —
        // see the unbreakable-word case below for that distinction.)
        let words = "alpha beta gamma delta epsilon";
        assert_eq!(
            line_count(&mut m, words, size, w, WrapMode::None),
            1,
            "Wrap::None must stay on a single line",
        );
        assert!(
            line_count(&mut m, words, size, w, WrapMode::Word) > 1,
            "Word should wrap"
        );
        assert!(
            line_count(&mut m, words, size, w, WrapMode::WordOrGlyph) > 1,
            "WordOrGlyph should wrap",
        );
        assert!(
            line_count(&mut m, words, size, w, WrapMode::Glyph) > 1,
            "Glyph should wrap"
        );

        // A single word with no break opportunities: `Word` cannot break it (it
        // overflows on one line) while `Glyph`/`WordOrGlyph` break mid-word.
        // This is the font-independent Word-vs-Glyph distinction.
        let long_word = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz";
        assert_eq!(
            line_count(&mut m, long_word, size, w, WrapMode::Word),
            1,
            "Word wrap cannot split a single long word — it overflows on one line",
        );
        assert!(
            line_count(&mut m, long_word, size, w, WrapMode::Glyph) > 1,
            "Glyph wrap must break a long word across lines",
        );
        assert!(
            line_count(&mut m, long_word, size, w, WrapMode::WordOrGlyph) > 1,
            "WordOrGlyph falls back to glyph breaks for a too-long word",
        );
    }

    #[test]
    fn wrap_mode_default_is_word_or_glyph() {
        // The TextBlock default and the bare `measure` default must agree.
        assert_eq!(WrapMode::default(), WrapMode::WordOrGlyph);
        let block = TextBlock::new("x", 0.0, 0.0);
        assert_eq!(block.wrap, WrapMode::WordOrGlyph);
        let with = block.with_wrap(WrapMode::None);
        assert_eq!(with.wrap, WrapMode::None);

        // `measure` (no wrap arg) must match `measure_styled` with the default,
        // proving the convenience path forwards the same policy.
        let mut m = TextMeasurer::new();
        let text = "alpha beta gamma delta epsilon";
        let bare = m.measure(text, 14.0, Some(70.0));
        let styled = m.measure_styled(
            text,
            14.0,
            Some(70.0),
            None,
            Weight::NORMAL,
            Style::Normal,
            WrapMode::default(),
        );
        assert_eq!(bare, styled);
    }

    #[test]
    fn a_block_is_measured_at_its_own_line_height() {
        let mut measurer = TextMeasurer::new();
        let block = TextBlock::new("one two three four five six", 0.0, 0.0)
            .with_size(14.0)
            .with_max_width(60.0);
        let (_, default_h) = measurer.measure_block(&block);
        let lines = (default_h / (14.0 * LINE_HEIGHT_RATIO)).round();
        assert!(lines >= 3.0, "wraps to several lines: {lines}");
        let (_, loose_h) = measurer.measure_block(&block.clone().with_line_height(22.0));
        assert!(
            (loose_h - lines * 22.0).abs() < 0.01,
            "{lines} lines of 22px, got {loose_h}"
        );
    }

    #[test]
    fn a_block_of_spans_measures_as_the_text_it_draws() {
        let mut measurer = TextMeasurer::new();
        let plain = TextBlock::new("Applies to leviticus, kept there", 0.0, 0.0)
            .with_size(14.0)
            .with_max_width(90.0);
        let spans = TextBlock::new("", 0.0, 0.0)
            .with_size(14.0)
            .with_max_width(90.0)
            .with_spans(vec![
                TextSpan {
                    text: "Applies to ".into(),
                    ..TextSpan::default()
                },
                TextSpan {
                    text: "leviticus".into(),
                    color: Some([1.0, 1.0, 1.0, 1.0]),
                    ..TextSpan::default()
                },
                TextSpan {
                    text: ", kept there".into(),
                    ..TextSpan::default()
                },
            ]);
        let measured = measurer.measure_block(&plain);
        assert!(
            measured.1 > 14.0 * LINE_HEIGHT_RATIO * 1.5,
            "precondition: it wraps"
        );
        assert_eq!(measurer.measure_block(&spans), measured);
        assert_eq!(
            measurer.measure_block_ink(&spans),
            measurer.measure_block_ink(&plain)
        );
    }

    #[test]
    fn measuring_text_and_measuring_its_block_share_one_layout() {
        let mut measurer = TextMeasurer::new();
        let start = layout_stats(&measurer);
        let text = measurer.measure("Shared layout", 16.0, Some(800.0));
        // A default block: 800px wide, default face, line height and wrap.
        let block =
            measurer.measure_block(&TextBlock::new("Shared layout", 5.0, 9.0).with_size(16.0));
        assert_eq!(text, block);
        let stats = layout_stats(&measurer);
        assert_eq!(
            (stats.shaped - start.shaped, stats.hits - start.hits),
            (1, 1)
        );
    }

    #[test]
    fn wrap_mode_is_part_of_measure_cache_key() {
        // Same content/metrics, different wrap → distinct cached results (None
        // stays one line, Glyph wraps), so the wrap must be in the key.
        let mut m = TextMeasurer::new();
        let text = "alpha beta gamma delta epsilon";
        let (_, h_none) = m.measure_styled(
            text,
            14.0,
            Some(70.0),
            None,
            Weight::NORMAL,
            Style::Normal,
            WrapMode::None,
        );
        let (_, h_glyph) = m.measure_styled(
            text,
            14.0,
            Some(70.0),
            None,
            Weight::NORMAL,
            Style::Normal,
            WrapMode::Glyph,
        );
        assert!(
            h_glyph > h_none,
            "distinct wrap modes must not collide in the cache"
        );
        // Re-measuring None still returns the one-line height (key really splits).
        let (_, h_none2) = m.measure_styled(
            text,
            14.0,
            Some(70.0),
            None,
            Weight::NORMAL,
            Style::Normal,
            WrapMode::None,
        );
        assert_eq!(h_none, h_none2);
    }

    // ---- caret layouts / caret helpers ----

    /// 16px text on 20px lines, `max_width` wide, wrapping by `wrap`.
    fn caret_spec(wrap: WrapMode, max_width: f32, direction: TextDirection) -> LayoutSpec<'static> {
        LayoutSpec {
            line_height: 20.0,
            wrap,
            direction,
            ..LayoutSpec::plain(16.0, Some(max_width))
        }
    }

    /// `text`'s carets as the shared font system keeps them with its layout
    /// under `spec` (CPU-only — no GPU needed).
    fn carets_of(spec: &LayoutSpec, text: &str) -> Vec<CaretPos> {
        shared_font_system()
            .lock()
            .unwrap()
            .caret_layout(spec, text)
            .to_vec()
    }

    /// `text`'s glyphs in visual order, as the shared font system keeps them
    /// with its layout under `spec`.
    fn visual_of(spec: &LayoutSpec, text: &str) -> Vec<VisualGlyph> {
        shared_font_system()
            .lock()
            .unwrap()
            .visual_layout(spec, text)
            .to_vec()
    }

    /// Lay out `text` `max_width` wide (no wrap unless `\n` with
    /// `WrapMode::None`) and return the caret entries.
    fn caret_layout(text: &str, wrap: WrapMode, max_width: f32) -> Vec<CaretPos> {
        carets_of(&caret_spec(wrap, max_width, TextDirection::Auto), text)
    }

    #[test]
    fn caret_layout_empty_text_has_single_origin_entry() {
        let layout = caret_layout("", WrapMode::None, 1000.0);
        assert_eq!(layout.len(), 1);
        assert_eq!(layout[0].byte, 0);
        assert_eq!(layout[0].x, 0.0);
        assert_eq!(layout[0].line, 0);
    }

    #[test]
    fn caret_layout_newline_splits_into_distinct_visual_lines() {
        // "ab\ncd": line 0 = "ab" (bytes 0,1,2), line 1 = "cd" (bytes 3,4,5).
        let layout = caret_layout("ab\ncd", WrapMode::None, 1000.0);
        let max_line = layout.iter().map(|p| p.line).max().unwrap();
        assert_eq!(max_line, 1, "two visual lines expected");

        // Line 1 must start at x=0 and at a byte after the newline (>=3).
        let line1: Vec<_> = layout.iter().filter(|p| p.line == 1).collect();
        assert!(!line1.is_empty());
        assert_eq!(line1[0].x, 0.0, "second line starts at x=0");
        assert!(
            line1[0].byte >= 3,
            "second line bytes are after the newline"
        );

        // Every byte index in the source is addressable, including the final one.
        assert!(layout.iter().any(|p| p.byte == "ab\ncd".len()));
        // line_top strictly increases between the two lines.
        let top0 = layout.iter().find(|p| p.line == 0).unwrap().line_top;
        let top1 = layout.iter().find(|p| p.line == 1).unwrap().line_top;
        assert!(top1 > top0, "second line sits below the first");
    }

    #[test]
    fn caret_layout_bytes_are_absolute_across_lines() {
        // The keystone correctness property: byte offsets on later lines are
        // absolute into the whole string, NOT relative to the buffer line.
        let text = "hello\nworld";
        let layout = caret_layout(text, WrapMode::None, 1000.0);
        // "world" starts at byte 6 (after "hello\n"). Some caret entry on line 1
        // must reference byte 6, and none may reference a byte < 6 there.
        let line1: Vec<_> = layout.iter().filter(|p| p.line == 1).collect();
        assert!(
            line1.iter().all(|p| p.byte >= 6),
            "line-1 bytes are absolute (>=6)"
        );
        assert!(
            line1.iter().any(|p| p.byte == 6),
            "line 1 begins at absolute byte 6"
        );
        assert!(layout.iter().any(|p| p.byte == text.len()));
    }

    #[test]
    fn caret_layout_blank_line_is_addressable() {
        // "a\n\nb": three buffer lines, the middle one empty. The blank middle
        // line must still get a caret entry at x=0.
        let layout = caret_layout("a\n\nb", WrapMode::None, 1000.0);
        let max_line = layout.iter().map(|p| p.line).max().unwrap();
        assert_eq!(max_line, 2, "three visual lines (incl. the empty middle)");
        let mid: Vec<_> = layout.iter().filter(|p| p.line == 1).collect();
        assert!(!mid.is_empty(), "blank middle line must be addressable");
        assert!(
            mid.iter().all(|p| p.x == 0.0),
            "blank line caret sits at x=0"
        );
        // The blank line's byte is the position just after the first '\n' (byte 2).
        assert!(mid.iter().any(|p| p.byte == 2));
    }

    #[test]
    fn caret_layout_long_line_wraps_into_multiple_lines() {
        // A long unbreakable run forces a glyph wrap at a narrow width → >1 line,
        // each line's carets x-monotonic increasing.
        let text = "abcdefghijklmnopqrstuvwxyz0123456789";
        let layout = caret_layout(text, WrapMode::WordOrGlyph, 60.0);
        let max_line = layout.iter().map(|p| p.line).max().unwrap();
        assert!(max_line >= 1, "narrow width must wrap the long run");
        // Within each visual line, x is non-decreasing.
        for line in 0..=max_line {
            let xs: Vec<f32> = layout
                .iter()
                .filter(|p| p.line == line)
                .map(|p| p.x)
                .collect();
            for w in xs.windows(2) {
                assert!(w[1] >= w[0] - 0.01, "x is monotonic within a line");
            }
        }
    }

    #[test]
    fn caret_for_byte_finds_exact_and_clamps() {
        let layout = caret_layout("ab\ncd", WrapMode::None, 1000.0);
        // Exact match for the first byte.
        assert_eq!(caret_for_byte(&layout, 0).byte, 0);
        // A byte past the end clamps to the last entry.
        let last = *layout.last().unwrap();
        assert_eq!(caret_for_byte(&layout, 9999).byte, last.byte);
    }

    #[test]
    fn byte_at_point_picks_line_by_y_then_nearest_x() {
        let text = "ab\ncd";
        let layout = caret_layout(text, WrapMode::None, 1000.0);
        let lh = layout[0].line_height;
        // A click well into the second line's y band, far left → its start byte.
        let y_line1 = layout.iter().find(|p| p.line == 1).unwrap().line_top + lh * 0.5;
        let b = byte_at_point(&layout, 0.0, y_line1);
        let line1_start = layout.iter().find(|p| p.line == 1).unwrap().byte;
        assert_eq!(
            b, line1_start,
            "click on line 1 left edge → line-1 start byte"
        );

        // A click above everything clamps to line 0.
        let b_top = byte_at_point(&layout, 0.0, -100.0);
        assert_eq!(caret_for_byte(&layout, b_top).line, 0);
        // A click far below clamps to the last line.
        let b_bot = byte_at_point(&layout, 1e6, 1e6);
        assert_eq!(caret_for_byte(&layout, b_bot).line, 1);
    }

    #[test]
    fn byte_on_adjacent_line_moves_with_sticky_column() {
        // Two lines of different content; moving down from line 0 at a desired x
        // lands on line 1, and moving up returns toward line 0.
        let text = "hello\nworld";
        let layout = caret_layout(text, WrapMode::None, 1000.0);
        // Start near the end of line 0 (byte 5 = the '\n' position, x≈line_w).
        let start = caret_for_byte(&layout, 5);
        let down = byte_on_adjacent_line(&layout, start.byte, 1, start.x);
        assert_eq!(
            caret_for_byte(&layout, down).line,
            1,
            "down moves to line 1"
        );
        // Moving up from there returns to line 0.
        let up = byte_on_adjacent_line(&layout, down, -1, start.x);
        assert_eq!(caret_for_byte(&layout, up).line, 0, "up returns to line 0");
        // At the top line, up is a no-op.
        let top = byte_on_adjacent_line(&layout, 0, -1, 0.0);
        assert_eq!(top, 0);
    }

    #[test]
    fn cache_returns_identical_results_on_repeat() {
        let mut measurer = TextMeasurer::new();
        let first = measurer.measure("Cached label", 16.0, None);
        // Second call must hit the cache and return the exact same dimensions.
        let second = measurer.measure("Cached label", 16.0, None);
        assert_eq!(first, second);
    }

    #[test]
    fn cache_keys_on_font_size_and_max_width() {
        let mut measurer = TextMeasurer::new();
        let small = measurer.measure("Hello", 12.0, None);
        let large = measurer.measure("Hello", 24.0, None);
        // Different font sizes are distinct cache entries with distinct metrics.
        assert!(large.0 > small.0);
        assert!(large.1 > small.1);
        // Re-measuring each still returns its own cached value.
        assert_eq!(measurer.measure("Hello", 12.0, None), small);
        assert_eq!(measurer.measure("Hello", 24.0, None), large);
    }

    #[test]
    fn positive_letter_spacing_changes_width_and_uses_distinct_cache_entry() {
        let mut measurer = TextMeasurer::new();
        let plain = TextBlock::new("Spacing", 0.0, 0.0).with_size(20.0);
        let spaced = plain.clone().with_letter_spacing(3.0);

        let plain_size = measurer.measure_block(&plain);
        assert_eq!(layout_stats(&measurer).layouts, 1);
        let spaced_size = measurer.measure_block(&spaced);
        assert_eq!(
            layout_stats(&measurer).layouts,
            2,
            "spacing must distinguish cache keys"
        );
        assert!(
            spaced_size.0 > plain_size.0,
            "positive spacing should widen text: plain={}, spaced={}",
            plain_size.0,
            spaced_size.0
        );
        assert_eq!(measurer.measure_block(&plain), plain_size);
        let stats = layout_stats(&measurer);
        assert_eq!(
            (stats.layouts, stats.hits),
            (2, 1),
            "repeat should hit plain cache entry"
        );
    }

    #[test]
    fn letter_spacing_is_in_pixels_at_any_font_size() {
        // cosmic-text takes letter spacing in em; the block's value is pixels,
        // so four glyphs with 2 px each widen by ~8 px whatever the size.
        let mut measurer = TextMeasurer::new();
        for size in [10.0, 20.0, 40.0] {
            let plain = TextBlock::new("abcd", 0.0, 0.0).with_size(size);
            let spaced = plain.clone().with_letter_spacing(2.0);
            let grown = measurer.measure_block(&spaced).0 - measurer.measure_block(&plain).0;
            assert!(
                (grown - 8.0).abs() < 1.0,
                "at {size} px, 2 px spacing over four glyphs grew the width by {grown}"
            );
        }
    }

    #[test]
    fn clear_cache_forces_remeasure_without_changing_result() {
        let mut measurer = TextMeasurer::new();
        let before = measurer.measure("Persistent", 18.0, None);
        measurer.clear_cache();
        let after = measurer.measure("Persistent", 18.0, None);
        assert_eq!(before, after);
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn bundled_sans_font_returns_family_name() {
        let fs = shared_font_system();
        let handle = super::register_bundled_fonts(&fs).expect("register bundled fonts");
        assert_eq!(handle.family(), "IBM Plex Sans");
    }

    #[test]
    fn font_systems_share_one_read_of_the_system_fonts() {
        let a = shared_font_system();
        let b = shared_font_system();
        let _measurer = TextMeasurer::new();
        assert_eq!(
            super::SYSTEM_FONT_SCANS.load(std::sync::atomic::Ordering::Relaxed),
            1
        );
        let faces = |fs: &super::FontSystemHandle| fs.lock().unwrap().db().len();
        // Both know every system face (plus the bundled ones).
        assert_eq!(faces(&a), faces(&b));
        assert!(faces(&a) >= super::system_font_db().1.len());
        // And none of them reopens its file to be read.
        assert!(
            super::system_font_db()
                .1
                .faces()
                .all(|face| !matches!(face.source, cosmic_text::fontdb::Source::File(_)))
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_font_loaded_into_one_font_system_is_not_seen_by_another() {
        let a = shared_font_system();
        let b = shared_font_system();
        let before = b.lock().unwrap().db().len();
        load_font_bytes(&a, super::IBM_PLEX_SANS_REGULAR_TTF).unwrap();
        assert_eq!(a.lock().unwrap().db().len(), before + 1);
        assert_eq!(b.lock().unwrap().db().len(), before);
    }

    #[test]
    fn load_font_bytes_rejects_garbage() {
        let fs = shared_font_system();
        assert!(load_font_bytes(&fs, &[0u8, 1, 2, 3, 4, 5, 6, 7]).is_err());
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn loaded_font_is_actually_selected_during_shaping() {
        // The real proof that `with_font` works: shape a string selecting the
        // loaded family and confirm cosmic-text resolved glyphs to *that* face.
        let fs = shared_font_system();
        let handle = super::register_bundled_fonts(&fs).unwrap();
        let mut shared = fs.lock().unwrap();
        let guard = shared.font_system();
        let mut buffer = Buffer::new(guard, Metrics::new(20.0, 25.0));
        buffer.set_text(
            "Ag",
            &Attrs::new().family(Family::Name(handle.family())),
            Shaping::Advanced,
            None,
        );
        buffer.shape_until_scroll(guard, false);
        let font_id = buffer.layout_runs().next().unwrap().glyphs[0].font_id;
        let info = guard.db().face(font_id).expect("resolved face exists");
        let family = info.families.first().map(|(n, _)| n.as_str()).unwrap_or("");
        assert_eq!(family, handle.family());
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn measure_with_font_is_cached_per_font() {
        // Default and explicit bundled-mono measurements live under distinct
        // cache keys and each round-trips.
        let fs = shared_font_system();
        let mono = super::bundled_mono_font(&fs).unwrap();
        let mut measurer = TextMeasurer::with_font_system(fs);
        let default = measurer.measure("Hello world", 16.0, None);
        let mono_measure = measurer.measure_with_font("Hello world", 16.0, None, Some(&mono));
        assert!(default.0 > 0.0 && mono_measure.0 > 0.0);
        // Re-measuring each returns its own cached value.
        assert_eq!(measurer.measure("Hello world", 16.0, None), default);
        assert_eq!(
            measurer.measure_with_font("Hello world", 16.0, None, Some(&mono)),
            mono_measure
        );
    }

    #[test]
    fn font_and_align_defaults_and_builders() {
        let plain = TextBlock::new("x", 0.0, 0.0);
        assert!(plain.font.is_none());
        assert_eq!(plain.align, TextAlign::Start);

        let styled = TextBlock::new("x", 0.0, 0.0)
            .with_font(FontHandle("IBM Plex Sans".into()))
            .with_align(TextAlign::Center);
        assert_eq!(styled.font.as_ref().unwrap().family(), "IBM Plex Sans");
        assert_eq!(styled.align, TextAlign::Center);
    }

    // ---- RTL / bidi display knobs ----

    #[test]
    fn direction_prefix_emits_the_right_bidi_mark() {
        assert_eq!(direction_prefix(TextDirection::Auto), "");
        assert_eq!(direction_prefix(TextDirection::Ltr), "\u{200E}"); // LRM
        assert_eq!(direction_prefix(TextDirection::Rtl), "\u{200F}"); // RLM
    }

    #[test]
    fn cosmic_align_maps_logical_and_absolute_variants() {
        use cosmic_text::Align as CA;
        // Start is cosmic-text's direction-relative default → no override.
        assert!(cosmic_align(TextAlign::Start).is_none());
        assert!(matches!(cosmic_align(TextAlign::Center), Some(CA::Center)));
        assert!(matches!(cosmic_align(TextAlign::End), Some(CA::End)));
        assert!(matches!(cosmic_align(TextAlign::Left), Some(CA::Left)));
        assert!(matches!(cosmic_align(TextAlign::Right), Some(CA::Right)));
    }

    #[test]
    fn direction_and_align_defaults_and_builders() {
        let plain = TextBlock::new("x", 0.0, 0.0);
        assert_eq!(
            plain.align,
            TextAlign::Start,
            "default align is reading-start"
        );
        assert_eq!(
            plain.direction,
            TextDirection::Auto,
            "default direction is auto"
        );

        let forced = TextBlock::new("x", 0.0, 0.0)
            .with_direction(TextDirection::Rtl)
            .with_align(TextAlign::End);
        assert_eq!(forced.direction, TextDirection::Rtl);
        assert_eq!(forced.align, TextAlign::End);
    }

    #[test]
    fn forced_rtl_right_flushes_neutral_content() {
        // A forced-RTL base direction makes a line flush to the right edge (cosmic
        // lays an RTL paragraph out from `line_width`), so even Latin content is
        // pushed rightward versus the LTR default. Mirrors the renderer's
        // prefix mechanism.
        let fs = shared_font_system();
        let mut shared = fs.lock().unwrap();
        let guard = shared.font_system();
        let leftmost = |guard: &mut cosmic_text::FontSystem, prefix: &str| -> f32 {
            let mut buffer = Buffer::new(guard, Metrics::new(16.0, 20.0));
            buffer.set_size(Some(400.0), None);
            buffer.set_text(
                &format!("{prefix}short"),
                &Attrs::new().family(Family::SansSerif),
                Shaping::Advanced,
                None,
            );
            buffer.shape_until_scroll(guard, false);
            // First glyph that carries ink (skip the zero-width mark at index 0).
            buffer
                .layout_runs()
                .next()
                .unwrap()
                .glyphs
                .iter()
                .map(|g| g.x)
                .fold(f32::MAX, f32::min)
        };
        let ltr = leftmost(guard, direction_prefix(TextDirection::Ltr));
        let rtl = leftmost(guard, direction_prefix(TextDirection::Rtl));
        assert!(
            rtl > ltr + 100.0,
            "forced RTL should right-flush: rtl {rtl} vs ltr {ltr}"
        );
    }

    // ---- Bidi editing primitives (pure, synthetic glyphs) ----

    /// A synthetic bidi line: logical "ab" (LTR) followed by "גד" (RTL, 2-byte
    /// chars). Visually: a@0 b@10 then the RTL run reversed — ד@20 ג@30 — each 10px.
    /// Byte layout: a=0..1, b=1..2, ג=2..4, ד=4..6.
    fn bidi_line() -> Vec<VisualGlyph> {
        let vg = |byte_start, byte_end, x, rtl| VisualGlyph {
            byte_start,
            byte_end,
            x,
            w: 10.0,
            line: 0,
            line_top: 0.0,
            line_height: 20.0,
            rtl,
        };
        vec![
            vg(0, 1, 0.0, false),  // a
            vg(1, 2, 10.0, false), // b
            vg(4, 6, 20.0, true),  // ד (logical-last, visually-left of the RTL run)
            vg(2, 4, 30.0, true),  // ג
        ]
    }

    #[test]
    fn selection_rects_split_across_a_bidi_boundary() {
        // Selecting logical [1,4) covers b (LTR, x 10..20) and ג (RTL, x 30..40),
        // skipping ד (x 20..30) which is outside the range → two disjoint rects.
        let rects = selection_rects(&bidi_line(), 1, 4);
        assert_eq!(
            rects.len(),
            2,
            "bidi-straddling selection is two visual spans"
        );
        let mut xs: Vec<f32> = rects.iter().map(|r| r.x).collect();
        xs.sort_by(f32::total_cmp);
        assert!((xs[0] - 10.0).abs() < 0.6, "first span starts at b: {xs:?}");
        assert!(
            (xs[1] - 30.0).abs() < 0.6,
            "second span starts at ג: {xs:?}"
        );
    }

    #[test]
    fn selection_rects_contiguous_run_is_one_rect() {
        // Selecting just "ab" (logical 0..2) is one merged visual span [0,20].
        let rects = selection_rects(&bidi_line(), 0, 2);
        assert_eq!(rects.len(), 1);
        let r = rects[0];
        assert!(
            r.x.abs() < 0.6 && (r.w - 20.0).abs() < 0.6,
            "merged ab span: {r:?}"
        );
    }

    #[test]
    fn selection_rects_empty_when_degenerate() {
        assert!(
            selection_rects(&bidi_line(), 3, 3).is_empty(),
            "empty range"
        );
        assert!(selection_rects(&[], 0, 5).is_empty(), "no glyphs");
    }

    /// The byte one visual step from `byte`, with no stop to start from.
    fn step(line: &[VisualGlyph], byte: usize, dir: i32) -> usize {
        visual_caret_neighbor(line, byte, dir, None).0
    }

    #[test]
    fn visual_caret_moves_left_to_right_on_screen() {
        let line = bidi_line();
        // LTR portion: stepping right increases byte (0→1→2 at x 0,10,20).
        assert_eq!(step(&line, 0, 1), 1, "a→b");
        assert_eq!(step(&line, 1, 1), 2, "b→ab/RTL seam");
        // RTL interior: stepping right *decreases* logical byte (visual right in an
        // RTL run is logically backward): ד-left=6 → ג-left=4.
        assert_eq!(step(&line, 6, 1), 4, "ד→ג moving right");
        // Leftward is the mirror.
        assert_eq!(step(&line, 1, -1), 0, "b→a moving left");
    }

    #[test]
    fn visual_caret_pure_ltr_is_logical() {
        let vg = |byte_start, byte_end, x| VisualGlyph {
            byte_start,
            byte_end,
            x,
            w: 10.0,
            line: 0,
            line_top: 0.0,
            line_height: 20.0,
            rtl: false,
        };
        let line = vec![vg(0, 1, 0.0), vg(1, 2, 10.0), vg(2, 3, 20.0)]; // "abc"
        assert_eq!(step(&line, 0, 1), 1);
        assert_eq!(step(&line, 1, 1), 2);
        assert_eq!(step(&line, 2, -1), 1);
        // No-op at the visual extremes (single line, nowhere to wrap).
        assert_eq!(step(&line, 0, -1), 0);
        assert_eq!(step(&line, 3, 1), 3);
    }

    #[test]
    fn visual_layout_tags_bidi_levels() {
        // Real shaping of a Latin+Hebrew string: cosmic assigns bidi levels per
        // glyph regardless of whether a Hebrew face is installed, so the rtl flags
        // are deterministic. 'a' is LTR, the Hebrew letters are RTL.
        let glyphs = visual_of(
            &caret_spec(WrapMode::None, 400.0, TextDirection::Auto),
            "aאב",
        );
        assert!(!glyphs.is_empty(), "shaped some glyphs");
        assert!(glyphs.iter().any(|g| !g.rtl), "the Latin 'a' is LTR");
        assert!(glyphs.iter().any(|g| g.rtl), "the Hebrew letters are RTL");
        // Byte offsets stay within the source string (prefix-adjusted, here no prefix).
        assert!(glyphs.iter().all(|g| g.byte_end <= "aאב".len()));
    }

    #[test]
    fn visual_layout_strips_forced_direction_mark() {
        // Forcing a direction prepends a zero-width mark; it must not appear as a
        // glyph nor shift the reported byte offsets.
        let glyphs = visual_of(&caret_spec(WrapMode::None, 400.0, TextDirection::Rtl), "hi");
        assert!(
            glyphs.iter().all(|g| g.byte_end <= 2),
            "byte offsets map back to 'hi', not the prefixed string: {glyphs:?}"
        );
    }

    // `SelRect` is part of the public surface; touch it so the import is used in
    // builds that compile only a subset of tests.
    #[allow(dead_code)]
    fn _selrect_is_constructible() -> SelRect {
        SelRect {
            x: 0.0,
            y: 0.0,
            w: 0.0,
            h: 0.0,
        }
    }

    #[test]
    fn alignment_shifts_leftmost_glyph_within_max_width() {
        // Mirrors the renderer's shaping: a short line in a wide box
        // moves rightward under Center then Right. Asserting on cosmic-text's
        // per-glyph x (which the renderer adds to `block.x`) keeps this GPU-free.
        let fs = shared_font_system();
        let mut shared = fs.lock().unwrap();
        let guard = shared.font_system();
        let mut leftmost = |align: TextAlign| -> f32 {
            let mut buffer = Buffer::new(guard, Metrics::new(16.0, 20.0));
            buffer.set_size(Some(400.0), None);
            buffer.set_text(
                "short",
                &Attrs::new().family(Family::SansSerif),
                Shaping::Advanced,
                None,
            );
            if let Some(a) = cosmic_align(align) {
                for line in buffer.lines.iter_mut() {
                    line.set_align(Some(a));
                }
            }
            buffer.shape_until_scroll(guard, false);
            buffer.layout_runs().next().unwrap().glyphs[0].x
        };
        let left = leftmost(TextAlign::Left);
        let center = leftmost(TextAlign::Center);
        let right = leftmost(TextAlign::Right);
        assert!(center > left, "center {center} should exceed left {left}");
        assert!(
            right > center,
            "right {right} should exceed center {center}"
        );
    }

    #[test]
    fn with_ellipsis_is_opt_in() {
        assert!(!TextBlock::new("x", 0.0, 0.0).ellipsize);
        assert!(TextBlock::new("x", 0.0, 0.0).with_ellipsis().ellipsize);
    }

    #[test]
    fn a_clamped_block_measures_as_the_lines_it_shows() {
        let mut measurer = TextMeasurer::new();
        let text = "a paragraph long enough to wrap onto several lines at the \
                    narrow width this block is given, and then some more";
        let block = TextBlock::new(text, 0.0, 0.0)
            .with_size(14.0)
            .with_max_width(120.0);
        assert_eq!(block.max_lines, None, "unclamped by default");
        let whole = measurer.measure_block(&block);
        assert!(
            whole.1 > block.line_height * 2.5,
            "{whole:?} wraps past two lines"
        );
        let clamped = measurer.measure_block(&block.clone().with_max_lines(2));
        assert!(
            (clamped.1 - block.line_height * 2.0).abs() < 0.01,
            "{clamped:?}: two lines"
        );
        assert!(clamped.0 <= 120.0);
        let one = measurer.measure_block(&block.clone().with_max_lines(0));
        assert!(
            (one.1 - block.line_height).abs() < 0.01,
            "{one:?}: 0 is one line"
        );
    }

    #[test]
    fn weight_and_style_defaults_and_builders() {
        let plain = TextBlock::new("x", 0.0, 0.0);
        assert_eq!(plain.weight, Weight::NORMAL);
        assert_eq!(plain.style, Style::Normal);

        assert_eq!(TextBlock::new("x", 0.0, 0.0).bold().weight, Weight::BOLD);
        assert_eq!(TextBlock::new("x", 0.0, 0.0).italic().style, Style::Italic);
        assert_eq!(
            TextBlock::new("x", 0.0, 0.0)
                .with_weight(Weight(500))
                .weight,
            Weight(500)
        );
        assert_eq!(
            TextBlock::new("x", 0.0, 0.0)
                .with_style(Style::Oblique)
                .style,
            Style::Oblique
        );
    }

    #[test]
    fn with_font_opt_only_applies_some() {
        let none = TextBlock::new("x", 0.0, 0.0).with_font_opt(None);
        assert!(none.font.is_none());
        let some =
            TextBlock::new("x", 0.0, 0.0).with_font_opt(Some(FontHandle("IBM Plex Sans".into())));
        assert_eq!(some.font.as_ref().unwrap().family(), "IBM Plex Sans");
        // Some over an existing font replaces it; None leaves it untouched.
        let kept = TextBlock::new("x", 0.0, 0.0)
            .with_font(FontHandle("A".into()))
            .with_font_opt(None);
        assert_eq!(kept.font.as_ref().unwrap().family(), "A");
    }

    #[test]
    fn style_disc_is_stable() {
        assert_eq!(super::style_disc(Style::Normal), 0);
        assert_eq!(super::style_disc(Style::Italic), 1);
        assert_eq!(super::style_disc(Style::Oblique), 2);
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn bold_measures_wider_than_regular() {
        // The regular + bold IBM Plex Sans faces share one family; weight selects
        // between them at shape time. GPU-free — measurer only.
        let fs = shared_font_system();
        let regular = super::register_bundled_fonts(&fs).unwrap();
        let mut m = TextMeasurer::with_font_system(fs);
        let text = "The quick brown fox jumps";
        let (rw, _) = m.measure_styled(
            text,
            18.0,
            None,
            Some(&regular),
            Weight::NORMAL,
            Style::Normal,
            WrapMode::default(),
        );
        let (bw, _) = m.measure_styled(
            text,
            18.0,
            None,
            Some(&regular),
            Weight::BOLD,
            Style::Normal,
            WrapMode::default(),
        );
        assert!(rw > 0.0 && bw > 0.0);
        assert!(bw > rw, "bold width {bw} should exceed regular {rw}");
        // Distinct cache entries keyed by weight: re-measuring regular still
        // returns the regular width (proves weight is part of the key).
        let (rw2, _) = m.measure_styled(
            text,
            18.0,
            None,
            Some(&regular),
            Weight::NORMAL,
            Style::Normal,
            WrapMode::default(),
        );
        assert_eq!(rw2, rw);
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn bundled_font_is_default_sans_serif() {
        // `shared_font_system` registers bundled IBM Plex Sans and makes it the
        // default sans-serif, so `Family::SansSerif` resolves to that family.
        let fs = shared_font_system();
        let mut shared = fs.lock().unwrap();
        let guard = shared.font_system();

        let mut buffer = Buffer::new(guard, Metrics::new(18.0, 22.0));
        buffer.set_text(
            "Ag",
            &Attrs::new().family(Family::SansSerif),
            Shaping::Advanced,
            None,
        );
        buffer.shape_until_scroll(guard, false);
        let font_id = buffer.layout_runs().next().unwrap().glyphs[0].font_id;
        let fam = guard
            .db()
            .face(font_id)
            .and_then(|f| f.families.first().map(|(n, _)| n.clone()))
            .unwrap_or_default();
        assert_eq!(
            fam, "IBM Plex Sans",
            "default sans-serif should be the bundled Plex Sans family"
        );

        // Bold weight selects a heavier face from the same bundled family.
        let mut bold = Buffer::new(guard, Metrics::new(18.0, 22.0));
        bold.set_text(
            "Ag",
            &Attrs::new().family(Family::SansSerif).weight(Weight::BOLD),
            Shaping::Advanced,
            None,
        );
        bold.shape_until_scroll(guard, false);
        let bold_id = bold.layout_runs().next().unwrap().glyphs[0].font_id;
        let bold_weight = guard.db().face(bold_id).map(|f| f.weight.0).unwrap_or(0);
        assert!(
            bold_weight >= 600,
            "bold weight should select a bold face (>=600), got {bold_weight}"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn bundled_mono_font_loads_nothing_into_a_font_system_that_has_it() {
        let fs = shared_font_system();
        let faces = || fs.lock().unwrap().db().faces().count();
        let before = faces();
        for _ in 0..3 {
            assert_eq!(
                super::bundled_mono_font(&fs).unwrap().family(),
                super::BUNDLED_MONO_FAMILY
            );
        }
        assert_eq!(faces(), before);
        assert_eq!(
            crate::Theme::default().mono_font.unwrap().family(),
            super::BUNDLED_MONO_FAMILY
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn bundled_mono_font_selects_the_technical_companion_family() {
        let fs = shared_font_system();
        let mono = super::bundled_mono_font(&fs).expect("bundled mono is available");
        assert_eq!(mono.family(), "IBM Plex Mono");

        let mut shared = fs.lock().unwrap();
        let guard = shared.font_system();
        let mut buffer = Buffer::new(guard, Metrics::new(18.0, 22.0));
        buffer.set_text(
            "x=42",
            &Attrs::new().family(Family::Name(mono.family())),
            Shaping::Advanced,
            None,
        );
        buffer.shape_until_scroll(guard, false);
        let font_id = buffer.layout_runs().next().unwrap().glyphs[0].font_id;
        let face = guard.db().face(font_id).expect("resolved face exists");
        let family = face.families.first().map(|(name, _)| name.as_str());
        assert_eq!(family, Some("IBM Plex Mono"));
    }

    // ---- single-line caret layout ----

    /// One line of `text`, 800px wide.
    fn line_carets(text: &str) -> Vec<CaretPos> {
        caret_layout(text, WrapMode::None, 800.0)
    }

    #[test]
    fn single_line_carets_of_empty_text() {
        let carets = line_carets("");
        assert_eq!(carets.len(), 1, "{carets:?}");
        assert_eq!((carets[0].byte, carets[0].x), (0, 0.0));
    }

    #[test]
    fn single_line_carets_start_at_the_origin() {
        let first = line_carets("Hi")[0];
        assert_eq!((first.byte, first.x), (0, 0.0));
    }

    #[test]
    fn single_line_carets_end_at_the_text_end() {
        let text = "Hello";
        assert_eq!(line_carets(text).last().map(|c| c.byte), Some(text.len()));
    }

    #[test]
    fn single_line_carets_increase_monotonically() {
        let carets = line_carets("The quick brown fox");
        for pair in carets.windows(2) {
            assert!(pair[0].x <= pair[1].x, "x regressed: {pair:?}");
            assert!(pair[0].byte <= pair[1].byte, "byte regressed: {pair:?}");
        }
    }

    #[test]
    fn single_line_carets_end_at_the_measured_width() {
        let text = "Hello World";
        let font_size = 16.0;
        let final_x = line_carets(text).last().map_or(0.0, |c| c.x);
        let fs = shared_font_system();
        let mut shared = fs.lock().unwrap();
        let (total_w, _) = shape_layout(
            shared.font_system(),
            &LayoutSpec::plain(font_size, None),
            text,
        )
        .size;
        assert!(
            (final_x - total_w).abs() < 2.0,
            "final x {final_x} differs from measured width {total_w} by >2px"
        );
    }

    #[test]
    fn single_line_carets_stand_on_utf8_boundaries() {
        // "é" is 2 bytes (U+00E9), "あ" is 3 bytes (U+3042):
        //   "éXあ" → bytes: [0..2) = é, [2..3) = X, [3..6) = あ
        let bytes: Vec<usize> = line_carets("éXあ").iter().map(|c| c.byte).collect();
        assert_eq!(bytes, [0, 2, 3, 6]);
    }

    // ----- Shaped-text cache -----

    #[cfg(feature = "bundled-font")]
    /// The CPU half of a text renderer: all that drawing text needs before
    /// the GPU, so these tests need none.
    struct Prep {
        cpu: super::MsdfCpu,
        prepared: super::MsdfPrepared,
    }

    #[cfg(feature = "bundled-font")]
    impl Prep {
        /// The instances drawing `blocks` as one command uploads, placed as a
        /// new renderer places them.
        fn build_instances(&mut self, blocks: &[TextBlock]) -> Vec<MsdfInstance> {
            let grid = PixelGrid {
                snap: GlyphSnap::default(),
                scale: 1.0,
                view_origin: [0.0, 0.0],
                hint: true,
                target: None,
            };
            self.cpu.prepare_texts(
                &mut self.prepared,
                grid,
                blocks,
                std::iter::once(0..blocks.len() as u32),
            );
            self.prepared.text_instances.clone()
        }

        fn clear_shape_cache(&mut self) {
            self.cpu
                .font_system
                .lock()
                .expect("FontSystem poisoned")
                .clear_caches();
        }
    }

    #[cfg(feature = "bundled-font")]
    /// A text renderer's CPU half on a font system of its own, and a bundled
    /// Plex Sans handle.
    fn text_prep() -> (Prep, FontHandle) {
        let fs = shared_font_system();
        let font = super::register_bundled_fonts(&fs).expect("register bundled fonts");
        let prep = Prep {
            cpu: super::MsdfCpu::new(fs),
            prepared: super::MsdfPrepared::default(),
        };
        (prep, font)
    }

    #[cfg(feature = "bundled-font")]
    /// Layouts kept in the renderer's shared font system.
    fn cache_total(r: &Prep) -> usize {
        r.cpu.font_system.lock().unwrap().layout_stats().layouts
    }

    /// What a glyph uploads: one packed record, not six vertices.
    #[test]
    fn an_msdf_instance_is_64_bytes() {
        assert_eq!(std::mem::size_of::<super::MsdfInstance>(), 64);
    }

    #[cfg(feature = "bundled-font")]
    /// Reinterpret an instance slice as raw bytes, to compare instances bit
    /// for bit.
    fn vbytes(v: &[MsdfInstance]) -> &[u8] {
        bytemuck::cast_slice(v)
    }

    #[cfg(feature = "bundled-font")]
    fn label(text: &str, font: &FontHandle) -> TextBlock {
        TextBlock::new(text, 40.0, 40.0)
            .with_size(18.0)
            .with_font(font.clone())
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn shape_cache_reuses_layout_and_matches_cold() {
        let (mut r, font) = text_prep();
        let blocks = [label("Cached label", &font)];

        // Cold: shapes and records exactly one entry.
        let cold = r.build_instances(&blocks);
        assert_eq!(cache_total(&r), 1, "one shaping entry recorded");
        assert!(!cold.is_empty(), "non-empty glyph geometry");

        // Warm: served from the cache, byte-identical output, still one entry.
        let warm = r.build_instances(&blocks);
        assert_eq!(cache_total(&r), 1, "warm frame adds no new entries");
        assert_eq!(vbytes(&cold), vbytes(&warm), "cache must not change pixels");
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn moving_block_reuses_cache_and_shifts() {
        let (mut r, font) = text_prep();
        let a = r.build_instances(&[label("Move me", &font)]);
        let mut moved = label("Move me", &font);
        moved.x += 100.0;
        moved.y += 50.0;
        let b = r.build_instances(&[moved]);

        // Same key + content => still a single cache entry (a hit, not a re-shape).
        assert_eq!(cache_total(&r), 1, "moved block reuses the cached layout");
        assert_eq!(a.len(), b.len());
        for (va, vb) in a.iter().zip(b.iter()) {
            for (ca, cb) in va.corners().iter().zip(vb.corners()) {
                assert!((cb[0] - ca[0] - 100.0).abs() < 1e-3);
                assert!((cb[1] - ca[1] - 50.0).abs() < 1e-3);
            }
            // Everything but position is unchanged: compare uv + fill.
            assert_eq!(va.texels, vb.texels);
            assert_eq!(va.fill, vb.fill);
        }
    }

    /// 2,000 lines of 20px, and a 100px clip on lines 50 to 55.
    #[cfg(feature = "bundled-font")]
    fn long_block(font: &FontHandle, clip: crate::layout::Rect) -> TextBlock {
        let content = (0..2_000)
            .map(|i| format!("line {i}: the quick brown fox"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut block = TextBlock::new(content, 0.0, 0.0)
            .with_size(16.0)
            .with_max_width(800.0)
            .with_font(font.clone());
        block.clip = Some(clip);
        block
    }

    /// Each glyph quad's corners in `instances`.
    #[cfg(feature = "bundled-font")]
    fn quads(instances: &[MsdfInstance]) -> Vec<[[f32; 2]; 4]> {
        instances.iter().map(|quad| quad.corners()).collect()
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_long_block_clipped_to_a_screenful_places_a_screenful() {
        let (mut r, font) = text_prep();
        let clip = crate::layout::Rect::new(0.0, 1_000.0, 800.0, 100.0);
        let all = r.build_instances(&[long_block(
            &font,
            crate::layout::Rect::new(0.0, 0.0, 800.0, 1e6),
        )]);
        let shown = r.build_instances(&[long_block(&font, clip)]);
        assert!(!shown.is_empty());
        assert!(
            shown.len() * 100 < all.len(),
            "{} instances of {}",
            shown.len(),
            all.len()
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_clipped_block_keeps_every_glyph_its_clip_shows() {
        let (mut r, font) = text_prep();
        let clip = crate::layout::Rect::new(30.0, 1_003.0, 120.0, 90.0);
        let all = quads(&r.build_instances(&[long_block(
            &font,
            crate::layout::Rect::new(0.0, 0.0, 800.0, 1e6),
        )]));
        let shown = quads(&r.build_instances(&[long_block(&font, clip)]));
        let in_clip: Vec<_> = all
            .iter()
            .filter(|quad| {
                let xs = quad.iter().map(|p| p[0]);
                let ys = quad.iter().map(|p| p[1]);
                let (left, right) = (
                    xs.clone().fold(f32::MAX, f32::min),
                    xs.fold(f32::MIN, f32::max),
                );
                let (top, bottom) = (
                    ys.clone().fold(f32::MAX, f32::min),
                    ys.fold(f32::MIN, f32::max),
                );
                right > clip.x
                    && left < clip.x + clip.width
                    && bottom > clip.y
                    && top < clip.y + clip.height
            })
            .collect();
        assert!(
            in_clip.len() > 20,
            "the clip shows some text: {}",
            in_clip.len()
        );
        for quad in in_clip {
            assert!(shown.contains(quad), "a glyph in the clip went: {quad:?}");
        }
        assert!(
            shown.len() * 50 < all.len(),
            "and the rest did: {}",
            shown.len()
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn distinct_attributes_create_distinct_entries() {
        let (mut r, font) = text_prep();
        // Each variant differs in exactly one keyed attribute, so each is a miss.
        let base = label("Same", &font);
        let mut bigger = label("Same", &font);
        bigger.font_size = 24.0;
        let mut narrower = label("Same", &font);
        narrower.max_width = 20.0;
        let mut centered = label("Same", &font);
        centered.align = TextAlign::Center;
        let mut clipped_ellipsis = label("Same", &font);
        clipped_ellipsis.ellipsize = true;
        let other_content = label("Different", &font);
        let default_font = label("Same", &font).with_max_width(800.0);
        let mut default_font = default_font;
        default_font.font = None; // None vs Noto => different family hash
        let bold_variant = label("Same", &font).bold();
        let italic_variant = label("Same", &font).italic();

        r.build_instances(&[
            base,
            bigger,
            narrower,
            centered,
            clipped_ellipsis,
            other_content,
            default_font,
            bold_variant,
            italic_variant,
        ]);
        // The ellipsized label also keeps itself unwrapped, which its cut is
        // read from (and its measure).
        assert_eq!(
            cache_total(&r),
            10,
            "each distinct (content|size|width|align|ellipsize|font|weight|style) is its own entry"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn direction_is_part_of_the_shape_cache_key() {
        let (mut r, font) = text_prep();
        // Same content/metrics, three base directions → three distinct entries.
        let auto = label("dir", &font);
        let ltr = label("dir", &font).with_direction(TextDirection::Ltr);
        let rtl = label("dir", &font).with_direction(TextDirection::Rtl);
        r.build_instances(&[auto, ltr, rtl]);
        assert_eq!(
            cache_total(&r),
            3,
            "each base direction caches and shapes independently"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn span_colours_survive_the_direction_prefix() {
        let (mut r, font) = text_prep();
        // A two-span string: the direction prefix shifts cosmic's byte offsets,
        // but `byte_start` is corrected back so per-span colour resolution is
        // unaffected. The set of emitted fills must match between Auto and Rtl.
        let spans = vec![
            TextSpan {
                text: "AB".into(),
                color: Some(red()),
                underline: Underline::None,
            },
            TextSpan {
                text: "cd".into(),
                color: Some(blue()),
                underline: Underline::None,
            },
        ];
        let auto = label("ABcd", &font).with_spans(spans.clone());
        let rtl = label("ABcd", &font)
            .with_spans(spans)
            .with_direction(TextDirection::Rtl);
        let va = r.build_instances(&[auto]);
        let vb = r.build_instances(&[rtl]);

        let fills = |v: &[MsdfInstance]| -> std::collections::BTreeSet<[u8; 4]> {
            v.iter().map(|x| x.fill).collect()
        };
        let fa = fills(&va);
        assert!(
            fa.contains(&srgb8(red())) && fa.contains(&srgb8(blue())),
            "both span colours present in the LTR baseline"
        );
        assert_eq!(
            fa,
            fills(&vb),
            "forcing RTL must not corrupt per-span colour mapping"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_block_measured_for_layout_is_drawn_without_shaping_it_again() {
        let (mut r, font) = text_prep();
        let mut measurer =
            TextMeasurer::with_font_system(std::sync::Arc::clone(&r.cpu.font_system));
        let block = label("Measured, then drawn", &font)
            .with_max_width(90.0)
            .with_align(TextAlign::Center);
        let start = layout_stats(&measurer);
        let size = measurer.measure_block(&block);
        assert!(size.1 > block.line_height, "wraps: {size:?}");
        let measured = layout_stats(&measurer);
        assert_eq!(
            (measured.shaped - start.shaped, measured.hits - start.hits),
            (1, 0)
        );

        let verts = r.build_instances(std::slice::from_ref(&block));
        assert!(!verts.is_empty());
        let drawn = layout_stats(&measurer);
        assert_eq!(
            (drawn.shaped - start.shaped, drawn.hits - start.hits),
            (1, 1),
            "the renderer used the measured layout"
        );

        // And it draws exactly what shaping it afresh draws.
        r.clear_shape_cache();
        assert_eq!(vbytes(&verts), vbytes(&r.build_instances(&[block])));
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn clear_shape_cache_forces_reshape_with_identical_result() {
        let (mut r, font) = text_prep();
        let blocks = [label("Reshape", &font)];
        let before = r.build_instances(&blocks);
        assert_eq!(cache_total(&r), 1);

        r.clear_shape_cache();
        assert_eq!(cache_total(&r), 0, "clear empties the cache");

        let after = r.build_instances(&blocks);
        assert_eq!(cache_total(&r), 1, "re-shaped and re-cached");
        assert_eq!(vbytes(&before), vbytes(&after), "re-shape is identical");
    }

    // ---- per-glyph byte mapping (style ranges / syntax highlighting) ----

    /// A glyph's `byte_start` must address the **whole block content**, not its
    /// buffer line. cosmic-text reports `glyph.start` relative to the original
    /// text *line*, so the horizontal shaping path must rebase it by the line's
    /// starting byte — exactly what the caret layouts and the vertical shaping
    /// branch already do. Without the rebase, every
    /// line after the first resolves style ranges against earlier lines' bytes
    /// and syntax highlighting drifts off the text it describes.
    #[cfg(feature = "bundled-font")]
    #[test]
    fn style_ranges_map_to_the_correct_glyphs_across_lines() {
        let (mut r, font) = text_prep();
        // Two lines; the second starts at byte 4 ("RED\n"). Only the first
        // line's bytes carry a style range, so only "RED" may render red. The
        // block colour is white — any red on line 2 is the bug.
        let content = "RED\nBLUE";
        let red = [1.0, 0.0, 0.0, 1.0];
        let block = label(content, &font)
            .with_wrap(WrapMode::None)
            .with_style_ranges(vec![TextStyleRange {
                range: 0..3,
                color: Some(red),
                underline: Underline::None,
            }]);
        let verts = r.build_instances(&[block]);

        // Fills are the last back-to-front sweep, one instance per glyph.
        // With the line-rebase fix exactly "RED" (3 glyphs) is red; the bug
        // mapped "BLUE"'s line-relative bytes (0..3) into the same range and
        // turned B/L/U red too (6 red quads).
        let red_quads: Vec<_> = verts.iter().filter(|q| q.fill == srgb8(red)).collect();
        assert_eq!(
            red_quads.len(),
            3,
            "only the 3 glyphs of the styled range may resolve to the range colour"
        );
        let first_line_bottom = 40.0 + 18.0 * super::LINE_HEIGHT_RATIO; // block.y + one line box
        for quad in &red_quads {
            let y = quad.corners()[0][1];
            assert!(
                y < first_line_bottom,
                "red glyph quad at y={y} is below the first line — \
                 style bytes leaked across lines"
            );
        }
    }

    /// Same mapping with an explicit base direction: the 3-byte zero-width LRM
    /// sits once at the head of the shaped string. Line bases are computed over
    /// the *shaped* text (mark included), and the prefix is subtracted once from
    /// the absolute byte — so line 2's glyphs must land on caller bytes 8.. and
    /// stay white; the styled range still colours only line 1's "RED".
    #[cfg(feature = "bundled-font")]
    #[test]
    fn style_ranges_stay_aligned_with_a_direction_prefix() {
        let (mut r, font) = text_prep();
        let content = "RED\nBLUE";
        let red = [1.0, 0.0, 0.0, 1.0];
        let block = label(content, &font)
            .with_wrap(WrapMode::None)
            .with_direction(TextDirection::Ltr)
            .with_style_ranges(vec![TextStyleRange {
                range: 0..3,
                color: Some(red),
                underline: Underline::None,
            }]);
        let verts = r.build_instances(&[block]);
        assert_eq!(verts.iter().filter(|q| q.fill == srgb8(red)).count(), 3);
    }

    /// Soft-wrap mapping: a narrow `max_width` splits "REDBLUE" into several
    /// visual rows of the *same* buffer line. Every row's glyphs must keep
    /// addressing their true content bytes — the styled "RED" prefix stays red
    /// and the rest falls back to the block colour, never the reverse.
    #[cfg(feature = "bundled-font")]
    #[test]
    fn style_ranges_survive_soft_wrapping() {
        let (mut r, font) = text_prep();
        // Wide-ish glyphs at 18px: force a wrap after ~3 glyphs.
        let content = "REDBLUE";
        let red = [1.0, 0.0, 0.0, 1.0];
        let block = label(content, &font)
            .with_max_width(40.0)
            .with_style_ranges(vec![TextStyleRange {
                range: 0..3,
                color: Some(red),
                underline: Underline::None,
            }]);
        let verts = r.build_instances(&[block]);
        let quads: Vec<_> = verts.iter().collect();
        assert!(quads.len() >= 7, "every letter produced a quad");
        // The red ones are exactly the 3 "R E D" glyphs, and they sit on the
        // top row (smallest y).
        let mut reds: Vec<[f32; 2]> = quads
            .iter()
            .filter(|q| q.fill == srgb8(red))
            .map(|q| q.corners()[0])
            .collect();
        reds.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[0].total_cmp(&b[0])));
        assert_eq!(reds.len(), 3);
        let top_y = quads
            .iter()
            .map(|q| q.corners()[0][1])
            .fold(f32::MAX, f32::min);
        for p in &reds {
            assert!(
                (p[1] - top_y).abs() < 1.0,
                "red quad at {:?} left the top row — wrap rows mis-resolve ranges",
                p
            );
        }
    }

    // ---- optical vertical centring metrics ----

    #[test]
    fn has_lowercase_detects_case() {
        assert!(has_lowercase("Apply"));
        assert!(has_lowercase("a"));
        // No lowercase letters: all-caps, digits, symbols, and (case-less) CJK.
        assert!(!has_lowercase("OK"));
        assert!(!has_lowercase("100%"));
        assert!(!has_lowercase(""));
        assert!(!has_lowercase("漢字"));
    }

    #[test]
    fn vmetrics_default_font_in_plausible_ranges() {
        let mut m = TextMeasurer::new();
        let v = m.vmetrics(None, Weight::NORMAL, Style::Normal);
        // IBM Plex Sans stays in these broad optical-centering-safe ranges.
        assert!(
            v.baseline_ratio > 0.9 && v.baseline_ratio < 1.1,
            "baseline {v:?}"
        );
        assert!(v.x_ratio > 0.4 && v.x_ratio < 0.65, "x-height {v:?}");
        assert!(v.cap_ratio > 0.6 && v.cap_ratio < 0.85, "cap {v:?}");
        // The lowercase body is shorter than the caps.
        assert!(
            v.x_ratio < v.cap_ratio,
            "x-height must be below cap height {v:?}"
        );
        // CJK centre sits above the baseline. It is either measured from a real
        // CJK face (a touch above the cap-band centre) or, with no CJK font
        // installed, falls back exactly to the cap-band centre.
        assert!(
            v.cjk_center_ratio > 0.2 && v.cjk_center_ratio < 0.6,
            "cjk {v:?}"
        );
        // CJK baseline is at least as far down as the roman one (CJK rides taller).
        assert!(
            v.cjk_baseline_ratio >= v.baseline_ratio - 0.05,
            "cjk baseline {v:?}"
        );
    }

    #[test]
    fn has_cjk_detects_ideographs() {
        assert!(has_cjk("中"));
        assert!(has_cjk("こんにちは"));
        assert!(has_cjk("한글"));
        assert!(has_cjk("Tab 中")); // mixed
        assert!(!has_cjk("Apply"));
        assert!(!has_cjk("OK"));
        assert!(!has_cjk("100%"));
        assert!(!has_cjk(""));
    }

    #[test]
    fn visual_center_picks_band_by_script_then_case() {
        let mut m = TextMeasurer::new();
        let v = m.vmetrics(None, Weight::NORMAL, Style::Normal);
        // Roman: centre measured down from block top on the roman baseline.
        assert_eq!(
            v.visual_center_ratio("Apply"),
            v.baseline_ratio - v.x_ratio / 2.0
        );
        assert_eq!(
            v.visual_center_ratio("OK"),
            v.baseline_ratio - v.cap_ratio / 2.0
        );
        // CJK wins over case and uses its OWN baseline, not the roman one.
        let cjk_center = v.cjk_baseline_ratio - v.cjk_center_ratio;
        assert_eq!(v.visual_center_ratio("中"), cjk_center);
        assert_eq!(v.visual_center_ratio("Tab 中"), cjk_center);
    }

    #[test]
    fn vmetrics_is_deterministic_across_calls() {
        let mut m = TextMeasurer::new();
        let a = m.vmetrics(None, Weight::NORMAL, Style::Normal);
        let b = m.vmetrics(None, Weight::NORMAL, Style::Normal); // cache hit
        assert_eq!(a, b);
    }

    #[test]
    fn band_ratio_picks_band_by_case() {
        let mut m = TextMeasurer::new();
        let v = m.vmetrics(None, Weight::NORMAL, Style::Normal);
        // Lowercase present → x-height band; absent → cap-height band.
        assert_eq!(v.band_ratio(true), v.x_ratio);
        assert_eq!(v.band_ratio(false), v.cap_ratio);
        assert_eq!(v.band_ratio(has_lowercase("Apply")), v.x_ratio);
        assert_eq!(v.band_ratio(has_lowercase("OK")), v.cap_ratio);
    }

    // ---- Ink band ----

    #[cfg(feature = "bundled-font")]
    #[test]
    fn ink_band_sits_inside_the_line_box() {
        let mut m = TextMeasurer::new();
        let block = TextBlock::new("Medium", 0.0, 0.0).with_size(16.0);
        let (_, line_h) = m.measure_block(&block);
        let (top, bottom) = m.measure_block_ink(&block).expect("glyphs ink");
        assert!(
            top > 0.0 && bottom < line_h,
            "ink {top}..{bottom} should sit strictly inside the {line_h}px line box"
        );
        // Leading above the ascent is what makes the line box taller than the
        // ink, and it is exactly what `vcentered_text_y` compensates for.
        assert!(
            bottom - top < line_h,
            "ink height {} should be under the line box {line_h}",
            bottom - top
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_descender_reaches_below_a_baseline_only_glyph() {
        let mut m = TextMeasurer::new();
        let no_desc = TextBlock::new("mow", 0.0, 0.0).with_size(16.0);
        let desc = TextBlock::new("mop", 0.0, 0.0).with_size(16.0);
        let (_, b_no) = m.measure_block_ink(&no_desc).expect("inks");
        let (_, b_yes) = m.measure_block_ink(&desc).expect("inks");
        assert!(
            b_yes > b_no,
            "the 'p' descender should extend the band: {b_no} vs {b_yes}"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn an_ascender_reaches_above_an_x_height_glyph() {
        let mut m = TextMeasurer::new();
        let low = TextBlock::new("nom", 0.0, 0.0).with_size(16.0);
        let tall = TextBlock::new("nomd", 0.0, 0.0).with_size(16.0);
        let (t_low, _) = m.measure_block_ink(&low).expect("inks");
        let (t_tall, _) = m.measure_block_ink(&tall).expect("inks");
        assert!(
            t_tall < t_low,
            "the 'd' ascender should raise the band top: {t_low} vs {t_tall}"
        );
    }

    #[test]
    fn text_without_outlines_inks_nothing() {
        let mut m = TextMeasurer::new();
        assert_eq!(
            m.measure_block_ink(&TextBlock::new("", 0.0, 0.0).with_size(16.0)),
            None
        );
        assert_eq!(
            m.measure_block_ink(&TextBlock::new("   ", 0.0, 0.0).with_size(16.0)),
            None,
            "spaces have no outline, so there is no ink band to report"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn ink_band_scales_with_font_size() {
        let mut m = TextMeasurer::new();
        let small = m
            .measure_block_ink(&TextBlock::new("Medium", 0.0, 0.0).with_size(10.0))
            .expect("inks");
        let large = m
            .measure_block_ink(&TextBlock::new("Medium", 0.0, 0.0).with_size(20.0))
            .expect("inks");
        let ratio = (large.1 - large.0) / (small.1 - small.0);
        assert!(
            (ratio - 2.0).abs() < 0.05,
            "doubling the font size should double the ink height (got {ratio}x)"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn a_wrapped_block_inks_across_every_line() {
        let mut m = TextMeasurer::new();
        let one = TextBlock::new("Medium", 0.0, 0.0).with_size(16.0);
        let mut two = TextBlock::new("Medium medium", 0.0, 0.0).with_size(16.0);
        two.max_width = 50.0; // forces a wrap
        let (_, h_two) = m.measure_block(&two);
        assert!(h_two > m.measure_block(&one).1, "precondition: it wrapped");
        let single = m.measure_block_ink(&one).expect("inks");
        let wrapped = m.measure_block_ink(&two).expect("inks");
        assert!(
            wrapped.1 - wrapped.0 > single.1 - single.0,
            "a wrapped block's ink must span its lines: {single:?} vs {wrapped:?}"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn ink_band_is_cached_per_key() {
        let mut m = TextMeasurer::new();
        let block = TextBlock::new("Medium", 0.0, 0.0).with_size(16.0);
        let a = m.measure_block_ink(&block);
        let b = m.measure_block_ink(&block); // cache hit
        assert_eq!(a, b);
        // A different size is a different key, so it must re-measure, not reuse.
        let bigger = TextBlock::new("Medium", 0.0, 0.0).with_size(32.0);
        assert_ne!(a, m.measure_block_ink(&bigger));
    }

    #[test]
    fn embox_fallback_matches_line_box_centring() {
        // When a font lacks cap/x metrics, `resolve_vmetrics` stores the em-box
        // equivalent so optical centring degrades to `vcentered_line_y`. Construct
        // that fallback explicitly and verify the identity holds.
        let baseline_ratio = 1.013_f32;
        let embox = 2.0 * (baseline_ratio - LINE_HEIGHT_RATIO / 2.0);
        let v = FontVMetrics {
            baseline_ratio,
            x_ratio: embox,
            cap_ratio: embox,
            cjk_baseline_ratio: baseline_ratio,
            cjk_center_ratio: embox / 2.0,
        };
        let (top, height, fs) = (10.0_f32, 40.0_f32, 16.0_f32);
        // Optical y using the (fallback) band.
        let optical = top + height / 2.0 - fs * v.visual_center_ratio("Apply");
        let line_box = vcentered_line_y(top, height, fs);
        assert!(
            (optical - line_box).abs() < 1e-4,
            "optical {optical} vs line-box {line_box}"
        );
    }

    // ---- Vertical (stacked) text ----

    #[test]
    fn vertical_stack_string_one_cluster_per_line() {
        // Three kana → three lines joined by '\n', clusters intact and in order.
        assert_eq!(vertical_stack_string("あいう"), "あ\nい\nう");
        // Empty stays empty; a single cluster has no separator.
        assert_eq!(vertical_stack_string(""), "");
        assert_eq!(vertical_stack_string("あ"), "あ");
    }

    #[test]
    fn vertical_stack_string_keeps_grapheme_clusters_intact() {
        // A base + combining dakuten is one grapheme cluster — it must NOT be split
        // across rows (no newline injected between base and mark).
        let combining = "\u{304B}\u{3099}"; // か + combining ゛ = が
        assert_eq!(vertical_stack_string(combining), combining);
        // A ZWJ emoji sequence (family) is a single cluster too.
        let family = "\u{1F468}\u{200D}\u{1F469}\u{200D}\u{1F467}";
        assert_eq!(vertical_stack_string(family), family);
        // Mixed: each of two clusters on its own line, the combining one whole.
        assert_eq!(
            vertical_stack_string(&format!("{combining}A")),
            format!("{combining}\nA")
        );
    }

    #[test]
    fn vertical_measure_is_tall_and_narrow() {
        // The vertical column of N clusters is ~N rows tall and one glyph wide —
        // the transpose of the same string measured horizontally (wide and short).
        let mut m = TextMeasurer::new();
        let text = "あいうえお"; // 5 clusters
        let (vw, vh) = m.measure_vertical(text, 24.0);
        let (hw, hh) = m.measure(text, 24.0, None);

        assert!(
            vh > vw,
            "vertical column should be taller than wide: {vw}x{vh}"
        );
        assert!(
            hw > hh,
            "horizontal run should be wider than tall: {hw}x{hh}"
        );
        // Stacked height ≈ 5 rows; clearly taller than the single-line height.
        assert!(
            vh > hh * 4.0,
            "5-cluster column ({vh}) should dwarf one line ({hh})"
        );
        // Column width ≈ one glyph: far narrower than the 5-glyph horizontal run.
        assert!(
            vw < hw * 0.5,
            "column width ({vw}) should be a fraction of the run width ({hw})"
        );
    }

    #[test]
    fn vertical_measure_height_scales_with_cluster_count() {
        // Each extra cluster adds one row of `line_height` (= size * ratio).
        let mut m = TextMeasurer::new();
        let (_, h3) = m.measure_vertical("あいう", 20.0);
        let (_, h6) = m.measure_vertical("あいうえおか", 20.0);
        let row = 20.0 * LINE_HEIGHT_RATIO;
        assert!(
            (h6 - h3 - 3.0 * row).abs() < row * 0.5,
            "doubling 3→6 clusters should add ~3 rows ({row} each): {h3} -> {h6}"
        );
    }

    #[test]
    fn vertical_and_horizontal_measure_cache_independently() {
        // The orientation is part of the measure cache key, so the two never
        // collide on the same (text, size).
        let mut m = TextMeasurer::new();
        let v = m.measure_vertical("漢字", 18.0);
        let h = m.measure("漢字", 18.0, None);
        assert_ne!(v, h, "vertical and horizontal dims must differ for CJK");
        // Re-measuring returns the cached value unchanged.
        assert_eq!(m.measure_vertical("漢字", 18.0), v);
        assert_eq!(m.measure("漢字", 18.0, None), h);
    }

    // GPU-gated: exercise the real `build_vertices` vertical layout via the shape
    // cache (stacking, in-column centering, and the byte→content offset map).

    /// Pull the cached `ShapedGlyph`s for a block's content, sorted by `rel_y`
    /// then `rel_x` (visual top→bottom, left→right within a row).
    #[cfg(feature = "bundled-font")]
    fn cached_vertical_glyphs(r: &Prep, content: &str) -> Vec<(f32, f32, u32)> {
        let shared = r.cpu.font_system.lock().unwrap();
        let mut out: Vec<(f32, f32, u32)> = shared
            .kept_layouts(content)
            .flat_map(|layout| layout.glyphs.iter())
            .map(|g| (g.rel_x, g.rel_y, g.byte_start))
            .collect();
        out.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.total_cmp(&b.0)));
        out
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn vertical_stacks_glyphs_top_to_bottom() {
        let (mut r, font) = text_prep();
        let content = "あいう";
        let block = TextBlock::new(content, 0.0, 0.0)
            .with_size(24.0)
            .with_font(font)
            .with_vertical();
        r.build_instances(&[block]);

        let glyphs = cached_vertical_glyphs(&r, content);
        assert_eq!(glyphs.len(), 3, "three kana → three glyphs");
        // Strictly descending rows.
        assert!(glyphs[0].1 < glyphs[1].1 && glyphs[1].1 < glyphs[2].1);
        // Byte offsets map back to the caller's content (3-byte kana: 0,3,6) —
        // guards the `glyph.start - run.line_i` correction.
        assert_eq!(glyphs[0].2, 0);
        assert_eq!(glyphs[1].2, 3);
        assert_eq!(glyphs[2].2, 6);
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn vertical_centers_narrow_glyph_in_column() {
        let (mut r, font) = text_prep();
        // A wide full-width kanji over a thin Latin 'l': the narrow row gets pushed
        // right so it centers under the wide one (manual in-column centering).
        let content = "漢l";
        let block = TextBlock::new(content, 0.0, 0.0)
            .with_size(28.0)
            .with_font(font)
            .with_vertical();
        r.build_instances(&[block]);

        let glyphs = cached_vertical_glyphs(&r, content);
        assert_eq!(glyphs.len(), 2);
        let (wide_x, _, _) = glyphs[0]; // top row = 漢
        let (thin_x, _, _) = glyphs[1]; // bottom row = l
        assert!(
            thin_x > wide_x,
            "narrow glyph ({thin_x}) should be centered right of the wide one ({wide_x})"
        );
    }

    #[cfg(feature = "bundled-font")]
    #[test]
    fn vertical_align_center_offsets_column_within_max_width() {
        let (mut r, font) = text_prep();
        // Full-width kana (equal advance) so per-row centering is zero — any x
        // offset is purely the column being centred within `max_width`.
        let content = "あいう";
        let max_width = 120.0;
        let block = TextBlock::new(content, 0.0, 0.0)
            .with_size(24.0)
            .with_font(font)
            .with_max_width(max_width)
            .with_align(TextAlign::Center)
            .with_vertical();
        r.build_instances(&[block]);

        let glyphs = cached_vertical_glyphs(&r, content);
        assert_eq!(glyphs.len(), 3);
        let min_x = glyphs.iter().fold(f32::MAX, |m, g| m.min(g.0));
        let max_x = glyphs.iter().fold(0.0f32, |m, g| m.max(g.0));
        // Clearly inset from the left (a left-flushed column starts at ~0) and
        // still within the box — i.e. the column sits centred, not flush-left.
        assert!(
            (30.0..70.0).contains(&min_x),
            "centred column should be inset ~half the slack from the left (min_x={min_x})"
        );
        assert!(
            max_x < max_width,
            "column stays within max_width (max_x={max_x})"
        );
    }

    #[test]
    fn line_starts_follow_every_line_break_cosmic_text_knows() {
        assert_eq!(line_starts(""), [0]);
        assert_eq!(line_starts("ab"), [0]);
        assert_eq!(line_starts("ab\n"), [0, 3]);
        assert_eq!(line_starts("a\r\nb"), [0, 3]);
        assert_eq!(line_starts("a\rb\n\rc"), [0, 2, 5]);
        assert_eq!(line_starts("a\n\nb"), [0, 2, 3]);
    }

    #[test]
    fn caret_and_visual_layouts_place_bytes_after_a_lone_cr_on_the_next_line() {
        let text = "a\rb";
        let spec = caret_spec(WrapMode::None, 400.0, TextDirection::default());
        let carets = carets_of(&spec, text);
        let b = carets.iter().find(|c| c.line == 1).expect("a second line");
        assert_eq!(b.byte, 2, "{carets:?}");
        let visual = visual_of(&spec, text);
        let b = visual.iter().find(|g| g.line == 1).expect("a second line");
        assert_eq!(b.byte_start..b.byte_end, 2..3, "{visual:?}");
    }
}

#[cfg(all(test, feature = "phosphor-icons"))]
mod icon_tests {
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
            include_bytes!("../assets/fonts/ibm-plex/IBMPlexSans-Regular.ttf"),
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
}

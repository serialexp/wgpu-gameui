//! The font system and the faces in it, and how a paragraph is set: alignment,
//! wrapping and direction.

use super::*;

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
pub(super) fn system_font_db() -> &'static (String, fontdb::Database) {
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
pub(super) static SYSTEM_FONT_SCANS: AtomicUsize = AtomicUsize::new(0);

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
pub(super) const IBM_PLEX_SANS_REGULAR_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-Regular.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_BOLD_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-Bold.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_ITALIC_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-Italic.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_SANS_BOLD_ITALIC_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexSans-BoldItalic.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_REGULAR_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexMono-Regular.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_BOLD_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexMono-Bold.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_ITALIC_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexMono-Italic.ttf");
#[cfg(feature = "bundled-font")]
const IBM_PLEX_MONO_BOLD_ITALIC_TTF: &[u8] =
    include_bytes!("../../assets/fonts/ibm-plex/IBMPlexMono-BoldItalic.ttf");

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

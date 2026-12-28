//! Text input widget with selection, cursor navigation, and clipboard support.

use std::borrow::Cow;
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::Arc;

use crate::InputState;
use crate::StyleKey;
use crate::TextUnit;
use crate::layout::Rect;
use crate::text::{
    CaretPos, TextSpan, Underline, VisualGlyph, WrapMode, caret_for_byte, on_line, selection_rects,
    visual_caret_neighbor, visual_caret_pos, visual_hit,
};
#[cfg(feature = "syntax-highlighting")]
use crate::{SyntaxHighlighting, TextStyleRange};
#[cfg(feature = "syntax-highlighting")]
use tree_sitter_highlight::Highlighter;

use super::field_paragraphs::{FieldParagraphs, FieldText, Shown};
use super::text_history::{Caret, Edit, EditKind, TextHistory};
use super::{DrawContext, DrawList, FocusId};

/// Write over `text`'s bytes in place, then empty it, so a secret it held
/// is not left in the freed memory.
pub(crate) fn overwrite(text: &mut String) {
    let len = text.len();
    text.clear();
    // Within the capacity the text already has, so the same bytes.
    text.extend(std::iter::repeat_n('\0', len));
    std::hint::black_box(text.as_str());
    text.clear();
}

/// Shared clipboard reader used by retained text editors.
pub type ClipboardGet = Rc<RefCell<dyn FnMut() -> String>>;
/// Shared clipboard writer used by retained text editors.
pub type ClipboardSet = Rc<RefCell<dyn FnMut(String)>>;

/// Width of the text caret, in pixels. It is drawn right of its position, so a
/// single-line field scrolls this much further to keep it inside the box.
const CARET_WIDTH: f32 = 1.5;

/// Snap a byte index to the nearest char boundary at or below it, clamped to
/// `s.len()`. Guards the `value[..cursor]` slice in [`compose_preedit`] against
/// a `cursor_pos` that lands inside a multi-byte UTF-8 sequence.
fn floor_char_boundary(s: &str, mut idx: usize) -> usize {
    if idx >= s.len() {
        return s.len();
    }
    while idx > 0 && !s.is_char_boundary(idx) {
        idx -= 1;
    }
    idx
}

/// Build the inline-composition display for a focused field that is composing
/// an IME preedit.
///
/// Returns `(spans, caret_byte_in_display)` where:
/// - `spans` = the before / preedit / after runs of the display
///   `value[..cursor] + preedit + value[cursor..]`, with empty before/after
///   segments omitted so we never emit zero-length spans. Only the preedit span
///   carries `underline` (and `color: None`, so it inherits the block's normal
///   colour — the standard IME convention of normal-coloured underlined text).
/// - `caret_byte_in_display` = `cursor + (preedit_cursor.start | preedit.len())`,
///   i.e. the caret sits inside the preedit where the IME asked, or at its end.
///
/// `cursor_pos` is clamped and snapped to a char boundary; `preedit_cursor`'s
/// start is likewise snapped to a preedit char boundary.
fn compose_preedit(
    value: &str,
    cursor_pos: usize,
    preedit: &str,
    preedit_cursor: Option<[usize; 2]>,
) -> (Vec<TextSpan>, usize) {
    let cursor = floor_char_boundary(value, cursor_pos);
    let before = &value[..cursor];
    let after = &value[cursor..];

    let mut spans = Vec::with_capacity(3);
    if !before.is_empty() {
        spans.push(TextSpan {
            text: before.to_string(),
            color: None,
            underline: Underline::None,
        });
    }
    spans.push(TextSpan {
        text: preedit.to_string(),
        color: None,
        // The preedit underline tracks the field's text colour.
        underline: Underline::Inherit,
    });
    if !after.is_empty() {
        spans.push(TextSpan {
            text: after.to_string(),
            color: None,
            underline: Underline::None,
        });
    }

    // Caret within the preedit: the IME's cursor start, snapped to a boundary,
    // else the preedit end. Display-space byte = cursor + that offset.
    let ime_caret = preedit_cursor
        .map(|[start, _]| floor_char_boundary(preedit, start))
        .unwrap_or(preedit.len());
    let caret_byte = cursor + ime_caret;

    (spans, caret_byte)
}

/// The style ranges of `ranges` (sorted and not overlapping, as highlighting
/// makes them) that fall within `within`, cut to it and counted from its
/// start: what a paragraph drawn on its own is coloured with.
#[cfg(feature = "syntax-highlighting")]
fn ranges_within(ranges: &[TextStyleRange], within: std::ops::Range<usize>) -> Vec<TextStyleRange> {
    let first = ranges.partition_point(|r| r.range.end <= within.start);
    ranges[first..]
        .iter()
        .take_while(|r| r.range.start < within.end)
        .map(|r| TextStyleRange {
            range: r.range.start.max(within.start) - within.start
                ..r.range.end.min(within.end) - within.start,
            ..r.clone()
        })
        .collect()
}

/// The `(first_byte, last_byte)` byte range of a specific visual `line`.
fn line_byte_range(layout: &[CaretPos], line: usize) -> (usize, usize) {
    let mut lo = usize::MAX;
    let mut hi = 0usize;
    for p in on_line(layout, line, |p| p.line) {
        lo = lo.min(p.byte);
        hi = hi.max(p.byte);
    }
    if lo == usize::MAX { (0, 0) } else { (lo, hi) }
}

/// The caret x on visual `line` at (or just after) `byte`, falling back to the
/// last caret x on that line.
fn line_x_for_byte(layout: &[CaretPos], line: usize, byte: usize) -> f32 {
    let mut last = 0.0;
    for p in on_line(layout, line, |p| p.line) {
        if p.byte >= byte {
            return p.x;
        }
        last = p.x;
    }
    last
}

/// Where a multiline field's caret stood, and in how tall a box: when any of
/// it changes (a move, an edit, a new wrap, a resize) the field scrolls to
/// the caret again. Its height is taken within its paragraph, so paragraphs
/// above measured late (by a wheel scroll past them) don't count as a move.
#[derive(Clone, Copy, Debug, PartialEq)]
struct CaretMark {
    cursor: usize,
    selection: Option<usize>,
    len: usize,
    segment: usize,
    top_in_segment: f32,
    height: f32,
    inner_h: f32,
}

/// A text input widget with selection, cursor navigation, and optional clipboard integration.
///
/// Supports:
/// - Click-to-position the cursor
/// - Shift+click to extend selection
/// - Arrow keys (Left/Right) to move cursor
/// - Shift+Left/Shift+Right to extend selection
/// - Home/End to jump to start/end
/// - Ctrl+A to select all
/// - Backspace/Delete (selection-aware)
/// - Selection highlight rendering
/// - The mouse wheel, over a multiline field
///
/// # Clipboard
///
/// To enable Ctrl+X/C/V, set the [`set_clipboard_get`](Self::set_clipboard_get)
/// and [`set_clipboard_set`](Self::set_clipboard_set) closures (e.g. wrapping
/// `arboard`).
pub struct TextInput {
    /// Left edge of the field, in pixels.
    pub x: f32,
    /// Top edge of the field, in pixels.
    pub y: f32,
    /// Width of the field, in pixels.
    pub width: f32,
    /// Height of the field, in pixels.
    pub height: f32,
    /// Current text contents (real plaintext, even when masked).
    pub value: String,
    /// Greyed-out prompt shown when `value` is empty.
    pub placeholder: String,
    /// Byte index of the text cursor (insertion point) within `value`.
    pub cursor_pos: usize,
    /// When set, the text between `selection_start` and `cursor_pos` is selected.
    /// `None` means no active selection.
    pub selection_start: Option<usize>,
    /// Multi-line (textarea) mode: `Enter` inserts a newline, the value wraps to
    /// the field width, Up/Down navigate lines, and the field clips + autoscrolls
    /// vertically to keep the caret visible. Single-line (`false`) is unchanged.
    pub multiline: bool,
    /// Vertical scroll offset in pixels (multiline only), for reading: worked
    /// out each frame from where the field keeps its scroll, the paragraph at
    /// the top and how far into it. The wheel over the field moves that;
    /// [`draw`](Self::draw) brings the caret line back inside the box
    /// whenever the caret moves or the text changes.
    pub scroll_offset: f32,
    /// The paragraph at the top of a multi-line field and how far into it the
    /// box starts. Kept by paragraph rather than in pixels so a paragraph
    /// above, measured late, doesn't move what is shown.
    scroll_anchor: (usize, f32),
    /// A multi-line field's paragraphs, laid out only when drawn or asked
    /// about (`docs/design/paragraph-text-layout.md`).
    paragraphs: FieldParagraphs,

    /// Horizontal scroll offset in pixels (single-line only). Maintained by
    /// [`draw`](Self::draw) so long values keep the caret inside the field.
    pub horizontal_scroll_offset: f32,
    /// Selection anchor captured when a primary-button drag begins. This is kept
    /// separately from `selection_start` so dragging back to the anchor and then
    /// past it continues to extend the same selection.
    drag_selection_anchor: Option<usize>,
    /// What a double or triple click selected, and so what a drag after it
    /// grows by. `None` for a single click: the drag selects characters.
    drag_unit: Option<(TextUnit, std::ops::Range<usize>)>,
    /// Sticky horizontal column (pixels) for Up/Down navigation. Seeded from the
    /// caret's x on the first vertical move and cleared by any horizontal
    /// move/edit, so a run of Up/Down keeps the original column.
    desired_caret_x: Option<f32>,
    /// Where the caret stood when the multiline field last scrolled to it.
    /// The field scrolls to the caret only when this changes, so a wheel
    /// scroll away from a caret that stays put is kept. `None` while unfocused.
    caret_followed: Option<CaretMark>,
    /// The caret's byte and the x of the stop it stands at, in the display's
    /// visual layout, as the click or Left/Right that put it there found them:
    /// at a direction boundary a byte has two stops (the end of one run, the
    /// start of the other), and the byte alone doesn't say which. Kept for
    /// that byte only; any other caret is drawn at its leftmost stop.
    caret_at: Option<(usize, f32)>,
    /// Password masking: when `Some(ch)`, every value character is *displayed*
    /// (and measured) as `ch`, while `value` keeps the real plaintext. Masking
    /// implies single-line behaviour (a `multiline` flag is ignored while masked)
    /// and suppresses inline IME preedit so the composition can't leak. `None`
    /// renders normally. Set via [`password`](Self::password) /
    /// [`with_mask`](Self::with_mask).
    pub mask: Option<char>,
    /// Base paragraph direction for the field's content (default
    /// [`Auto`](crate::TextDirection::Auto)). Bidi reordering of mixed scripts is
    /// automatic regardless; this forces the base direction (and hence the
    /// reading-start alignment + caret home edge) for direction-neutral content.
    /// Set via [`with_direction`](Self::with_direction).
    pub direction: crate::TextDirection,
    /// The face the field's text is set in; `None` (the default) is the
    /// theme's [`font`](crate::Theme::font). A field for a command, a path or
    /// a handle takes the theme's [`mono_font`](crate::Theme::mono_font). Set
    /// via [`with_font`](Self::with_font).
    pub font: Option<crate::FontHandle>,
    /// Paint the field's own input well (the default). A widget that paints
    /// its own frame around the field, like the
    /// [`SearchField`](super::SearchField)'s round well, turns this off.
    pub well: bool,
    /// Paint the well's error border and ring: the value was rejected. Set
    /// via [`with_invalid`](Self::with_invalid).
    pub invalid: bool,
    /// Left and right text insets in pixels, replacing the theme's
    /// [`StyleKey::WellPadX`] on those two sides, for fields with something
    /// beside the text (an icon, a key). `None` pads both sides evenly.
    pub insets: Option<[f32; 2]>,
    /// Clipboard getter — returns the current clipboard contents.
    clipboard_get: Option<ClipboardGet>,
    /// Clipboard setter — writes text to the clipboard.
    clipboard_set: Option<ClipboardSet>,
    /// The edits Undo and Redo walk. A masked field keeps none, so what it
    /// holds is not copied there; text set from outside
    /// ([`set_value`](Self::set_value), [`clear`](Self::clear)) forgets them.
    history: TextHistory,
    /// Optional language and palette for multiline source highlighting.
    #[cfg(feature = "syntax-highlighting")]
    syntax: Option<SyntaxHighlighting>,
    /// Value for which `syntax_ranges` was last built.
    #[cfg(feature = "syntax-highlighting")]
    syntax_cached_value: String,
    /// Cached byte-range styles; cheap `Arc` clone into each frame's TextBlock.
    #[cfg(feature = "syntax-highlighting")]
    syntax_ranges: std::sync::Arc<Vec<TextStyleRange>>,
    /// Reusable range storage and parser, used only when source changes.
    #[cfg(feature = "syntax-highlighting")]
    syntax_range_scratch: Vec<TextStyleRange>,
    #[cfg(feature = "syntax-highlighting")]
    syntax_highlighter: Highlighter,
    #[cfg(all(test, feature = "syntax-highlighting"))]
    syntax_rebuilds: usize,
}

impl Default for TextInput {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            width: 200.0,
            height: 24.0,
            value: String::new(),
            placeholder: String::new(),
            cursor_pos: 0,
            selection_start: None,
            multiline: false,
            scroll_offset: 0.0,
            scroll_anchor: (0, 0.0),
            paragraphs: FieldParagraphs::default(),
            horizontal_scroll_offset: 0.0,
            drag_selection_anchor: None,
            drag_unit: None,
            desired_caret_x: None,
            caret_followed: None,
            caret_at: None,
            mask: None,
            direction: crate::TextDirection::Auto,
            font: None,
            well: true,
            invalid: false,
            insets: None,
            clipboard_get: None,
            clipboard_set: None,
            history: TextHistory::default(),
            #[cfg(feature = "syntax-highlighting")]
            syntax: None,
            #[cfg(feature = "syntax-highlighting")]
            syntax_cached_value: String::new(),
            #[cfg(feature = "syntax-highlighting")]
            syntax_ranges: std::sync::Arc::new(Vec::new()),
            #[cfg(feature = "syntax-highlighting")]
            syntax_range_scratch: Vec::new(),
            #[cfg(feature = "syntax-highlighting")]
            syntax_highlighter: Highlighter::new(),
            #[cfg(all(test, feature = "syntax-highlighting"))]
            syntax_rebuilds: 0,
        }
    }
}

impl TextInput {
    /// Create an empty single-line field at the given rect.
    pub fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            x,
            y,
            width,
            height,
            ..Self::default()
        }
    }

    /// Enable multi-line (textarea) mode. See [`multiline`](Self::multiline).
    pub fn with_multiline(mut self, multiline: bool) -> Self {
        self.multiline = multiline;
        self
    }

    /// Set the initial text, placing the caret at the end.
    pub fn with_value(mut self, value: impl Into<String>) -> Self {
        self.value = value.into();
        self.cursor_pos = self.value.len();
        self.history.forget();
        self
    }

    /// Replace the text from outside the editor, preserving the caret's byte
    /// offset where possible and snapping it backward to a UTF-8 boundary.
    /// Selection and drag/navigation state belong to the old text and are
    /// reset, and so is the undo history: it describes the old text.
    pub fn set_value(&mut self, value: &str) {
        self.history.forget();
        self.value.clear();
        self.value.push_str(value);
        self.cursor_pos = floor_char_boundary(&self.value, self.cursor_pos);
        self.selection_start = None;
        self.drag_selection_anchor = None;
        self.drag_unit = None;
        self.desired_caret_x = None;
    }

    /// Bring a multi-line field's paragraphs in step with `value`, keeping
    /// the scroll on the paragraph it was on wherever an edit moved it.
    fn sync_paragraphs(&mut self, field: FieldText<'_>) {
        if let Some(splice) = self.paragraphs.sync(&self.value, field) {
            self.scroll_anchor.0 = splice.index(self.scroll_anchor.0).0;
        }
        self.scroll_anchor.0 = self.scroll_anchor.0.min(self.paragraphs.len() - 1);
    }

    /// Where a multi-line field's box starts, from the top of its text.
    fn view_top(&self) -> f32 {
        self.paragraphs.top(self.scroll_anchor.0) + self.scroll_anchor.1
    }

    /// Scroll a multi-line field so its box starts `y` from the top of its
    /// text, kept as the paragraph there and how far into it.
    fn scroll_to(&mut self, y: f32) {
        let y = y.max(0.0);
        let segment = self.paragraphs.segment_at(y);
        self.scroll_anchor = (segment, y - self.paragraphs.top(segment));
    }

    /// Paint the field's own well (`true`, the default) or leave the frame to
    /// the caller. See [`well`](Self::well).
    pub fn with_well(mut self, well: bool) -> Self {
        self.well = well;
        self
    }

    /// Paint the well as rejected (error border and ring). See
    /// [`invalid`](Self::invalid).
    pub fn with_invalid(mut self, invalid: bool) -> Self {
        self.invalid = invalid;
        self
    }

    /// Set the text in `font`, or the theme's font for `None`. See
    /// [`font`](Self::font).
    pub fn with_font(mut self, font: Option<crate::FontHandle>) -> Self {
        self.font = font;
        self
    }

    /// Inset the text `left` and `right` px from the field's sides instead of
    /// the theme's well padding. See [`insets`](Self::insets).
    pub fn with_insets(mut self, left: f32, right: f32) -> Self {
        self.insets = Some([left, right]);
        self
    }

    /// Set the placeholder prompt shown while the field is empty.
    pub fn with_placeholder(mut self, placeholder: impl Into<String>) -> Self {
        self.placeholder = placeholder.into();
        self
    }

    /// Set or clear syntax highlighting. Changing the language or palette
    /// invalidates the retained byte-range cache; reusing the same configuration
    /// does not reparse.
    #[cfg(feature = "syntax-highlighting")]
    pub fn set_syntax_highlighting(&mut self, syntax: Option<SyntaxHighlighting>) {
        if self.syntax != syntax {
            self.syntax = syntax;
            self.syntax_cached_value.clear();
            self.syntax_ranges = std::sync::Arc::new(Vec::new());
        }
    }

    /// Builder form of [`set_syntax_highlighting`](Self::set_syntax_highlighting).
    #[cfg(feature = "syntax-highlighting")]
    pub fn with_syntax_highlighting(mut self, syntax: SyntaxHighlighting) -> Self {
        self.set_syntax_highlighting(Some(syntax));
        self
    }

    #[cfg(feature = "syntax-highlighting")]
    fn update_syntax_cache(&mut self) {
        let Some(syntax) = &self.syntax else {
            return;
        };
        if self.syntax_cached_value == self.value {
            return;
        }
        self.syntax_range_scratch.clear();
        syntax.highlight_into(
            &mut self.syntax_highlighter,
            &self.value,
            &mut self.syntax_range_scratch,
        );
        let fresh = std::mem::take(&mut self.syntax_range_scratch);
        let old = std::mem::replace(&mut self.syntax_ranges, std::sync::Arc::new(fresh));
        self.syntax_range_scratch = std::sync::Arc::try_unwrap(old).unwrap_or_default();
        self.syntax_cached_value.clear();
        self.syntax_cached_value.push_str(&self.value);
        #[cfg(test)]
        {
            self.syntax_rebuilds += 1;
        }
    }

    /// Make this a password field: characters are displayed as a bullet (`•`)
    /// while [`value`](Self::value) keeps the real text. See [`mask`](Self::mask).
    pub fn password(mut self) -> Self {
        self.mask = Some('•');
        self
    }

    /// Mask displayed characters with `ch` (e.g. `'*'`). See [`mask`](Self::mask).
    pub fn with_mask(mut self, ch: char) -> Self {
        self.mask = Some(ch);
        self
    }

    /// Force the base paragraph direction of the field's content. See
    /// [`direction`](Self::direction). Leaving this `Auto` still edits RTL text
    /// correctly (the base direction is auto-detected from the content); set it
    /// to pin the direction for neutral content or a consistently-RTL field.
    pub fn with_direction(mut self, direction: crate::TextDirection) -> Self {
        self.direction = direction;
        self
    }

    // ---- Masking (display vs. value) ----

    /// The string actually drawn and measured: the plaintext `value`, or — when
    /// masked — one mask glyph per value character. Placeholder text is never
    /// masked (it's handled separately at draw time).
    fn display_value(&self) -> Cow<'_, str> {
        match self.mask {
            Some(ch) => Cow::Owned(std::iter::repeat_n(ch, self.value.chars().count()).collect()),
            None => Cow::Borrowed(&self.value),
        }
    }

    /// Map a byte offset in `value` to the matching byte offset in the displayed
    /// (masked) string. Identity when unmasked. Relies on the 1:1 char mapping
    /// between value and mask glyphs.
    fn value_to_display_byte(&self, byte: usize) -> usize {
        match self.mask {
            None => byte,
            Some(ch) => {
                let clamped = byte.min(self.value.len());
                self.value[..clamped].chars().count() * ch.len_utf8()
            }
        }
    }

    /// Inverse of [`value_to_display_byte`](Self::value_to_display_byte): map a
    /// byte offset in the displayed string back to a `value` byte offset.
    fn display_to_value_byte(&self, display_byte: usize) -> usize {
        match self.mask {
            None => display_byte,
            Some(ch) => {
                let char_index = display_byte / ch.len_utf8();
                self.value
                    .char_indices()
                    .nth(char_index)
                    .map(|(i, _)| i)
                    .unwrap_or(self.value.len())
            }
        }
    }

    /// The value byte of the character under `local`, the pointer relative to
    /// the text's origin: what a double or triple click picks its word or
    /// paragraph around.
    /// Multiline picks from its paragraphs, laid out as `field`; single-line
    /// from `pick_vis`, the display's glyphs in visual order.
    fn byte_under(
        &mut self,
        list: &mut DrawList,
        field: FieldText<'_>,
        pick_vis: &[VisualGlyph],
        multiline: bool,
        local: [f32; 2],
    ) -> usize {
        if multiline {
            let y = local[1] + self.view_top();
            self.paragraphs.byte_under(list, field, local[0], y)
        } else {
            let x = local[0] + self.horizontal_scroll_offset;
            self.display_to_value_byte(visual_hit(pick_vis, x).map_or(0, |hit| hit.under))
        }
    }

    /// Set the clipboard getter closure (e.g. `|| arboard::Clipboard::new().unwrap().get_text().unwrap_or_default()`).
    pub fn set_clipboard_get(&mut self, f: impl FnMut() -> String + 'static) {
        self.clipboard_get = Some(Rc::new(RefCell::new(f)));
    }

    /// Share a clipboard getter across retained text fields.
    pub fn set_shared_clipboard_get(&mut self, f: ClipboardGet) {
        self.clipboard_get = Some(f);
    }

    /// Set the clipboard setter closure (e.g. `|t| { let _ = arboard::Clipboard::new().unwrap().set_text(t); }`).
    pub fn set_clipboard_set(&mut self, f: impl FnMut(String) + 'static) {
        self.clipboard_set = Some(Rc::new(RefCell::new(f)));
    }

    /// Share a clipboard setter across retained text fields.
    pub fn set_shared_clipboard_set(&mut self, f: ClipboardSet) {
        self.clipboard_set = Some(f);
    }

    // ---- Selection helpers ----

    /// The byte range of the current selection `(start, end)` with start <= end.
    /// Returns `None` when there is no selection.
    pub fn selection_range(&self) -> Option<(usize, usize)> {
        self.selection_start.map(|s| {
            if s <= self.cursor_pos {
                (s, self.cursor_pos)
            } else {
                (self.cursor_pos, s)
            }
        })
    }

    /// Return the selected text, if any.
    pub fn selected_text(&self) -> Option<&str> {
        self.selection_range()
            .map(|(start, end)| &self.value[start..end])
    }

    /// The text changed under the pointer: a drag's anchor and a double-click's
    /// word are byte offsets into the text they were taken from, so they end
    /// here. Kept past an edit, a hold would select past the end of the text.
    fn forget_drag(&mut self) {
        self.drag_selection_anchor = None;
        self.drag_unit = None;
    }

    /// Where the caret stands and what is selected, as the history keeps it.
    fn caret(&self) -> Caret {
        Caret {
            cursor: self.cursor_pos,
            selection: self.selection_start,
        }
    }

    /// Replace `range` of the text with `text`, leaving the caret after it,
    /// and note it in the history as a `kind` of edit. Every edit the field
    /// makes comes through here, so every one can be undone.
    fn splice(&mut self, range: std::ops::Range<usize>, text: &str, kind: EditKind) {
        let before = self.caret();
        let removed = self
            .mask
            .is_none()
            .then(|| self.value[range.clone()].to_owned());
        self.forget_drag();
        self.value.replace_range(range.clone(), text);
        self.cursor_pos = range.start + text.len();
        self.selection_start = None;
        if let Some(removed) = removed {
            self.history.record(Edit {
                start: range.start,
                removed: &removed,
                inserted: text,
                before,
                after: self.caret(),
                kind,
            });
        }
    }

    /// Put `text` in place of the selection, or at the caret when nothing is
    /// selected.
    fn replace_selection(&mut self, text: &str, kind: EditKind) {
        let (start, end) = self
            .selection_range()
            .unwrap_or((self.cursor_pos, self.cursor_pos));
        self.splice(start..end, text, kind);
    }

    /// Delete the current selection, if any, and return the deleted text.
    /// Returns `None` if there was no selection.
    pub fn delete_selection(&mut self) -> Option<String> {
        self.delete_selection_as(EditKind::Deleting)
    }

    /// [`delete_selection`](Self::delete_selection), noted in the history as
    /// a `kind` of edit.
    fn delete_selection_as(&mut self, kind: EditKind) -> Option<String> {
        let (start, end) = self.selection_range()?;
        let deleted = self.value[start..end].to_string();
        self.splice(start..end, "", kind);
        Some(deleted)
    }

    /// Delete one character before the cursor (Backspace), or the selection if active.
    fn delete_before_cursor(&mut self) {
        if self.selection_start.is_some() {
            self.delete_selection();
        } else if self.cursor_pos > 0 {
            let prev = self.value[..self.cursor_pos]
                .char_indices()
                .last()
                .map_or(0, |(i, _)| i);
            self.splice(prev..self.cursor_pos, "", EditKind::Deleting);
        }
    }

    /// Delete one character after the cursor (Delete), or the selection if active.
    fn delete_after_cursor(&mut self) {
        if self.selection_start.is_some() {
            self.delete_selection();
        } else if self.cursor_pos < self.value.len() {
            let end = self.value[self.cursor_pos..]
                .chars()
                .next()
                .map_or(self.cursor_pos, |c| self.cursor_pos + c.len_utf8());
            self.splice(self.cursor_pos..end, "", EditKind::Deleting);
        }
    }

    /// Take back the last edit: a run of typing or deleting, or one other
    /// edit. The caret and selection go back to where they were before it.
    /// `false` when there was nothing to undo.
    pub fn undo(&mut self) -> bool {
        let caret = self.history.undo(&mut self.value);
        caret.inspect(|&caret| self.put_caret(caret)).is_some()
    }

    /// Make again the last edit [`undo`](Self::undo) took back. `false` when
    /// there was nothing to redo.
    pub fn redo(&mut self) -> bool {
        let caret = self.history.redo(&mut self.value);
        caret.inspect(|&caret| self.put_caret(caret)).is_some()
    }

    /// Put the caret and selection back as an undo or redo says.
    fn put_caret(&mut self, caret: Caret) {
        self.forget_drag();
        self.cursor_pos = floor_char_boundary(&self.value, caret.cursor);
        self.selection_start = caret
            .selection
            .map(|start| floor_char_boundary(&self.value, start));
        self.desired_caret_x = None;
        self.caret_at = None;
    }

    /// Move the caret one stop `dir` across the screen from the stop it is
    /// drawn at, and keep the stop it lands on.
    fn step_visually(&mut self, vis: &[VisualGlyph], dir: i32) {
        let (byte, x) = visual_caret_neighbor(vis, self.cursor_pos, dir, self.caret_x());
        self.cursor_pos = byte;
        self.caret_at = x.map(|x| (byte, x));
    }

    /// The x of the stop the caret stands at, if a click or an arrow put it
    /// on one (`caret_at`).
    fn caret_x(&self) -> Option<f32> {
        self.caret_at
            .filter(|&(byte, _)| byte == self.cursor_pos)
            .map(|(_, x)| x)
    }

    /// Move the cursor one step to the **visual left**.
    ///
    /// When a visual glyph layout is available (`vis` non-empty — focused,
    /// unmasked fields), the caret steps one glyph cell to the left *on screen*
    /// regardless of run direction, so the key matches the physical arrow in
    /// bidi text (macOS/Windows/GTK behaviour). With no layout (masked fields,
    /// or callers driving the widget without geometry) it falls back to a
    /// logical previous-grapheme step — identical to the historical behaviour
    /// and correct for the LTR/masked case where visual == logical.
    fn cursor_left(&mut self, vis: &[VisualGlyph]) {
        if !vis.is_empty() {
            self.step_visually(vis, -1);
            return;
        }
        if self.cursor_pos > 0 {
            let prev = self.value[..self.cursor_pos]
                .char_indices()
                .last()
                .map(|(i, _)| i)
                .unwrap_or(0);
            self.cursor_pos = prev;
        }
    }

    /// Move the cursor one step to the **visual right**. See [`cursor_left`] for
    /// the visual-vs-logical contract.
    ///
    /// [`cursor_left`]: Self::cursor_left
    fn cursor_right(&mut self, vis: &[VisualGlyph]) {
        if !vis.is_empty() {
            self.step_visually(vis, 1);
            return;
        }
        if self.cursor_pos < self.value.len() {
            let next = self.value[self.cursor_pos..]
                .char_indices()
                .nth(1)
                .map(|(i, _)| self.cursor_pos + i)
                .unwrap_or(self.value.len());
            self.cursor_pos = next;
        }
    }

    /// Select all text, caret at the end (a dialog field that opens with
    /// its value ready to be typed over).
    pub fn select_all(&mut self) {
        if !self.value.is_empty() {
            self.selection_start = Some(0);
            self.cursor_pos = self.value.len();
        }
    }

    /// Empty the field, back to its first line and column. Like
    /// [`set_value`](Self::set_value), this replaces the text from outside the
    /// editor, so the undo history is forgotten; the clear-field key empties
    /// it as an edit that can be undone.
    pub fn clear(&mut self) {
        self.history.forget();
        self.forget_drag();
        self.value.clear();
        self.cursor_pos = 0;
        self.selection_start = None;
        self.desired_caret_x = None;
        self.scroll_offset = 0.0;
        self.scroll_anchor = (0, 0.0);
        self.horizontal_scroll_offset = 0.0;
    }

    /// Overwrite every copy of the text the field keeps, then empty it: for
    /// a field that held a secret, before it is dropped
    /// ([`UiState::forget_text_input`](crate::UiState::forget_text_input)).
    pub(crate) fn wipe(&mut self) {
        overwrite(&mut self.value);
        self.history.wipe();
        self.paragraphs.wipe();
        #[cfg(feature = "syntax-highlighting")]
        overwrite(&mut self.syntax_cached_value);
        self.clear();
    }

    /// Cut: copy selection to clipboard then delete it. A masked field
    /// neither copies nor cuts, as a password field doesn't: what it shows
    /// is bullets, and what it holds must not reach the clipboard.
    fn cut(&mut self) {
        if self.mask.is_some() {
            return;
        }
        let text = self.selected_text().map(|s| s.to_string());
        if let (Some(text), Some(set)) = (&text, &self.clipboard_set) {
            (set.borrow_mut())(text.clone());
            self.delete_selection_as(EditKind::Other);
        }
    }

    /// Copy: copy selection to clipboard. Not from a masked field (see
    /// [`cut`](Self::cut)).
    fn copy(&mut self) {
        if self.mask.is_some() {
            return;
        }
        let text = self.selected_text().map(|s| s.to_string());
        if let (Some(text), Some(set)) = (&text, &self.clipboard_set) {
            (set.borrow_mut())(text.clone());
        }
    }

    /// Paste: replace selection (or insert at cursor) with clipboard contents.
    fn paste(&mut self) {
        let clip = self
            .clipboard_get
            .as_ref()
            .map(|get| (get.borrow_mut())())
            .unwrap_or_default();
        if clip.is_empty() {
            return;
        }
        self.replace_selection(&clip, EditKind::Other);
    }

    // ---- Input processing ----

    /// Process keyboard events for the text field. Called by `draw()` only when
    /// the widget holds focus; callers driving it directly are responsible for
    /// the focus gate.
    ///
    /// This is the no-layout entry point: vertical navigation and line-relative
    /// Home/End (which need laid-out line geometry) are inert. `draw` handles
    /// a focused field's keys with its layout.
    pub fn process_keyboard(&mut self, input: &InputState) {
        self.handle_keyboard(input, None, &[]);
    }

    /// Full keyboard handler. `nav` is a draw list to lay a multi-line field's
    /// paragraphs out with, and how (vertical nav / line Home-End); `vis` is
    /// the visual-order glyph layout used for bidi-correct Left/Right caret
    /// movement. `draw` supplies both; [`process_keyboard`] neither. The
    /// paragraphs are the value as it stands before this frame's edits, which
    /// re-layout next frame: a one-frame latency that only affects the
    /// Up/Down target line.
    ///
    /// [`process_keyboard`]: Self::process_keyboard
    fn handle_keyboard(
        &mut self,
        input: &InputState,
        mut nav: Option<(&mut DrawList, FieldText<'_>)>,
        vis: &[VisualGlyph],
    ) {
        // Masking forces single-line semantics (Enter submits, Up/Down inert).
        let multiline = self.multiline && self.mask.is_none();
        if let Some((_, field)) = &nav
            && multiline
        {
            self.sync_paragraphs(*field);
        }
        // Check for Ctrl shortcuts via text_input.
        // When Ctrl is held, `ReceivedCharacter` may send ASCII control codes
        // (0x01 = Ctrl+A, 0x03 = Ctrl+C, 0x16 = Ctrl+V, 0x18 = Ctrl+X)
        // OR the lowercase letter depending on the platform/backend.
        let ctrl_char: Option<char> = if input.ctrl_pressed {
            input.text_input.chars().next()
        } else {
            None
        };

        // Map ASCII control codes to their letter equivalents.
        let ctrl_letter = ctrl_char.and_then(|c| {
            if ('\x01'..='\x1a').contains(&c) {
                Some((c as u8 + b'a' - 1) as char)
            } else {
                let lower = c.to_ascii_lowercase();
                if lower.is_ascii_lowercase() {
                    Some(lower)
                } else {
                    None
                }
            }
        });

        // Explicit shortcut edges are preferred: unlike committed text, hosts can
        // populate these reliably even when Ctrl/Cmd suppresses text delivery.
        // `ctrl_letter` remains as a compatibility fallback for existing adapters.
        if input.key_select_all || ctrl_letter == Some('a') {
            self.select_all();
            return;
        }
        if input.key_cut || ctrl_letter == Some('x') {
            self.cut();
            return;
        }
        if input.key_copy || ctrl_letter == Some('c') {
            self.copy();
            return;
        }
        if input.key_paste || ctrl_letter == Some('v') {
            self.paste();
            return;
        }
        if input.key_undo || (ctrl_letter == Some('z') && !input.shift_pressed) {
            self.undo();
            return;
        }
        let redo_letter =
            ctrl_letter == Some('z') || (ctrl_letter == Some('y') && !cfg!(target_os = "macos"));
        if input.key_redo || redo_letter {
            self.redo();
            return;
        }
        if input.key_clear {
            // An edit, unlike `clear`: the text can be had back.
            if !self.value.is_empty() {
                self.splice(0..self.value.len(), "", EditKind::Other);
            }
            self.desired_caret_x = None;
            self.scroll_offset = 0.0;
            self.scroll_anchor = (0, 0.0);
            self.horizontal_scroll_offset = 0.0;
            return;
        }

        // Enter — insert a newline in multiline mode. (Single-line fields leave
        // `enter_pressed` for the caller to read as a submit signal.)
        if input.enter_pressed && multiline {
            self.replace_selection("\n", EditKind::Other);
            self.desired_caret_x = None;
            return;
        }

        // Up/Down — vertical line navigation (multiline only; needs layout).
        if multiline
            && (input.key_up || input.key_down)
            && let Some((list, field)) = nav.as_mut()
        {
            let dir = if input.key_up { -1 } else { 1 };
            // Seed the sticky column from the current caret on the first vertical
            // move; subsequent moves keep the original column.
            let desired = match self.desired_caret_x {
                Some(x) => x,
                None => self.paragraphs.caret(list, *field, self.cursor_pos).x,
            };
            let was = self.cursor_pos;
            let target = self
                .paragraphs
                .adjacent(list, *field, self.cursor_pos, dir, desired);
            // No line beyond this one: go to the end of the text (down) or its
            // start (up), as other editors do, so the rest of the line is
            // selected with Shift instead of being left out.
            let target = if target == was {
                if dir > 0 { self.value.len() } else { 0 }
            } else {
                target
            };
            if input.shift_pressed {
                if self.selection_start.is_none() {
                    self.selection_start = Some(was);
                }
            } else {
                self.selection_start = None;
            }
            self.cursor_pos = target;
            self.desired_caret_x = Some(desired);
            return;
        }

        // Arrow keys (with possible Shift for selection extension).
        if input.key_left {
            self.desired_caret_x = None;
            let was = self.cursor_pos;
            if input.shift_pressed {
                if self.selection_start.is_none() {
                    self.selection_start = Some(was);
                }
                self.cursor_left(vis);
            } else {
                if self.selection_start.is_some()
                    && self.cursor_pos != self.selection_start.unwrap()
                {
                    // Moving without Shift collapses the selection to its
                    // logical start. (In bidi text the logical start may not be
                    // the visual-left edge; collapsing visually is a documented
                    // v1 limitation alongside boundary affinity.)
                    let (s, _e) = self.selection_range().unwrap();
                    self.cursor_pos = s;
                } else {
                    self.cursor_left(vis);
                }
                self.selection_start = None;
            }
            return;
        }

        if input.key_right {
            self.desired_caret_x = None;
            let was = self.cursor_pos;
            if input.shift_pressed {
                if self.selection_start.is_none() {
                    self.selection_start = Some(was);
                }
                self.cursor_right(vis);
            } else {
                if self.selection_start.is_some()
                    && self.cursor_pos != self.selection_start.unwrap()
                {
                    let (_, e) = self.selection_range().unwrap();
                    self.cursor_pos = e;
                } else {
                    self.cursor_right(vis);
                }
                self.selection_start = None;
            }
            return;
        }

        if input.key_home {
            self.desired_caret_x = None;
            let was = self.cursor_pos;
            if input.shift_pressed {
                if self.selection_start.is_none() {
                    self.selection_start = Some(was);
                }
            } else {
                self.selection_start = None;
            }
            // Multiline: jump to the start of the current visual line; single-line:
            // document start.
            self.cursor_pos = match nav.as_mut() {
                Some((list, field)) if multiline => {
                    self.paragraphs.line_bounds(list, *field, self.cursor_pos).0
                }
                _ => 0,
            };
            return;
        }

        if input.key_end {
            self.desired_caret_x = None;
            let was = self.cursor_pos;
            if input.shift_pressed {
                if self.selection_start.is_none() {
                    self.selection_start = Some(was);
                }
            } else {
                self.selection_start = None;
            }
            // Multiline: jump to the end of the current visual line; single-line:
            // document end.
            self.cursor_pos = match nav.as_mut() {
                Some((list, field)) if multiline => {
                    self.paragraphs.line_bounds(list, *field, self.cursor_pos).1
                }
                _ => self.value.len(),
            };
            return;
        }

        // Backspace — delete before cursor or selection.
        if input.backspace_pressed {
            self.desired_caret_x = None;
            self.delete_before_cursor();
            return;
        }

        // Delete — delete after cursor or selection.
        if input.key_delete {
            self.desired_caret_x = None;
            self.delete_after_cursor();
            return;
        }

        // Text insertion.
        if !input.text_input.is_empty() {
            self.desired_caret_x = None;
            // Typed over a selection, the text takes its place.
            self.replace_selection(&input.text_input, EditKind::Typing);
        }
    }

    /// Draw the input, handle text changes, and return true if clicked (to request focus).
    ///
    /// Focus is arbitrated by the caller-owned [`FocusState`](crate::FocusState):
    /// the widget [`register`](crate::FocusState::register)s itself in the Tab
    /// ring each frame and [`request`](crate::FocusState::request)s focus when
    /// clicked. Keyboard input is
    /// processed only while this widget is the focus owner, so multiple inputs
    /// can no longer all type at once. To wire up Ctrl+A/C/V/X, also call
    /// [`set_clipboard_get`](Self::set_clipboard_get) /
    /// [`set_clipboard_set`](Self::set_clipboard_set) before drawing.
    pub fn draw(&mut self, id: FocusId, ctx: &mut DrawContext) -> bool {
        ctx.area(Rect::new(self.x, self.y, self.width, self.height), |ctx| {
            self.draw_in_area(id, ctx)
        })
    }

    fn draw_in_area(&mut self, id: FocusId, ctx: &mut DrawContext) -> bool {
        // I-beam cursor while hovering the field (before borrowing ctx fields).
        if ctx
            .input
            .is_hovered(self.x, self.y, self.width, self.height)
        {
            ctx.request_cursor(crate::CursorIcon::Text);
        }
        // The field owns its own geometry, so it declares the box it was
        // configured with. Pushed before the reborrows below, which hold `ctx`
        // for the rest of the body.
        ctx.push_debug_scope_rect(
            "TextInput",
            Rect::new(self.x, self.y, self.width, self.height),
        );
        // Join the Tab ring for this frame (the layer's ring inside a modal
        // or popup).
        ctx.register_focus(id);
        let s = ctx.styles();
        let list = &mut *ctx.draw_list;
        let focus = &mut *ctx.focus;
        let input = ctx.input;

        let hovered = input.is_hovered(self.x, self.y, self.width, self.height);
        let clicked = hovered && input.mouse_clicked;

        // Clicking takes focus immediately (same-frame caret).
        if clicked {
            focus.request(id);
        }
        let focused = focus.is_focused(id);

        // Masking forces single-line behaviour (passwords never wrap), so all the
        // multiline branches below key off this effective flag, not `self.multiline`.
        let multiline = self.multiline && self.mask.is_none();

        // ---- Geometry & layout policy ----
        let padding = s.scalar(StyleKey::WellPadY);
        let pad_x = s.scalar(StyleKey::WellPadX);
        let [want_left, want_right] = self.insets.unwrap_or([pad_x, pad_x]);
        // Clamp padding so the inner clip always has positive area. If the
        // padding exceeds what the field can afford, the text clip collapses
        // to zero and all content becomes invisible — a silent, baffling
        // failure mode that previously went undetected.
        let max_pad_h = (self.height / 2.0 - 1.0).max(0.0);
        let max_pad_w = (self.width / 2.0 - 1.0).max(0.0);
        if padding > max_pad_h || want_left > max_pad_w || want_right > max_pad_w {
            log::warn!(
                "TextInput: padding ({padding:.1}px, sides {want_left:.1}/{want_right:.1}px) \
                 exceeds field size ({w:.0}×{h:.0}px) — clamping to ({pw:.1}, {ph:.1}) so \
                 text stays visible. Increase the field size or reduce the padding.",
                w = self.width,
                h = self.height,
                pw = max_pad_w,
                ph = max_pad_h,
            );
        }
        let pad_left = want_left.min(max_pad_w);
        let pad_right = want_right.min(max_pad_w);
        let eff_pad_h = padding.min(max_pad_h);
        let text_x = self.x + pad_left;
        let text_max_w = self.width - pad_left - pad_right;
        // Single-line never wraps (a long value overflows + clips); multiline
        // wraps to the field width.
        let wrap = if multiline {
            WrapMode::WordOrGlyph
        } else {
            WrapMode::None
        };
        // The field's own face, else the theme's: the text is shaped in it
        // and the single-line field centres on its metrics.
        let font = self.font.clone().or_else(|| s.theme().font.clone());
        let field_text = FieldText {
            font_size: s.scalar(StyleKey::FontSize),
            wrap,
            max_width: text_max_w,
            direction: self.direction,
            font: font.as_ref(),
        };
        // Laid-out line height — matches `TextBlock::with_size`
        // (font_size * 1.25). Single-line keeps font_size for the selection/caret
        // quad height (unchanged behaviour).
        let line_height = if multiline {
            s.scalar(StyleKey::FontSize) * 1.25
        } else {
            s.scalar(StyleKey::FontSize)
        };
        // Top-aligned for multiline, vertically centred for single-line. Unlike
        // static labels (which pick the band from their text), an editable field
        // must centre on a *content-independent* band so the text doesn't hop up
        // and down as the user types capitals vs lowercase — pin it to the
        // x-height band (the common typing case).
        let text_top = if multiline {
            self.y + eff_pad_h
        } else {
            let m = list.font_vmetrics(font.as_ref());
            let font_size = s.scalar(StyleKey::FontSize);
            self.y + self.height / 2.0 - font_size * m.baseline_ratio + font_size * m.x_ratio / 2.0
        };
        let inner_rect = Rect::new(
            text_x,
            self.y + eff_pad_h,
            text_max_w,
            (self.height - eff_pad_h * 2.0).max(1.0),
        );

        // Single-line selection/caret band, centred on the field box. `text_top`
        // is tuned to baseline-place the glyphs (so the visual body sits centred
        // in the box), which is ~0.25em *below* the line-box top — anchoring the
        // band there makes it ride high over the text. Centre the band on the box
        // instead so it brackets the glyph body symmetrically, and make it a touch
        // taller than `line_height` (1.1×) so ascenders/descenders sit fully
        // inside it. Multiline keeps per-line tops from the laid-out caret geometry.
        let sl_band_h = line_height * 1.1;
        let sl_band_top = self.y + (self.height - sl_band_h) / 2.0;

        // A multi-line field's paragraphs as the value stands before this
        // frame's input, so clicks and keys see this frame's geometry (a
        // one-frame edit latency, see `handle_keyboard`).
        if multiline {
            self.sync_paragraphs(field_text);
        }
        // What a single-line click or drag picks a byte from: the glyphs of
        // the drawn string in visual order, which is the display (the bullets,
        // when masked), so a click in right-to-left text lands on the edge the
        // caret is drawn at. Multiline picks from its paragraphs.
        let pick_vis: Arc<[VisualGlyph]> = if focused && !multiline {
            list.visual_layout(&field_text.block(self.display_value(), 0.0, 0.0))
        } else {
            Arc::from([])
        };

        // Visual-order glyph layout for bidi-correct Left/Right caret movement,
        // built BEFORE keyboard handling (same one-frame-latency contract as
        // the paragraphs). Only for focused, single-line, *unmasked* fields,
        // where it is `pick_vis`: masked bullets are LTR (visual == logical, so
        // the logical fallback in `cursor_left`/`cursor_right` is exact);
        // multiline keeps the existing logical movement + left-edge caret
        // rendering so it stays coherent (single-line is the bidi-precise
        // editing surface — multiline RTL caret edge-precision is a documented
        // limitation, like boundary affinity).
        let move_vis: Arc<[VisualGlyph]> = if self.mask.is_none() && !self.value.is_empty() {
            pick_vis.clone()
        } else {
            Arc::from([])
        };

        // ---- Click-to-position ----
        let pre_click_anchor = self.selection_start.unwrap_or(self.cursor_pos);
        if clicked && focused {
            // The single-line stop picked, kept if the caret ends on it.
            let mut picked = None;
            if multiline {
                // Hit-test against the laid-out lines, accounting for the scroll
                // offset and top-left text origin.
                let local_x = input.mouse_x - text_x;
                let local_y = input.mouse_y - text_top + self.view_top();
                let byte_pos = self.paragraphs.byte_at(list, field_text, local_x, local_y);
                if input.shift_pressed {
                    if self.selection_start.is_none() {
                        self.selection_start = Some(self.cursor_pos);
                    }
                } else {
                    self.selection_start = None;
                }
                self.cursor_pos = byte_pos;
                self.desired_caret_x = None;
            } else {
                let click_x = input.mouse_x;
                let text_left = text_x;
                let text_right = self.x + self.width - pad_right;

                if click_x >= text_left && click_x <= text_right {
                    let local_x = click_x - text_left + self.horizontal_scroll_offset;
                    // Pick from the masked display, then map the picked display
                    // byte back to a real value byte.
                    let hit = visual_hit(&pick_vis, local_x);
                    let byte_pos = self.display_to_value_byte(hit.map_or(0, |hit| hit.caret));
                    picked = hit.map(|hit| (byte_pos, hit.caret_x));
                    if input.shift_pressed {
                        // Extend selection.
                        if self.selection_start.is_none() {
                            self.selection_start = Some(self.cursor_pos);
                        }
                    } else {
                        self.selection_start = None;
                    }
                    self.cursor_pos = byte_pos;
                } else if click_x < text_left {
                    self.cursor_pos = 0;
                    if !input.shift_pressed {
                        self.selection_start = None;
                    }
                } else {
                    self.cursor_pos = self.value.len();
                    if !input.shift_pressed {
                        self.selection_start = None;
                    }
                }
            }
            self.drag_selection_anchor = Some(if input.shift_pressed {
                pre_click_anchor
            } else {
                self.cursor_pos
            });
            // A double or triple click selects the word or paragraph under the
            // pointer (a password, whole: its words aren't shown).
            let unit = TextUnit::for_clicks(input.mouse_click_count);
            self.drag_unit = (unit != TextUnit::Char).then(|| {
                let range = if self.mask.is_some() {
                    0..self.value.len()
                } else {
                    let under = self.byte_under(
                        list,
                        field_text,
                        &pick_vis,
                        multiline,
                        [input.mouse_x - text_x, input.mouse_y - text_top],
                    );
                    unit.range_at(&self.value, under)
                };
                self.selection_start = Some(range.start);
                self.cursor_pos = range.end;
                self.desired_caret_x = None;
                (unit, range)
            });
            self.caret_at = picked.filter(|&(byte, _)| byte == self.cursor_pos);
        }

        // Continue a primary-button selection after the press, including while
        // the pointer is outside the field. The retained anchor makes reverse
        // drags stable and lets the viewport scroll independently of the pointer.
        if focused && self.drag_selection_anchor.is_some() && input.mouse_down && !clicked {
            let mut picked = None;
            let byte_pos = if multiline {
                let local_x = input.mouse_x - text_x;
                let local_y = input.mouse_y - text_top + self.view_top();
                self.paragraphs.byte_at(list, field_text, local_x, local_y)
            } else {
                let local_x =
                    (input.mouse_x - text_x + self.horizontal_scroll_offset).clamp(0.0, f32::MAX);
                let hit = visual_hit(&pick_vis, local_x);
                let byte_pos = self.display_to_value_byte(hit.map_or(0, |hit| hit.caret));
                picked = hit.map(|hit| (byte_pos, hit.caret_x));
                byte_pos
            };
            let (anchor, cursor) = match self.drag_unit.clone() {
                Some((_, origin)) if self.mask.is_some() => (origin.start, origin.end),
                Some((unit, origin)) => {
                    let under = self.byte_under(
                        list,
                        field_text,
                        &pick_vis,
                        multiline,
                        [input.mouse_x - text_x, input.mouse_y - text_top],
                    );
                    unit.extend(&self.value, origin, under, byte_pos)
                }
                None => (self.drag_selection_anchor.unwrap_or(byte_pos), byte_pos),
            };
            self.selection_start = Some(anchor);
            self.cursor_pos = cursor;
            self.desired_caret_x = None;
            self.caret_at = picked.filter(|&(byte, _)| byte == self.cursor_pos);
        }
        if !input.mouse_down {
            self.drag_selection_anchor = None;
            self.drag_unit = None;
        }

        // Process keyboard events only while focused.
        if focused {
            let nav = multiline.then_some((&mut *list, field_text));
            self.handle_keyboard(input, nav, &move_vis);
        }

        // A live IME composition is shown inline (underlined) and supersedes the
        // value selection; commit reuses the normal `text_input` path so the
        // preedit itself is display-only and never mutates `self.value`. Masked
        // (password) fields suppress the inline preedit so it can't leak.
        let composing = focused && !input.preedit.is_empty() && self.mask.is_none();

        // ---- Draw background + border (the 4a input well) ----
        // Sunken fill, black border, inset shadow, bottom light line; focus
        // switches the border to the accent + soft outer ring (see
        // `material::draw_well`). Hover keeps the resting border — the design
        // highlights focus, not hover, on wells.
        if self.well {
            let frame = Rect::new(self.x, self.y, self.width, self.height);
            crate::widgets::material::draw_well(list, &s, frame, focused, self.invalid);
        }

        // The wheel over a multiline field scrolls it, focused or not.
        let wheel = if multiline && hovered && !input.scroll_consumed {
            input.scroll_delta
        } else {
            0.0
        };

        // The paragraphs after this frame's edits, which the field scrolls to
        // and draws from.
        if multiline {
            self.sync_paragraphs(field_text);
        }

        // Single-line: the display's glyphs in visual order as they stand after
        // this frame's edits, which the field scrolls to and draws its
        // selection and caret from. Masked bullets lay out LTR, so this
        // collapses to the single-span / left-edge behaviour for passwords.
        let line_vis: Arc<[VisualGlyph]> = if multiline {
            Arc::from([])
        } else {
            list.visual_layout(&field_text.block(self.display_value(), 0.0, 0.0))
        };

        // ---- Autoscroll to keep the caret visible ----
        if multiline {
            let inner_h = (self.height - eff_pad_h * 2.0).max(1.0);
            // Re-anchor on the paragraph the box starts in now: an edit may
            // have shortened the one it was on.
            self.scroll_to(self.view_top());
            // Follow the caret only when it moved, the text changed or the
            // box did, so a wheel scroll away from a caret that stays put is
            // kept.
            let follow = if focused {
                let caret = self.paragraphs.caret(list, field_text, self.cursor_pos);
                let mark = CaretMark {
                    cursor: self.cursor_pos,
                    selection: self.selection_start,
                    len: self.value.len(),
                    segment: caret.segment,
                    top_in_segment: caret.top - self.paragraphs.top(caret.segment),
                    height: caret.height,
                    inner_h,
                };
                let moved = self.caret_followed != Some(mark);
                self.caret_followed = Some(mark);
                moved
            } else {
                self.caret_followed = None;
                false
            };
            // Scroll to the caret, then lay out what that brings into view:
            // where the caret sits against the box counts the heights of the
            // paragraphs between, estimated until then, so a second round
            // settles it.
            for _ in 0..3 {
                if !follow {
                    break;
                }
                let caret = self.paragraphs.caret(list, field_text, self.cursor_pos);
                let caret_h = if caret.height > 0.0 {
                    caret.height
                } else {
                    line_height
                };
                let top = self.view_top();
                let moved = if caret.top < top {
                    self.scroll_to(caret.top);
                    true
                } else if caret.top + caret_h > top + inner_h {
                    self.scroll_to(caret.top + caret_h - inner_h);
                    true
                } else {
                    false
                };
                let top = self.view_top();
                self.paragraphs.shown(list, field_text, top, top + inner_h);
                if !moved {
                    break;
                }
            }
            if wheel != 0.0 {
                self.scroll_to(self.view_top() - wheel * line_height);
            }
            // No further down than the last line at the bottom of the box.
            // Laying out what is in view measures the paragraphs at the end
            // when it gets there, so a second round has their real height.
            for _ in 0..2 {
                let end = self.paragraphs.top(self.paragraphs.len());
                let top = self.view_top();
                let last_top = (end - inner_h).max(0.0);
                if top > last_top {
                    self.scroll_to(last_top);
                }
                let top = self.view_top();
                self.paragraphs.shown(list, field_text, top, top + inner_h);
                if self.paragraphs.top(self.paragraphs.len()) == end {
                    break;
                }
            }
            self.scroll_offset = self.view_top();
        } else {
            let caret_byte = self.value_to_display_byte(self.cursor_pos);
            let caret_x =
                visual_caret_pos(&line_vis, caret_byte, self.caret_x()).map_or(0.0, |c| c.x);
            let content_w = line_vis.iter().map(|g| g.x + g.w).fold(0.0, f32::max);
            // A focused field scrolls far enough to show all of the caret.
            let caret_room = if focused { CARET_WIDTH } else { 0.0 };
            if focused {
                if caret_x < self.horizontal_scroll_offset {
                    self.horizontal_scroll_offset = caret_x;
                } else if caret_x + caret_room > self.horizontal_scroll_offset + text_max_w {
                    self.horizontal_scroll_offset = caret_x + caret_room - text_max_w;
                }
            }
            self.horizontal_scroll_offset = self
                .horizontal_scroll_offset
                .clamp(0.0, (content_w + caret_room - text_max_w).max(0.0));
        }

        // ---- Resolve drawn text ----
        // Reparse only after an edit or syntax configuration change. Cached byte
        // ranges are shared into the per-frame TextBlock in constant time.
        #[cfg(feature = "syntax-highlighting")]
        if multiline && !composing {
            self.update_syntax_cache();
        }

        // All editable content is clipped to the inner box. Multiline scrolls
        // vertically; single-line fields scroll horizontally for long values.
        list.push_clip_viewport(inner_rect);

        let scroll = if multiline { self.scroll_offset } else { 0.0 };
        let horizontal_scroll = if multiline {
            0.0
        } else {
            self.horizontal_scroll_offset
        };
        let draw_text_x = text_x - horizontal_scroll;

        // A multi-line field draws its paragraphs in view one by one, each
        // with its selection; an empty one draws its placeholder below.
        let paragraphs_drawn = multiline && !self.value.is_empty();
        // Where a multi-line caret is drawn when it isn't where the value
        // puts it: in a composition. On screen: x, top and height.
        let mut drawn_caret: Option<(f32, f32, f32)> = None;
        if paragraphs_drawn {
            let selection = self
                .selection_range()
                .filter(|(start, end)| focused && !composing && start < end);
            let composing_in = composing.then(|| {
                self.paragraphs
                    .caret(list, field_text, self.cursor_pos)
                    .segment
            });
            let shown = self
                .paragraphs
                .shown(list, field_text, scroll, scroll + inner_rect.height);
            // How far a composition taller or shorter than its paragraph
            // moves the paragraphs below it, this frame.
            let mut shift = 0.0;
            for Shown {
                segment,
                top,
                carets,
            } in shown
            {
                let range = self.paragraphs.range(segment);
                let y = text_top - scroll + top + shift;
                if let Some((sel_start, sel_end)) = selection.filter(|&(_, end)| end >= range.start)
                {
                    let a_from = sel_start.saturating_sub(range.start);
                    let b_to = sel_end - range.start;
                    for line in carets.chunk_by(|a, b| a.line == b.line) {
                        let (line_top, height) = (line[0].line_top, line[0].line_height);
                        // Only the selected lines in view.
                        if top + line_top + height <= scroll
                            || top + line_top >= scroll + inner_rect.height
                        {
                            continue;
                        }
                        let (line_lo, line_hi) = line_byte_range(line, line[0].line);
                        let a = a_from.max(line_lo);
                        let b = b_to.min(line_hi);
                        if b < a {
                            continue;
                        }
                        let x1 = line_x_for_byte(line, line[0].line, a);
                        // Selection that continues onto the next line fills to
                        // the inner edge (shows the newline is selected).
                        let x2 = if b_to > line_hi {
                            text_max_w
                        } else {
                            line_x_for_byte(line, line[0].line, b)
                        };
                        list.quad(
                            text_x + x1,
                            y + line_top,
                            (x2 - x1).max(1.0),
                            line_height,
                            s.color(StyleKey::Selection),
                        );
                    }
                }
                if composing_in == Some(segment) {
                    // The composition goes into the caret's paragraph alone.
                    let (spans, caret_byte) = compose_preedit(
                        self.paragraphs.text(segment),
                        self.cursor_pos.saturating_sub(range.start),
                        &input.preedit,
                        input.preedit_cursor,
                    );
                    let block = field_text
                        .block("", draw_text_x, y)
                        .with_color_f32(s.color(StyleKey::Text))
                        .with_spans(spans);
                    let composed = list.caret_layout(&block);
                    let caret = caret_for_byte(&composed, caret_byte);
                    drawn_caret =
                        Some((draw_text_x + caret.x, y + caret.line_top, caret.line_height));
                    let height = composed
                        .iter()
                        .map(|c| c.line_top + c.line_height)
                        .fold(0.0, f32::max);
                    shift += height - self.paragraphs.height(segment);
                    list.text(block);
                    continue;
                }
                let block = field_text
                    .block(self.paragraphs.text(segment), draw_text_x, y)
                    .with_color_f32(s.color(StyleKey::Text));
                #[cfg(feature = "syntax-highlighting")]
                let block = if self.syntax.is_some() {
                    block.with_style_ranges(ranges_within(&self.syntax_ranges, range))
                } else {
                    block
                };
                list.text(block);
            }
        }

        // ---- Draw a single-line selection highlight ----
        if focused
            && !composing
            && !self.value.is_empty()
            && !multiline
            && let Some((sel_start, sel_end)) =
                self.selection_range().filter(|(start, end)| start < end)
        {
            // Resolve bidi-correct visual rectangles. A logically-contiguous
            // selection can map to several disjoint visual spans across an
            // LTR↔RTL boundary, so we draw one quad per returned rect.
            // Selection bytes are mapped to display bytes first (identity when
            // unmasked; masked bullets are LTR so this yields a single span).
            let ds = self.value_to_display_byte(sel_start);
            let de = self.value_to_display_byte(sel_end);
            for r in selection_rects(&line_vis, ds, de) {
                list.quad(
                    draw_text_x + r.x,
                    sl_band_top,
                    r.w.max(1.0),
                    sl_band_h,
                    s.color(StyleKey::Selection),
                );
            }
        }

        // A composing field splices the underlined preedit into the value at
        // the caret and renders it as spans; otherwise it's the plain value (or
        // placeholder). `composed` is owned, so it is reused for the caret below.
        let composed = if composing && !paragraphs_drawn {
            Some(compose_preedit(
                &self.value,
                self.cursor_pos,
                &input.preedit,
                input.preedit_cursor,
            ))
        } else {
            None
        };

        // The drawn string is the masked display (plaintext when unmasked); the
        // placeholder is shown unmasked when the value is empty. Built after the
        // paragraphs are drawn so the borrow it holds on `self` doesn't clash.
        let display = self.display_value();
        let (text_content, text_color): (&str, [f32; 4]) = if self.value.is_empty() {
            (&self.placeholder, s.color(StyleKey::TextDim))
        } else {
            (&display, s.color(StyleKey::Text))
        };
        let block_y = text_top - scroll;
        // The caret within a composition, from the layout it is drawn with.
        let composed_caret = if paragraphs_drawn {
            None
        } else if let Some((spans, caret_byte)) = &composed {
            let text = field_text
                .block("", draw_text_x, block_y)
                .with_color_f32(s.color(StyleKey::Text))
                .with_spans(spans.clone());
            let mut caret = caret_for_byte(&list.caret_layout(&text), *caret_byte);
            if !multiline {
                // Single-line, on the edge where its byte begins, as the
                // value's caret is below.
                if let Some(edge) = visual_caret_pos(&list.visual_layout(&text), *caret_byte, None)
                {
                    caret.x = edge.x;
                }
            }
            list.text(text);
            if multiline {
                drawn_caret = Some((
                    draw_text_x + caret.x,
                    block_y + caret.line_top,
                    caret.line_height,
                ));
            }
            Some(caret)
        } else {
            list.text(
                field_text
                    .block(text_content, draw_text_x, block_y)
                    .with_color_f32(text_color),
            );
            None
        };

        // ---- Draw cursor ----
        if focused {
            let (caret_x, caret_top, caret_h) = if multiline {
                // A composition's caret sits in the preedit where the IME asked,
                // on whichever line the preedit has reached.
                let (x, top, h) = drawn_caret.unwrap_or_else(|| {
                    let caret = self.paragraphs.caret(list, field_text, self.cursor_pos);
                    (draw_text_x + caret.x, block_y + caret.top, caret.height)
                });
                (x, top, if h > 0.0 { h } else { line_height })
            } else {
                let x = if let Some(caret) = composed_caret {
                    draw_text_x + caret.x
                } else if self.value.is_empty() {
                    draw_text_x
                } else {
                    // Edge-correct caret position from the visual layout: in RTL
                    // (or bidi) content the caret for a byte sits on the cell edge
                    // where that byte logically begins — the *right* edge of an
                    // RTL cell. `line_vis` is over the display, so the value byte
                    // is mapped first (identity unmasked; masked = LTR).
                    let caret_disp = self.value_to_display_byte(self.cursor_pos);
                    visual_caret_pos(&line_vis, caret_disp, self.caret_x())
                        .map(|c| draw_text_x + c.x)
                        .unwrap_or(draw_text_x)
                };
                // Single-line carets share the box-centred band with the
                // selection (see `sl_band_top`/`sl_band_h`).
                (x, sl_band_top, sl_band_h)
            };
            list.quad(
                caret_x,
                caret_top,
                CARET_WIDTH,
                caret_h,
                s.color(StyleKey::Text),
            );
            // Tell the windowing layer a text field is focused (so it can
            // enable IME) and where to anchor the IME candidate window: on
            // screen, so a field drawn in a scrolled view anchors it where
            // it shows.
            let [x, y] = list
                .current_transform()
                .transform_point([caret_x, caret_top]);
            focus.request_ime(Rect::new(x, y, CARET_WIDTH, caret_h));
        }

        list.pop_clip();

        list.pop_debug_scope();
        clicked
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{DrawList, FocusState, InputState, Theme};

    fn make_input(val: &str) -> TextInput {
        TextInput::new(0.0, 0.0, 200.0, 24.0).with_value(val.to_string())
    }

    /// Draw a text input through a throwaway `DrawContext`. Scoping the context
    /// to this call drops its `&mut FocusState` borrow before the caller asserts
    /// on focus state.
    fn draw_input(
        ti: &mut TextInput,
        id: FocusId,
        focus: &mut FocusState,
        list: &mut DrawList,
        theme: &Theme,
        input: &InputState,
    ) -> bool {
        let mut ctx = DrawContext::new(list, focus, theme, input, 800.0, 600.0);
        ti.draw(id, &mut ctx)
    }

    fn fake_input() -> InputState {
        InputState::default()
    }

    #[test]
    fn external_value_replacement_preserves_only_valid_caret_state() {
        for (replacement, old_cursor, expected_cursor) in [
            ("é", 1, 0),
            ("a界z", 2, 1),
            ("a🦀z", 4, 1),
            ("a界z", 4, 4),
            ("é", 99, 2),
            ("", 1, 0),
        ] {
            let mut ti = TextInput::default().with_value("original");
            ti.cursor_pos = old_cursor;
            ti.selection_start = Some(3);
            ti.drag_selection_anchor = Some(3);
            ti.drag_unit = Some((TextUnit::Word, 0..3));
            ti.desired_caret_x = Some(50.0);
            ti.set_value(replacement);
            assert_eq!(ti.cursor_pos, expected_cursor);
            assert_eq!(ti.selection_start, None);
            assert_eq!(ti.drag_selection_anchor, None);
            assert_eq!(ti.drag_unit, None);
            assert_eq!(ti.desired_caret_x, None);
            ti.process_keyboard(&InputState {
                text_input: "x".into(),
                ..Default::default()
            });
            let mut expected = replacement.to_owned();
            expected.insert(expected_cursor, 'x');
            assert_eq!(ti.value, expected);
        }
    }

    #[test]
    fn focused_field_requests_ime_unfocused_does_not() {
        let mut ti = TextInput::new(5.0, 6.0, 120.0, 24.0).with_value("hi".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();

        // Unfocused frame: the field must not request IME.
        focus.begin_frame(&input);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &input);
        assert_eq!(
            focus.ime_request(),
            None,
            "an unfocused text field must not enable IME"
        );

        // Focused frame: it requests IME with a caret rect anchored in the field.
        focus.focus(0);
        focus.begin_frame(&input);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &input);
        let req = focus
            .ime_request()
            .expect("a focused text field must request IME");
        assert!(req.x >= 5.0, "caret x within the field");
        assert!(req.y >= 6.0, "caret y within the field");
        assert!(req.height > 0.0, "caret has a height for IME anchoring");
    }

    #[test]
    fn primary_drag_selects_text_and_keeps_anchor_outside_field() {
        let mut ti = TextInput::new(0.0, 0.0, 90.0, 24.0).with_value("selection".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();

        let press = InputState {
            mouse_x: 10.0,
            mouse_y: 12.0,
            mouse_down: true,
            mouse_clicked: true,
            ..Default::default()
        };
        focus.begin_frame(&press);
        draw_input(&mut ti, 7, &mut focus, &mut list, &theme, &press);
        let anchor = ti.cursor_pos;

        list.clear();
        let drag = InputState {
            mouse_x: 200.0,
            mouse_y: 12.0,
            mouse_down: true,
            is_dragging: true,
            ..Default::default()
        };
        focus.begin_frame(&drag);
        draw_input(&mut ti, 7, &mut focus, &mut list, &theme, &drag);
        assert_eq!(ti.selection_start, Some(anchor));
        assert_eq!(ti.cursor_pos, ti.value.len());
        assert!(ti.selection_range().is_some_and(|(a, b)| a < b));
    }

    /// Press at `(x, y)` as the `clicks`-th click of a run, then hold still.
    fn click_n(ti: &mut TextInput, focus: &mut FocusState, x: f32, y: f32, clicks: u32) {
        let mut list = DrawList::new();
        let press = InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_down: true,
            mouse_clicked: true,
            mouse_click_count: clicks,
            ..Default::default()
        };
        focus.begin_frame(&press);
        draw_input(ti, 7, focus, &mut list, &Theme::default(), &press);
    }

    fn drag_to(ti: &mut TextInput, focus: &mut FocusState, x: f32, y: f32) {
        let mut list = DrawList::new();
        let drag = InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_down: true,
            is_dragging: true,
            ..Default::default()
        };
        focus.begin_frame(&drag);
        draw_input(ti, 7, focus, &mut list, &Theme::default(), &drag);
    }

    fn selected(ti: &TextInput) -> &str {
        ti.selection_range().map_or("", |(a, b)| &ti.value[a..b])
    }

    #[test]
    fn a_double_click_selects_the_word_and_a_drag_grows_it_by_words() {
        let mut ti =
            TextInput::new(0.0, 0.0, 300.0, 24.0).with_value("hello big world".to_string());
        let mut focus = FocusState::new();
        // Right of the text: the last character is under the pointer.
        click_n(&mut ti, &mut focus, 250.0, 12.0, 2);
        assert_eq!(selected(&ti), "world");
        // Back over the first word: everything from it to the end of
        // "world", with the caret at the start.
        drag_to(&mut ti, &mut focus, 1.0, 12.0);
        assert_eq!(selected(&ti), "hello big world");
        assert_eq!(ti.cursor_pos, 0);
        assert_eq!(ti.selection_start, Some(ti.value.len()));
    }

    #[test]
    fn a_triple_click_selects_the_paragraph() {
        let mut ti = TextInput::new(0.0, 0.0, 300.0, 120.0)
            .with_multiline(true)
            .with_value("one two\nthree four\nfive".to_string());
        let mut focus = FocusState::new();
        // Past the end of the first line.
        click_n(&mut ti, &mut focus, 250.0, 12.0, 3);
        assert_eq!(selected(&ti), "one two\n");
        click_n(&mut ti, &mut focus, 250.0, 12.0, 1);
        assert_eq!(selected(&ti), "", "a single click drops it again");
    }

    #[test]
    fn a_double_click_in_a_password_selects_all_of_it() {
        let mut ti = TextInput::new(0.0, 0.0, 300.0, 24.0)
            .with_value("two words".to_string())
            .password();
        let mut focus = FocusState::new();
        click_n(&mut ti, &mut focus, 250.0, 12.0, 2);
        assert_eq!(selected(&ti), "two words");
        drag_to(&mut ti, &mut focus, 1.0, 12.0);
        assert_eq!(selected(&ti), "two words");
    }

    #[test]
    fn long_single_line_scrolls_caret_into_inner_box() {
        let mut ti = TextInput::new(0.0, 0.0, 80.0, 24.0)
            .with_value("a very long value that cannot fit".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        focus.focus(1);
        focus.begin_frame(&input);
        draw_input(&mut ti, 1, &mut focus, &mut list, &theme, &input);

        assert!(ti.horizontal_scroll_offset > 0.0);
        let caret = focus.ime_request().expect("focused input requests IME");
        assert!(caret.x >= theme.well_pad_x);
        assert!(caret.x <= ti.width - theme.well_pad_x + 0.1);
    }

    #[test]
    fn scrolled_single_line_text_stays_visible_up_to_the_right_edge() {
        let mut ti = TextInput::new(0.0, 0.0, 80.0, 24.0)
            .with_value("a very long value that cannot fit".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        focus.focus(1);
        focus.begin_frame(&input);
        draw_input(&mut ti, 1, &mut focus, &mut list, &theme, &input);

        assert!(ti.horizontal_scroll_offset > 0.0);
        let text = list.texts.last().expect("a text block was drawn");
        assert!(
            text.x < theme.well_pad_x,
            "the text starts left of the field"
        );
        // The text is clipped to the field's inner box, not to a box that
        // starts where the scrolled text starts: the end of the value, which
        // the field scrolled into view, must not be clipped away.
        let clip = text.clip.expect("the text is clipped");
        assert_eq!(clip.x, theme.well_pad_x);
        assert_eq!(clip.x + clip.width, ti.width - theme.well_pad_x);
    }

    #[test]
    fn well_padding_follows_the_theme_tokens() {
        for (theme, pad_x) in [(Theme::overlay(), 12.0), (Theme::forge(), 7.0)] {
            assert_eq!(theme.well_pad_x, pad_x);
            let mut ti = TextInput::new(0.0, 0.0, 200.0, 32.0).with_value("hello".to_string());
            let mut focus = FocusState::new();
            let mut list = DrawList::new();
            let input = InputState::default();
            draw_input(&mut ti, 1, &mut focus, &mut list, &theme, &input);
            let text = list.texts.last().expect("a text block was drawn");
            assert_eq!(
                text.x, pad_x,
                "text starts at the well's horizontal padding"
            );
            let clip = text.clip.expect("the text is clipped");
            assert_eq!(clip.width, 200.0 - pad_x * 2.0);
        }
    }

    #[test]
    fn a_field_is_set_in_its_own_font_else_the_themes() {
        let mut theme = Theme::default();
        theme.font = Some(crate::FontHandle("Theme Sans".into()));
        let drawn_font = |ti: &mut TextInput| {
            let mut focus = FocusState::new();
            let mut list = DrawList::new();
            let input = InputState::default();
            focus.begin_frame(&input);
            draw_input(ti, 1, &mut focus, &mut list, &theme, &input);
            list.texts
                .iter()
                .find(|t| t.content == "value")
                .expect("the value is drawn")
                .font
                .clone()
        };
        for multiline in [false, true] {
            let mut ti = TextInput::new(0.0, 0.0, 120.0, 48.0)
                .with_multiline(multiline)
                .with_value("value");
            assert_eq!(drawn_font(&mut ti), theme.font, "{multiline}: the theme's");
            let mono = Some(crate::FontHandle("Field Mono".into()));
            let mut ti = ti.with_font(mono.clone());
            assert_eq!(drawn_font(&mut ti), mono, "{multiline}: its own");
        }
    }

    #[test]
    fn the_caret_at_the_end_of_a_scrolled_field_is_inside_the_box() {
        let mut ti = TextInput::new(0.0, 0.0, 80.0, 24.0)
            .with_value("a very long value that cannot fit".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        focus.focus(1);
        focus.begin_frame(&input);
        draw_input(&mut ti, 1, &mut focus, &mut list, &theme, &input);

        assert_eq!(ti.cursor_pos, ti.value.len());
        let caret = focus.ime_request().expect("focused input requests IME");
        // All of the caret, not just its left edge: the text is clipped at the
        // inner box, so a caret starting on that edge is invisible.
        assert!(
            caret.x + caret.width <= ti.width - theme.well_pad_x + 0.01,
            "caret {caret:?} ends past the inner box"
        );
    }

    #[test]
    fn hover_requests_text_cursor() {
        use crate::{CursorIcon, CursorState};
        let mut ti = TextInput::new(5.0, 6.0, 120.0, 24.0).with_value("hi".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();

        // Pointer over the field → I-beam.
        let hover = InputState {
            mouse_x: 30.0,
            mouse_y: 12.0,
            ..Default::default()
        };
        let mut cursor = CursorState::new();
        {
            let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &hover, 800.0, 600.0)
                .with_cursor(&mut cursor);
            ti.draw(0, &mut ctx);
        }
        assert_eq!(cursor.resolve(), CursorIcon::Text);

        // Pointer elsewhere → no request.
        let away = InputState {
            mouse_x: 500.0,
            mouse_y: 500.0,
            ..Default::default()
        };
        let mut cursor = CursorState::new();
        {
            let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &away, 800.0, 600.0)
                .with_cursor(&mut cursor);
            ti.draw(0, &mut ctx);
        }
        assert_eq!(cursor.resolve(), CursorIcon::Default);
    }

    #[test]
    fn multiline_focused_field_requests_ime() {
        let mut ti = TextInput::new(0.0, 0.0, 120.0, 80.0)
            .with_multiline(true)
            .with_value("line one\nline two".to_string());
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();

        focus.focus(0);
        focus.begin_frame(&input);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &input);
        assert!(
            focus.ime_request().is_some(),
            "a focused multiline field requests IME"
        );
    }

    /// A focused 3-row textarea of 20 lines, at (10, 10), drawn once with
    /// its caret at the end: scrolled to the bottom.
    fn tall_area(focus: &mut FocusState, list: &mut DrawList, theme: &Theme) -> TextInput {
        let text = (1..=20)
            .map(|n| format!("line {n}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut ti = TextInput::new(10.0, 10.0, 200.0, 60.0)
            .with_multiline(true)
            .with_value(text);
        focus.focus(0);
        draw_input(&mut ti, 0, focus, list, theme, &away());
        ti
    }

    /// The pointer outside every field, and nothing else.
    fn away() -> InputState {
        InputState {
            mouse_x: 500.0,
            mouse_y: 500.0,
            ..Default::default()
        }
    }

    /// `lines` of the wheel over the field at (10, 10).
    fn wheel(lines: f32) -> InputState {
        InputState {
            mouse_x: 50.0,
            mouse_y: 30.0,
            scroll_delta: lines,
            ..Default::default()
        }
    }

    #[test]
    fn the_wheel_scrolls_a_textarea_and_the_scroll_stays_until_the_caret_moves() {
        let (mut focus, mut list, theme) = (FocusState::new(), DrawList::new(), Theme::default());
        let mut ti = tall_area(&mut focus, &mut list, &theme);
        let bottom = ti.scroll_offset;
        assert!(bottom > 0.0, "the caret at the end scrolled the field down");
        let line = theme.font_size * 1.25;

        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &wheel(2.0));
        assert!((ti.scroll_offset - (bottom - 2.0 * line)).abs() < 0.01);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &away());
        assert!(
            (ti.scroll_offset - (bottom - 2.0 * line)).abs() < 0.01,
            "a frame without a move or an edit keeps the wheel's scroll"
        );

        let typed = InputState {
            text_input: "x".into(),
            ..away()
        };
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &typed);
        assert!(
            ti.scroll_offset >= bottom - 0.01,
            "typing brings the caret back into view"
        );
    }

    #[test]
    fn the_wheel_stops_at_either_end_of_a_textarea() {
        let (mut focus, mut list, theme) = (FocusState::new(), DrawList::new(), Theme::default());
        let mut ti = tall_area(&mut focus, &mut list, &theme);
        let bottom = ti.scroll_offset;
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &wheel(-50.0));
        assert!(
            (ti.scroll_offset - bottom).abs() < 0.01,
            "no further than the last line"
        );
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &wheel(500.0));
        assert_eq!(ti.scroll_offset, 0.0);
    }

    #[test]
    fn the_wheel_scrolls_an_unfocused_textarea_but_not_one_it_was_claimed_from() {
        let (mut focus, mut list, theme) = (FocusState::new(), DrawList::new(), Theme::default());
        let mut ti = tall_area(&mut focus, &mut list, &theme);
        let bottom = ti.scroll_offset;
        focus.focus(1);

        let claimed = InputState {
            scroll_consumed: true,
            ..wheel(2.0)
        };
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &claimed);
        assert_eq!(
            ti.scroll_offset, bottom,
            "an inner scrollable took the wheel"
        );

        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &wheel(2.0));
        assert!(ti.scroll_offset < bottom);
    }

    // ---- Password / masking ----

    #[test]
    fn password_builder_sets_bullet_mask() {
        assert_eq!(
            TextInput::new(0.0, 0.0, 100.0, 24.0).password().mask,
            Some('•')
        );
        assert_eq!(
            TextInput::new(0.0, 0.0, 100.0, 24.0).with_mask('*').mask,
            Some('*')
        );
        assert_eq!(make_input("x").mask, None, "unmasked by default");
    }

    #[test]
    fn display_value_masks_per_char_but_value_is_plaintext() {
        let ti = make_input("secret").password();
        assert_eq!(ti.value, "secret", "value stays plaintext");
        assert_eq!(
            &*ti.display_value(),
            "••••••",
            "display is one bullet per char"
        );
        // Unmasked borrows the value unchanged.
        let plain = make_input("secret");
        assert_eq!(&*plain.display_value(), "secret");
    }

    #[test]
    fn masked_byte_mapping_roundtrips_multibyte() {
        // "aé☃" — a=1 byte, é=2 bytes, ☃=3 bytes (value len 6); 3 chars.
        let ti = make_input("aé☃").with_mask('*'); // '*' is 1 byte
        // value byte → display byte (char index * 1).
        assert_eq!(ti.value_to_display_byte(0), 0);
        assert_eq!(ti.value_to_display_byte(1), 1); // after 'a' → char 1
        assert_eq!(ti.value_to_display_byte(3), 2); // after 'é' → char 2
        assert_eq!(ti.value_to_display_byte(6), 3); // end → char 3
        // display byte → value byte.
        assert_eq!(ti.display_to_value_byte(0), 0);
        assert_eq!(ti.display_to_value_byte(1), 1);
        assert_eq!(ti.display_to_value_byte(2), 3);
        assert_eq!(ti.display_to_value_byte(3), 6);
    }

    #[test]
    fn masked_byte_mapping_with_multibyte_mask_glyph() {
        // '•' is 3 bytes; two value chars → display "••" (6 bytes).
        let ti = make_input("hi").password();
        assert_eq!(ti.value_to_display_byte(1), 3, "char 1 → 1 * 3 bytes");
        assert_eq!(ti.value_to_display_byte(2), 6);
        assert_eq!(ti.display_to_value_byte(3), 1);
        assert_eq!(ti.display_to_value_byte(6), 2);
    }

    #[test]
    fn masked_field_renders_bullets_not_plaintext() {
        let mut ti = make_input("hunter2").password();
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        focus.begin_frame(&input);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &input);
        let drawn = &list.texts.last().expect("a text block was drawn").content;
        assert_eq!(drawn, "•••••••", "renders one bullet per char");
        assert!(!drawn.contains("hunter2"), "plaintext must never be drawn");
    }

    #[test]
    fn masked_field_forces_single_line_enter() {
        // multiline + mask: Enter must NOT insert a newline (passwords are single-line).
        let mut ti = make_input("pw").with_multiline(true).password();
        ti.cursor_pos = 1;
        let mut ev = fake_input();
        ev.enter_pressed = true;
        ti.process_keyboard(&ev);
        assert_eq!(
            ti.value, "pw",
            "masked field ignores multiline newline insertion"
        );
    }

    #[test]
    fn masked_editing_operates_on_plaintext() {
        // Typing and backspace mutate the real value, not the mask.
        let mut ti = make_input("").password();
        let mut ev = fake_input();
        ev.text_input = "ab".to_string();
        ti.process_keyboard(&ev);
        assert_eq!(ti.value, "ab");
        let mut bs = fake_input();
        bs.backspace_pressed = true;
        ti.process_keyboard(&bs);
        assert_eq!(ti.value, "a");
        assert_eq!(&*ti.display_value(), "•");
    }

    #[test]
    fn initial_cursor_at_end() {
        let ti = make_input("hello");
        assert_eq!(ti.cursor_pos, 5);
        assert_eq!(ti.selection_start, None);
    }

    #[test]
    fn empty_input_cursor_at_zero() {
        let ti = make_input("");
        assert_eq!(ti.cursor_pos, 0);
    }

    #[test]
    fn delete_selection_works() {
        let mut ti = make_input("abcdef");
        ti.selection_start = Some(1);
        ti.cursor_pos = 4;
        let deleted = ti.delete_selection();
        assert_eq!(deleted.as_deref(), Some("bcd"));
        assert_eq!(ti.value, "aef");
        assert_eq!(ti.cursor_pos, 1);
        assert_eq!(ti.selection_start, None);
    }

    #[test]
    fn backspace_deletes_before_cursor() {
        let mut ti = make_input("abc");
        ti.cursor_pos = 2;
        ti.delete_before_cursor();
        assert_eq!(ti.value, "ac");
        assert_eq!(ti.cursor_pos, 1);
    }

    #[test]
    fn backspace_deletes_selection_first() {
        let mut ti = make_input("abcdef");
        ti.selection_start = Some(1);
        ti.cursor_pos = 4;
        ti.delete_before_cursor();
        assert_eq!(ti.value, "aef");
        assert_eq!(ti.cursor_pos, 1);
    }

    #[test]
    fn delete_after_cursor_works() {
        let mut ti = make_input("abc");
        ti.cursor_pos = 1;
        ti.delete_after_cursor();
        assert_eq!(ti.value, "ac");
        assert_eq!(ti.cursor_pos, 1);
    }

    #[test]
    fn cursor_left_right() {
        let mut ti = make_input("hi");
        assert_eq!(ti.cursor_pos, 2);
        ti.cursor_left(&[]);
        assert_eq!(ti.cursor_pos, 1);
        ti.cursor_left(&[]);
        assert_eq!(ti.cursor_pos, 0);
        ti.cursor_left(&[]); // no-op
        assert_eq!(ti.cursor_pos, 0);
        ti.cursor_right(&[]);
        assert_eq!(ti.cursor_pos, 1);
        ti.cursor_right(&[]);
        assert_eq!(ti.cursor_pos, 2);
        ti.cursor_right(&[]); // no-op
        assert_eq!(ti.cursor_pos, 2);
    }

    #[test]
    fn home_end() {
        // Single-line Home/End jump to document start/end via the keyboard path.
        let mut ti = make_input("hello world");
        ti.cursor_pos = 5;
        let mut home = fake_input();
        home.key_home = true;
        ti.process_keyboard(&home);
        assert_eq!(ti.cursor_pos, 0);
        let mut end = fake_input();
        end.key_end = true;
        ti.process_keyboard(&end);
        assert_eq!(ti.cursor_pos, 11);
    }

    #[test]
    fn field_in_a_layer_joins_that_layers_tab_ring() {
        let mut ti = make_input("hi");
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        let tab = InputState {
            nav: crate::NavInput {
                next: true,
                ..Default::default()
            },
            ..InputState::default()
        };
        focus.begin_frame(&tab);
        focus.register(1); // a base-layer widget under the modal
        {
            let mut ctx =
                DrawContext::new(&mut list, &mut focus, &theme, &tab, 800.0, 600.0).with_layer(0);
            ti.draw(9, &mut ctx);
        }
        focus.end_frame(Some(0));
        assert_eq!(focus.focused(), Some(9), "Tab stays in the layer");
    }

    #[test]
    fn invalid_field_wears_the_error_border() {
        let theme = Theme::default();
        let border_of = |invalid: bool| {
            let mut ti = make_input("hi").with_invalid(invalid);
            let mut focus = FocusState::new();
            let mut list = DrawList::new();
            draw_input(&mut ti, 1, &mut focus, &mut list, &theme, &fake_input());
            list.chrome_instances().next().unwrap().border
        };
        assert_ne!(border_of(false), border_of(true));
        assert_eq!(
            border_of(true),
            crate::StyleResolver::new(&theme).color(StyleKey::Error)
        );
    }

    #[test]
    fn select_all_works() {
        let mut ti = make_input("hello");
        ti.select_all();
        assert_eq!(ti.selection_start, Some(0));
        assert_eq!(ti.cursor_pos, 5);
        assert_eq!(ti.selected_text(), Some("hello"));
    }

    #[test]
    fn selection_range_ordered() {
        let mut ti = make_input("abcdef");
        ti.selection_start = Some(4);
        ti.cursor_pos = 1;
        let range = ti.selection_range();
        assert_eq!(range, Some((1, 4)));
    }

    #[test]
    fn text_insertion_deletes_selection() {
        let mut ti = make_input("hello");
        ti.selection_start = Some(1);
        ti.cursor_pos = 4;
        let mut input = fake_input();
        input.text_input = "XY".to_string();
        ti.process_keyboard(&input);
        assert_eq!(ti.value, "hXYo");
        assert_eq!(ti.cursor_pos, 3);
        assert_eq!(ti.selection_start, None);
    }

    #[test]
    fn ctrl_a_selects_all() {
        let mut ti = make_input("hello world");
        let mut input = fake_input();
        input.ctrl_pressed = true;
        input.text_input = "a".to_string();
        ti.process_keyboard(&input);
        assert_eq!(ti.selection_start, Some(0));
        assert_eq!(ti.cursor_pos, 11);
    }

    #[test]
    fn explicit_shortcut_selects_all_without_text_input() {
        let mut ti = make_input("hello world");
        let input = InputState {
            key_select_all: true,
            ..Default::default()
        };
        ti.process_keyboard(&input);
        assert_eq!(ti.selection_range(), Some((0, 11)));
    }

    #[test]
    fn the_clear_shortcut_empties_the_whole_field() {
        let mut ti = make_input("first line\nsecond line");
        ti.multiline = true;
        ti.cursor_pos = 14;
        ti.selection_start = Some(3);
        ti.scroll_offset = 40.0;
        ti.horizontal_scroll_offset = 12.0;
        let input = InputState {
            key_clear: true,
            ..Default::default()
        };
        ti.process_keyboard(&input);
        assert_eq!(ti.value, "");
        assert_eq!(ti.cursor_pos, 0);
        assert_eq!(ti.selection_range(), None);
        assert_eq!((ti.scroll_offset, ti.horizontal_scroll_offset), (0.0, 0.0));
    }

    /// Handle one frame of keys that set `flag` and type `typed`.
    fn keys(ti: &mut TextInput, typed: &str, flag: fn(&mut InputState)) {
        let mut input = InputState {
            text_input: typed.to_owned(),
            ..Default::default()
        };
        flag(&mut input);
        ti.process_keyboard(&input);
    }

    fn type_chars(ti: &mut TextInput, typed: &str) {
        for character in typed.chars() {
            keys(ti, &character.to_string(), |_| {});
        }
    }

    fn undo(ti: &mut TextInput) {
        keys(ti, "", |input| input.key_undo = true);
    }

    fn redo(ti: &mut TextInput) {
        keys(ti, "", |input| input.key_redo = true);
    }

    #[test]
    fn undo_takes_back_a_run_of_typing_and_redo_makes_it_again() {
        let mut ti = make_input("say ");
        type_chars(&mut ti, "hello");
        assert_eq!(ti.value, "say hello");
        undo(&mut ti);
        assert_eq!((ti.value.as_str(), ti.cursor_pos), ("say ", 4));
        undo(&mut ti);
        assert_eq!(ti.value, "say ", "nothing before the run to undo");
        redo(&mut ti);
        assert_eq!((ti.value.as_str(), ti.cursor_pos), ("say hello", 9));
    }

    #[test]
    fn every_kind_of_edit_can_be_undone() {
        let mut ti = make_input("one");
        ti.multiline = true;
        let clipboard = Rc::new(RefCell::new(String::from(" two")));
        let get = clipboard.clone();
        ti.set_clipboard_get(move || get.borrow().clone());
        let set = clipboard.clone();
        ti.set_clipboard_set(move |text| *set.borrow_mut() = text);
        keys(&mut ti, "", |input| input.key_paste = true);
        keys(&mut ti, "", |input| input.enter_pressed = true);
        type_chars(&mut ti, "xyz");
        keys(&mut ti, "", |input| input.backspace_pressed = true);
        ti.selection_start = Some(0);
        ti.cursor_pos = 3;
        keys(&mut ti, "", |input| input.key_cut = true);
        assert_eq!(ti.value, " two\nxy");
        keys(&mut ti, "", |input| input.key_clear = true);
        assert_eq!(ti.value, "");
        for expected in [
            " two\nxy",
            "one two\nxy",
            "one two\nxyz",
            "one two\n",
            "one two",
            "one",
        ] {
            undo(&mut ti);
            assert_eq!(ti.value, expected);
        }
        undo(&mut ti);
        assert_eq!(ti.value, "one");
    }

    #[test]
    fn undoing_a_deleted_selection_selects_it_again() {
        let mut ti = make_input("hello world");
        ti.selection_start = Some(5);
        ti.cursor_pos = 11;
        type_chars(&mut ti, "!");
        assert_eq!(ti.value, "hello!");
        undo(&mut ti);
        assert_eq!(ti.value, "hello world");
        assert_eq!(ti.selection_range(), Some((5, 11)));
    }

    #[test]
    fn the_shortcut_letters_undo_and_redo_where_a_host_sets_no_flag() {
        let mut ti = make_input("");
        type_chars(&mut ti, "ab");
        let ctrl = |letter: &str, shift: bool| InputState {
            ctrl_pressed: true,
            shift_pressed: shift,
            text_input: letter.to_owned(),
            ..Default::default()
        };
        ti.process_keyboard(&ctrl("z", false));
        assert_eq!(ti.value, "");
        ti.process_keyboard(&ctrl("Z", true));
        assert_eq!(ti.value, "ab");
    }

    #[test]
    fn text_set_from_outside_forgets_the_history() {
        let mut ti = make_input("");
        type_chars(&mut ti, "typed");
        ti.set_value("another draft");
        undo(&mut ti);
        assert_eq!(ti.value, "another draft");
        type_chars(&mut ti, "!");
        ti.clear();
        undo(&mut ti);
        assert_eq!(ti.value, "");
    }

    #[test]
    fn a_masked_field_keeps_no_history() {
        let mut ti = make_input("").password();
        type_chars(&mut ti, "secret");
        assert_eq!(ti.history.steps(), (0, 0));
        undo(&mut ti);
        assert_eq!(ti.value, "secret");
    }

    #[test]
    fn cut_without_clipboard_does_not_delete_selection() {
        let mut ti = make_input("hello");
        ti.selection_start = Some(0);
        ti.cursor_pos = 5;
        let input = InputState {
            key_cut: true,
            ..Default::default()
        };
        ti.process_keyboard(&input);
        assert_eq!(ti.value, "hello");
        assert_eq!(ti.selection_range(), Some((0, 5)));
    }

    #[test]
    fn shift_arrow_extends_selection() {
        let mut ti = make_input("abcd");
        // Start with cursor at 2, press shift+left.
        ti.cursor_pos = 2;
        let mut input = fake_input();
        input.shift_pressed = true;
        input.key_left = true;
        ti.process_keyboard(&input);
        assert_eq!(ti.selection_start, Some(2));
        assert_eq!(ti.cursor_pos, 1);

        // Now press shift+left again.
        let mut input2 = fake_input();
        input2.shift_pressed = true;
        input2.key_left = true;
        ti.process_keyboard(&input2);
        assert_eq!(ti.cursor_pos, 0);

        // Without shift, arrow should clear selection and jump to the right end.
        let mut input3 = fake_input();
        input3.key_right = true;
        ti.process_keyboard(&input3);
        assert_eq!(ti.selection_start, None);
        assert_eq!(ti.cursor_pos, 2);
    }

    #[test]
    fn cursor_moves_by_char_not_byte_multibyte() {
        // "é" is 2 UTF-8 bytes, "あ" is 3 bytes.
        let mut ti = make_input("éXあ");
        // Cursor starts at end (byte 6: 2 + 1 + 3).
        assert_eq!(ti.cursor_pos, 6);

        // Move left: should skip "あ" (3 bytes) → byte 3 (after 'X').
        ti.cursor_left(&[]);
        assert_eq!(ti.cursor_pos, 3, "left from end should land after X");

        // Move left again: skip 'X' (1 byte) → byte 2 (after 'é').
        ti.cursor_left(&[]);
        assert_eq!(ti.cursor_pos, 2, "left from X should land after é");

        // Move left again: skip 'é' (2 bytes) → byte 0.
        ti.cursor_left(&[]);
        assert_eq!(ti.cursor_pos, 0, "left from é should land at start");

        // Move right: skip 'é' (2 bytes) → byte 2.
        ti.cursor_right(&[]);
        assert_eq!(ti.cursor_pos, 2, "right from start should land after é");

        // Move right: skip 'X' (1 byte) → byte 3.
        ti.cursor_right(&[]);
        assert_eq!(ti.cursor_pos, 3, "right from é should land after X");

        // Move right: skip 'あ' (3 bytes) → byte 6.
        ti.cursor_right(&[]);
        assert_eq!(ti.cursor_pos, 6, "right from X should land at end");
    }

    // ---- RTL / bidi editing ----

    #[test]
    fn with_direction_sets_field_direction_default_auto() {
        let rtl = TextInput::new(0.0, 0.0, 200.0, 24.0).with_direction(crate::TextDirection::Rtl);
        assert_eq!(rtl.direction, crate::TextDirection::Rtl);
        assert_eq!(
            TextInput::new(0.0, 0.0, 10.0, 10.0).direction,
            crate::TextDirection::Auto,
            "fields default to auto direction"
        );
    }

    #[test]
    fn focused_arrows_move_visually_for_ltr() {
        // Visual Left/Right must coincide with logical prev/next for LTR content
        // — a regression guard that the new visual-movement wiring leaves the
        // common case untouched. Movement runs inside `draw` (which builds the
        // visual layout), so we drive it through focused frames.
        let mut ti = make_input("hello");
        ti.cursor_pos = 5;
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        focus.focus(0);

        let mut left = fake_input();
        left.key_left = true;
        focus.begin_frame(&left);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &left);
        assert_eq!(ti.cursor_pos, 4, "visual-left from end steps back one char");

        let mut right = fake_input();
        right.key_right = true;
        focus.begin_frame(&right);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &right);
        assert_eq!(ti.cursor_pos, 5, "visual-right returns to the end");
    }

    #[test]
    fn focused_arrow_moves_caret_in_rtl_value() {
        // An RTL value lays out right-to-left; cosmic assigns bidi levels
        // regardless of which faces are installed, so visual movement engages.
        // The logical end of RTL text is the visual *left* edge, so a visual
        // Right step moves rightward into the text. We assert only that the
        // caret moves (the exact byte depends on the shaped run), confirming the
        // visual-movement path is wired for RTL content.
        let mut ti = make_input("אבג"); // three Hebrew letters
        let start = ti.cursor_pos; // logical end of the value
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();
        focus.focus(0);

        let mut right = fake_input();
        right.key_right = true;
        focus.begin_frame(&right);
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &right);
        assert_ne!(
            ti.cursor_pos, start,
            "a visual arrow moves the caret in RTL text"
        );
    }

    #[test]
    fn active_selection_adds_a_fill_quad() {
        // The bidi selection-rect path must still draw a highlight for a plain
        // contiguous selection. Compare vertex counts with and without an active
        // selection on an otherwise identical focused field.
        let theme = Theme::default();
        let mut focus = FocusState::new();
        focus.focus(0);

        let mut plain = make_input("hello");
        plain.cursor_pos = 5;
        let mut l0 = DrawList::new();
        focus.begin_frame(&fake_input());
        draw_input(&mut plain, 0, &mut focus, &mut l0, &theme, &fake_input());
        // Filled quads take the instanced-chrome fast path under a translate-only
        // transform, so the selection rectangle lands in `chrome_instances`.
        let base = l0.chrome_instance_count();

        let mut sel = make_input("hello");
        sel.cursor_pos = 4;
        sel.selection_start = Some(1);
        let mut l1 = DrawList::new();
        focus.begin_frame(&fake_input());
        draw_input(&mut sel, 0, &mut focus, &mut l1, &theme, &fake_input());
        assert!(
            l1.chrome_instance_count() > base,
            "an active selection adds at least one fill quad ({} vs {})",
            l1.chrome_instance_count(),
            base
        );
    }

    #[test]
    fn single_line_selection_band_is_vertically_centred() {
        // The single-line selection highlight must bracket the glyph body — its
        // band is centred on the field box, not anchored at the text line-box top
        // (which is tuned to baseline-place glyphs and so rides ~0.25em high).
        // Regression guard for the selection appearing shifted up over the text.
        let theme = Theme::default();
        let mut focus = FocusState::new();
        focus.focus(0);

        let mut ti = make_input("hello"); // box at y=0, height=24
        ti.selection_start = Some(0);
        ti.cursor_pos = ti.value.len();
        let mut list = DrawList::new();
        focus.begin_frame(&fake_input());
        draw_input(&mut ti, 0, &mut focus, &mut list, &theme, &fake_input());

        // The selection fill is the only selection-`bg` chrome quad.
        let sel = list
            .chrome_instances()
            .find(|c| c.bg == theme.selection)
            .expect("a focused selection draws a selection-filled quad");
        let box_centre = ti.y + ti.height / 2.0;
        let band_centre = sel.rect[1] + sel.rect[3] / 2.0;
        assert!(
            (band_centre - box_centre).abs() < 1.0,
            "selection band centre ({band_centre}) should sit on the box centre ({box_centre})"
        );
    }

    #[test]
    fn cut_with_clipboard() {
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let mut ti = make_input("hello world");
        ti.selection_start = Some(0);
        ti.cursor_pos = 5; // select "hello"
        ti.set_clipboard_set({
            let copied = copied.clone();
            move |t| *copied.borrow_mut() = t
        });
        ti.cut();
        assert_eq!(ti.value, " world");
        assert_eq!(ti.cursor_pos, 0);
        assert_eq!(ti.selection_start, None);
        assert_eq!(*copied.borrow(), "hello");
    }

    #[test]
    fn a_masked_field_neither_copies_nor_cuts() {
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let mut ti = make_input("hunter2").password();
        ti.select_all();
        ti.set_clipboard_set({
            let copied = copied.clone();
            move |t| *copied.borrow_mut() = t
        });
        ti.copy();
        ti.cut();
        assert_eq!(*copied.borrow(), "", "nothing reached the clipboard");
        assert_eq!(ti.value, "hunter2", "the cut took nothing out");
    }

    #[test]
    fn a_wiped_field_keeps_no_text() {
        let mut ti = make_input("one\ntwo").with_multiline(true);
        ti.paragraphs.sync(&ti.value, FIELD);
        ti.wipe();
        assert_eq!(ti.value, "");
        assert_eq!(ti.cursor_pos, 0);
        assert_eq!(ti.paragraphs.len(), 0);
    }

    #[test]
    fn copy_with_clipboard() {
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let mut ti = make_input("hello world");
        ti.selection_start = Some(6);
        ti.cursor_pos = 11; // select "world"
        ti.set_clipboard_set({
            let copied = copied.clone();
            move |t| *copied.borrow_mut() = t
        });
        ti.copy();
        // Value unchanged after copy.
        assert_eq!(ti.value, "hello world");
        assert_eq!(ti.selection_start, Some(6));
        assert_eq!(ti.cursor_pos, 11);
        assert_eq!(*copied.borrow(), "world");
    }

    #[test]
    fn paste_with_clipboard() {
        let mut ti = make_input("heo");
        ti.cursor_pos = 2; // between 'e' and 'o'
        ti.set_clipboard_get(|| "ll".to_string());
        ti.paste();
        assert_eq!(ti.value, "hello");
        assert_eq!(ti.cursor_pos, 4);
    }

    #[test]
    fn paste_replaces_selection() {
        let mut ti = make_input("hello world");
        ti.selection_start = Some(6);
        ti.cursor_pos = 11; // select "world"
        ti.set_clipboard_get(|| "there".to_string());
        ti.paste();
        assert_eq!(ti.value, "hello there");
        assert_eq!(ti.cursor_pos, 11);
        assert_eq!(ti.selection_start, None);
    }

    #[test]
    fn ctrl_x_cut_with_clipboard() {
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let mut ti = make_input("abcdef");
        ti.selection_start = Some(1);
        ti.cursor_pos = 4; // select "bcd"
        ti.set_clipboard_set({
            let copied = copied.clone();
            move |t| *copied.borrow_mut() = t
        });
        let mut input = fake_input();
        input.ctrl_pressed = true;
        // Ctrl+X: the 'x' may come as ASCII control code 0x18 or as the letter 'x'.
        input.text_input = "\x18".to_string();
        ti.process_keyboard(&input);
        assert_eq!(ti.value, "aef");
        assert_eq!(*copied.borrow(), "bcd");
    }

    #[test]
    fn ctrl_c_copy_with_clipboard() {
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let mut ti = make_input("abcdef");
        ti.selection_start = Some(2);
        ti.cursor_pos = 5; // select "cde"
        ti.set_clipboard_set({
            let copied = copied.clone();
            move |t| *copied.borrow_mut() = t
        });
        let mut input = fake_input();
        input.ctrl_pressed = true;
        input.text_input = "\x03".to_string(); // Ctrl+C ASCII code
        ti.process_keyboard(&input);
        assert_eq!(ti.value, "abcdef"); // unchanged
        assert_eq!(*copied.borrow(), "cde");
    }

    #[test]
    fn ctrl_v_paste_with_clipboard() {
        let mut ti = make_input("helo");
        ti.cursor_pos = 3; // between 'l' and 'o'
        ti.set_clipboard_get(|| "l".to_string());
        let mut input = fake_input();
        input.ctrl_pressed = true;
        input.text_input = "\x16".to_string(); // Ctrl+V ASCII code
        ti.process_keyboard(&input);
        assert_eq!(ti.value, "hello");
        assert_eq!(ti.cursor_pos, 4);
    }

    /// Clicking one input then the other (across frames) hands focus to exactly
    /// one — the old `focused: bool` bug let multiple inputs activate at once.
    #[test]
    fn two_inputs_cannot_both_be_focused() {
        let mut a = TextInput::new(0.0, 0.0, 100.0, 24.0);
        let mut b = TextInput::new(0.0, 40.0, 100.0, 24.0);
        let mut focus = FocusState::new();
        let mut list = DrawList::new();
        let theme = Theme::default();

        // A frame in which the mouse clicks at (x, y).
        let click_at = |x: f32, y: f32| InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_clicked: true,
            ..Default::default()
        };

        // Frame 1: click input A.
        let input = click_at(10.0, 10.0);
        focus.begin_frame(&input);
        draw_input(&mut a, 0, &mut focus, &mut list, &theme, &input);
        draw_input(&mut b, 1, &mut focus, &mut list, &theme, &input);
        focus.end_frame(None);
        assert!(focus.is_focused(0));
        assert!(!focus.is_focused(1));

        // Frame 2: click input B — focus moves, A loses it.
        let input = click_at(10.0, 50.0);
        focus.begin_frame(&input);
        draw_input(&mut a, 0, &mut focus, &mut list, &theme, &input);
        draw_input(&mut b, 1, &mut focus, &mut list, &theme, &input);
        focus.end_frame(None);
        assert!(!focus.is_focused(0));
        assert!(focus.is_focused(1));

        // Frame 3: click empty space — both blur.
        let input = click_at(500.0, 500.0);
        focus.begin_frame(&input);
        draw_input(&mut a, 0, &mut focus, &mut list, &theme, &input);
        draw_input(&mut b, 1, &mut focus, &mut list, &theme, &input);
        focus.end_frame(None);
        assert!(!focus.is_focused(0));
        assert!(!focus.is_focused(1));
        assert_eq!(focus.focused(), None);
    }

    // ---- Multi-line behaviour ----

    /// How the keyboard tests lay a multi-line field out.
    const FIELD: FieldText<'static> = FieldText {
        font_size: 16.0,
        wrap: WrapMode::WordOrGlyph,
        max_width: 1000.0,
        direction: crate::TextDirection::Auto,
        font: None,
    };

    /// Build a `[CaretPos]` layout matching what a multiline field lays out, so
    /// keyboard tests can check where vertical nav / line Home-End land.
    fn caret_layout(text: &str) -> Vec<CaretPos> {
        DrawList::new()
            .caret_layout(&FIELD.block(text, 0.0, 0.0))
            .to_vec()
    }

    /// Handle `input` as a focused multi-line field does, laid out as
    /// [`FIELD`], off-screen.
    fn keys_laid_out(ti: &mut TextInput, input: &InputState) {
        let mut list = DrawList::new();
        ti.handle_keyboard(input, Some((&mut list, FIELD)), &[]);
    }

    #[test]
    fn enter_inserts_newline_only_when_multiline() {
        // Single-line: Enter is left for the caller (no value change).
        let mut single = make_input("ab");
        single.cursor_pos = 1;
        let mut ev = fake_input();
        ev.enter_pressed = true;
        single.process_keyboard(&ev);
        assert_eq!(
            single.value, "ab",
            "single-line Enter must not insert a newline"
        );

        // Multiline: Enter inserts '\n' at the cursor and advances.
        let mut multi = make_input("ab").with_multiline(true);
        multi.cursor_pos = 1;
        let mut ev2 = fake_input();
        ev2.enter_pressed = true;
        multi.process_keyboard(&ev2);
        assert_eq!(multi.value, "a\nb");
        assert_eq!(multi.cursor_pos, 2);
    }

    #[test]
    fn up_down_move_across_lines() {
        // Two short lines; the layout is unambiguous.
        let mut ti = make_input("foo\nbar").with_multiline(true);
        let layout = caret_layout("foo\nbar");
        // Put the cursor at the end of line 0 ("foo", byte 3).
        ti.cursor_pos = 3;
        // Down → land on line 1.
        let mut down = fake_input();
        down.key_down = true;
        keys_laid_out(&mut ti, &down);
        assert_eq!(
            caret_for_byte(&layout, ti.cursor_pos).line,
            1,
            "down moves to line 1"
        );
        // Up → back to line 0.
        let mut up = fake_input();
        up.key_up = true;
        keys_laid_out(&mut ti, &up);
        assert_eq!(
            caret_for_byte(&layout, ti.cursor_pos).line,
            0,
            "up returns to line 0"
        );
    }

    #[test]
    fn up_at_top_and_down_at_bottom_go_to_the_text_edges() {
        let mut ti = make_input("foo\nbar").with_multiline(true);
        ti.cursor_pos = 1; // line 0
        let mut up = fake_input();
        up.key_up = true;
        keys_laid_out(&mut ti, &up);
        assert_eq!(ti.cursor_pos, 0, "up on the first line goes to the start");

        ti.cursor_pos = 5; // line 1 ("bar"), not at its end
        let mut down = fake_input();
        down.key_down = true;
        keys_laid_out(&mut ti, &down);
        assert_eq!(ti.cursor_pos, 7, "down on the last line goes to the end");
    }

    #[test]
    fn shift_down_on_the_last_line_selects_the_rest() {
        let mut ti = make_input("foo\nbar").with_multiline(true);
        ti.cursor_pos = 5;
        let mut ev = fake_input();
        ev.key_down = true;
        ev.shift_pressed = true;
        keys_laid_out(&mut ti, &ev);
        assert_eq!(ti.selection_range(), Some((5, 7)));
    }

    #[test]
    fn shift_down_extends_selection() {
        let mut ti = make_input("foo\nbar").with_multiline(true);
        ti.cursor_pos = 1;
        let mut ev = fake_input();
        ev.key_down = true;
        ev.shift_pressed = true;
        keys_laid_out(&mut ti, &ev);
        assert_eq!(
            ti.selection_start,
            Some(1),
            "shift+down anchors the selection at the old caret"
        );
        assert!(ti.cursor_pos > 1, "caret moved down");
    }

    #[test]
    fn desired_caret_x_sticks_then_resets_on_horizontal_move() {
        // A long line then a short line then a long line. Moving down from a far
        // column on line 0 should keep the column across the short middle line.
        let text = "abcdefghij\nx\nabcdefghij";
        let mut ti = make_input(text).with_multiline(true);
        let layout = caret_layout(text);
        // Place the caret near the end of line 0 (byte 10, the '\n').
        ti.cursor_pos = 10;
        let start_x = caret_for_byte(&layout, ti.cursor_pos).x;

        let mut down = fake_input();
        down.key_down = true;
        keys_laid_out(&mut ti, &down);
        // Now on the short line (line 1) — clamped near its end.
        assert_eq!(caret_for_byte(&layout, ti.cursor_pos).line, 1);

        // Down again — sticky column should land near the original x on line 2,
        // NOT clamped to the short middle line's end.
        keys_laid_out(&mut ti, &down);
        let landed = caret_for_byte(&layout, ti.cursor_pos);
        assert_eq!(landed.line, 2);
        assert!(
            (landed.x - start_x).abs() < 30.0,
            "sticky column preserved across the short line (landed x {} vs start {})",
            landed.x,
            start_x,
        );

        // A horizontal move clears the sticky column.
        let mut left = fake_input();
        left.key_left = true;
        keys_laid_out(&mut ti, &left);
        assert!(
            ti.desired_caret_x.is_none(),
            "horizontal move resets the sticky column"
        );
    }

    #[test]
    fn home_end_are_line_relative_in_multiline() {
        let text = "hello\nworld";
        let mut ti = make_input(text).with_multiline(true);
        // Cursor in the middle of line 1 ("world", byte 8).
        ti.cursor_pos = 8;
        let mut home = fake_input();
        home.key_home = true;
        keys_laid_out(&mut ti, &home);
        assert_eq!(ti.cursor_pos, 6, "Home → start of line 1 (absolute byte 6)");
        let mut end = fake_input();
        end.key_end = true;
        keys_laid_out(&mut ti, &end);
        assert_eq!(ti.cursor_pos, 11, "End → end of line 1 (absolute byte 11)");
    }

    // ---- IME preedit composition (compose_preedit) ----

    /// The display a composition's spans draw: their texts, joined.
    fn joined(spans: &[TextSpan]) -> String {
        spans.iter().map(|s| s.text.as_str()).collect()
    }

    #[test]
    fn compose_preedit_empty_value_single_underlined_span() {
        let (spans, caret) = compose_preedit("", 0, "ㄓㄨ", None);
        assert_eq!(joined(&spans), "ㄓㄨ");
        assert_eq!(spans.len(), 1, "no before/after segments → one span");
        assert_eq!(spans[0].text, "ㄓㄨ");
        assert_eq!(spans[0].underline, Underline::Inherit);
        assert_eq!(spans[0].color, None, "preedit inherits the block colour");
        // Caret at end of preedit (no preedit_cursor): 'ㄓㄨ' is 6 bytes.
        assert_eq!(caret, 6);
    }

    #[test]
    fn compose_preedit_caret_mid_value_splices_in_order() {
        // value "abXYZ", caret after "ab" (byte 2), preedit "QQ".
        let (spans, caret) = compose_preedit("abXYZ", 2, "QQ", None);
        assert_eq!(joined(&spans), "abQQXYZ");
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].text, "ab");
        assert_eq!(spans[0].underline, Underline::None);
        assert_eq!(spans[1].text, "QQ");
        assert_eq!(spans[1].underline, Underline::Inherit);
        assert_eq!(spans[2].text, "XYZ");
        assert_eq!(spans[2].underline, Underline::None);
        // Caret at end of preedit: 2 (before) + 2 (preedit) = 4.
        assert_eq!(caret, 4);
    }

    #[test]
    fn compose_preedit_uses_preedit_cursor_start() {
        // preedit_cursor [1,1] → caret one byte into the preedit.
        let (_spans, caret) = compose_preedit("ab", 2, "QQ", Some([1, 1]));
        assert_eq!(caret, 2 + 1);
    }

    #[test]
    fn compose_preedit_at_value_start_omits_before_span() {
        let (spans, caret) = compose_preedit("xyz", 0, "PRE", None);
        assert_eq!(joined(&spans), "PRExyz");
        assert_eq!(spans.len(), 2, "empty before segment is omitted");
        assert_eq!(spans[0].text, "PRE");
        assert_eq!(spans[0].underline, Underline::Inherit);
        assert_eq!(spans[1].text, "xyz");
        assert_eq!(caret, 3);
    }

    #[test]
    fn compose_preedit_at_value_end_omits_after_span() {
        let (spans, _caret) = compose_preedit("xyz", 3, "PRE", None);
        assert_eq!(joined(&spans), "xyzPRE");
        assert_eq!(spans.len(), 2, "empty after segment is omitted");
        assert_eq!(spans[0].text, "xyz");
        assert_eq!(spans[1].text, "PRE");
        assert_eq!(spans[1].underline, Underline::Inherit);
    }

    #[test]
    fn compose_preedit_multibyte_value_and_preedit_on_boundaries() {
        // value "あい" (each 3 bytes), caret after first char (byte 3),
        // preedit "ん" (3 bytes).
        let (spans, caret) = compose_preedit("あい", 3, "ん", None);
        assert_eq!(joined(&spans), "あんい");
        assert_eq!(spans.len(), 3);
        assert_eq!(spans[0].text, "あ");
        assert_eq!(spans[1].text, "ん");
        assert_eq!(spans[2].text, "い");
        assert_eq!(caret, 6, "3 (before) + 3 (preedit)");
    }

    #[test]
    fn compose_preedit_cursor_past_end_is_clamped() {
        // A cursor_pos beyond the value length is clamped to value.len().
        let (spans, caret) = compose_preedit("ab", 999, "Q", None);
        assert_eq!(joined(&spans), "abQ");
        assert_eq!(caret, 3);
    }

    #[test]
    fn floor_char_boundary_snaps_into_multibyte() {
        // "é" = bytes [0,1]; index 1 is mid-char → snaps to 0.
        assert_eq!(floor_char_boundary("é", 1), 0);
        assert_eq!(floor_char_boundary("é", 2), 2);
        assert_eq!(floor_char_boundary("é", 99), 2, "clamped to len");
    }

    #[cfg(feature = "syntax-lua")]
    #[test]
    fn syntax_cache_rebuilds_only_for_value_or_configuration_changes() {
        let syntax = crate::SyntaxHighlighting::lua(crate::SyntaxTheme::default()).unwrap();
        let mut field = TextInput::new(0.0, 0.0, 200.0, 100.0)
            .with_multiline(true)
            .with_value("local x = 1")
            .with_syntax_highlighting(syntax.clone());

        field.update_syntax_cache();
        assert_eq!(field.syntax_rebuilds, 1);
        let first = field.syntax_ranges.clone();
        field.update_syntax_cache();
        assert_eq!(field.syntax_rebuilds, 1);
        assert!(std::sync::Arc::ptr_eq(&first, &field.syntax_ranges));

        field.value.push_str("\nreturn x");
        field.update_syntax_cache();
        assert_eq!(field.syntax_rebuilds, 2);
        assert!(!std::sync::Arc::ptr_eq(&first, &field.syntax_ranges));

        let mut changed_theme = crate::SyntaxTheme::default();
        changed_theme.keyword = [1.0, 0.0, 0.0, 1.0];
        field.set_syntax_highlighting(Some(crate::SyntaxHighlighting::lua(changed_theme).unwrap()));
        field.update_syntax_cache();
        assert_eq!(field.syntax_rebuilds, 3);
    }
}

#[cfg(test)]
#[path = "text_input_layout_tests.rs"]
mod layout_tests;

#[cfg(test)]
#[path = "text_input_fuzz_tests.rs"]
mod fuzz_tests;

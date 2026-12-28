//! Group list — a sidebar list whose items sit under collapsible group
//! headers (Forge's session sidebar): a project header, its sessions, and a
//! "… N older" row that folds the rest away.

use std::ops::Range;

use crate::SpriteId;
use crate::layout::Rect;
use crate::render::PhosphorIcon;
use crate::style::{Ink, StyleKey, StyleResolver, TextSize};
use crate::text::{TextBlock, vcentered_line_y};
use crate::{Edge, InputState};

use super::badge::{BADGE_COMPACT_HEIGHT, Badge, BadgeTone};
use super::material::{self, Material, Tone};
use super::scroll_view::{ScrollState, ScrollView};
use super::status_dot::{STATUS_DOT_SIZE, Status, asking_dot, status_dot};
use super::tree::{CARET_HALF, draw_disclosure};
use super::{DrawList, Icon, Thumb, scope_name};

/// Height of a header row, including the rule under it.
pub const GROUP_HEADER_HEIGHT: f32 = 23.0;
/// Height of an item row, including the rule under it.
pub const GROUP_ITEM_HEIGHT: f32 = 37.0;
/// Height of a "more" row, including the rule under it.
pub const GROUP_MORE_HEIGHT: f32 = 23.0;
/// Height of a line, including the rule under it.
pub const GROUP_LINE_HEIGHT: f32 = 20.0;
/// How far each nesting depth moves a row's content right.
pub const GROUP_DEPTH_INDENT: f32 = 11.0;

/// Left padding of a header, an item and a "more" row at depth 0.
const HEADER_PAD_LEFT: f32 = 8.0;
const ITEM_PAD_LEFT: f32 = 12.0;
/// Right padding of a header, and of items and "more" rows.
const HEADER_PAD_RIGHT: f32 = 10.0;
const ITEM_PAD_RIGHT: f32 = 9.0;
/// Gaps between a header's parts, and an item's.
const HEADER_GAP: f32 = 6.0;
const ITEM_GAP: f32 = 8.0;
/// Width of a header's disclosure column.
const CARET_W: f32 = 10.0;
/// A header's thumb size.
const HEADER_THUMB: f32 = 14.0;
/// The side of the image [`GroupHeader::mark`] draws.
pub const GROUP_HEADER_MARK: f32 = 12.0;
/// An item's content height (without its rule), and the centres of its two
/// text lines: a 14.3 px title line, a 2 px gap and a 13 px sub line,
/// centred in the row.
const ITEM_BODY: f32 = 36.0;
const TITLE_CY: f32 = 10.5;
const SUB_CY: f32 = 26.15;
/// The chip's top, and the centre of the meta (age) line under it.
const CHIP_TOP: f32 = 4.0;
const META_CY: f32 = 26.0;
/// The hover `⋯` key: its size, and how far it reaches past the right padding.
const KEY_SIZE: f32 = 15.0;
const KEY_OVERHANG: f32 = 3.0;
/// The gap between the end of a tree rail's tick and the dot it points at.
const RAIL_GAP: f32 = 2.0;
/// Width of a "more" row's leading `…` column.
const MORE_MARK_W: f32 = 6.0;
/// A line's left padding at depth 0, and the gap between its parts.
const LINE_PAD_LEFT: f32 = 15.0;
const LINE_GAP: f32 = 6.0;
/// A line's rail column: its width, and where in it the rail runs.
const LINE_RAIL_W: f32 = 12.0;
const LINE_RAIL_X: f32 = 4.0;
/// Width of a line's glyph column.
const LINE_GLYPH_W: f32 = 9.0;
/// The carve under header names (`--carve`).
const CARVE_ALPHA: u8 = 128;
/// A header's asking count: its dot, the dot's glow, and the gap to the
/// number.
const ASKING_DOT: f32 = 6.0;
const ASKING_BLUR: f32 = 6.0;
const ASKING_GAP: f32 = 5.0;

/// Which kind a row is. Fixes the row's height.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GroupRowKind {
    /// A group header.
    Header,
    /// An item in a group.
    Item,
    /// A "… N older" row.
    More,
    /// A thin line under an item.
    Line,
}

impl GroupRowKind {
    /// The row's height, including the rule under it.
    pub const fn height(self) -> f32 {
        match self {
            GroupRowKind::Header => GROUP_HEADER_HEIGHT,
            GroupRowKind::Item => GROUP_ITEM_HEIGHT,
            GroupRowKind::More => GROUP_MORE_HEIGHT,
            GroupRowKind::Line => GROUP_LINE_HEIGHT,
        }
    }

    /// Whether a row of this kind can be selected: an item or a line.
    pub const fn selectable(self) -> bool {
        matches!(self, GroupRowKind::Item | GroupRowKind::Line)
    }
}

/// Where every row of a [`GroupList`] sits: the rows' kinds and the prefix
/// sum of their heights. Rebuild it when the rows change, not every frame;
/// [`rebuild`](Self::rebuild) reuses its buffers.
#[derive(Clone, Debug, Default)]
pub struct GroupLayout {
    kinds: Vec<GroupRowKind>,
    /// `tops[i]` is row `i`'s top; `tops[len]` is the total height.
    tops: Vec<f32>,
}

impl GroupLayout {
    /// An empty layout.
    pub fn new() -> Self {
        Self::default()
    }

    /// A layout of rows of these kinds.
    pub fn from_kinds(kinds: impl IntoIterator<Item = GroupRowKind>) -> Self {
        let mut layout = Self::new();
        layout.rebuild(kinds);
        layout
    }

    /// Replace the rows with rows of these kinds.
    pub fn rebuild(&mut self, kinds: impl IntoIterator<Item = GroupRowKind>) {
        self.kinds.clear();
        self.kinds.extend(kinds);
        self.tops.clear();
        self.tops.reserve(self.kinds.len() + 1);
        let mut y = 0.0;
        self.tops.push(y);
        for kind in &self.kinds {
            y += kind.height();
            self.tops.push(y);
        }
    }

    /// How many rows there are.
    pub fn len(&self) -> usize {
        self.kinds.len()
    }

    /// Whether there are no rows.
    pub fn is_empty(&self) -> bool {
        self.kinds.is_empty()
    }

    /// Row `i`'s kind.
    pub fn kind(&self, i: usize) -> GroupRowKind {
        self.kinds[i]
    }

    /// Row `i`'s top, from the top of the first row.
    pub fn top(&self, i: usize) -> f32 {
        self.tops[i]
    }

    /// The height of all rows together.
    pub fn height(&self) -> f32 {
        self.tops.last().copied().unwrap_or(0.0)
    }

    /// The row at `y` (from the top of the first row), if any.
    pub fn row_at(&self, y: f32) -> Option<usize> {
        if self.is_empty() || !(0.0..self.height()).contains(&y) {
            return None;
        }
        // The last top at or above `y`.
        Some(self.tops.partition_point(|&top| top <= y) - 1)
    }

    /// The rows that overlap `[y0, y1)`.
    pub fn rows_between(&self, y0: f32, y1: f32) -> Range<usize> {
        if self.is_empty() || y1 <= y0 {
            return 0..0;
        }
        let first = self.tops[1..].partition_point(|&bottom| bottom <= y0);
        let end = self.tops[..self.len()].partition_point(|&top| top < y1);
        first.min(end)..end
    }
}

/// A group header row. See [`GroupList`].
#[derive(Clone, Copy, Debug)]
pub struct GroupHeader<'a> {
    /// The group's name.
    pub name: &'a str,
    /// The right-aligned count ("2 / 5").
    pub count: &'a str,
    /// How many of the group's items ask the user something ("2"), shown
    /// before the count with a ringed amber dot; empty for none.
    pub asking: &'a str,
    /// A compact chip before the asking count and the count: its text and
    /// tone (where a project's code lives, "github").
    pub chip: Option<(&'a str, BadgeTone)>,
    /// A loaded image drawn where a chip would be, and what multiplies it:
    /// the mark of the forge a project's code lives on.
    pub mark: Option<(SpriteId, [f32; 4])>,
    /// Whether the group is open (the triangle points down).
    pub open: bool,
    /// The tile before the name.
    pub thumb: Option<Thumb<'a>>,
    /// Set the name in the mono font (a project) rather than sans (a
    /// section such as "quiet projects").
    pub mono: bool,
    /// Dim the name (a secondary section).
    pub dim: bool,
    /// Nesting depth; each step indents by [`GROUP_DEPTH_INDENT`].
    pub depth: u8,
}

impl<'a> GroupHeader<'a> {
    /// An open, mono, undimmed header at depth 0 with no thumb.
    pub fn new(name: &'a str) -> Self {
        Self {
            name,
            count: "",
            asking: "",
            chip: None,
            mark: None,
            open: true,
            thumb: None,
            mono: true,
            dim: false,
            depth: 0,
        }
    }

    /// Set the count.
    #[must_use]
    pub fn count(mut self, count: &'a str) -> Self {
        self.count = count;
        self
    }

    /// Set how many of the group's items ask the user something.
    #[must_use]
    pub fn asking(mut self, asking: &'a str) -> Self {
        self.asking = asking;
        self
    }

    /// Show a compact chip with `text` in `tone` before the count.
    #[must_use]
    pub fn chip(mut self, text: &'a str, tone: BadgeTone) -> Self {
        self.chip = Some((text, tone));
        self
    }

    /// Show the loaded image `sprite`, multiplied by `tint`, before the
    /// count ([`GROUP_HEADER_MARK`] square), as a chip with no words.
    #[must_use]
    pub fn mark(mut self, sprite: SpriteId, tint: [f32; 4]) -> Self {
        self.mark = Some((sprite, tint));
        self
    }

    /// Open or close the group.
    #[must_use]
    pub fn open(mut self, open: bool) -> Self {
        self.open = open;
        self
    }

    /// Put a tile before the name (its size is set to 14 px).
    #[must_use]
    pub fn thumb(mut self, thumb: Thumb<'a>) -> Self {
        self.thumb = Some(thumb);
        self
    }

    /// Set the name in mono (`true`, the default) or sans.
    #[must_use]
    pub fn mono(mut self, mono: bool) -> Self {
        self.mono = mono;
        self
    }

    /// Dim the name.
    #[must_use]
    pub fn dim(mut self, dim: bool) -> Self {
        self.dim = dim;
        self
    }

    /// Set the nesting depth.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }
}

/// An item row. See [`GroupList`].
#[derive(Clone, Copy, Debug)]
pub struct GroupItem<'a> {
    /// The title.
    pub title: &'a str,
    /// The mono line under the title.
    pub subtitle: &'a str,
    /// What the item asks the user, in the subtitle's place: amber sans,
    /// selected or not. Empty for nothing.
    pub notice: &'a str,
    /// A chip on the right: its text and tone.
    pub chip: Option<(&'a str, BadgeTone)>,
    /// An optional second chip drawn immediately to the left of `chip`.
    pub secondary_chip: Option<(&'a str, BadgeTone)>,
    /// The meta under the chip (an age), replaced by the `⋯` key on hover.
    pub meta: &'a str,
    /// The dot before the title.
    pub status: Status,
    /// Dim the title (an older item).
    pub dim: bool,
    /// Offer a menu: right-click and the hover `⋯` key ask for it.
    pub menu: bool,
    /// Nesting depth; each step indents by [`GROUP_DEPTH_INDENT`].
    pub depth: u8,
    /// Whether the item heads rows nested under it, and if so whether they
    /// show: a disclosure triangle in the gutter left of its dot, which
    /// asks to toggle them ([`GroupListOutput::toggle`]) when clicked or
    /// with `←` / `→`. `None` for an item that heads nothing.
    pub fold: Option<bool>,
    /// Draw a tree rail from the row's top, under the dot of the item one
    /// depth up, with a tick across to this item's dot: `Some(last)`, where
    /// the last item under its parent stops the rail at the tick. `None`
    /// for no rail; it has no effect at depth 0.
    pub rail: Option<bool>,
}

impl<'a> GroupItem<'a> {
    /// An idle, undimmed item at depth 0 with a menu, no subtitle, chip,
    /// meta, fold or rail.
    pub fn new(title: &'a str) -> Self {
        Self {
            title,
            subtitle: "",
            notice: "",
            chip: None,
            secondary_chip: None,
            meta: "",
            status: Status::Idle,
            dim: false,
            menu: true,
            depth: 0,
            fold: None,
            rail: None,
        }
    }

    /// Set the mono line under the title.
    #[must_use]
    pub fn subtitle(mut self, subtitle: &'a str) -> Self {
        self.subtitle = subtitle;
        self
    }

    /// Say what the item asks the user, in the subtitle's place.
    #[must_use]
    pub fn notice(mut self, notice: &'a str) -> Self {
        self.notice = notice;
        self
    }

    /// Show a chip with `text`, tinted by `hue`.
    #[must_use]
    pub fn chip(self, text: &'a str, hue: f32) -> Self {
        self.chip_tone(text, BadgeTone::Hue(hue))
    }

    /// Show a chip with `text` in `tone` ([`BadgeTone::Draft`] for a
    /// neutral one).
    #[must_use]
    pub fn chip_tone(mut self, text: &'a str, tone: BadgeTone) -> Self {
        self.chip = Some((text, tone));
        self
    }

    /// Show a second chip to the left of [`chip`](Self::chip), tinted by `hue`.
    #[must_use]
    pub fn secondary_chip(self, text: &'a str, hue: f32) -> Self {
        self.secondary_chip_tone(text, BadgeTone::Hue(hue))
    }

    /// Show a second chip to the left of [`chip`](Self::chip), in `tone`.
    #[must_use]
    pub fn secondary_chip_tone(mut self, text: &'a str, tone: BadgeTone) -> Self {
        self.secondary_chip = Some((text, tone));
        self
    }

    /// Set the meta.
    #[must_use]
    pub fn meta(mut self, meta: &'a str) -> Self {
        self.meta = meta;
        self
    }

    /// Set the status dot.
    #[must_use]
    pub fn status(mut self, status: Status) -> Self {
        self.status = status;
        self
    }

    /// Dim the title.
    #[must_use]
    pub fn dim(mut self, dim: bool) -> Self {
        self.dim = dim;
        self
    }

    /// Offer (the default) or withhold the item's menu.
    #[must_use]
    pub fn menu(mut self, menu: bool) -> Self {
        self.menu = menu;
        self
    }

    /// Set the nesting depth.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }

    /// Head rows nested under the item, shown when `open`. See
    /// [`fold`](Self::fold).
    #[must_use]
    pub fn fold(mut self, open: bool) -> Self {
        self.fold = Some(open);
        self
    }

    /// Hang the item on a tree rail; `last` for the last one under its
    /// parent. See [`rail`](Self::rail).
    #[must_use]
    pub fn rail(mut self, last: bool) -> Self {
        self.rail = Some(last);
        self
    }
}

/// The left edge of `item`'s dot in `row`.
fn item_left(row: Rect, item: &GroupItem) -> f32 {
    row.x + ITEM_PAD_LEFT + f32::from(item.depth) * GROUP_DEPTH_INDENT
}

/// The gutter left of a folding item's dot that holds its disclosure
/// triangle and takes the clicks that toggle it.
fn fold_gutter(row: Rect, item: &GroupItem) -> Rect {
    let left = item_left(row, item);
    Rect::new(left - ITEM_PAD_LEFT, row.y, ITEM_PAD_LEFT, row.height)
}

/// A "more" row. See [`GroupList`].
#[derive(Clone, Copy, Debug)]
pub struct GroupMore<'a> {
    /// The label ("3 older").
    pub label: &'a str,
    /// The right-aligned meta ("3d – 8d").
    pub meta: &'a str,
    /// Nesting depth; each step indents by [`GROUP_DEPTH_INDENT`].
    pub depth: u8,
}

impl<'a> GroupMore<'a> {
    /// A "more" row at depth 0.
    pub fn new(label: &'a str, meta: &'a str) -> Self {
        Self {
            label,
            meta,
            depth: 0,
        }
    }

    /// Set the nesting depth.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }
}

/// A thin line under an item, hanging on a tree rail (a pull request under
/// the conversation it came from). See [`GroupList`].
#[derive(Clone, Copy, Debug)]
pub struct GroupLine<'a> {
    /// A mono key before the label ("AUI-112"), in
    /// [`key_ink`](Self::key_ink); empty for none.
    pub key: &'a str,
    /// The key's ink, when the line isn't selected.
    pub key_ink: [f32; 4],
    /// The mono label after the glyph and the key ("#31"); may be empty
    /// when the key says it all.
    pub label: &'a str,
    /// The sans title, cut short with an ellipsis.
    pub title: &'a str,
    /// The glyph before the label ("✗"), in [`ink`](Self::ink).
    pub glyph: &'a str,
    /// The right-aligned mono status word ("Failing checks"), in
    /// [`ink`](Self::ink).
    pub status: &'a str,
    /// The glyph's and the status word's ink, when the line isn't selected.
    pub ink: [f32; 4],
    /// The glyph's own ink in place of [`ink`](Self::ink), when the line
    /// isn't selected (an issue's type glyph beside its status word).
    pub glyph_ink: Option<[f32; 4]>,
    /// Nesting depth, the item's above it; each step indents by
    /// [`GROUP_DEPTH_INDENT`].
    pub depth: u8,
    /// Whether it is the last line under its item, where the rail stops.
    pub last: bool,
    /// The depth of the items whose tree rail runs on past this line, when
    /// it sits between them: a steering session's lines before its first
    /// sub-session, or a sub-session's before the next one. `None` when no
    /// rail runs through.
    pub outer_rail: Option<u8>,
}

impl<'a> GroupLine<'a> {
    /// A line at depth 0 with no glyph or status, the rail running on.
    pub fn new(label: &'a str, title: &'a str) -> Self {
        Self {
            key: "",
            key_ink: [1.0; 4],
            label,
            title,
            glyph: "",
            status: "",
            ink: [1.0; 4],
            glyph_ink: None,
            depth: 0,
            last: false,
            outer_rail: None,
        }
    }

    /// Set the glyph and the status word, both in `ink`.
    #[must_use]
    pub fn status(mut self, glyph: &'a str, status: &'a str, ink: [f32; 4]) -> Self {
        self.glyph = glyph;
        self.status = status;
        self.ink = ink;
        self
    }

    /// Put the mono `key` before the label, in `ink`.
    #[must_use]
    pub fn key(mut self, key: &'a str, ink: [f32; 4]) -> Self {
        self.key = key;
        self.key_ink = ink;
        self
    }

    /// Draw the glyph in `ink` rather than the status word's.
    #[must_use]
    pub fn glyph_ink(mut self, ink: [f32; 4]) -> Self {
        self.glyph_ink = Some(ink);
        self
    }

    /// Set the nesting depth.
    #[must_use]
    pub fn depth(mut self, depth: u8) -> Self {
        self.depth = depth;
        self
    }

    /// Mark it the last line under its item.
    #[must_use]
    pub fn last(mut self, last: bool) -> Self {
        self.last = last;
        self
    }

    /// Run the tree rail of the items at `depth` through this line, as it
    /// runs between them (see [`outer_rail`](Self::outer_rail)).
    #[must_use]
    pub fn outer_rail(mut self, depth: u8) -> Self {
        self.outer_rail = Some(depth);
        self
    }
}

/// One row of a [`GroupList`], borrowed from the caller's data. Its kind
/// must match the [`GroupLayout`]'s kind for the same index.
#[derive(Clone, Copy, Debug)]
pub enum GroupRow<'a> {
    /// A group header.
    Header(GroupHeader<'a>),
    /// An item.
    Item(GroupItem<'a>),
    /// A "more" row.
    More(GroupMore<'a>),
    /// A line under an item.
    Line(GroupLine<'a>),
}

impl GroupRow<'_> {
    /// The row's kind.
    pub fn kind(&self) -> GroupRowKind {
        match self {
            GroupRow::Header(_) => GroupRowKind::Header,
            GroupRow::Item(_) => GroupRowKind::Item,
            GroupRow::More(_) => GroupRowKind::More,
            GroupRow::Line(_) => GroupRowKind::Line,
        }
    }
}

/// A request to open an item's menu.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupMenuRequest {
    /// The item's row.
    pub row: usize,
    /// Where to open the menu, in screen pixels (the pointer).
    pub at: [f32; 2],
}

/// What the user did with a [`GroupList`] this frame.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct GroupListOutput {
    /// An item or a line the user selected (a click or an arrow key), when
    /// it differs from the `selected` passed in.
    pub select: Option<usize>,
    /// An item or a line opened: double-clicked, or `Enter` while focused.
    pub open: Option<usize>,
    /// A header, or a folding item ([`GroupItem::fold`]), to open or close.
    pub toggle: Option<usize>,
    /// A "more" row to expand.
    pub more: Option<usize>,
    /// An item whose menu the user asked for.
    pub menu: Option<GroupMenuRequest>,
    /// The row under the pointer.
    pub hovered: Option<usize>,
    /// Whether the pointer is over the rows (for scroll routing).
    pub mouse_over_content: bool,
}

/// Rising-edge navigation keys.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Keys {
    up: bool,
    down: bool,
    left: bool,
    right: bool,
    home: bool,
    end: bool,
    confirm: bool,
}

impl Keys {
    fn raw(input: &InputState) -> Self {
        Self {
            up: input.nav.up,
            down: input.nav.down,
            left: input.nav.left,
            right: input.nav.right,
            home: input.key_home,
            end: input.key_end,
            confirm: input.nav.confirm,
        }
    }

    fn edges(self, prev: Self) -> Self {
        Self {
            up: self.up && !prev.up,
            down: self.down && !prev.down,
            left: self.left && !prev.left,
            right: self.right && !prev.right,
            home: self.home && !prev.home,
            end: self.end && !prev.end,
            confirm: self.confirm && !prev.confirm,
        }
    }
}

/// Caller-owned, persistent state of a [`GroupList`]: the scroll offset and
/// the keyboard cursor.
#[derive(Clone, Debug, Default)]
pub struct GroupListState {
    /// Scroll offset and content extent.
    pub scroll: ScrollState,
    /// The row the arrow keys move from.
    cursor: Option<usize>,
    /// The selection the caller passed last frame, to follow its changes.
    last_selected: Option<usize>,
    /// Last frame's raw keys, for edge detection.
    prev_keys: Keys,
}

impl GroupListState {
    /// A fresh state: scrolled to the top, no cursor.
    pub fn new() -> Self {
        Self::default()
    }

    /// The keyboard cursor's row.
    pub fn cursor(&self) -> Option<usize> {
        self.cursor
    }

    /// Move the keyboard cursor.
    pub fn set_cursor(&mut self, row: Option<usize>) {
        self.cursor = row;
    }

    /// The caller rebuilt its rows, so their indices moved: the cursor's row
    /// is now `cursor`, and the selected row the caller passes is now
    /// `selected`. The moved selection isn't a new one, so the cursor stays
    /// on its row rather than jumping to the selection.
    pub fn rows_moved(&mut self, cursor: Option<usize>, selected: Option<usize>) {
        self.cursor = cursor;
        self.last_selected = selected;
    }
}

/// A grouped sidebar list.
///
/// Group list — a sidebar list whose items sit under collapsible group
/// headers (Forge's session sidebar): a project header, its sessions, and a
/// "… N older" row that folds the rest away.
///
/// Four kinds of row, each a fixed height (including the 1 px rule under it):
///
/// - **Header** ([`GroupHeader`], 23 px): a disclosure triangle, an optional
///   [`Thumb`], the group's name and a right-aligned count, on an opaque
///   raised bar; before the count, a ringed amber dot and how many of its
///   items ask the user something, when any do. Clicking it asks to toggle
///   the group.
/// - **Item** ([`GroupItem`], 37 px): a [`status_dot`], a title with a mono
///   sub line under it, and on the right a compact hue [`Badge`](crate::Badge) over a meta text (an
///   age). An item that asks the user something says what in amber sans in
///   the sub line's place. While hovered, the meta gives way to a ghost `⋯`
///   key that asks for the item's menu. The selected item wears the held accent
///   chip, dark enough that its status dot still reads. An item can head
///   rows nested under it ([`GroupItem::fold`]: a disclosure triangle in the
///   gutter left of its dot), and a nested item can hang on a tree rail
///   ([`GroupItem::rail`]).
/// - **More** ([`GroupMore`], 23 px): a quiet mono "… 3 older" row with a
///   meta on the right. Clicking it asks to show what it hides.
/// - **Line** ([`GroupLine`], 20 px): a thin mono row under an item, on a
///   tree rail with a tick across: a glyph, a label, a sans title and a
///   right-aligned status word, the glyph and the word in the line's own
///   ink. It is selected and opened like an item, and has no menu.
///
/// The widget owns no data and no grouping rules. The caller decides which
/// rows exist, builds a [`GroupLayout`] from their kinds whenever they change
/// (a prefix sum of row tops, so finding the visible rows is a binary
/// search), and hands each frame a closure that builds row `i` from borrowed
/// strings. Only visible rows are built and drawn, so 10 000 rows cost what a
/// screenful does.
///
/// The caller owns the selection (by index, mapped from its own ids each
/// frame). [`GroupListOutput`] reports what the user asked for: a new
/// selection, an opened item, a header to toggle, a "more" row to expand, or
/// a menu for an item (with the point to open it at). While
/// [`focused`](GroupList::focused), the arrow keys walk every row: landing on
/// an item or a line selects it, `Enter` opens an item or a line, toggles a
/// header or expands a "more" row, and `←` / `→` fold and unfold a header or
/// a folding item (`←` on any other item jumps to its header, on a line to
/// the item it hangs under).
///
/// Gated behind the `phosphor-icons` feature.
///
/// # Example
/// ```ignore
/// if rows_changed { layout.rebuild(rows.iter().map(Row::kind)); }
/// let out = GroupList::new().focused(focused).draw(
///     rect, &layout, selected, &mut state, list, &style, &mut input,
///     |i| rows[i].as_group_row());
/// if let Some(i) = out.toggle { open.toggle(rows[i].group()); }
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct GroupList {
    focused: bool,
}

/// Per-frame facts one row's painter needs.
#[derive(Clone, Copy)]
struct RowPaint {
    /// The row in world space (the scroll view's transform applies).
    rect: Rect,
    hovered: bool,
    selected: bool,
    cursor: bool,
    /// The pointer is on the item's `⋯` key, and the mouse is down.
    key_hot: bool,
    key_down: bool,
}

impl GroupList {
    /// An unfocused group list.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether the list has the keyboard (arrow keys, `Enter`).
    #[must_use]
    pub fn focused(mut self, focused: bool) -> Self {
        self.focused = focused;
        self
    }

    /// Draw the rows of `layout` into `rect`. `selected` is the caller's
    /// selected item or line row, `row(i)` builds row `i` (asked only for visible
    /// rows, and for the cursor's row on a key press).
    #[allow(clippy::too_many_arguments)]
    pub fn draw<'r, F>(
        &self,
        rect: Rect,
        layout: &GroupLayout,
        selected: Option<usize>,
        state: &mut GroupListState,
        list: &mut DrawList,
        style: &StyleResolver,
        input: &mut InputState,
        row: F,
    ) -> GroupListOutput
    where
        F: Fn(usize) -> GroupRow<'r>,
    {
        list.push_debug_scope_rect("GroupList", rect);
        let count = layout.len();
        let selected = selected.filter(|&i| i < count && layout.kind(i).selectable());
        if selected != state.last_selected {
            if selected.is_some() {
                state.cursor = selected;
            }
            state.last_selected = selected;
        }
        state.cursor = state.cursor.filter(|&c| c < count);
        state.scroll.content_size = [rect.width, layout.height()];

        let mut out = GroupListOutput::default();
        let raw = Keys::raw(input);
        let keys = raw.edges(state.prev_keys);
        state.prev_keys = raw;
        if self.focused && count > 0 {
            self.navigate(keys, layout, selected, state, rect, &row, &mut out);
        }

        let mouse = (input.mouse_x, input.mouse_y);
        let over = rect.contains(mouse.0, mouse.1) && !input.mouse_consumed;
        out.mouse_over_content = over;

        let view = ScrollView::new(rect).vertical_only().overlay();
        let begun = view.begin(&mut state.scroll, list, input);
        let vp = begun.inner;
        let scroll_y = state.scroll.offset[1];
        // An overlay thumb under the pointer has taken it from the rows.
        let rows_hot = over && !input.mouse_consumed && vp.contains(mouse.0, mouse.1);
        let hovered = if rows_hot {
            layout.row_at(mouse.1 - vp.y + scroll_y)
        } else {
            None
        };
        out.hovered = hovered;

        for i in layout.rows_between(scroll_y, scroll_y + vp.height) {
            let kind = layout.kind(i);
            let world = Rect::new(vp.x, vp.y + layout.top(i), vp.width, kind.height());
            let screen = Rect::new(world.x, world.y - scroll_y, world.width, world.height);
            let r = row(i);
            debug_assert_eq!(r.kind(), kind, "row {i} does not match the layout");
            let is_hovered = hovered == Some(i);
            let key = match r {
                GroupRow::Item(item) if item.menu && is_hovered => Some(key_rect(screen)),
                _ => None,
            };
            let key_hot = key.is_some_and(|k| k.contains(mouse.0, mouse.1));
            let on_fold = match r {
                GroupRow::Item(item) if item.fold.is_some() && is_hovered => {
                    fold_gutter(screen, &item).contains(mouse.0, mouse.1)
                }
                _ => false,
            };
            let paint = RowPaint {
                rect: world,
                hovered: is_hovered,
                selected: selected == Some(i),
                cursor: self.focused && state.cursor == Some(i),
                key_hot,
                key_down: key_hot && input.mouse_down,
            };
            if is_hovered {
                self.click(r, i, selected, key_hot, on_fold, input, state, &mut out);
            }
            // Each row is a scope of its own, named for what it shows, so a
            // test can point at one row out of the list.
            let name = match r {
                GroupRow::Header(h) => scope_name("GroupHeader", h.name),
                GroupRow::Item(item) => scope_name("GroupItem", item.title),
                GroupRow::More(m) => scope_name("GroupMore", m.label),
                GroupRow::Line(line) => scope_name(
                    "GroupLine",
                    if line.label.is_empty() {
                        line.key
                    } else {
                        line.label
                    },
                ),
            };
            // Over the row above, so not part of this row's scope.
            if let GroupRow::Line(line) = &r {
                draw_line_join(list, style, line, world);
            }
            list.push_debug_scope_rect(name, world);
            match r {
                GroupRow::Header(h) => draw_header(list, style, &h, paint),
                GroupRow::Item(item) => draw_item(list, style, &item, paint),
                GroupRow::More(m) => draw_more(list, style, &m, paint),
                GroupRow::Line(line) => draw_line(list, style, &line, paint),
            }
            list.pop_debug_scope();
        }
        view.end(&mut state.scroll, list, style, input, begun);
        list.pop_debug_scope();
        out
    }

    /// Handle this frame's click on row `i` (the hovered row).
    #[allow(clippy::too_many_arguments)]
    fn click(
        &self,
        r: GroupRow,
        i: usize,
        selected: Option<usize>,
        on_key: bool,
        on_fold: bool,
        input: &InputState,
        state: &mut GroupListState,
        out: &mut GroupListOutput,
    ) {
        let at = [input.mouse_x, input.mouse_y];
        match r {
            GroupRow::Item(item) => {
                // The `⋯` key only exists on items with a menu.
                if (item.menu && input.mouse_right_clicked) || (input.mouse_clicked && on_key) {
                    out.menu = Some(GroupMenuRequest { row: i, at });
                } else if input.mouse_clicked && on_fold {
                    state.cursor = Some(i);
                    out.toggle = Some(i);
                } else if input.mouse_clicked {
                    Self::pick(i, selected, input, state, out);
                }
            }
            GroupRow::Line(_) if input.mouse_clicked => Self::pick(i, selected, input, state, out),
            GroupRow::Header(_) if input.mouse_clicked => {
                state.cursor = Some(i);
                out.toggle = Some(i);
            }
            GroupRow::More(_) if input.mouse_clicked => {
                state.cursor = Some(i);
                out.more = Some(i);
            }
            _ => {}
        }
    }

    /// A click on item or line `i`: select it, and open it on a double click.
    fn pick(
        i: usize,
        selected: Option<usize>,
        input: &InputState,
        state: &mut GroupListState,
        out: &mut GroupListOutput,
    ) {
        state.cursor = Some(i);
        if selected != Some(i) {
            out.select = Some(i);
        }
        if input.mouse_double_clicked {
            out.open = Some(i);
        }
    }

    /// Apply this frame's navigation keys.
    #[allow(clippy::too_many_arguments)]
    fn navigate<'r, F>(
        &self,
        keys: Keys,
        layout: &GroupLayout,
        selected: Option<usize>,
        state: &mut GroupListState,
        rect: Rect,
        row: &F,
        out: &mut GroupListOutput,
    ) where
        F: Fn(usize) -> GroupRow<'r>,
    {
        let last = layout.len() - 1;
        let target = match state.cursor {
            None if keys.up || keys.down => Some(0),
            None => None,
            Some(c) if keys.down => Some((c + 1).min(last)),
            Some(c) if keys.up => Some(c.saturating_sub(1)),
            Some(c) if keys.left || keys.right => {
                match row(c) {
                    GroupRow::Header(h) if h.open == keys.left => out.toggle = Some(c),
                    GroupRow::Item(item) if item.fold == Some(keys.left) => out.toggle = Some(c),
                    GroupRow::Item(_) | GroupRow::More(_) if keys.left => {
                        // Jump to the group's header.
                        return self.move_to(
                            (0..c)
                                .rev()
                                .find(|&j| layout.kind(j) == GroupRowKind::Header),
                            layout,
                            selected,
                            state,
                            rect,
                            out,
                        );
                    }
                    GroupRow::Line(_) if keys.left => {
                        // Jump to the item the line hangs under.
                        return self.move_to(
                            (0..c).rev().find(|&j| layout.kind(j) == GroupRowKind::Item),
                            layout,
                            selected,
                            state,
                            rect,
                            out,
                        );
                    }
                    _ => {}
                }
                None
            }
            Some(_) => None,
        };
        let target = if keys.home {
            Some(0)
        } else if keys.end {
            Some(last)
        } else {
            target
        };
        self.move_to(target, layout, selected, state, rect, out);

        if keys.confirm
            && let Some(c) = state.cursor
        {
            match layout.kind(c) {
                GroupRowKind::Header => out.toggle = Some(c),
                GroupRowKind::Item | GroupRowKind::Line => out.open = Some(c),
                GroupRowKind::More => out.more = Some(c),
            }
        }
    }

    /// Put the cursor on `target`, selecting it if it's an item or a line,
    /// and scroll it into view.
    fn move_to(
        &self,
        target: Option<usize>,
        layout: &GroupLayout,
        selected: Option<usize>,
        state: &mut GroupListState,
        rect: Rect,
        out: &mut GroupListOutput,
    ) {
        let Some(t) = target else {
            return;
        };
        state.cursor = Some(t);
        if layout.kind(t).selectable() && selected != Some(t) {
            out.select = Some(t);
        }
        let top = layout.top(t);
        state
            .scroll
            .scroll_range_into_view(1, top, top + layout.kind(t).height(), rect.height);
        state.scroll.clamp([rect.width, rect.height]);
    }
}

/// The hover `⋯` key's rect in an item row (screen or world, as `row` is).
fn key_rect(row: Rect) -> Rect {
    Rect::new(
        row.right() - ITEM_PAD_RIGHT + KEY_OVERHANG - KEY_SIZE,
        (row.y + META_CY - KEY_SIZE * 0.5).round(),
        KEY_SIZE,
        KEY_SIZE,
    )
}

/// The top `y` of a one-line block of `size` whose line box is centred on `cy`
/// (how the design's flex rows place their text).
fn line_y(cy: f32, size: f32) -> f32 {
    vcentered_line_y(cy, 0.0, size)
}

/// Draw a text block right-aligned so it ends at `right`; returns its left.
fn text_right(list: &mut DrawList, mut block: TextBlock, right: f32) -> f32 {
    let (w, _) = list.measure_block(&block);
    block.x = right - w;
    list.text(block);
    right - w
}

fn row_rule(list: &mut DrawList, s: &StyleResolver, rect: Rect) {
    let rule = s.group_list().row_rule;
    list.edge_line(rect, Edge::Bottom, rule.thickness, rule.color);
}

fn draw_header(list: &mut DrawList, s: &StyleResolver, h: &GroupHeader, p: RowPaint) {
    let chrome = s.group_list();
    let r = p.rect;
    list.paint_quad_background(r, chrome.header, crate::CornerRadii::uniform(0.0));
    if p.cursor {
        list.quad(r.x, r.y, r.width, r.height, s.color(StyleKey::RowHover));
    }
    list.edge_line(
        r,
        Edge::Top,
        chrome.header_highlight.thickness,
        chrome.header_highlight.color,
    );
    list.edge_line(
        r,
        Edge::Bottom,
        chrome.header_rule.thickness,
        chrome.header_rule.color,
    );
    let cy = r.y + (r.height - chrome.header_rule.thickness) * 0.5;
    let mut x = r.x + HEADER_PAD_LEFT + f32::from(h.depth) * GROUP_DEPTH_INDENT;
    draw_disclosure(
        list,
        x + CARET_W * 0.5,
        cy,
        CARET_HALF,
        h.open,
        s.ink(Ink::Body2),
    );
    x += CARET_W + HEADER_GAP;
    if let Some(thumb) = h.thumb {
        thumb
            .size(HEADER_THUMB)
            .draw(x, (cy - HEADER_THUMB * 0.5).round(), list, s);
        x += HEADER_THUMB + HEADER_GAP;
    }
    let mut right = r.right() - HEADER_PAD_RIGHT;
    if !h.count.is_empty() {
        let size = s.text_size(TextSize::Meta);
        let block = s.mono_block(h.count, 0.0, line_y(cy, size), TextSize::Meta, Ink::Caption);
        right = text_right(list, block, right) - HEADER_GAP;
    }
    if !h.asking.is_empty() {
        let size = s.text_size(TextSize::Meta);
        let block = s
            .mono_block(
                h.asking,
                0.0,
                line_y(cy, size),
                TextSize::Meta,
                Ink::Caption,
            )
            .with_color_f32(s.color(StyleKey::WarnSoftInk));
        let number = text_right(list, block, right);
        let dot_x = number - ASKING_GAP - ASKING_DOT * 0.5;
        asking_dot(list, s, (dot_x, cy), ASKING_DOT, ASKING_BLUR);
        right = dot_x - ASKING_DOT * 0.5 - HEADER_GAP;
    }
    if let Some((sprite, tint)) = h.mark {
        let mark = Rect::new(
            right - GROUP_HEADER_MARK,
            (cy - GROUP_HEADER_MARK * 0.5).round(),
            GROUP_HEADER_MARK,
            GROUP_HEADER_MARK,
        );
        list.image(sprite, mark, tint);
        right = mark.x - HEADER_GAP;
    }
    if let Some((text, tone)) = h.chip {
        let y = (cy - BADGE_COMPACT_HEIGHT * 0.5).round();
        let chip = Badge::new(tone)
            .compact()
            .draw_right(list, s, right, y, text);
        right = chip.x - HEADER_GAP;
    }
    let size = s.text_size(TextSize::Dense);
    let ink = if h.dim { Ink::Caption } else { Ink::Title };
    let block = if h.mono {
        s.mono_block(h.name, x, line_y(cy, size), TextSize::Dense, ink)
    } else {
        s.sans_block(h.name, x, line_y(cy, size), TextSize::Dense, ink)
    };
    list.text(
        block
            .with_shadow(0, 0, 0, CARVE_ALPHA, 0.0, -1.0, 0.0)
            .with_max_width((right - x).max(0.0))
            .with_ellipsis(),
    );
}

fn draw_item(list: &mut DrawList, s: &StyleResolver, item: &GroupItem, p: RowPaint) {
    let r = p.rect;
    let chrome = s.group_list();
    if p.selected {
        chrome.paint_selected(list, r, r.height - ITEM_BODY);
    } else if p.hovered || p.cursor {
        list.quad(r.x, r.y, r.width, r.height, s.color(StyleKey::RowHover));
    }
    row_rule(list, s, r);

    let left = item_left(r, item);
    let dot_cy = r.y + ITEM_BODY * 0.5;
    if let Some(last) = item.rail
        && item.depth > 0
    {
        let rail = chrome.rail;
        let x = item_rail_x(left, rail.thickness);
        let bottom = if last { dot_cy } else { r.bottom() };
        list.quad(x, r.y, rail.thickness, bottom - r.y, rail.color);
        let tick_y = (dot_cy - rail.thickness * 0.5).round();
        let tick_end = left - RAIL_GAP;
        list.quad(
            x,
            tick_y,
            (tick_end - x).max(0.0),
            rail.thickness,
            rail.color,
        );
    }
    if let Some(open) = item.fold {
        let gutter = fold_gutter(r, item);
        let ink = if p.selected {
            chrome.selected_sub_ink
        } else {
            s.ink(Ink::Body2)
        };
        draw_disclosure(
            list,
            gutter.x + gutter.width * 0.5,
            dot_cy,
            CARET_HALF,
            open,
            ink,
        );
    }
    status_dot(list, s, (left + STATUS_DOT_SIZE * 0.5, dot_cy), item.status);
    let text_x = left + STATUS_DOT_SIZE + ITEM_GAP;
    let right = r.right() - ITEM_PAD_RIGHT;
    let (title_ink, sub_ink) = if p.selected {
        (chrome.selected_ink, chrome.selected_sub_ink)
    } else if item.dim {
        (s.ink(Ink::Body2), s.ink(Ink::Caption))
    } else {
        (s.ink(Ink::Row), s.ink(Ink::Caption))
    };

    // The right side: the chip(s) on the title line, and the meta (or, hovered,
    // the key) on the subtitle line. Measure each line against its own right
    // occupant so a second chip does not squeeze the subtitle.
    let meta_size = s.text_size(TextSize::Meta);
    let mut chip_right = right;
    let mut top_right_w = 0.0f32;
    if let Some((text, tone)) = item.chip {
        let chip = Badge::new(tone)
            .compact()
            .draw_right(list, s, chip_right, r.y + CHIP_TOP, text);
        chip_right = chip.x - s.scalar(StyleKey::ChipGap);
        top_right_w = right - chip.x;
    }
    if let Some((text, tone)) = item.secondary_chip {
        let chip = Badge::new(tone)
            .compact()
            .draw_right(list, s, chip_right, r.y + CHIP_TOP, text);
        top_right_w = right - chip.x;
    }
    const { assert!(CHIP_TOP + BADGE_COMPACT_HEIGHT < META_CY) };
    let mut bottom_right_w = 0.0f32;
    if item.menu && p.hovered {
        let key = key_rect(r);
        let face = material::draw(
            list,
            s,
            key,
            &Material::new(Tone::Ghost)
                .hovered(p.key_hot)
                .pressed(p.key_down)
                .travel(0.0),
        );
        let ink = if p.key_down {
            s.ink(Ink::Glyph)
        } else {
            s.ink(Ink::Cell)
        };
        let side = 9.0;
        Icon::new(PhosphorIcon::DotsThree).tint(ink).draw(
            Rect::new(
                face.x + (face.width - side) * 0.5,
                face.y + (face.height - side) * 0.5,
                side,
                side,
            ),
            list,
        );
        bottom_right_w = KEY_SIZE - KEY_OVERHANG;
    } else if !item.meta.is_empty() {
        let block = s
            .mono_block(
                item.meta,
                0.0,
                line_y(r.y + META_CY, meta_size),
                TextSize::Meta,
                Ink::Caption,
            )
            .with_color_f32(sub_ink);
        let left = text_right(list, block, right);
        bottom_right_w = right - left;
    }

    let title_max_w =
        (right - top_right_w - if top_right_w > 0.0 { ITEM_GAP } else { 0.0 } - text_x).max(0.0);
    let sub_max_w =
        (right - bottom_right_w - if bottom_right_w > 0.0 { ITEM_GAP } else { 0.0 } - text_x)
            .max(0.0);
    let title_size = s.text_size(TextSize::Row);
    list.text(
        s.sans_block(
            item.title,
            text_x,
            line_y(r.y + TITLE_CY, title_size),
            TextSize::Row,
            Ink::Row,
        )
        .with_color_f32(title_ink)
        .with_max_width(title_max_w)
        .with_ellipsis(),
    );
    let sub_y = line_y(r.y + SUB_CY, meta_size);
    if !item.notice.is_empty() {
        list.text(
            s.sans_block(item.notice, text_x, sub_y, TextSize::Meta, Ink::Caption)
                .with_color_f32(s.color(StyleKey::WarnSoftInk))
                .with_max_width(sub_max_w)
                .with_ellipsis(),
        );
    } else if !item.subtitle.is_empty() {
        list.text(
            s.mono_block(item.subtitle, text_x, sub_y, TextSize::Meta, Ink::Caption)
                .with_color_f32(sub_ink)
                .with_max_width(sub_max_w)
                .with_ellipsis(),
        );
    }
}

fn draw_more(list: &mut DrawList, s: &StyleResolver, m: &GroupMore, p: RowPaint) {
    let r = p.rect;
    if p.hovered || p.cursor {
        list.quad(r.x, r.y, r.width, r.height, s.color(StyleKey::RowHover));
    }
    row_rule(list, s, r);
    let cy = r.y + (r.height - 1.0) * 0.5;
    let size = s.text_size(TextSize::Meta);
    let y = line_y(cy, size);
    let ink = if p.hovered { Ink::Row } else { Ink::Caption };
    let left = r.x + ITEM_PAD_LEFT + f32::from(m.depth) * GROUP_DEPTH_INDENT;
    let mut mark = s.mono_block("…", 0.0, y, TextSize::Meta, Ink::DisabledGlyph);
    let (mark_w, _) = list.measure_block(&mark);
    mark.x = left + (MORE_MARK_W - mark_w) * 0.5;
    list.text(mark);
    let right = r.right() - ITEM_PAD_RIGHT;
    let meta_left = if m.meta.is_empty() {
        right
    } else {
        text_right(
            list,
            s.mono_block(m.meta, 0.0, y, TextSize::Meta, ink),
            right,
        ) - ITEM_GAP
    };
    let x = left + MORE_MARK_W + ITEM_GAP;
    list.text(
        s.mono_block(m.label, x, y, TextSize::Meta, ink)
            .with_max_width((meta_left - x).max(0.0))
            .with_ellipsis(),
    );
}

/// Where the tree rail of an item whose content starts at `left` runs: under
/// the dot of the item one depth up.
fn item_rail_x(left: f32, thickness: f32) -> f32 {
    (left - GROUP_DEPTH_INDENT + (STATUS_DOT_SIZE - thickness) * 0.5).round()
}

/// The piece of a line's rail over the rule of the row above it, so the lines
/// under an item join into one rail.
fn draw_line_join(list: &mut DrawList, s: &StyleResolver, line: &GroupLine, row: Rect) {
    let chrome = s.group_list();
    let over = chrome.line_rule.thickness;
    if over <= 0.0 {
        return;
    }
    let left = row.x + LINE_PAD_LEFT + f32::from(line.depth) * GROUP_DEPTH_INDENT;
    list.quad(
        left + LINE_RAIL_X,
        row.y - over,
        chrome.rail.thickness,
        over,
        chrome.rail.color,
    );
}

fn draw_line(list: &mut DrawList, s: &StyleResolver, line: &GroupLine, p: RowPaint) {
    let r = p.rect;
    let chrome = s.group_list();
    let rule = chrome.line_rule;
    if p.selected {
        chrome.paint_selected(list, r, rule.thickness);
    } else if p.hovered || p.cursor {
        list.quad(r.x, r.y, r.width, r.height, s.color(StyleKey::RowHover));
    }
    list.edge_line(r, Edge::Bottom, rule.thickness, rule.color);
    if let Some(depth) = line.outer_rail {
        // As an item at that depth draws it, the whole height of the row.
        let left = r.x + ITEM_PAD_LEFT + f32::from(depth) * GROUP_DEPTH_INDENT;
        let thickness = chrome.rail.thickness;
        list.quad(
            item_rail_x(left, thickness),
            r.y,
            thickness,
            r.height,
            chrome.rail.color,
        );
    }

    let left = r.x + LINE_PAD_LEFT + f32::from(line.depth) * GROUP_DEPTH_INDENT;
    let cy = r.y + (r.height - rule.thickness) * 0.5;
    // The rail goes on from `draw_line_join`'s piece; on the last line it
    // stops at the tick.
    let rail = chrome.rail;
    let x = left + LINE_RAIL_X;
    let tick_y = (cy - rail.thickness * 0.5).round();
    let bottom = if line.last {
        tick_y + rail.thickness
    } else {
        r.bottom() - rule.thickness
    };
    list.quad(x, r.y, rail.thickness, bottom - r.y, rail.color);
    list.quad(
        x,
        tick_y,
        LINE_RAIL_W - LINE_RAIL_X,
        rail.thickness,
        rail.color,
    );

    let (key_ink, label_ink, title_ink, status_ink, glyph_ink) = if p.selected {
        (
            chrome.selected_ink,
            chrome.selected_ink,
            chrome.selected_ink,
            chrome.selected_status_ink,
            chrome.selected_status_ink,
        )
    } else {
        (
            line.key_ink,
            s.ink(Ink::Row),
            s.ink(Ink::Caption),
            line.ink,
            line.glyph_ink.unwrap_or(line.ink),
        )
    };
    let glyph_x = left + LINE_RAIL_W + LINE_GAP;
    if !line.glyph.is_empty() {
        let size = s.text_size(TextSize::Caption);
        let mut glyph = s
            .mono_block(
                line.glyph,
                0.0,
                line_y(cy, size),
                TextSize::Caption,
                Ink::Row,
            )
            .with_color_f32(glyph_ink);
        let (w, _) = list.measure_block(&glyph);
        glyph.x = glyph_x + (LINE_GLYPH_W - w) * 0.5;
        list.text(glyph);
    }
    let size = s.text_size(TextSize::Meta);
    let y = line_y(cy, size);
    let right = r.right() - ITEM_PAD_RIGHT;
    let status_left = if line.status.is_empty() {
        right
    } else {
        let block = s
            .mono_block(line.status, 0.0, y, TextSize::Meta, Ink::Row)
            .with_color_f32(status_ink);
        text_right(list, block, right) - LINE_GAP
    };
    let mut title_x = glyph_x + LINE_GLYPH_W + LINE_GAP;
    for (text, ink) in [(line.key, key_ink), (line.label, label_ink)] {
        if text.is_empty() {
            continue;
        }
        let block = s
            .mono_block(text, title_x, y, TextSize::Meta, Ink::Row)
            .with_color_f32(ink);
        let (w, _) = list.measure_block(&block);
        list.text(block);
        title_x += w + LINE_GAP;
    }
    list.text(
        s.sans_block(line.title, title_x, y, TextSize::Meta, Ink::Caption)
            .with_color_f32(title_ink)
            .with_max_width((status_left - title_x).max(0.0))
            .with_ellipsis(),
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;
    use crate::color::{HUE_ACCENT, oklch, text_color};

    const RECT: Rect = Rect {
        x: 0.0,
        y: 0.0,
        width: 272.0,
        height: 300.0,
    };

    /// A small fixture: a header, two items, a "more" row, a closed header.
    fn rows() -> Vec<GroupRow<'static>> {
        vec![
            GroupRow::Header(
                GroupHeader::new("agent-ui")
                    .count("2 / 5")
                    .thumb(Thumb::new().name("agent-ui")),
            ),
            GroupRow::Item(
                GroupItem::new("Session context menu")
                    .subtitle("@merry-tiger · 447 msgs")
                    .chip("claude opus", 45.0)
                    .meta("now")
                    .status(Status::Running),
            ),
            GroupRow::Item(
                GroupItem::new("README repo description")
                    .subtitle("@warm-otter · 6002 msgs")
                    .chip("codex", 160.0)
                    .meta("40m"),
            ),
            GroupRow::More(GroupMore::new("3 older", "3d – 8d")),
            GroupRow::Header(GroupHeader::new("dotfiles").count("1").open(false)),
        ]
    }

    fn layout(rows: &[GroupRow]) -> GroupLayout {
        GroupLayout::from_kinds(rows.iter().map(GroupRow::kind))
    }

    fn at(x: f32, y: f32) -> InputState {
        InputState {
            mouse_x: x,
            mouse_y: y,
            ..InputState::default()
        }
    }

    fn frame(
        rows: &[GroupRow],
        view: GroupList,
        selected: Option<usize>,
        state: &mut GroupListState,
        input: &mut InputState,
    ) -> (DrawList, GroupListOutput) {
        crate::map_keyboard(input);
        let theme = Theme::forge();
        let mut list = DrawList::new();
        let layout = layout(rows);
        let out = view.draw(
            RECT,
            &layout,
            selected,
            state,
            &mut list,
            &StyleResolver::new(&theme),
            input,
            |i| rows[i],
        );
        (list, out)
    }

    fn text<'l>(list: &'l DrawList, content: &str) -> &'l TextBlock {
        list.texts
            .iter()
            .find(|t| t.content == content)
            .unwrap_or_else(|| panic!("no text {content:?}"))
    }

    fn has_text(list: &DrawList, content: &str) -> bool {
        list.texts.iter().any(|t| t.content == content)
    }

    /// Every row is a scope named for what it shows, in the list's scope,
    /// declaring the row's box.
    #[test]
    fn each_row_is_a_named_scope() {
        let rows = rows();
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::default(),
            &mut at(-1.0, -1.0),
        );
        let scopes = list.debug_scopes();
        let names: Vec<&str> = scopes.iter().map(|s| s.name.as_str()).collect();
        for name in [
            r#"GroupHeader "agent-ui""#,
            r#"GroupItem "Session context menu""#,
            r#"GroupItem "README repo description""#,
            r#"GroupMore "3 older""#,
            r#"GroupHeader "dotfiles""#,
        ] {
            let scope = scopes
                .iter()
                .find(|s| s.name == name)
                .unwrap_or_else(|| panic!("no scope {name}: {names:?}"));
            assert!(scope.closed);
            let mut ancestors = std::iter::successors(scope.parent, |&p| scopes[p].parent);
            assert!(
                ancestors.any(|p| scopes[p].name == "GroupList"),
                "{name} is not inside the list"
            );
        }
        let second = scopes
            .iter()
            .find(|s| s.name == r#"GroupItem "README repo description""#)
            .expect("the second item");
        assert_eq!(second.declared, Some(Rect::new(0.0, 60.0, 272.0, 37.0)));
    }

    #[test]
    fn layout_tops_are_a_prefix_sum_of_row_heights() {
        let l = layout(&rows());
        assert_eq!(l.len(), 5);
        assert_eq!(l.top(0), 0.0);
        assert_eq!(l.top(1), 23.0);
        assert_eq!(l.top(2), 60.0);
        assert_eq!(l.top(3), 97.0);
        assert_eq!(l.top(4), 120.0);
        assert_eq!(l.height(), 143.0);
    }

    #[test]
    fn row_at_and_rows_between_binary_search_the_tops() {
        let l = layout(&rows());
        assert_eq!(l.row_at(0.0), Some(0));
        assert_eq!(l.row_at(22.9), Some(0));
        assert_eq!(l.row_at(23.0), Some(1));
        assert_eq!(l.row_at(96.0), Some(2));
        assert_eq!(l.row_at(142.0), Some(4));
        assert_eq!(l.row_at(143.0), None);
        assert_eq!(l.row_at(-1.0), None);
        assert_eq!(l.rows_between(0.0, 23.0), 0..1);
        assert_eq!(l.rows_between(22.0, 61.0), 0..3);
        assert_eq!(l.rows_between(100.0, 1000.0), 3..5);
        assert_eq!(l.rows_between(500.0, 600.0), 5..5);
        assert_eq!(GroupLayout::new().rows_between(0.0, 10.0), 0..0);
    }

    #[test]
    fn rebuild_reuses_its_buffers() {
        let mut l = GroupLayout::from_kinds([GroupRowKind::Item; 100]);
        let cap = l.tops.capacity();
        l.rebuild([GroupRowKind::Header; 50]);
        assert_eq!(l.tops.capacity(), cap);
        assert_eq!(l.height(), 50.0 * GROUP_HEADER_HEIGHT);
    }

    #[test]
    fn rows_show_their_parts() {
        let rows = rows();
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        for t in [
            "agent-ui",
            "2 / 5",
            "AU",
            "Session context menu",
            "@merry-tiger · 447 msgs",
            "claude opus",
            "now",
            "…",
            "3 older",
            "3d – 8d",
            "dotfiles",
        ] {
            assert!(has_text(&list, t), "missing {t:?}");
        }
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        assert_eq!(text(&list, "agent-ui").font, theme.mono_font);
        assert_eq!(
            text(&list, "Session context menu").color,
            text_color(s.ink(Ink::Row))
        );
        // The running dot glows; the idle one doesn't.
        assert!(list.shadow_instance_count() >= 1);
    }

    #[test]
    fn what_asks_the_user_shows_in_amber_on_the_item_and_its_header() {
        let rows = vec![
            GroupRow::Header(GroupHeader::new("agent-ui").count("2 / 5").asking("1")),
            GroupRow::Item(
                GroupItem::new("Session context menu")
                    .subtitle("@merry-tiger · 447 msgs")
                    .notice("Question · Which database?")
                    .meta("now")
                    .status(Status::Asking),
            ),
        ];
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            Some(1),
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let amber = text_color(theme.warn_soft_ink);
        let notice = text(&list, "Question · Which database?");
        assert_eq!(notice.color, amber, "amber even on the selected row");
        assert_eq!(notice.font, theme.font);
        assert!(!has_text(&list, "@merry-tiger · 447 msgs"), "in its place");
        let asking = text(&list, "1");
        let count = text(&list, "2 / 5");
        assert_eq!(asking.color, amber);
        assert!(asking.x < count.x, "before the count");
    }

    #[test]
    fn the_title_stops_short_of_the_right_column() {
        let rows = rows();
        let (mut list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let title = text(&list, "Session context menu").clone();
        let chip = text(&list, "claude opus").clone();
        let (chip_w, _) = list.measure_block(&chip);
        assert_eq!(title.x, ITEM_PAD_LEFT + STATUS_DOT_SIZE + ITEM_GAP);
        assert!(title.ellipsize);
        let chip_left = chip.x - 4.0;
        assert!(
            (title.x + title.max_width - (chip_left - ITEM_GAP)).abs() < 0.5,
            "the title ends a gap before the chip"
        );
        assert!((chip.x + chip_w + 4.0 - (RECT.width - ITEM_PAD_RIGHT)).abs() < 0.5);
    }

    #[test]
    fn hovering_an_item_swaps_its_age_for_the_key() {
        let rows = rows();
        let (list, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(100.0, 30.0),
        );
        assert_eq!(out.hovered, Some(1));
        assert!(!has_text(&list, "now"), "the age gives way to the key");
        assert!(has_text(&list, "40m"), "other rows keep theirs");
    }

    #[test]
    fn clicks_select_toggle_expand_and_ask_for_menus() {
        let rows = rows();
        let mut state = GroupListState::new();
        let click = |x: f32, y: f32| InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..at(x, y)
        };
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(100.0, 30.0),
        );
        assert_eq!(out.select, Some(1));
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            Some(1),
            &mut state,
            &mut click(100.0, 30.0),
        );
        assert_eq!(out.select, None, "already selected");
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(100.0, 10.0),
        );
        assert_eq!(out.toggle, Some(0));
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(100.0, 105.0),
        );
        assert_eq!(out.more, Some(3));

        let key = key_rect(Rect::new(0.0, 60.0, RECT.width, GROUP_ITEM_HEIGHT));
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(key.x + 5.0, key.y + 5.0),
        );
        assert_eq!(
            out.menu.map(|m| m.row),
            Some(2),
            "the key asks for the menu"
        );
        assert_eq!(out.select, None, "without selecting");

        let mut right = at(100.0, 70.0);
        right.mouse_right_clicked = true;
        let (_, out) = frame(&rows, GroupList::new(), None, &mut state, &mut right);
        assert_eq!(
            out.menu,
            Some(GroupMenuRequest {
                row: 2,
                at: [100.0, 70.0]
            })
        );

        let mut double = click(100.0, 30.0);
        double.mouse_double_clicked = true;
        let (_, out) = frame(&rows, GroupList::new(), Some(1), &mut state, &mut double);
        assert_eq!(out.open, Some(1));
    }

    /// A header, an item heading two nested items on a rail, and another
    /// header; `open` is whether the nested items show.
    fn family(open: bool) -> Vec<GroupRow<'static>> {
        let mut rows = vec![
            GroupRow::Header(GroupHeader::new("agent-ui").count("3")),
            GroupRow::Item(
                GroupItem::new("Ship steering")
                    .subtitle("1 running · 1 done")
                    .chip_tone("steers 2", BadgeTone::Hue(230.0))
                    .fold(open),
            ),
        ];
        if open {
            rows.push(GroupRow::Item(
                GroupItem::new("Sidebar")
                    .subtitle("@calm-otter · running")
                    .depth(1)
                    .rail(false),
            ));
            rows.push(GroupRow::Item(
                GroupItem::new("Server")
                    .subtitle("@warm-fox · done")
                    .chip_tone("gothab", BadgeTone::Draft)
                    .depth(1)
                    .rail(true),
            ));
        }
        rows.push(GroupRow::Header(GroupHeader::new("dotfiles").count("1")));
        rows
    }

    /// The solid quads drawn in `color`, as `[x, y, width, height]`.
    fn quads_of(list: &DrawList, color: [f32; 4]) -> Vec<[f32; 4]> {
        (0..list.chrome_instance_count())
            .filter_map(|i| list.chrome_instance(i))
            .filter(|q| q.bg == color && q.bg2 == color)
            .map(|q| q.rect)
            .collect()
    }

    #[test]
    fn a_folding_item_toggles_from_its_gutter_and_selects_elsewhere() {
        let rows = family(true);
        let mut state = GroupListState::new();
        let click = |x: f32, y: f32| InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..at(x, y)
        };
        let y = GROUP_HEADER_HEIGHT + 10.0;
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(5.0, y),
        );
        assert_eq!(out.toggle, Some(1), "the gutter folds it");
        assert_eq!(out.select, None, "without selecting it");
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(100.0, y),
        );
        assert_eq!(out.select, Some(1), "the rest of the row selects it");
        assert_eq!(out.toggle, None);
        // An item that heads nothing has no gutter to click.
        let y = GROUP_HEADER_HEIGHT + GROUP_ITEM_HEIGHT + 10.0;
        let (_, out) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut state,
            &mut click(5.0, y),
        );
        assert_eq!((out.select, out.toggle), (Some(2), None));
    }

    #[test]
    fn the_arrow_keys_fold_and_unfold_a_folding_item() {
        let open = family(true);
        let mut state = GroupListState::new();
        state.set_cursor(Some(1));
        let out = press(&mut state, &open, Some(1), |i| i.nav.left = true);
        assert_eq!(out.toggle, Some(1), "← folds an open item");
        let out = press(&mut state, &open, Some(1), |i| i.nav.right = true);
        assert_eq!(out.toggle, None, "→ on an open item does nothing");
        let closed = family(false);
        let out = press(&mut state, &closed, Some(1), |i| i.nav.right = true);
        assert_eq!(out.toggle, Some(1), "→ unfolds a folded item");
        let out = press(&mut state, &closed, Some(1), |i| i.nav.left = true);
        assert_eq!(out.toggle, None);
        assert_eq!(
            state.cursor(),
            Some(0),
            "← on a folded item jumps to the header"
        );
    }

    #[test]
    fn nested_items_hang_on_a_rail_that_stops_at_the_last() {
        let rows = family(true);
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let rail = StyleResolver::new(&theme).group_list().rail;
        let quads = quads_of(&list, rail.color);
        assert_eq!(
            quads.len(),
            4,
            "a run and a tick per nested item: {quads:?}"
        );
        let first = GROUP_HEADER_HEIGHT + GROUP_ITEM_HEIGHT;
        let second = first + GROUP_ITEM_HEIGHT;
        // Under the parent's dot, which sits at depth 0.
        let x = (ITEM_PAD_LEFT + (STATUS_DOT_SIZE - rail.thickness) * 0.5).round();
        let runs: Vec<_> = quads.iter().filter(|q| q[2] == rail.thickness).collect();
        assert_eq!(runs.len(), 2);
        assert_eq!(*runs[0], [x, first, rail.thickness, GROUP_ITEM_HEIGHT]);
        assert_eq!(
            *runs[1],
            [x, second, rail.thickness, ITEM_BODY * 0.5],
            "the last one's rail stops at its tick"
        );
        let ticks: Vec<_> = quads.iter().filter(|q| q[3] == rail.thickness).collect();
        let dot_left = ITEM_PAD_LEFT + GROUP_DEPTH_INDENT;
        for tick in ticks {
            assert_eq!(tick[0], x);
            assert_eq!(
                tick[0] + tick[2],
                dot_left - RAIL_GAP,
                "it ends short of the dot"
            );
        }
        assert!(has_text(&list, "gothab"), "a neutral chip draws its label");
    }

    #[test]
    fn the_selected_item_wears_the_held_accent_chip_and_its_ink() {
        let rows = rows();
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            Some(1),
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let chip = (0..list.chrome_instance_count())
            .filter_map(|i| list.chrome_instance(i))
            .find(|q| q.bg == oklch(0.42, 0.07, HUE_ACCENT, 1.0));
        assert_eq!(
            chip.map(|q| q.bg2),
            Some(oklch(0.52, 0.09, HUE_ACCENT, 1.0)),
            "the fill runs from the chip's top to its bottom"
        );
        assert_eq!(
            text(&list, "Session context menu").color,
            text_color(oklch(0.93, 0.08, HUE_ACCENT, 1.0))
        );
        assert_eq!(
            text(&list, "@merry-tiger · 447 msgs").color,
            text_color(oklch(0.84, 0.05, HUE_ACCENT, 1.0))
        );
    }

    #[test]
    fn a_header_can_not_be_selected() {
        let rows = rows();
        let mut state = GroupListState::new();
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            Some(0),
            &mut state,
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        assert_eq!(text(&list, "agent-ui").color, text_color(s.ink(Ink::Title)));
        assert_eq!(state.cursor(), None);
    }

    fn press(
        state: &mut GroupListState,
        rows: &[GroupRow],
        selected: Option<usize>,
        set: impl Fn(&mut InputState),
    ) -> GroupListOutput {
        let mut input = at(-1.0, -1.0);
        set(&mut input);
        let view = GroupList::new().focused(true);
        let (_, out) = frame(rows, view, selected, state, &mut input);
        // Release, so the next press is a new edge.
        frame(rows, view, selected, state, &mut at(-1.0, -1.0));
        out
    }

    #[test]
    fn the_keyboard_walks_every_row_and_acts_on_it() {
        let rows = rows();
        let mut state = GroupListState::new();
        let out = press(&mut state, &rows, None, |i| i.nav.down = true);
        assert_eq!(state.cursor(), Some(0));
        assert_eq!(out.select, None, "a header isn't selected");
        let out = press(&mut state, &rows, None, |i| i.nav.down = true);
        assert_eq!(out.select, Some(1), "landing on an item selects it");
        let out = press(&mut state, &rows, Some(1), |i| i.nav.confirm = true);
        assert_eq!(out.open, Some(1));
        let out = press(&mut state, &rows, Some(1), |i| i.nav.left = true);
        assert_eq!(state.cursor(), Some(0), "← jumps to the header");
        assert_eq!(out.toggle, None);
        let out = press(&mut state, &rows, Some(1), |i| i.nav.left = true);
        assert_eq!(out.toggle, Some(0), "← folds an open header");
        let out = press(&mut state, &rows, Some(1), |i| i.nav.right = true);
        assert_eq!(out.toggle, None, "→ on an open header does nothing");
        let out = press(&mut state, &rows, Some(1), |i| i.key_end = true);
        assert_eq!(state.cursor(), Some(4));
        assert_eq!(out.select, None);
        let out = press(&mut state, &rows, Some(1), |i| i.nav.right = true);
        assert_eq!(out.toggle, Some(4), "→ unfolds a closed header");
        press(&mut state, &rows, Some(1), |i| i.nav.up = true);
        let out = press(&mut state, &rows, Some(1), |i| i.nav.confirm = true);
        assert_eq!(out.more, Some(3));
    }

    #[test]
    fn a_rebuild_that_moves_the_rows_keeps_the_cursor_off_the_selection() {
        let rows = rows();
        let mut state = GroupListState::new();
        // Item 1 is selected; the cursor walks on to item 2.
        frame(
            &rows,
            GroupList::new(),
            Some(1),
            &mut state,
            &mut at(-1.0, -1.0),
        );
        press(&mut state, &rows, Some(1), |i| i.nav.down = true);
        assert_eq!(state.cursor(), Some(2));
        // A new item lands above both: the selection is now row 2, the
        // cursor's item row 3.
        let mut moved = rows.clone();
        moved.insert(1, GroupRow::Item(GroupItem::new("Newest")));
        state.rows_moved(Some(3), Some(2));
        frame(
            &moved,
            GroupList::new(),
            Some(2),
            &mut state,
            &mut at(-1.0, -1.0),
        );
        assert_eq!(state.cursor(), Some(3));
        // A real change of selection still moves the cursor to it.
        frame(
            &moved,
            GroupList::new(),
            Some(1),
            &mut state,
            &mut at(-1.0, -1.0),
        );
        assert_eq!(state.cursor(), Some(1));
    }

    #[test]
    fn an_unfocused_list_ignores_keys() {
        let rows = rows();
        let mut state = GroupListState::new();
        let mut input = at(-1.0, -1.0);
        input.nav.down = true;
        let (_, out) = frame(&rows, GroupList::new(), None, &mut state, &mut input);
        assert_eq!(out, GroupListOutput::default());
        assert_eq!(state.cursor(), None);
    }

    const RED: [f32; 4] = [0.9, 0.3, 0.3, 1.0];

    /// A header with a forge chip, an item with two lines under it, and
    /// another header.
    fn lines() -> Vec<GroupRow<'static>> {
        vec![
            GroupRow::Header(
                GroupHeader::new("agent-ui")
                    .count("3")
                    .chip("github", BadgeTone::Muted(250.0)),
            ),
            GroupRow::Item(GroupItem::new("Revert store I/O").subtitle("@brisk-lynx · 2 PRs")),
            GroupRow::Line(
                GroupLine::new("#31", "Store I/O back to sync for 0.4").status(
                    "✗",
                    "Failing checks",
                    RED,
                ),
            ),
            GroupRow::Line(
                GroupLine::new("#33", "hooks: map stdin write errors")
                    .status("◆", "Needs review", RED)
                    .last(true),
            ),
            GroupRow::Header(GroupHeader::new("dotfiles").count("1")),
        ]
    }

    const FIRST_LINE: f32 = GROUP_HEADER_HEIGHT + GROUP_ITEM_HEIGHT;

    #[test]
    fn lines_are_twenty_pixel_named_rows() {
        let rows = lines();
        let l = layout(&rows);
        assert_eq!(l.top(3), FIRST_LINE + GROUP_LINE_HEIGHT);
        assert_eq!(
            l.height(),
            2.0 * GROUP_HEADER_HEIGHT + GROUP_ITEM_HEIGHT + 40.0
        );
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let scope = list
            .debug_scopes()
            .iter()
            .find(|s| s.name == r##"GroupLine "#31""##)
            .cloned()
            .expect("the line's scope");
        assert_eq!(
            scope.declared,
            Some(Rect::new(0.0, FIRST_LINE, RECT.width, GROUP_LINE_HEIGHT))
        );
    }

    #[test]
    fn a_line_shows_its_glyph_label_title_and_status_in_a_row() {
        let rows = lines();
        let (mut list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let glyph = text(&list, "✗").clone();
        let label = text(&list, "#31").clone();
        let title = text(&list, "Store I/O back to sync for 0.4").clone();
        let status = text(&list, "Failing checks").clone();
        let (glyph_w, _) = list.measure_block(&glyph);
        let (label_w, _) = list.measure_block(&label);
        let (status_w, _) = list.measure_block(&status);

        let glyph_column = LINE_PAD_LEFT + LINE_RAIL_W + LINE_GAP;
        assert!((glyph.x + glyph_w * 0.5 - (glyph_column + LINE_GLYPH_W * 0.5)).abs() < 0.01);
        assert_eq!(label.x, glyph_column + LINE_GLYPH_W + LINE_GAP);
        assert!((title.x - (label.x + label_w + LINE_GAP)).abs() < 0.01);
        assert!((status.x + status_w - (RECT.width - ITEM_PAD_RIGHT)).abs() < 0.01);
        assert!(title.ellipsize);
        assert!((title.x + title.max_width - (status.x - LINE_GAP)).abs() < 0.01);

        assert_eq!(glyph.color, text_color(RED));
        assert_eq!(status.color, text_color(RED));
        assert_eq!(label.color, text_color(s.ink(Ink::Row)));
        assert_eq!(title.color, text_color(s.ink(Ink::Caption)));
        assert_eq!(label.font, theme.mono_font);
        assert_eq!(status.font, theme.mono_font);
        assert_eq!(title.font, theme.font);
        assert_eq!(glyph.font_size, s.text_size(TextSize::Caption));
        assert_eq!(title.font_size, s.text_size(TextSize::Meta));
    }

    #[test]
    fn a_line_can_lead_with_a_key_in_its_own_ink_and_a_glyph_in_another() {
        const BLUE: [f32; 4] = [0.5, 0.7, 0.9, 1.0];
        const GREEN: [f32; 4] = [0.4, 0.8, 0.4, 1.0];
        let rows = [
            GroupRow::Item(GroupItem::new("Revert store I/O")),
            GroupRow::Line(
                GroupLine::new("#31 #34", "Store I/O back to sync")
                    .key("AUI-112", BLUE)
                    .status("✗", "Failing checks", RED),
            ),
            GroupRow::Line(
                GroupLine::new("", "Retry the store")
                    .key("AUI-118", BLUE)
                    .status("▲", "In Progress", BLUE)
                    .glyph_ink(GREEN)
                    .last(true),
            ),
        ];
        let (mut list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let key = text(&list, "AUI-112").clone();
        let label = text(&list, "#31 #34").clone();
        let title = text(&list, "Store I/O back to sync").clone();
        let (key_w, _) = list.measure_block(&key);
        let (label_w, _) = list.measure_block(&label);
        let start = LINE_PAD_LEFT + LINE_RAIL_W + LINE_GAP + LINE_GLYPH_W + LINE_GAP;
        assert_eq!(key.x, start);
        assert!((label.x - (key.x + key_w + LINE_GAP)).abs() < 0.01);
        assert!((title.x - (label.x + label_w + LINE_GAP)).abs() < 0.01);
        assert_eq!(key.color, text_color(BLUE));
        assert_eq!(text(&list, "✗").color, text_color(RED));

        // With no label, the title follows the key; the glyph has its own ink.
        let key = text(&list, "AUI-118").clone();
        let (key_w, _) = list.measure_block(&key);
        assert_eq!(key.x, start);
        assert!((text(&list, "Retry the store").x - (key.x + key_w + LINE_GAP)).abs() < 0.01);
        assert_eq!(text(&list, "▲").color, text_color(GREEN));
        assert_eq!(text(&list, "In Progress").color, text_color(BLUE));
        assert!(
            list.debug_scopes()
                .iter()
                .any(|s| s.name == r#"GroupLine "AUI-118""#),
            "an issue's line is named by its key"
        );
    }

    #[test]
    fn lines_hang_on_a_rail_that_stops_at_the_last() {
        let rows = lines();
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let chrome = StyleResolver::new(&theme).group_list();
        let rail = chrome.rail.thickness;
        let quads = quads_of(&list, chrome.rail.color);
        assert_eq!(quads.len(), 6, "a join, a run and a tick each: {quads:?}");
        let x = LINE_PAD_LEFT + LINE_RAIL_X;
        let second = FIRST_LINE + GROUP_LINE_HEIGHT;
        // The content box is 19 px over a 1 px rule; its middle is 9.5.
        let tick = |top: f32| (top + 9.5 - rail * 0.5).round();
        assert_eq!(quads[0], [x, FIRST_LINE - 1.0, rail, 1.0], "over the rule");
        assert_eq!(
            quads[1],
            [x, FIRST_LINE, rail, GROUP_LINE_HEIGHT - 1.0],
            "on down to its own rule"
        );
        assert_eq!(quads[2], [x, tick(FIRST_LINE), 8.0, rail]);
        assert_eq!(quads[3], [x, second - 1.0, rail, 1.0]);
        assert_eq!(
            quads[4],
            [x, second, rail, tick(second) + rail - second],
            "the last one stops at its tick"
        );
        assert_eq!(quads[5], [x, tick(second), 8.0, rail]);
        let rules = quads_of(&list, chrome.line_rule.color);
        assert_eq!(rules.len(), 2, "a lighter rule under each line");
    }

    #[test]
    fn a_family_rail_runs_on_through_the_lines_between_its_items() {
        let line = |outer: Option<u8>| {
            let line = GroupLine::new("#31", "Store I/O").last(true);
            GroupRow::Line(match outer {
                Some(depth) => line.outer_rail(depth),
                None => line,
            })
        };
        let rows = |outer| {
            vec![
                GroupRow::Item(GroupItem::new("Ship steering").fold(true)),
                line(outer),
                GroupRow::Item(GroupItem::new("Sidebar").depth(1).rail(true)),
            ]
        };
        let theme = Theme::forge();
        let chrome = StyleResolver::new(&theme).group_list();
        let rail = chrome.rail.thickness;
        let draw = |rows: &[GroupRow]| {
            let (list, _) = frame(
                rows,
                GroupList::new(),
                None,
                &mut GroupListState::new(),
                &mut at(-1.0, -1.0),
            );
            quads_of(&list, chrome.rail.color)
        };
        let plain = draw(&rows(None));
        let through = draw(&rows(Some(1)));
        assert_eq!(through.len(), plain.len() + 1, "one more run: {through:?}");
        // Where the sub-item's own rail runs, the whole height of the line.
        let item_rail = plain
            .iter()
            .find(|q| q[1] == GROUP_ITEM_HEIGHT + GROUP_LINE_HEIGHT)
            .copied()
            .expect("the sub-item's rail");
        assert!(
            through.contains(&[item_rail[0], GROUP_ITEM_HEIGHT, rail, GROUP_LINE_HEIGHT]),
            "{through:?}"
        );
    }

    #[test]
    fn a_line_is_selected_and_opened_like_an_item_but_has_no_menu() {
        let rows = lines();
        let mut state = GroupListState::new();
        let click = |y: f32| InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..at(100.0, y)
        };
        let y = FIRST_LINE + 10.0;
        let (_, out) = frame(&rows, GroupList::new(), None, &mut state, &mut click(y));
        assert_eq!(out.select, Some(2));
        let mut double = click(y);
        double.mouse_double_clicked = true;
        let (_, out) = frame(&rows, GroupList::new(), Some(2), &mut state, &mut double);
        assert_eq!((out.select, out.open), (None, Some(2)));
        let mut right = at(100.0, y);
        right.mouse_right_clicked = true;
        let (_, out) = frame(&rows, GroupList::new(), Some(2), &mut state, &mut right);
        assert_eq!(out.menu, None);

        let (list, _) = frame(
            &rows,
            GroupList::new(),
            Some(2),
            &mut state,
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let chrome = StyleResolver::new(&theme).group_list();
        assert_eq!(text(&list, "#31").color, text_color(chrome.selected_ink));
        assert_eq!(
            text(&list, "Store I/O back to sync for 0.4").color,
            text_color(chrome.selected_ink)
        );
        assert_eq!(
            text(&list, "Failing checks").color,
            text_color(oklch(0.92, 0.05, HUE_ACCENT, 1.0))
        );
        assert_eq!(
            text(&list, "✗").color,
            text_color(chrome.selected_status_ink)
        );
        assert_eq!(
            text(&list, "Failing checks").color,
            text_color(chrome.selected_status_ink)
        );
        let fill = (0..list.chrome_instance_count())
            .filter_map(|i| list.chrome_instance(i))
            .find(|q| q.bg == oklch(0.42, 0.07, HUE_ACCENT, 1.0))
            .expect("the held accent fill");
        assert_eq!(fill.rect, [0.0, FIRST_LINE, RECT.width, GROUP_LINE_HEIGHT]);
        assert_eq!(
            text(&list, "#33").color,
            text_color(StyleResolver::new(&theme).ink(Ink::Row)),
            "the other line keeps its ink"
        );
    }

    #[test]
    fn the_keyboard_walks_onto_lines_and_back_to_their_item() {
        let rows = lines();
        let mut state = GroupListState::new();
        state.set_cursor(Some(1));
        let out = press(&mut state, &rows, Some(1), |i| i.nav.down = true);
        assert_eq!(out.select, Some(2), "landing on a line selects it");
        let out = press(&mut state, &rows, Some(2), |i| i.nav.down = true);
        assert_eq!(out.select, Some(3));
        let out = press(&mut state, &rows, Some(3), |i| i.nav.confirm = true);
        assert_eq!(out.open, Some(3), "Enter opens a line");
        let out = press(&mut state, &rows, Some(3), |i| i.nav.left = true);
        assert_eq!(state.cursor(), Some(1), "← goes to the item it hangs under");
        assert_eq!(out.select, Some(1));
    }

    #[test]
    fn a_header_chip_sits_between_the_name_and_the_count() {
        let rows = lines();
        let (mut list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let chip = text(&list, "github").clone();
        let count = text(&list, "3").clone();
        let name = text(&list, "agent-ui").clone();
        let (chip_w, _) = list.measure_block(&chip);
        let chip_right = chip.x + chip_w + 4.0;
        assert!(
            (chip_right - (count.x - HEADER_GAP)).abs() < 0.01,
            "a gap before the count"
        );
        assert!(
            (name.x + name.max_width - (chip.x - 4.0 - HEADER_GAP)).abs() < 0.01,
            "the name stops a gap short of the chip"
        );
        let plate = (0..list.chrome_instance_count())
            .filter_map(|i| list.chrome_instance(i))
            .find(|q| q.bg == oklch(0.32, 0.01, 250.0, 1.0))
            .expect("the muted plate");
        let cy = (GROUP_HEADER_HEIGHT - 1.0) * 0.5;
        assert_eq!(plate.rect[1], (cy - BADGE_COMPACT_HEIGHT * 0.5).round());
        assert_eq!(plate.rect[3], BADGE_COMPACT_HEIGHT);
    }

    #[test]
    fn a_header_mark_sits_between_the_name_and_the_count() {
        let tint = [0.9, 0.5, 0.2, 1.0];
        let rows = vec![GroupRow::Header(
            GroupHeader::new("agent-ui").count("3").mark(7, tint),
        )];
        let (list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let count = text(&list, "3").clone();
        let name = text(&list, "agent-ui").clone();
        let drawn: Vec<_> = list.icons.iter().filter(|i| i.sprite == Some(7)).collect();
        assert_eq!(drawn.len(), 1, "one mark");
        assert_eq!(drawn[0].tint, tint);
        let [left, top] = drawn[0].corners[0];
        let [right, bottom] = drawn[0].corners[2];
        assert_eq!(
            (right - left, bottom - top),
            (GROUP_HEADER_MARK, GROUP_HEADER_MARK)
        );
        assert!(
            (right + HEADER_GAP - count.x).abs() < 0.5,
            "a gap before the count"
        );
        assert!(
            (name.x + name.max_width - (left - HEADER_GAP)).abs() < 0.01,
            "the name stops a gap short of the mark"
        );
        let cy = (GROUP_HEADER_HEIGHT - 1.0) * 0.5;
        assert_eq!(top, (cy - GROUP_HEADER_MARK * 0.5).round());
    }

    #[test]
    fn a_secondary_chip_sits_left_of_the_primary_chip_without_squeezing_the_subtitle() {
        let rows = [GroupRow::Item(
            GroupItem::new("Release lead")
                .subtitle("1 running · 1 done")
                .chip("claude", 45.0)
                .secondary_chip("steers 2", 230.0)
                .meta("5m"),
        )];
        let (mut list, _) = frame(
            &rows,
            GroupList::new(),
            None,
            &mut GroupListState::new(),
            &mut at(-1.0, -1.0),
        );
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let gap = s.scalar(StyleKey::ChipGap);
        let primary = text(&list, "claude").clone();
        let secondary = text(&list, "steers 2").clone();
        let title = text(&list, "Release lead").clone();
        let sub = text(&list, "1 running · 1 done").clone();
        let meta = text(&list, "5m").clone();
        let (sec_w, _) = list.measure_block(&secondary);
        let primary_left = primary.x - 4.0;
        let secondary_right = secondary.x + sec_w + 4.0;
        let secondary_left = secondary.x - 4.0;
        assert!(
            (secondary_right + gap - primary_left).abs() < 0.5,
            "secondary chip sits ChipGap left of primary chip"
        );
        assert!(
            (title.x + title.max_width - (secondary_left - ITEM_GAP)).abs() < 0.5,
            "title stops ITEM_GAP before the leftmost chip"
        );
        assert!(
            (sub.x + sub.max_width - (meta.x - ITEM_GAP)).abs() < 0.5,
            "subtitle stops ITEM_GAP before meta, not squeezed by the top chips"
        );
    }

    #[test]
    fn only_visible_rows_are_built() {
        use std::cell::Cell;
        let rows: Vec<GroupRow> = (0..10_000)
            .map(|_| GroupRow::Item(GroupItem::new("x")))
            .collect();
        let layout = layout(&rows);
        let built = Cell::new(0usize);
        let theme = Theme::forge();
        let mut list = DrawList::new();
        GroupList::new().draw(
            RECT,
            &layout,
            None,
            &mut GroupListState::new(),
            &mut list,
            &StyleResolver::new(&theme),
            &mut at(-1.0, -1.0),
            |i| {
                built.set(built.get() + 1);
                rows[i]
            },
        );
        let visible = (RECT.height / GROUP_ITEM_HEIGHT).ceil() as usize + 1;
        assert!(built.get() <= visible, "{} rows built", built.get());
    }
}

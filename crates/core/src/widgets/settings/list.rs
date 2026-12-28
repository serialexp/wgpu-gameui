//! An ordered list a settings page edits in place; see [`SettingList`].

use super::section::{action_key, action_key_size};
use super::view::{CustomFrame, CustomRow, CustomStop, PlacedRow};
use crate::layout::Rect;
#[cfg(feature = "phosphor-icons")]
use crate::render::PhosphorIcon;
use crate::widgets::DragMove;
use crate::widgets::material::draw_row_well;
use crate::{
    BoxShadow, Button, CornerRadii, CursorIcon, DrawList, FocusId, IconKey, Ink, StyleKey,
    StyleResolver, TextSize, Toggle, Tone, Tracking, UiContext,
};

/// The space above and below a collapsed row's content.
const ROW_PAD_Y: f32 = 7.0;
/// The gap between a row's columns, and between the keys in an editor's
/// head.
const GAP: f32 = 8.0;
/// The grip's column, the number's, and the edit and arrow keys' faces.
const GRIP_W: f32 = 12.0;
const NUMBER_W: f32 = 16.0;
const KEY: f32 = 17.0;
/// The grip: where its dots start in its column, their size and pitch, and
/// the height of the line it sits on.
const GRIP_INSET: [f32; 2] = [3.5, 4.0];
const GRIP_DOT: f32 = 2.0;
const GRIP_PITCH: f32 = 3.0;
const GRIP_LINE: f32 = 14.0;
/// The number and the switch sit this far below the row's content top.
const NUDGE: f32 = 1.0;
/// The editor: the space above and below its well, its head, the padding
/// around its fields and the gap between them.
pub(super) const WELL_MARGIN: f32 = 6.0;
const HEAD_H: f32 = 24.0;
const HEAD_PAD_LEFT: f32 = 9.0;
const HEAD_PAD_RIGHT: f32 = 6.0;
const FIELDS_PAD_TOP: f32 = 10.0;
const FIELDS_PAD_RIGHT: f32 = 10.0;
const FIELDS_PAD_BOTTOM: f32 = 12.0;
const FIELDS_PAD_LEFT: f32 = 9.0;
const FIELD_GAP: f32 = 10.0;
/// The footer's padding, and the gap between its parts.
const FOOT_PAD: f32 = 6.0;
const FOOT_PAD_LEFT: f32 = 9.0;
const FOOT_GAP: f32 = 6.0;
/// An item that is off shows its summary at this opacity; the item being
/// dragged, the whole of it.
const OFF_ALPHA: f32 = 0.45;
const DRAGGED_ALPHA: f32 = 0.35;
/// How far the pointer travels from the press before a drag starts.
const MOVE_THRESHOLD: f32 = 3.0;
/// The line where a dragged item would drop, and its glow.
const SLOT_H: f32 = 2.0;
const SLOT_GLOW: f32 = 6.0;
/// How many frames a focus handoff waits for the app to open or close an
/// editor.
const HANDOFF_FRAMES: u8 = 2;

/// The editor's defaults.
const TITLE: &str = "editing";
const NOTE: &str = "changes apply as you type";
const REMOVE: &str = "Remove";
const DONE: &str = "Done";
/// The tooltips.
const EDIT_TIP: &str = "Edit";
const UP_TIP: &str = "Move up";
const DOWN_TIP: &str = "Move down";
const DRAG_TIP: &str = "Drag to reorder";

/// A list's rows carry this bit in their [`CustomRow::id`], the item's key
/// above the low byte, and which part of the item they are in that byte.
const ROW_MARK: u64 = 1 << 63;
const PART_ROW: u8 = 0;
const PART_HEAD: u8 = 1;
pub(super) const PART_FIELD: u8 = 2;
pub(super) const PART_FOOT: u8 = 0xFF;
/// The most fields an editor holds.
const MAX_FIELDS: usize = (PART_FOOT - PART_FIELD) as usize;
/// Keys stay under this, so they fit between the mark and the part.
const KEY_LIMIT: u64 = 1 << 55;

/// Which of an item's widgets a focus id is.
const SWITCH: u64 = 0;
const EDIT: u64 = 1;
const UP: u64 = 2;
const DOWN: u64 = 3;
const REMOVE_KEY: u64 = 4;
const DONE_KEY: u64 = 5;

pub(super) fn row_id(key: u64, part: u8) -> u64 {
    ROW_MARK | key << 8 | u64::from(part)
}

/// The item key and part of a list's row id; `None` for another row.
fn decode(id: u64) -> Option<(u64, u8)> {
    (id & ROW_MARK != 0).then_some(((id & !ROW_MARK) >> 8, id as u8))
}

/// An ordered list on a settings page whose items each have more to set
/// than one row holds: servers, rules, language servers. Order matters
/// (the first match wins), so items can be dragged into place or moved with
/// the arrow keys in their editor.
///
/// Collapsed, an item is a row: a grip, its number, the app's summary, a
/// switch and an edit key. Editing, it is a sunken well with a head (its
/// number, a title and the arrow keys), the app's fields (laid out with
/// [`SettingField`](super::SettingField)), and a footer with Remove, a note
/// and Done. Changes apply as they are made; Done only closes the editor.
///
/// The list lives in a page's custom rows ([`SettingsHooks`](super::SettingsHooks)):
///
/// ```ignore
/// // plan_custom:
/// let items = servers.iter().map(|s| {
///     let item = SettingListItem::new(s.key, summary_height(s)).on(s.enabled);
///     match editing == Some(s.key) {
///         true => item.editing(SettingListEditor::new().field(url_h, url_stops)),
///         false => item,
///     }
/// });
/// rows.extend(list.plan(&items.collect::<Vec<_>>(), &mut state, list_dl, styles));
/// // draw_custom:
/// let action = list.draw(row, &mut state, frame, ui, |part, ui| match part {
///     SettingListPart::Summary { key, rect, .. } => draw_summary(key, rect, ui),
///     SettingListPart::Field { key, field, edges, top, .. } => draw_field(key, field, edges, top, ui),
/// });
/// // finish_custom:
/// let action = list.finish(&mut state, frame, ui);
/// ```
///
/// The app keeps the items and which one is open: it applies each
/// [`SettingListAction`] and plans the list again. With no items the list
/// plans no rows; the app plans its own empty state in their place.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SettingList {
    id: u64,
    numbered: bool,
    reorderable: bool,
    toggles: bool,
    editable: bool,
    removable: bool,
}

impl SettingList {
    /// A list whose widgets take focus ids from `id` up (eight per item key),
    /// and whose drag is `id` in the surface's drag capture. Numbered,
    /// reorderable, with switches, edit keys and Remove.
    pub const fn new(id: u64) -> Self {
        Self {
            id,
            numbered: true,
            reorderable: true,
            toggles: true,
            editable: true,
            removable: true,
        }
    }

    /// Whether each item shows its place in the list.
    pub const fn numbered(mut self, numbered: bool) -> Self {
        self.numbered = numbered;
        self
    }

    /// Whether items can be dragged and moved with the arrow keys: a grip on
    /// each row, and the keys in the editor's head.
    pub const fn reorderable(mut self, reorderable: bool) -> Self {
        self.reorderable = reorderable;
        self
    }

    /// Whether items that are [`on`](SettingListItem::on) or off show a
    /// switch.
    pub const fn toggles(mut self, toggles: bool) -> Self {
        self.toggles = toggles;
        self
    }

    /// Whether rows have an edit key.
    pub const fn editable(mut self, editable: bool) -> Self {
        self.editable = editable;
        self
    }

    /// Whether editors have a Remove key.
    pub const fn removable(mut self, removable: bool) -> Self {
        self.removable = removable;
        self
    }

    fn widget_id(&self, key: u64, which: u64) -> FocusId {
        self.id
            .wrapping_add(key.wrapping_mul(8))
            .wrapping_add(which)
    }

    /// The focus id of item `key`'s switch.
    pub fn switch_id(&self, key: u64) -> FocusId {
        self.widget_id(key, SWITCH)
    }

    /// The focus id of item `key`'s edit key.
    pub fn edit_id(&self, key: u64) -> FocusId {
        self.widget_id(key, EDIT)
    }

    /// The focus id of item `key`'s Move up key.
    pub fn up_id(&self, key: u64) -> FocusId {
        self.widget_id(key, UP)
    }

    /// The focus id of item `key`'s Move down key.
    pub fn down_id(&self, key: u64) -> FocusId {
        self.widget_id(key, DOWN)
    }

    /// The focus id of item `key`'s Remove key.
    pub fn remove_id(&self, key: u64) -> FocusId {
        self.widget_id(key, REMOVE_KEY)
    }

    /// The focus id of item `key`'s Done key.
    pub fn done_id(&self, key: u64) -> FocusId {
        self.widget_id(key, DONE_KEY)
    }

    /// The custom row item `key` is collapsed into, for
    /// [`CustomFrame::reveal`].
    pub fn row(key: u64) -> u64 {
        row_id(key, PART_ROW)
    }

    /// The custom row of the head of item `key`'s editor, for
    /// [`CustomFrame::reveal`].
    pub fn head_row(key: u64) -> u64 {
        row_id(key, PART_HEAD)
    }

    /// How wide a collapsed row's summary is between `edges` (the custom
    /// rows' left and right), with a switch or without.
    pub fn summary_width(
        &self,
        edges: (f32, f32),
        switch: bool,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> f32 {
        self.row_layout(edges, 0.0, 0.0, switch, list, styles)
            .summary
            .width
    }

    /// How wide an editor's fields are between `edges` (the custom rows'
    /// left and right): the width to give
    /// [`SettingField`](super::SettingField).
    pub fn field_width(edges: (f32, f32), styles: &StyleResolver) -> f32 {
        let (left, right) = field_edges(edges.0, edges.1, styles);
        (right - left).max(0.0)
    }

    /// The custom rows for `items`, in order: one for each collapsed item,
    /// and a head, one per field and a footer for each item being edited.
    /// Keeps what drawing them needs in `state`.
    pub fn plan(
        &self,
        items: &[SettingListItem],
        state: &mut SettingListState,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> Vec<CustomRow> {
        state.items.clear();
        let border = styles.scalar(StyleKey::BorderWidth);
        let len = items.len();
        let mut rows = Vec::new();
        for (index, item) in items.iter().enumerate() {
            debug_assert!(item.key < KEY_LIMIT, "a SettingList key is under 2^55");
            let key = item.key % KEY_LIMIT;
            let mut parts = Vec::new();
            let mut push = |part: u8, height: f32, stops: Vec<CustomStop>| {
                parts.push((part, height));
                rows.push(CustomRow {
                    id: row_id(key, part),
                    height,
                    stops,
                });
            };
            let editor = match &item.editor {
                Some(editor) => {
                    let fields = &editor.fields[..editor.fields.len().min(MAX_FIELDS)];
                    // The head, and the light line under it.
                    let mut head = WELL_MARGIN + border + HEAD_H + 1.0;
                    if fields.is_empty() {
                        head += FIELDS_PAD_TOP + FIELDS_PAD_BOTTOM - 1.0;
                    }
                    let mut stops = Vec::new();
                    if self.reorderable {
                        if index > 0 {
                            stops.push(CustomStop::new(self.up_id(key)));
                        }
                        if index + 1 < len {
                            stops.push(CustomStop::new(self.down_id(key)));
                        }
                    }
                    push(PART_HEAD, head, stops);
                    for (i, field) in fields.iter().enumerate() {
                        let above = match i {
                            0 => FIELDS_PAD_TOP - 1.0,
                            _ => FIELD_GAP,
                        };
                        let below = match i + 1 == fields.len() {
                            true => FIELDS_PAD_BOTTOM,
                            false => 0.0,
                        };
                        push(
                            PART_FIELD + i as u8,
                            above + field.height + below,
                            field.stops.clone(),
                        );
                    }
                    let mut stops = Vec::new();
                    if self.removable {
                        stops.push(CustomStop::new(self.remove_id(key)));
                    }
                    stops.push(CustomStop::new(self.done_id(key)));
                    push(PART_FOOT, self.foot_height(editor, list, styles), stops);
                    Some(PlannedEditor {
                        title: editor.title.clone(),
                        note: editor.note.clone(),
                        remove: editor.remove.clone(),
                        first_stop: fields
                            .iter()
                            .find_map(|field| field.stops.first())
                            .map(|stop| stop.id),
                    })
                }
                None => {
                    let switch = self.has_switch(item.on);
                    let mut stops = Vec::new();
                    if switch {
                        stops.push(CustomStop::new(self.switch_id(key)));
                    }
                    if self.editable {
                        stops.push(CustomStop::new(self.edit_id(key)));
                    }
                    push(
                        PART_ROW,
                        self.row_height(item.summary_height, switch, list, styles),
                        stops,
                    );
                    None
                }
            };
            state.items.push(Planned {
                key,
                on: item.on,
                parts,
                editor,
            });
        }
        rows
    }

    /// Draw `row` if it is one of this list's, calling `content` for what
    /// the app draws in it (a summary, a field). Returns what was pressed.
    /// `None`, drawing nothing, for another row.
    pub fn draw(
        &self,
        row: &PlacedRow,
        state: &mut SettingListState,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
        content: impl FnOnce(SettingListPart, &mut UiContext),
    ) -> Option<SettingListAction> {
        let (key, part) = decode(row.id)?;
        let index = state.items.iter().position(|item| item.key == key)?;
        state.tag = Some(row.tag);
        let edges = (frame.left, frame.right);
        // A scope for each row, so an editor's parts aren't held up against
        // the rows around it.
        ui.list().push_debug_scope_rect(
            "SettingListRow",
            Rect::new(edges.0, row.top, edges.1 - edges.0, row.height),
        );
        let action = match part {
            PART_ROW => self.draw_row(row, index, edges, state, frame, ui, content),
            PART_HEAD => self.draw_head(row, index, edges, state, frame, ui),
            PART_FOOT => self.draw_foot(row, index, edges, state, frame, ui),
            field => {
                let well = self.well(&state.items[index], row, part, edges, frame.styles);
                self.draw_well(well, row, edges, ui.list(), frame.styles);
                let i = usize::from(field - PART_FIELD);
                let above = match i {
                    0 => FIELDS_PAD_TOP - 1.0,
                    _ => FIELD_GAP,
                };
                content(
                    SettingListPart::Field {
                        key,
                        index,
                        field: i,
                        edges: field_edges(edges.0, edges.1, frame.styles),
                        top: row.top + above,
                    },
                    ui,
                );
                None
            }
        };
        ui.list().pop_debug_scope();
        action
    }

    /// Run the drag once every row of the list that shows was drawn: where
    /// the dragged item would drop, and the move when it is let go. Also
    /// hands the focus on after an editor opens or closes from the keyboard
    /// or a gamepad.
    pub fn finish(
        &self,
        state: &mut SettingListState,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) -> Option<SettingListAction> {
        self.hand_off(state, frame, ui);
        let mut held = state.held?;
        let owned = ui
            .drag_capture()
            .is_some_and(|capture| capture.is_active(self.id));
        let from = state.items.iter().position(|item| item.key == held.key);
        let Some(from) = from.filter(|_| owned) else {
            // Another widget took the drag, or the item went away under it.
            self.release(state, ui);
            return None;
        };
        let pointer = frame.pointer;
        let moved = (pointer.mouse_x - held.press[0]).hypot(pointer.mouse_y - held.press[1]);
        held.moving |= moved >= MOVE_THRESHOLD;
        let extents = self.extents(state, frame);
        if held.moving
            && let Some(slot) = slot_at(&extents, pointer.mouse_y)
        {
            held.slot = Some(slot);
        }
        if !pointer.mouse_down {
            self.release(state, ui);
            let slot = held.slot.filter(|_| held.moving)?;
            if slot == from || slot == from + 1 {
                return None;
            }
            let to = if slot > from { slot - 1 } else { slot };
            return Some(SettingListAction::Move(DragMove { from, to }));
        }
        state.held = Some(held);
        if held.moving {
            ui.with_draw_context(|cx| cx.request_cursor(CursorIcon::Grabbing));
            if let Some(slot) = held.slot
                && let Some(y) = slot_y(&extents, slot, state.items.len())
            {
                let line = Rect::new(
                    frame.left,
                    y - SLOT_H / 2.0,
                    frame.right - frame.left,
                    SLOT_H,
                );
                let styles = frame.styles;
                let list = ui.list();
                list.box_shadow_outset(
                    line,
                    CornerRadii::uniform(0.0),
                    BoxShadow {
                        blur: SLOT_GLOW,
                        color: styles.color(StyleKey::AccentGlow),
                        ..BoxShadow::default()
                    },
                );
                list.quad(
                    line.x,
                    line.y,
                    line.width,
                    line.height,
                    styles.color(StyleKey::Accent),
                );
            }
        }
        None
    }

    fn release(&self, state: &mut SettingListState, ui: &mut UiContext) {
        state.held = None;
        if let Some(capture) = ui.drag_capture() {
            capture.release(self.id);
        }
    }

    fn has_switch(&self, on: Option<bool>) -> bool {
        self.toggles && on.is_some()
    }

    fn edit_key(&self) -> IconKey {
        #[cfg(feature = "phosphor-icons")]
        let key = IconKey::new(PhosphorIcon::PencilSimple, KEY);
        #[cfg(not(feature = "phosphor-icons"))]
        let key = IconKey::glyph("\u{270e}", KEY);
        key.tone(Tone::Ghost)
    }

    fn caret(up: bool) -> IconKey {
        #[cfg(feature = "phosphor-icons")]
        let key = IconKey::new(
            match up {
                true => PhosphorIcon::CaretUp,
                false => PhosphorIcon::CaretDown,
            },
            KEY,
        );
        #[cfg(not(feature = "phosphor-icons"))]
        let key = IconKey::glyph(
            match up {
                true => "\u{25b4}",
                false => "\u{25be}",
            },
            KEY,
        );
        key.tone(Tone::Ghost)
    }

    /// A collapsed row's height around a summary `summary` tall.
    fn row_height(
        &self,
        summary: f32,
        switch: bool,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> f32 {
        let mut content = summary;
        if switch {
            content = content.max(NUDGE + Toggle::new().intrinsic_size(list, styles).1);
        }
        if self.editable {
            content = content.max(self.edit_key().outer_size(styles)[1]);
        }
        if self.reorderable {
            content = content.max(GRIP_LINE);
        }
        if self.numbered {
            content = content.max(NUDGE + number_line(list, styles));
        }
        ROW_PAD_Y + content + ROW_PAD_Y
    }

    /// Where a collapsed row's parts go when it is drawn from `top`,
    /// `height` tall, between `edges`.
    pub(super) fn row_layout(
        &self,
        (left, right): (f32, f32),
        top: f32,
        height: f32,
        switch: bool,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> RowLayout {
        let content = top + ROW_PAD_Y;
        let mut x = left;
        let grip = self.reorderable.then(|| {
            let grip = Rect::new(x, content, GRIP_W, GRIP_LINE);
            x += GRIP_W + GAP;
            grip
        });
        let number = self.numbered.then(|| {
            let number = x;
            x += NUMBER_W + GAP;
            number
        });
        let key = self.edit_key().outer_size(styles);
        let edit_x = right - KEY;
        let edit = self
            .editable
            .then(|| Rect::new(edit_x, content, key[0], key[1]));
        let (switch_w, switch_h) = Toggle::new().intrinsic_size(list, styles);
        // The switch's column is there, empty, without a switch.
        let switch_x = edit_x - GAP - if switch { switch_w } else { 0.0 };
        let switch = switch.then(|| Rect::new(switch_x, content + NUDGE, switch_w, switch_h));
        RowLayout {
            grip,
            number,
            summary: Rect::new(
                x,
                content,
                (switch_x - GAP - x).max(0.0),
                (height - 2.0 * ROW_PAD_Y).max(0.0),
            ),
            switch,
            edit,
        }
    }

    /// The editor footer's height: its padding, its tallest part, and the
    /// well's border and margin under it.
    fn foot_height(
        &self,
        editor: &SettingListEditor,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> f32 {
        let border = styles.scalar(StyleKey::BorderWidth);
        let mut content = Button::new(DONE).intrinsic_size(list, styles).1;
        content = content.max(note_line(&editor.note, list, styles));
        if self.removable {
            content = content.max(action_key_size(&editor.remove, list, styles).1);
        }
        FOOT_PAD + content + FOOT_PAD + border + WELL_MARGIN
    }

    /// The well of `item`, being edited, as `row` (its part `part`) places
    /// it.
    fn well(
        &self,
        item: &Planned,
        row: &PlacedRow,
        part: u8,
        (left, right): (f32, f32),
        styles: &StyleResolver,
    ) -> Rect {
        let _ = styles;
        let top = row.top - item.offset(part);
        Rect::new(
            left,
            top + WELL_MARGIN,
            right - left,
            (item.height() - 2.0 * WELL_MARGIN).max(0.0),
        )
    }

    /// Paint the part of `well` that `row` holds.
    fn draw_well(
        &self,
        well: Rect,
        row: &PlacedRow,
        (left, right): (f32, f32),
        list: &mut DrawList,
        styles: &StyleResolver,
    ) {
        list.push_clip(Rect::new(left, row.top, right - left, row.height));
        draw_row_well(list, styles, well, false);
        list.pop_clip();
    }

    /// Where the head's arrow keys go in `well`: Move up, then Move down.
    pub(super) fn head_keys(&self, well: Rect, styles: &StyleResolver) -> Option<(Rect, Rect)> {
        if !self.reorderable {
            return None;
        }
        let border = styles.scalar(StyleKey::BorderWidth);
        let [width, height] = Self::caret(true).outer_size(styles);
        let y = well.y + border + (HEAD_H - height) / 2.0;
        let down = Rect::new(
            well.right() - border - HEAD_PAD_RIGHT - width,
            y,
            width,
            height,
        );
        let up = Rect::new(down.x - GAP - width, y, width, height);
        Some((up, down))
    }

    /// Where the footer's parts go in `well` when its row starts at `top`.
    pub(super) fn foot_layout(
        &self,
        well: Rect,
        top: f32,
        remove: &str,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> FootLayout {
        let border = styles.scalar(StyleKey::BorderWidth);
        let content_top = top + FOOT_PAD;
        let content_h = (well.bottom() - border - FOOT_PAD - content_top).max(0.0);
        let centred = |width: f32, height: f32, x: f32| {
            Rect::new(x, content_top + (content_h - height) / 2.0, width, height)
        };
        let (done_w, done_h) = Button::new(DONE).intrinsic_size(list, styles);
        let done = centred(done_w, done_h, well.right() - border - FOOT_PAD - done_w);
        let start = well.x + border + FOOT_PAD_LEFT;
        let remove = self.removable.then(|| {
            let (width, height) = action_key_size(remove, list, styles);
            centred(width, height, start)
        });
        let note_x = remove.map_or(start, |remove| remove.right() + FOOT_GAP);
        FootLayout {
            remove,
            done,
            note: Rect::new(
                note_x,
                content_top,
                (done.x - FOOT_GAP - note_x).max(0.0),
                content_h,
            ),
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_row(
        &self,
        row: &PlacedRow,
        index: usize,
        edges: (f32, f32),
        state: &mut SettingListState,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
        content: impl FnOnce(SettingListPart, &mut UiContext),
    ) -> Option<SettingListAction> {
        let styles = frame.styles;
        let item = &state.items[index];
        let (key, on) = (item.key, item.on);
        let (left, right) = edges;
        let layout = self.row_layout(
            edges,
            row.top,
            row.height,
            self.has_switch(on),
            ui.list(),
            styles,
        );
        let dragged = state
            .held
            .is_some_and(|held| held.key == key && held.moving);
        let mut action = None;

        // The pointer: a press anywhere but the switch and the edit key
        // picks the item up, a double click on the summary opens it.
        let row_rect = Rect::new(left, row.top, right - left, row.height);
        let pointer = ui.with_draw_context(|cx| {
            let input = cx.input;
            let (x, y) = (input.mouse_x, input.mouse_y);
            let on_key = [layout.switch, layout.edit]
                .iter()
                .flatten()
                .any(|rect| rect.contains(x, y));
            let free = !input.mouse_consumed && row_rect.contains(x, y) && !on_key;
            Pointer {
                at: [x, y],
                press: free && input.mouse_clicked,
                double: free && input.mouse_double_clicked && layout.summary.contains(x, y),
                on_grip: !input.mouse_consumed
                    && layout.grip.is_some_and(|grip| grip.contains(x, y)),
            }
        });
        let pointer = pointer.unwrap_or_default();
        if self.reorderable && pointer.press && state.held.is_none() {
            let begun = ui
                .drag_capture()
                .is_some_and(|capture| capture.is_free() && capture.try_begin(self.id));
            if begun {
                state.held = Some(Held {
                    key,
                    press: pointer.at,
                    moving: false,
                    slot: None,
                });
            }
        }
        if pointer.on_grip && state.held.is_none() {
            ui.with_draw_context(|cx| cx.request_cursor(CursorIcon::Grab));
        }
        if self.editable && pointer.double {
            action = Some(SettingListAction::Edit(key));
        }

        ui.push();
        if dragged {
            ui.color_filter(1.0, 1.0, 1.0, DRAGGED_ALPHA);
        }
        let list = ui.list();
        list.quad(
            left,
            row.top + row.height - 1.0,
            right - left,
            1.0,
            styles.color(StyleKey::RowRule),
        );
        if let Some(grip) = layout.grip {
            list.dot_grid(
                [grip.x + GRIP_INSET[0], grip.y + GRIP_INSET[1]],
                (2, 3),
                GRIP_DOT,
                GRIP_PITCH,
                styles.ink(Ink::Dim),
            );
            frame.tooltip(DRAG_TIP, grip, None);
        }
        if let Some(x) = layout.number {
            let text = (index + 1).to_string();
            let width = styles.mono_width(list, &text, TextSize::Meta);
            list.text(styles.mono_block(
                text,
                x + NUMBER_W - width,
                layout.summary.y + NUDGE,
                TextSize::Meta,
                Ink::Caption,
            ));
        }
        ui.push();
        if on == Some(false) {
            ui.color_filter(1.0, 1.0, 1.0, OFF_ALPHA);
        }
        content(
            SettingListPart::Summary {
                key,
                index,
                rect: layout.summary,
            },
            ui,
        );
        ui.pop();
        if let (Some(rect), Some(on)) = (layout.switch, on) {
            ui.push();
            ui.translate(rect.x, rect.y);
            let now = ui.toggle_with(Toggle::new().focusable(self.switch_id(key)), on);
            ui.pop();
            if now != on {
                action = Some(SettingListAction::Toggle(key, now));
            }
        }
        if let Some(rect) = layout.edit {
            let id = self.edit_id(key);
            let edit = self.edit_key().focusable(id);
            let pressed =
                ui.with_draw_context(|cx| (edit.draw(rect, cx).clicked, cx.focus.focus_visible()));
            frame.tooltip(EDIT_TIP, rect, Some(id));
            if let Some((true, from_keys)) = pressed {
                action = Some(SettingListAction::Edit(key));
                if from_keys {
                    state.hand_off(Handoff::Editor(key));
                }
            }
        }
        ui.pop();
        action
    }

    fn draw_head(
        &self,
        row: &PlacedRow,
        index: usize,
        edges: (f32, f32),
        state: &mut SettingListState,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) -> Option<SettingListAction> {
        let styles = frame.styles;
        let len = state.items.len();
        let item = &state.items[index];
        let key = item.key;
        let well = self.well(item, row, PART_HEAD, edges, styles);
        let title = item
            .editor
            .as_ref()
            .map_or(TITLE, |editor| editor.title.as_str());
        let border = styles.scalar(StyleKey::BorderWidth);
        let head = Rect::new(
            well.x + border,
            well.y + border,
            well.width - 2.0 * border,
            HEAD_H,
        );
        let keys = self.head_keys(well, styles);

        let list = ui.list();
        self.draw_well(well, row, edges, list, styles);
        // The carved edge along the head's foot.
        list.quad(
            head.x,
            head.bottom() - 1.0,
            head.width,
            1.0,
            styles.color(StyleKey::SectionRule),
        );
        list.quad(
            head.x,
            head.bottom(),
            head.width,
            1.0,
            styles.color(StyleKey::SectionHighlight),
        );
        let mut x = head.x + HEAD_PAD_LEFT;
        if self.numbered {
            let text = (index + 1).to_string();
            let font = styles.theme().mono_font.clone();
            let size = styles.text_size(TextSize::Meta);
            let y = list.vcentered_text_y(head.y, HEAD_H, size, font.as_ref(), "0");
            let width = styles.mono_width(list, &text, TextSize::Meta);
            list.text(styles.mono_block(text, x, y, TextSize::Meta, Ink::Caption));
            x += width + GAP;
        }
        let end = keys.map_or(head.right() - HEAD_PAD_RIGHT, |(up, _)| up.x - GAP);
        let font = styles.theme().mono_font.clone();
        let size = styles.text_size(TextSize::Caption);
        let mut block = styles
            .caption_block(title, x, 0.0, Tracking::Section, Ink::Glyph)
            .with_max_width((end - x).max(0.0))
            .with_ellipsis();
        block.y = list.vcentered_text_y(head.y, HEAD_H, size, font.as_ref(), "A");
        list.text(block);

        let (up, down) = keys?;
        let (up_id, down_id) = (self.up_id(key), self.down_id(key));
        let (can_up, can_down) = (index > 0, index + 1 < len);
        // An arrow key that just went off (its item reached an end) hands
        // the focus to the other.
        ui.with_draw_context(|cx| match cx.focus.focused() {
            Some(id) if id == up_id && !can_up && can_down => cx.focus.focus(down_id),
            Some(id) if id == down_id && !can_down && can_up => cx.focus.focus(up_id),
            _ => {}
        });
        let mut action = None;
        for (rect, is_up, can, id, tip) in [
            (up, true, can_up, up_id, UP_TIP),
            (down, false, can_down, down_id, DOWN_TIP),
        ] {
            let mut caret = Self::caret(is_up).enabled(can);
            if can {
                caret = caret.focusable(id);
            }
            let clicked = ui
                .with_draw_context(|cx| caret.draw(rect, cx).clicked)
                .unwrap_or(false);
            frame.tooltip(tip, rect, can.then_some(id));
            if clicked && can {
                let to = if is_up { index - 1 } else { index + 1 };
                action = Some(SettingListAction::Move(DragMove { from: index, to }));
            }
        }
        action
    }

    fn draw_foot(
        &self,
        row: &PlacedRow,
        index: usize,
        edges: (f32, f32),
        state: &mut SettingListState,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) -> Option<SettingListAction> {
        let styles = frame.styles;
        let item = &state.items[index];
        let key = item.key;
        let (note, remove) = item.editor.as_ref().map_or((NOTE, REMOVE), |editor| {
            (editor.note.as_str(), editor.remove.as_str())
        });
        let well = self.well(item, row, PART_FOOT, edges, styles);
        let border = styles.scalar(StyleKey::BorderWidth);
        let layout = self.foot_layout(well, row.top, remove, ui.list(), styles);

        let list = ui.list();
        self.draw_well(well, row, edges, list, styles);
        // The footer is set below the well: a darker band with a rule along
        // its top, rounded with the well at the bottom.
        let band = Rect::new(
            well.x + border,
            row.top,
            well.width - 2.0 * border,
            (well.bottom() - border - row.top).max(0.0),
        );
        let radius = (styles.scalar(StyleKey::BorderRadius) - border).max(0.0);
        list.push_clip(band);
        list.rounded_rect(
            Rect::new(band.x, band.y - radius, band.width, band.height + radius),
            radius,
            styles.color(StyleKey::SideFill),
        );
        list.pop_clip();
        list.quad(
            band.x,
            band.y,
            band.width,
            1.0,
            styles.color(StyleKey::SectionRule),
        );
        let font = styles.theme().mono_font.clone();
        let size = styles.text_size(TextSize::Meta);
        let note_y =
            list.vcentered_text_y(layout.note.y, layout.note.height, size, font.as_ref(), note);
        let note_w = styles
            .mono_width(list, note, TextSize::Meta)
            .min(layout.note.width);
        list.text(
            styles
                .mono_block(
                    note,
                    layout.note.right() - note_w,
                    note_y,
                    TextSize::Meta,
                    Ink::Caption,
                )
                .with_max_width(layout.note.width)
                .with_ellipsis(),
        );

        let from_keys = ui
            .with_draw_context(|cx| cx.focus.focus_visible())
            .unwrap_or(false);
        let mut action = None;
        if let Some(rect) = layout.remove {
            ui.push();
            ui.translate(rect.x, rect.y);
            let pressed = ui.button(
                action_key(remove).focusable(self.remove_id(key)),
                Some(rect.width),
                Some(rect.height),
            );
            ui.pop();
            if pressed {
                action = Some(SettingListAction::Remove(key));
                if from_keys {
                    state.hand_off(Handoff::Index(index));
                }
            }
        }
        let done = layout.done;
        ui.push();
        ui.translate(done.x, done.y);
        let pressed = ui.button(
            Button::new(DONE).focusable(self.done_id(key)),
            Some(done.width),
            Some(done.height),
        );
        ui.pop();
        if pressed {
            action = Some(SettingListAction::Done(key));
            if from_keys {
                state.hand_off(Handoff::Row(key));
            }
        }
        action
    }

    /// Each item that shows, by its place in the list: its top and bottom,
    /// and the span a dragged item is dropped against (an editor's well,
    /// not the space around it).
    fn extents(&self, state: &SettingListState, frame: &CustomFrame) -> Vec<Extent> {
        let mut extents: Vec<Extent> = Vec::new();
        for row in frame.rows.iter().filter(|row| Some(row.tag) == state.tag) {
            let Some((key, _)) = decode(row.id) else {
                continue;
            };
            let Some(index) = state.items.iter().position(|item| item.key == key) else {
                continue;
            };
            let bottom = row.top + row.height;
            match extents.iter_mut().find(|extent| extent.index == index) {
                Some(extent) => {
                    extent.top = extent.top.min(row.top);
                    extent.bottom = extent.bottom.max(bottom);
                }
                None => extents.push(Extent {
                    index,
                    top: row.top,
                    bottom,
                    margin: match state.items[index].editor {
                        Some(_) => WELL_MARGIN,
                        None => 0.0,
                    },
                }),
            }
        }
        extents
    }

    /// Hand the focus on as the last Edit, Done or Remove from the keyboard
    /// asked, once the app has opened or closed the editor.
    fn hand_off(&self, state: &mut SettingListState, frame: &mut CustomFrame, ui: &mut UiContext) {
        let Some((handoff, frames)) = state.handoff else {
            return;
        };
        let collapsed = |key: u64| {
            state
                .item(key)
                .filter(|item| item.editor.is_none() && self.editable)
                .map(|_| (self.edit_id(key), Self::row(key)))
        };
        let target = match handoff {
            Handoff::Editor(key) => state.item(key).and_then(|item| {
                let editor = item.editor.as_ref()?;
                let id = editor.first_stop.unwrap_or(self.done_id(key));
                Some((id, Self::head_row(key)))
            }),
            Handoff::Row(key) => collapsed(key),
            Handoff::Index(index) => state
                .items
                .get(index.min(state.items.len().saturating_sub(1)))
                .and_then(|item| collapsed(item.key)),
        };
        match target {
            Some((id, row)) => {
                ui.with_draw_context(|cx| cx.focus.focus(id));
                frame.reveal(row);
                state.handoff = None;
            }
            None if frames > 1 => state.handoff = Some((handoff, frames - 1)),
            None => state.handoff = None,
        }
    }
}

/// The left and right edges of an editor's fields, for the custom rows'
/// `left` and `right`.
fn field_edges(left: f32, right: f32, styles: &StyleResolver) -> (f32, f32) {
    let border = styles.scalar(StyleKey::BorderWidth);
    (
        left + border + FIELDS_PAD_LEFT,
        right - border - FIELDS_PAD_RIGHT,
    )
}

/// The height of a line of the number's mono.
fn number_line(list: &mut DrawList, styles: &StyleResolver) -> f32 {
    list.measure_block(&styles.mono_block("0", 0.0, 0.0, TextSize::Meta, Ink::Caption))
        .1
}

/// The height of the footer's note.
fn note_line(note: &str, list: &mut DrawList, styles: &StyleResolver) -> f32 {
    list.measure_block(&styles.mono_block(note, 0.0, 0.0, TextSize::Meta, Ink::Caption))
        .1
}

/// Which slot a pointer at `y` points at: before the item it is over when
/// in that item's top half, after it in the bottom half. `None` off every
/// item.
fn slot_at(extents: &[Extent], y: f32) -> Option<usize> {
    extents.iter().find_map(|extent| {
        let (top, bottom) = (extent.top + extent.margin, extent.bottom - extent.margin);
        (y >= top && y < bottom).then(|| match y < (top + bottom) / 2.0 {
            true => extent.index,
            false => extent.index + 1,
        })
    })
}

/// Where slot `slot`'s line goes: along the top of the item it comes
/// before, or the bottom of the last.
fn slot_y(extents: &[Extent], slot: usize, len: usize) -> Option<f32> {
    match slot < len {
        true => extents.iter().find(|e| e.index == slot).map(|e| e.top),
        false => extents
            .iter()
            .find(|e| e.index + 1 == len)
            .map(|e| e.bottom),
    }
}

/// One item of a [`SettingList`], as the app plans it each frame.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingListItem {
    key: u64,
    on: Option<bool>,
    summary_height: f32,
    editor: Option<SettingListEditor>,
}

impl SettingListItem {
    /// Item `key` (the app's name for it, under 2^55, kept as the item
    /// moves), whose summary is `summary_height` tall.
    pub fn new(key: u64, summary_height: f32) -> Self {
        Self {
            key,
            on: None,
            summary_height,
            editor: None,
        }
    }

    /// The item can be switched on and off, and is `on`. An off item's
    /// summary is dimmed.
    pub fn on(mut self, on: bool) -> Self {
        self.on = Some(on);
        self
    }

    /// The item is open in `editor`.
    pub fn editing(mut self, editor: SettingListEditor) -> Self {
        self.editor = Some(editor);
        self
    }
}

/// The editor an item of a [`SettingList`] is open in: its title, its
/// fields, and its footer's note and Remove caption.
#[derive(Clone, Debug, PartialEq)]
pub struct SettingListEditor {
    title: String,
    note: String,
    remove: String,
    fields: Vec<SettingListField>,
}

impl Default for SettingListEditor {
    fn default() -> Self {
        Self {
            title: TITLE.to_owned(),
            note: NOTE.to_owned(),
            remove: REMOVE.to_owned(),
            fields: Vec::new(),
        }
    }
}

impl SettingListEditor {
    /// An editor titled "editing" with no fields, whose note says changes
    /// apply as they are typed.
    pub fn new() -> Self {
        Self::default()
    }

    /// The title in the head, in small capitals.
    pub fn title(mut self, title: impl Into<String>) -> Self {
        self.title = title.into();
        self
    }

    /// The note in the footer, between Remove and Done.
    pub fn note(mut self, note: impl Into<String>) -> Self {
        self.note = note.into();
        self
    }

    /// The Remove key's caption ("Remove rule").
    pub fn remove_label(mut self, caption: impl Into<String>) -> Self {
        self.remove = caption.into();
        self
    }

    /// Add a field `height` tall (a [`SettingField`](super::SettingField)'s
    /// height), with what a gamepad can step onto in it.
    pub fn field(mut self, height: f32, stops: Vec<CustomStop>) -> Self {
        self.fields.push(SettingListField { height, stops });
        self
    }
}

/// One field of a [`SettingListEditor`].
#[derive(Clone, Debug, PartialEq)]
pub struct SettingListField {
    /// How tall the field is.
    pub height: f32,
    /// What a gamepad can step onto in it, left to right.
    pub stops: Vec<CustomStop>,
}

/// What [`SettingList::draw`] asks the app to draw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum SettingListPart {
    /// Item `key`'s summary, at `index` in the list, in `rect` (in the space
    /// rows are drawn in).
    Summary {
        /// The item's key.
        key: u64,
        /// Its place in the list.
        index: usize,
        /// Where its summary goes.
        rect: Rect,
    },
    /// Field `field` of item `key`'s editor, between `edges`, from `top`.
    Field {
        /// The item's key.
        key: u64,
        /// Its place in the list.
        index: usize,
        /// Which of its editor's fields.
        field: usize,
        /// The field's left and right edges.
        edges: (f32, f32),
        /// The field's top.
        top: f32,
    },
}

/// What was pressed in a [`SettingList`]. The app applies it to its items.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingListAction {
    /// Open item `key`'s editor (its edit key, or a double click on it).
    Edit(u64),
    /// Close item `key`'s editor.
    Done(u64),
    /// Remove item `key`.
    Remove(u64),
    /// Switch item `key` on or off.
    Toggle(u64, bool),
    /// Move an item: dragged, or by its editor's arrow keys.
    Move(DragMove),
}

/// What a [`SettingList`] keeps between frames: the items as last planned,
/// the drag, and where the focus goes once an editor opens or closes.
#[derive(Debug, Default)]
pub struct SettingListState {
    items: Vec<Planned>,
    held: Option<Held>,
    handoff: Option<(Handoff, u8)>,
    /// The custom rows' tag the list was last drawn under.
    tag: Option<u32>,
}

impl SettingListState {
    /// A list with nothing planned.
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether an item is being dragged.
    pub fn dragging(&self) -> bool {
        self.held.is_some_and(|held| held.moving)
    }

    /// Where the dragged item would drop: the index it would come before.
    #[cfg(test)]
    pub(super) fn slot(&self) -> Option<usize> {
        self.held
            .filter(|held| held.moving)
            .and_then(|held| held.slot)
    }

    fn item(&self, key: u64) -> Option<&Planned> {
        self.items.iter().find(|item| item.key == key)
    }

    fn hand_off(&mut self, handoff: Handoff) {
        self.handoff = Some((handoff, HANDOFF_FRAMES));
    }
}

/// An item as planned.
#[derive(Debug)]
struct Planned {
    key: u64,
    on: Option<bool>,
    /// Its rows, top to bottom: each part and its height.
    parts: Vec<(u8, f32)>,
    editor: Option<PlannedEditor>,
}

impl Planned {
    fn height(&self) -> f32 {
        self.parts.iter().map(|(_, height)| height).sum()
    }

    /// How far below the item's top its row `part` starts.
    fn offset(&self, part: u8) -> f32 {
        self.parts
            .iter()
            .take_while(|(each, _)| *each != part)
            .map(|(_, height)| height)
            .sum()
    }
}

#[derive(Debug)]
struct PlannedEditor {
    title: String,
    note: String,
    remove: String,
    /// The first thing in its fields a gamepad can step onto.
    first_stop: Option<FocusId>,
}

/// An item picked up by the pointer.
#[derive(Clone, Copy, Debug)]
struct Held {
    key: u64,
    /// Where the press was, in the space rows are drawn in.
    press: [f32; 2],
    /// Whether the pointer has gone far enough to drag.
    moving: bool,
    /// The slot it would drop in, once the pointer was over an item.
    slot: Option<usize>,
}

/// Where the focus goes next.
#[derive(Clone, Copy, Debug)]
enum Handoff {
    /// Into item `key`'s editor, once it opens.
    Editor(u64),
    /// Onto item `key`'s edit key, once its editor closes.
    Row(u64),
    /// Onto the edit key of the item now at this place, once one was removed.
    Index(usize),
}

/// What the pointer does to a collapsed row this frame.
#[derive(Clone, Copy, Debug, Default)]
struct Pointer {
    at: [f32; 2],
    press: bool,
    double: bool,
    on_grip: bool,
}

/// An item's span on the page; see [`SettingList::extents`].
#[derive(Clone, Copy, Debug)]
struct Extent {
    index: usize,
    top: f32,
    bottom: f32,
    /// The space at its top and bottom a drop ignores.
    margin: f32,
}

/// Where a collapsed row's parts go.
#[derive(Clone, Copy, Debug)]
pub(super) struct RowLayout {
    pub grip: Option<Rect>,
    /// The number column's left edge.
    pub number: Option<f32>,
    pub summary: Rect,
    pub switch: Option<Rect>,
    pub edit: Option<Rect>,
}

/// Where an editor footer's parts go.
#[derive(Clone, Copy, Debug)]
pub(super) struct FootLayout {
    pub remove: Option<Rect>,
    pub done: Rect,
    pub note: Rect,
}

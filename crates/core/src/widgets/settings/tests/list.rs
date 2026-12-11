//! Headless frames of a [`SettingList`] on a custom page: what clicks,
//! drags and keys do to its items, and where the focus goes.

use std::collections::HashMap;

use super::super::list::{PART_FIELD, PART_FOOT, WELL_MARGIN, row_id};
use super::{HOOKED, Harness, centre};
use crate::layout::Rect;
use crate::widgets::DragMove;
use crate::*;

const LIST: u64 = 0x10_0000;
/// The focus id of an editor's field `i` is `FIELD + i`.
const FIELD: FocusId = 0xF1E1D;
const SUMMARY_H: f32 = 14.0;
const FIELD_H: f32 = 24.0;

/// An app with a list of servers on [`HOOKED`]'s Servers page: it keeps the
/// items and which one is open, and applies what the list reports.
struct Servers {
    list: SettingList,
    state: SettingListState,
    /// Each item's key, and whether it is on.
    items: Vec<(u64, bool)>,
    editing: Option<u64>,
    /// How many fields an editor has.
    fields: usize,
    /// What the list reported, in order.
    actions: Vec<SettingListAction>,
    /// What the last frame drew.
    placed: Vec<PlacedRow>,
    /// Each summary drawn last frame: its key, rect and opacity.
    summaries: Vec<(u64, Rect, f32)>,
    /// Each field drawn last frame: its key, which, edges and top.
    fields_drawn: Vec<(u64, usize, (f32, f32), f32)>,
    /// Where the last frame put each item's widgets.
    rows: HashMap<u64, RowLayout>,
    heads: HashMap<u64, (Rect, Rect)>,
    foots: HashMap<u64, FootLayout>,
}

use super::super::list::{FootLayout, RowLayout};

impl Servers {
    fn new(keys: &[u64]) -> Self {
        Self {
            list: SettingList::new(LIST),
            state: SettingListState::new(),
            items: keys.iter().map(|&key| (key, true)).collect(),
            editing: None,
            fields: 2,
            actions: Vec::new(),
            placed: Vec::new(),
            summaries: Vec::new(),
            fields_drawn: Vec::new(),
            rows: HashMap::new(),
            heads: HashMap::new(),
            foots: HashMap::new(),
        }
    }

    fn keys(&self) -> Vec<u64> {
        self.items.iter().map(|(key, _)| *key).collect()
    }

    fn apply(&mut self, action: SettingListAction) {
        match action {
            SettingListAction::Edit(key) => self.editing = Some(key),
            SettingListAction::Done(_) => self.editing = None,
            SettingListAction::Remove(key) => {
                self.items.retain(|(each, _)| *each != key);
                self.editing = None;
            }
            SettingListAction::Toggle(key, on) => {
                for item in self.items.iter_mut().filter(|(each, _)| *each == key) {
                    item.1 = on;
                }
            }
            SettingListAction::Move(moved) => moved.apply(&mut self.items),
        }
        self.actions.push(action);
    }

    fn row(&self, key: u64) -> RowLayout {
        *self.rows.get(&key).expect("a collapsed row")
    }

    fn summary(&self, key: u64) -> (Rect, f32) {
        self.summaries
            .iter()
            .find(|(each, ..)| *each == key)
            .map(|(_, rect, alpha)| (*rect, *alpha))
            .expect("a summary")
    }
}

impl SettingsHooks for Servers {
    fn plan_custom(
        &mut self,
        _tag: u32,
        _query: Option<&str>,
        layout: &CustomLayout,
        list: &mut DrawList,
    ) -> CustomPlan {
        self.placed.clear();
        self.summaries.clear();
        self.fields_drawn.clear();
        self.rows.clear();
        self.heads.clear();
        self.foots.clear();
        let items: Vec<SettingListItem> = self
            .items
            .iter()
            .map(|&(key, on)| {
                let item = SettingListItem::new(key, SUMMARY_H).on(on);
                if self.editing != Some(key) {
                    return item;
                }
                let editor = (0..self.fields)
                    .fold(SettingListEditor::new().title("server"), |editor, i| {
                        editor.field(FIELD_H, vec![CustomStop::new(FIELD + i as FocusId)])
                    });
                item.editing(editor)
            })
            .collect();
        let rows = self.list.plan(&items, &mut self.state, list, layout.styles);
        CustomPlan {
            count: items.len(),
            rows,
        }
    }

    fn draw_custom(
        &mut self,
        _tag: u32,
        row: &PlacedRow,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) {
        self.placed.push(*row);
        let list = self.list;
        let edges = (frame.left, frame.right);
        let key = (row.id & !(1 << 63)) >> 8;
        match row.id as u8 {
            0 => {
                let on = self
                    .items
                    .iter()
                    .find(|(each, _)| *each == key)
                    .map(|i| i.1);
                let layout = list.row_layout(
                    edges,
                    row.top,
                    row.height,
                    on.is_some(),
                    ui.list(),
                    frame.styles,
                );
                self.rows.insert(key, layout);
            }
            1 => {
                let well = Rect::new(edges.0, row.top + WELL_MARGIN, edges.1 - edges.0, 0.0);
                if let Some(keys) = list.head_keys(well, frame.styles) {
                    self.heads.insert(key, keys);
                }
            }
            PART_FOOT => {
                let bottom = row.top + row.height - WELL_MARGIN;
                let well = Rect::new(edges.0, 0.0, edges.1 - edges.0, bottom);
                let layout = list.foot_layout(well, row.top, "Remove", ui.list(), frame.styles);
                self.foots.insert(key, layout);
            }
            _ => {}
        }
        let (summaries, fields) = (&mut self.summaries, &mut self.fields_drawn);
        let action = list.draw(row, &mut self.state, frame, ui, |part, ui| match part {
            SettingListPart::Summary { key, rect, .. } => {
                summaries.push((key, rect, ui.list().current_tint()[3]));
            }
            SettingListPart::Field {
                key,
                field,
                edges,
                top,
                ..
            } => {
                ui.with_draw_context(|cx| cx.register_focus(FIELD + field as FocusId));
                fields.push((key, field, edges, top));
            }
        });
        if let Some(action) = action {
            self.apply(action);
        }
    }

    fn finish_custom(&mut self, _tag: u32, frame: &mut CustomFrame, ui: &mut UiContext) {
        if let Some(action) = self.list.finish(&mut self.state, frame, ui) {
            self.apply(action);
        }
    }
}

/// A harness on the Servers page, drawn once.
fn servers(hooks: &mut Servers) -> Harness {
    let mut h = Harness::new(HOOKED);
    assert!(h.state.show_page(&HOOKED, "servers"));
    idle(&mut h, hooks);
    h
}

fn idle(h: &mut Harness, hooks: &mut Servers) {
    h.frame_hooked(InputState::default(), GamepadNav::default(), hooks);
}

fn at(x: f32, y: f32) -> InputState {
    InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    }
}

fn click(h: &mut Harness, hooks: &mut Servers, rect: Rect) {
    let (x, y) = centre(rect);
    h.click_hooked(x, y, hooks);
    // A frame for the app's change to show.
    h.frame_hooked(at(x, y), GamepadNav::default(), hooks);
}

/// Press Enter on what has the focus, shown as from the keyboard, then let
/// the list settle.
fn enter(h: &mut Harness, hooks: &mut Servers) {
    h.ui.focus.set_focus_visible(true);
    let pad = GamepadNav::default();
    h.frame_hooked(
        InputState {
            enter_pressed: true,
            ..InputState::default()
        },
        pad,
        hooks,
    );
    for _ in 0..3 {
        h.ui.focus.set_focus_visible(true);
        h.frame_hooked(InputState::default(), pad, hooks);
    }
}

/// Press at `from`, drag through `path` and let go at the last point.
fn drag(h: &mut Harness, hooks: &mut Servers, from: (f32, f32), path: &[(f32, f32)]) {
    let pad = GamepadNav::default();
    h.frame_hooked(at(from.0, from.1), pad, hooks);
    h.frame_hooked(
        InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..at(from.0, from.1)
        },
        pad,
        hooks,
    );
    for &(x, y) in path {
        h.frame_hooked(
            InputState {
                mouse_down: true,
                ..at(x, y)
            },
            pad,
            hooks,
        );
    }
    let last = path.last().copied().unwrap_or(from);
    h.frame_hooked(
        InputState {
            mouse_released: true,
            ..at(last.0, last.1)
        },
        pad,
        hooks,
    );
    h.frame_hooked(at(last.0, last.1), pad, hooks);
}

#[test]
fn plans_a_row_per_item_and_an_editors_parts() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    hooks.editing = Some(2);
    let _h = servers(&mut hooks);
    let ids: Vec<u64> = hooks.placed.iter().map(|row| row.id).collect();
    assert_eq!(
        ids,
        [
            SettingList::row(1),
            SettingList::head_row(2),
            row_id(2, PART_FIELD),
            row_id(2, PART_FIELD + 1),
            row_id(2, PART_FOOT),
            SettingList::row(3),
        ]
    );
    let height = |id: u64| hooks.placed.iter().find(|row| row.id == id).unwrap().height;
    // Collapsed rows are as tall as their tallest part, padded.
    assert_eq!(height(SettingList::row(1)), height(SettingList::row(3)));
    assert!(height(SettingList::row(1)) >= 7.0 + SUMMARY_H + 7.0);
    // The fields' padding goes on the first and last.
    assert_eq!(height(row_id(2, PART_FIELD)), 9.0 + FIELD_H);
    assert_eq!(height(row_id(2, PART_FIELD + 1)), 10.0 + FIELD_H + 12.0);
    // The rows follow each other with no gap.
    for pair in hooks.placed.windows(2) {
        assert_eq!(pair[0].top + pair[0].height, pair[1].top);
    }
}

#[test]
fn plans_the_stops_a_gamepad_steps_on() {
    let theme = Theme::default();
    let styles = StyleResolver::new(&theme);
    let mut list = DrawList::new();
    let mut state = SettingListState::new();
    let settings = SettingList::new(LIST);
    let items = [
        SettingListItem::new(1, SUMMARY_H).on(true),
        SettingListItem::new(2, SUMMARY_H),
        SettingListItem::new(3, SUMMARY_H)
            .editing(SettingListEditor::new().field(FIELD_H, vec![CustomStop::new(FIELD)])),
    ];
    let rows = settings.plan(&items, &mut state, &mut list, &styles);
    let stops: Vec<Vec<FocusId>> = rows
        .iter()
        .map(|row| row.stops.iter().map(|stop| stop.id).collect())
        .collect();
    assert_eq!(
        stops,
        [
            vec![settings.switch_id(1), settings.edit_id(1)],
            // No switch on an item that can't be switched.
            vec![settings.edit_id(2)],
            // The last item can only move up.
            vec![settings.up_id(3)],
            vec![FIELD],
            vec![settings.remove_id(3), settings.done_id(3)],
        ]
    );
    // Without the optional parts, only Done is left.
    let bare = SettingList::new(LIST)
        .reorderable(false)
        .toggles(false)
        .editable(false)
        .removable(false);
    let rows = bare.plan(&items, &mut state, &mut list, &styles);
    let stops: Vec<usize> = rows.iter().map(|row| row.stops.len()).collect();
    assert_eq!(stops, [0, 0, 0, 1, 1]);
}

#[test]
fn the_edit_key_opens_an_item_and_done_closes_it() {
    let mut hooks = Servers::new(&[1, 2]);
    let mut h = servers(&mut hooks);
    let edit = hooks.row(2).edit.expect("an edit key");
    click(&mut h, &mut hooks, edit);
    assert_eq!(hooks.editing, Some(2));
    assert_eq!(hooks.fields_drawn.len(), 2);
    let (_, _, edges, _) = hooks.fields_drawn[0];
    let field_w = SettingList::field_width(
        (hooks.row(1).grip.unwrap().x, edit.x + 17.0),
        &StyleResolver::new(&Theme::default()),
    );
    assert_eq!(edges.1 - edges.0, field_w);
    let done = hooks.foots[&2].done;
    click(&mut h, &mut hooks, done);
    assert_eq!(hooks.editing, None);
    assert_eq!(
        hooks.actions,
        [SettingListAction::Edit(2), SettingListAction::Done(2)]
    );
}

#[test]
fn a_double_click_on_a_summary_opens_it() {
    let mut hooks = Servers::new(&[1, 2]);
    let mut h = servers(&mut hooks);
    let (x, y) = centre(hooks.summary(1).0);
    let pad = GamepadNav::default();
    h.frame_hooked(
        InputState {
            mouse_down: true,
            mouse_clicked: true,
            mouse_double_clicked: true,
            ..at(x, y)
        },
        pad,
        &mut hooks,
    );
    h.frame_hooked(
        InputState {
            mouse_released: true,
            ..at(x, y)
        },
        pad,
        &mut hooks,
    );
    assert_eq!(hooks.editing, Some(1));
}

#[test]
fn the_switch_turns_an_item_off_and_dims_its_summary() {
    let mut hooks = Servers::new(&[1, 2]);
    let mut h = servers(&mut hooks);
    assert_eq!(hooks.summary(1).1, 1.0);
    let switch = hooks.row(1).switch.expect("a switch");
    click(&mut h, &mut hooks, switch);
    assert_eq!(hooks.items, [(1, false), (2, true)]);
    assert_eq!(hooks.actions, [SettingListAction::Toggle(1, false)]);
    assert!((hooks.summary(1).1 - 0.45).abs() < 1e-4);
    assert_eq!(hooks.summary(2).1, 1.0);
}

#[test]
fn the_arrow_keys_move_an_item_and_stop_at_the_ends() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    hooks.editing = Some(2);
    let mut h = servers(&mut hooks);
    let (up, _) = hooks.heads[&2];
    click(&mut h, &mut hooks, up);
    assert_eq!(hooks.keys(), [2, 1, 3]);
    assert_eq!(
        hooks.actions,
        [SettingListAction::Move(DragMove { from: 1, to: 0 })]
    );
    // At the top, Move up does nothing.
    let (up, down) = hooks.heads[&2];
    click(&mut h, &mut hooks, up);
    assert_eq!(hooks.keys(), [2, 1, 3]);
    click(&mut h, &mut hooks, down);
    let down = hooks.heads[&2].1;
    click(&mut h, &mut hooks, down);
    assert_eq!(hooks.keys(), [1, 3, 2]);
    // At the bottom, Move down does nothing.
    let down = hooks.heads[&2].1;
    click(&mut h, &mut hooks, down);
    assert_eq!(hooks.keys(), [1, 3, 2]);
}

#[test]
fn an_arrow_key_that_goes_off_hands_the_focus_to_the_other() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    hooks.editing = Some(2);
    let mut h = servers(&mut hooks);
    let list = hooks.list;
    h.ui.focus.focus(list.up_id(2));
    enter(&mut h, &mut hooks);
    assert_eq!(hooks.keys(), [2, 1, 3]);
    assert_eq!(h.focused(), Some(list.down_id(2)));
}

#[test]
fn remove_drops_the_item() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    hooks.editing = Some(2);
    let mut h = servers(&mut hooks);
    let remove = hooks.foots[&2].remove.expect("a Remove key");
    click(&mut h, &mut hooks, remove);
    assert_eq!(hooks.keys(), [1, 3]);
    assert_eq!(hooks.editing, None);
    assert_eq!(hooks.actions, [SettingListAction::Remove(2)]);
}

#[test]
fn dragging_an_item_down_moves_it_past_the_one_it_is_dropped_on() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    let mut h = servers(&mut hooks);
    let (from, _) = hooks.summary(1);
    let (over, _) = hooks.summary(3);
    let start = centre(from);
    // Below the middle of the last item: the slot after it.
    let end = (start.0, over.y + over.height);
    drag(&mut h, &mut hooks, start, &[(start.0, start.1 + 1.0), end]);
    assert_eq!(hooks.keys(), [2, 3, 1]);
    assert_eq!(
        hooks.actions,
        [SettingListAction::Move(DragMove { from: 0, to: 2 })]
    );
    assert!(!hooks.state.dragging());
}

#[test]
fn a_drag_shows_its_slot_and_dims_the_item() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    let mut h = servers(&mut hooks);
    let start = centre(hooks.summary(3).0);
    let pad = GamepadNav::default();
    h.frame_hooked(
        InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..at(start.0, start.1)
        },
        pad,
        &mut hooks,
    );
    // Under the threshold, nothing is dragged yet.
    let near = InputState {
        mouse_down: true,
        ..at(start.0, start.1 + 2.0)
    };
    h.frame_hooked(near, pad, &mut hooks);
    assert!(!hooks.state.dragging());
    assert_eq!(hooks.summary(3).1, 1.0);
    // Over the top half of the first item: the slot before it.
    let top = hooks.row(1);
    let over = InputState {
        mouse_down: true,
        ..at(start.0, top.summary.y - 2.0)
    };
    h.frame_hooked(over.clone(), pad, &mut hooks);
    h.frame_hooked(over, pad, &mut hooks);
    assert!(hooks.state.dragging());
    assert_eq!(hooks.state.slot(), Some(0));
    assert!((hooks.summary(3).1 - 0.35).abs() < 1e-4);
    // Off every item, the slot stays.
    h.frame_hooked(
        InputState {
            mouse_down: true,
            ..at(start.0, 515.0)
        },
        pad,
        &mut hooks,
    );
    assert_eq!(hooks.state.slot(), Some(0));
}

#[test]
fn dropping_an_item_on_its_own_place_does_nothing() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    let mut h = servers(&mut hooks);
    let (rect, _) = hooks.summary(2);
    let start = (rect.x + 4.0, rect.y + 1.0);
    // Past the threshold, but still over its own top half, then its own
    // bottom half.
    drag(&mut h, &mut hooks, start, &[(start.0 + 5.0, start.1)]);
    let start = centre(rect);
    drag(
        &mut h,
        &mut hooks,
        start,
        &[(start.0 + 6.0, rect.y + rect.height)],
    );
    assert_eq!(hooks.keys(), [1, 2, 3]);
    assert!(hooks.actions.is_empty());
}

#[test]
fn a_click_without_moving_does_not_drag() {
    let mut hooks = Servers::new(&[1, 2]);
    let mut h = servers(&mut hooks);
    let (rect, _) = hooks.summary(1);
    click(&mut h, &mut hooks, rect);
    assert!(hooks.actions.is_empty());
    assert!(!hooks.state.dragging());
    // The drag capture is free again: the switch still works.
    let switch = hooks.row(2).switch.unwrap();
    click(&mut h, &mut hooks, switch);
    assert_eq!(hooks.actions, [SettingListAction::Toggle(2, false)]);
}

#[test]
fn a_list_that_cannot_be_reordered_ignores_a_drag() {
    let mut hooks = Servers::new(&[1, 2]);
    hooks.list = SettingList::new(LIST).reorderable(false);
    let mut h = servers(&mut hooks);
    assert!(hooks.row(1).grip.is_none());
    let start = centre(hooks.summary(1).0);
    let end = centre(hooks.summary(2).0);
    drag(
        &mut h,
        &mut hooks,
        start,
        &[(start.0, start.1 + 5.0), (end.0, end.1 + 6.0)],
    );
    assert_eq!(hooks.keys(), [1, 2]);
}

#[test]
fn opening_from_the_keyboard_focuses_the_first_field() {
    let mut hooks = Servers::new(&[1, 2]);
    let mut h = servers(&mut hooks);
    let list = hooks.list;
    h.ui.focus.focus(list.edit_id(2));
    enter(&mut h, &mut hooks);
    assert_eq!(hooks.editing, Some(2));
    assert_eq!(h.focused(), Some(FIELD));
}

#[test]
fn opening_an_editor_without_fields_focuses_done() {
    let mut hooks = Servers::new(&[1, 2]);
    hooks.fields = 0;
    let mut h = servers(&mut hooks);
    let list = hooks.list;
    h.ui.focus.focus(list.edit_id(1));
    enter(&mut h, &mut hooks);
    assert_eq!(hooks.editing, Some(1));
    assert_eq!(h.focused(), Some(list.done_id(1)));
}

#[test]
fn done_from_the_keyboard_returns_to_the_edit_key() {
    let mut hooks = Servers::new(&[1, 2]);
    hooks.editing = Some(2);
    let mut h = servers(&mut hooks);
    let list = hooks.list;
    h.ui.focus.focus(list.done_id(2));
    enter(&mut h, &mut hooks);
    assert_eq!(hooks.editing, None);
    assert_eq!(h.focused(), Some(list.edit_id(2)));
}

#[test]
fn remove_from_the_keyboard_focuses_the_item_that_took_its_place() {
    let mut hooks = Servers::new(&[1, 2, 3]);
    hooks.editing = Some(2);
    let mut h = servers(&mut hooks);
    let list = hooks.list;
    h.ui.focus.focus(list.remove_id(2));
    enter(&mut h, &mut hooks);
    assert_eq!(hooks.keys(), [1, 3]);
    assert_eq!(h.focused(), Some(list.edit_id(3)));
    // Removing the last item focuses the one before it.
    hooks.editing = Some(3);
    idle(&mut h, &mut hooks);
    h.ui.focus.focus(list.remove_id(3));
    enter(&mut h, &mut hooks);
    assert_eq!(hooks.keys(), [1]);
    assert_eq!(h.focused(), Some(list.edit_id(1)));
}

#[test]
fn a_click_on_edit_does_not_move_the_focus_into_the_editor() {
    let mut hooks = Servers::new(&[1, 2]);
    let mut h = servers(&mut hooks);
    let edit = hooks.row(1).edit.unwrap();
    click(&mut h, &mut hooks, edit);
    assert_eq!(hooks.editing, Some(1));
    assert_ne!(h.focused(), Some(FIELD));
}

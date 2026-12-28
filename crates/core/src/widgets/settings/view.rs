//! The settings view; see [`SettingsView`].

use super::page_list::{NavRow, PageBadge, PageBadgeTone, carved, draw_nav_row};
use super::schema::{
    PathKind, Setting, SettingKind, SettingOption, SettingsPage, SettingsSchema, SettingsTab,
};
use super::section::SettingSection;
use super::values::{SettingValue, SettingsValues};
use crate::layout::Rect;
use crate::widgets::binding::{Binding, KeyCode, PadButton};
use crate::{
    BoxShadow, Button, CornerRadii, DockPanel, DockPanelState, DockSide, DockTab, DrawContext,
    DrawList, DropdownId, FocusId, FocusState, GamepadNav, Ink, InputState, LayerStack, NavInput,
    ScrollState, ScrollView, SpanTab, SpanTabs, StyleKey, StyleResolver, TextBlock,
    TextInputOptions, TextSize, TextStyleRange, Theme, Toggle, Tone, TooltipHint, UiContext,
    UiState, Underline, Weight,
};

/// The page list's column's width by default, and the space inside it.
const NAV_W: f32 = 158.0;
const NAV_PAD_X: f32 = 6.0;
const NAV_PAD_Y: f32 = 8.0;
const NAV_ROW_H: f32 = 22.0;
const NAV_ROW_GAP: f32 = 1.0;
/// The line along the bottom.
const FOOTER_H: f32 = 24.0;
const FOOTER_PAD_X: f32 = 10.0;
/// Space around the settings: wider on the left, where a changed setting's
/// dot hangs outside its label.
const PAGE_PAD_LEFT: f32 = 22.0;
const PAGE_PAD_RIGHT: f32 = 14.0;
const PAGE_PAD_TOP: f32 = 4.0;
const PAGE_PAD_BOTTOM: f32 = 14.0;
/// The line naming the page, with Restore Defaults at its right.
const HEADER_H: f32 = 30.0;
const RESTORE_W: f32 = 108.0;
const RESTORE_H: f32 = 19.0;
/// The space above an untitled section.
const SECTION_TOP: f32 = 10.0;
/// A setting's row: the space above and below it, the gap between its
/// columns, and the widths of its control and its reset key's column.
const ROW_PAD_Y: f32 = 8.0;
const COLUMN_GAP: f32 = 12.0;
const CONTROL_W: f32 = 200.0;
/// The most of a row a choice may widen its control into, leftwards, so
/// its labels show whole (Forge lets them run over the column instead).
const MAX_CONTROL_SHARE: f32 = 0.6;
const RESET_W: f32 = 18.0;
/// The reset key in its column, and how far below the row's top padding.
const RESET_KEY: f32 = 17.0;
const RESET_TOP: f32 = 2.0;
/// How far below the row's top padding its label starts.
const LABEL_TOP: f32 = 3.0;
/// The gap between a label and the sentence under it.
const LABEL_GAP: f32 = 3.0;
/// The dot marking a changed setting, how far left of the label its left
/// edge sits, and how wide its glow is.
const DOT: f32 = 5.0;
const DOT_OUT: f32 = 11.0;
const DOT_GLOW: f32 = 5.0;
/// The alpha of a setting the app says cannot be set now.
const UNAVAILABLE_ALPHA: f32 = 0.45;
/// The line box a description's lines sit in, as a share of its size.
const DESCRIPTION_RATIO: f32 = 1.45;
/// The value beside a slider, and the gap before it.
const READOUT_W: f32 = 40.0;
const READOUT_GAP: f32 = 8.0;
/// The unit after a number field.
const UNIT_W: f32 = 18.0;
const UNIT_GAP: f32 = 5.0;

/// Offsets from [`SettingsState::id_base`] for each kind of id the view
/// takes. A setting's ids come from its place in the schema, so a field keeps
/// the keyboard while the page around it is planned again.
const SEARCH_OFFSET: u64 = 0;
const RESTORE_OFFSET: u64 = 1;
const NAV_OFFSET: u64 = 0x100;
const FIELD_OFFSET: u64 = 0x1000;
const RESET_OFFSET: u64 = 0x2000;
const BROWSE_OFFSET: u64 = 0x3000;

/// The space either side of a path's browse key's "…" (Forge's `0 7px`),
/// and the gap between the key and the field.
const BROWSE_PAD_X: f32 = 7.0;
const BROWSE_GAP: f32 = 4.0;
/// What a path's browse key's tooltip says (Forge's words).
const CHOOSE_FILE: &str = "Choose file\u{2026}";
const CHOOSE_FOLDER: &str = "Choose folder\u{2026}";
const NO_FILE_SYSTEM: &str = "No file system connected";

/// What a binding's key says while it waits.
const LISTENING: &str = "press a key\u{2026} (Esc cancels)";
/// What a binding's key says with nothing bound.
const UNBOUND: &str = "\u{2014}";

// ---------------------------------------------------------------------------
// Hooks
// ---------------------------------------------------------------------------

/// What the app tells a [`SettingsView`] that a schema cannot: options known
/// only at runtime, settings that cannot be set right now, the footer's note,
/// and the rows it draws itself ([`SettingsPage::custom`],
/// [`SettingsPage::custom_rows`]).
///
/// Every method has a default that does nothing, so an app writes only what
/// its schema uses.
pub trait SettingsHooks {
    /// The options a [`SettingKind::DropdownFrom`] with `tag` offers now.
    fn options(&self, tag: u32) -> Vec<SettingOption<'_>> {
        let _ = tag;
        Vec::new()
    }

    /// Why `setting` cannot be set now, shown under its description with the
    /// row dimmed; `None` while it can.
    fn unavailable(&self, setting: &Setting) -> Option<&str> {
        let _ = setting;
        None
    }

    /// Whether `setting` is left out for now: not on its page, not found by
    /// a search, not counted as changed, and left alone by Restore Defaults.
    /// For a setting that only means something while another holds some
    /// value (a file path while the source is a file). A section whose
    /// settings are all hidden goes too.
    fn hidden(&self, setting: &Setting) -> bool {
        let _ = setting;
        false
    }

    /// Whether the app can answer the path `setting`'s browse key with a
    /// picker. While it can't, the key is drawn off, a gamepad steps past it,
    /// and its tooltip says no file system is connected.
    fn can_browse(&self, setting: &Setting) -> bool {
        let _ = setting;
        true
    }

    /// The note at the right of the footer ("saved to …"). `tab` is the open
    /// tab, or `None` while a search spans them all.
    fn footer_note(&self, tab: Option<&SettingsTab>) -> Option<String> {
        let _ = tab;
        None
    }

    /// What `page`'s row in the page list shows at its right in place of
    /// how many of its settings changed ("2 down"); `None`, or an empty
    /// text, for the count. A search shows its own count instead.
    fn page_badge(&self, page: &SettingsPage) -> Option<PageBadge> {
        let _ = page;
        None
    }

    /// How many of the custom rows `tag` differ from their default: counted
    /// into their page's row, its tab's dot and the footer, with the
    /// page's own settings.
    fn custom_changed(&self, tag: u32) -> usize {
        let _ = tag;
        0
    }

    /// Whether the custom rows `tag` have a Restore Defaults key, and whether
    /// they have anything to restore: `None` for no key. A page with
    /// sections has the key anyway, and it works while either part has
    /// something to restore.
    fn custom_restore(&self, tag: u32) -> Option<bool> {
        let _ = tag;
        None
    }

    /// Restore Defaults was pressed on the page of the custom rows `tag`
    /// while they had something to restore. The page's settings are reset
    /// by the view.
    fn restore_custom(&mut self, tag: u32) {
        let _ = tag;
    }

    /// The custom rows `tag` shows, and how tall each is. On a page with
    /// sections they come after the last one.
    ///
    /// While a search runs, `query` holds its text, trimmed and lowercase:
    /// the plan then holds only what matched, and its
    /// [`count`](CustomPlan::count) says how many things did. It adds to the
    /// page's matching settings; a page with no match at all is left out of
    /// the results.
    fn plan_custom(
        &mut self,
        tag: u32,
        query: Option<&str>,
        layout: &CustomLayout,
        list: &mut DrawList,
    ) -> CustomPlan {
        let _ = (tag, query, layout, list);
        CustomPlan::default()
    }

    /// Draw one of the custom rows `tag`, as
    /// [`plan_custom`](Self::plan_custom) planned it.
    fn draw_custom(
        &mut self,
        tag: u32,
        row: &PlacedRow,
        frame: &mut CustomFrame,
        ui: &mut UiContext,
    ) {
        let _ = (tag, row, frame, ui);
    }

    /// Every one of the custom rows `tag` that shows was drawn: draw what
    /// spans rows (where a dragged row would drop).
    fn finish_custom(&mut self, tag: u32, frame: &mut CustomFrame, ui: &mut UiContext) {
        let _ = (tag, frame, ui);
    }
}

/// The hooks of a view given none.
struct NoHooks;

impl SettingsHooks for NoHooks {}

/// Where custom rows go, for planning them.
pub struct CustomLayout<'s> {
    /// The left edge rows are set from, where labels start.
    pub left: f32,
    /// Their right edge.
    pub right: f32,
    /// The theme's styles.
    pub styles: &'s StyleResolver<'s>,
}

/// The custom rows of a page, from [`SettingsHooks::plan_custom`].
#[derive(Clone, Debug, Default)]
pub struct CustomPlan {
    /// The rows, top to bottom.
    pub rows: Vec<CustomRow>,
    /// While a search runs: how many things matched.
    pub count: usize,
}

/// One custom row.
#[derive(Clone, Debug, PartialEq)]
pub struct CustomRow {
    /// The app's name for the row.
    pub id: u64,
    /// How tall it is.
    pub height: f32,
    /// What a gamepad can step onto in the row, left to right: up and down
    /// land on the first, left and right walk along them, and left of the
    /// first is the page list. Empty for a row with nothing to press.
    pub stops: Vec<CustomStop>,
}

/// Something a gamepad (or the arrow keys) can step onto in a row of the
/// page: a setting's field, its browse and reset keys, or a custom row's
/// widgets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CustomStop {
    /// The widget's focus id.
    pub id: FocusId,
    /// Who the left and right arrows belong to while it has the focus.
    pub arrows: StopArrows,
}

impl CustomStop {
    /// A key, a switch or a dropdown: left and right step past it.
    pub const fn new(id: FocusId) -> Self {
        Self {
            id,
            arrows: StopArrows::Step,
        }
    }

    /// A text field: the arrow keys move its caret, a gamepad still steps.
    pub const fn text(id: FocusId) -> Self {
        Self {
            id,
            arrows: StopArrows::Keys,
        }
    }

    /// A slider or a row of tabs: left and right are its own, from the keys
    /// and the gamepad alike.
    pub const fn own_arrows(id: FocusId) -> Self {
        Self {
            id,
            arrows: StopArrows::Own,
        }
    }
}

/// Who a row's left and right arrows belong to while a [`CustomStop`] has
/// the focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum StopArrows {
    /// The view's: they step to the stop beside it.
    #[default]
    Step,
    /// The arrow keys are the widget's (a caret); a gamepad's steps.
    Keys,
    /// The widget's, from the keys and the gamepad alike.
    Own,
}

/// A custom row where this frame put it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlacedRow {
    /// The custom rows' tag.
    pub tag: u32,
    /// The row's [`CustomRow::id`].
    pub id: u64,
    /// Its top, in the space it is drawn in: under the page's scroll.
    pub top: f32,
    /// Its height.
    pub height: f32,
}

/// What custom rows are drawn with, and what they can ask of the
/// view.
pub struct CustomFrame<'c> {
    /// The id of the page the rows are on.
    pub page: &'c str,
    /// The search's text, trimmed and lowercase, while one runs.
    pub query: Option<&'c str>,
    /// The left edge rows are set from.
    pub left: f32,
    /// Their right edge.
    pub right: f32,
    /// This frame's input as the page's widgets see it, for `UiContext`
    /// verbs, which map the pointer through the scroll themselves. The
    /// pointer is spent while it is outside the page.
    pub input: &'c InputState,
    /// The same input with the pointer moved into the space rows are drawn
    /// in, for hit-testing what is drawn straight into the list.
    pub pointer: &'c InputState,
    /// Every custom row drawn this frame.
    pub rows: &'c [PlacedRow],
    /// The theme's styles.
    pub styles: &'c StyleResolver<'c>,
    show_page: Option<String>,
    reveal: Option<u64>,
    /// How far the page is scrolled: the space rows are drawn in, less this,
    /// is the screen.
    offset: f32,
    focused: Option<FocusId>,
    focus_visible: bool,
    /// What a tooltip is kept inside.
    viewport: Rect,
    tip: Option<Tip>,
}

impl CustomFrame<'_> {
    /// Show `label` in a tooltip over `rect` (in the space rows are drawn
    /// in) while the pointer is on it, or while `id` has the focus from the
    /// keyboard or a gamepad. The host paints it with
    /// [`SettingsState::draw_tooltip_layer`].
    pub fn tooltip(&mut self, label: &str, rect: Rect, id: Option<FocusId>) {
        let hovered = rect.contains(self.pointer.mouse_x, self.pointer.mouse_y);
        let focused = self.focus_visible && id.is_some() && self.focused == id;
        if hovered || focused {
            self.tip = Some(Tip {
                label: label.to_owned(),
                anchor: Rect::new(rect.x, rect.y - self.offset, rect.width, rect.height),
                viewport: self.viewport,
            });
        }
    }

    /// Show the page `page_id` once this frame is drawn, ending any search.
    pub fn show_page(&mut self, page_id: &str) {
        self.show_page = Some(page_id.to_owned());
    }

    /// Scroll the custom row `row_id` into view on the next frame, once it is
    /// planned.
    pub fn reveal(&mut self, row_id: u64) {
        self.reveal = Some(row_id);
    }
}

// ---------------------------------------------------------------------------
// State and output
// ---------------------------------------------------------------------------

/// What a [`SettingsView`] keeps between frames: the open tab and pages, the
/// search, the scroll positions, and the binding waiting for a key.
pub struct SettingsState {
    /// The first of the ids the view takes. Give a second view on the same
    /// screen another base. Default `0x5E77_0000`.
    pub id_base: u64,
    tab: usize,
    /// The page open on each tab, so leaving a tab and coming back finds it
    /// as it was.
    pages: Vec<usize>,
    query: String,
    scroll: ScrollState,
    nav_scroll: ScrollState,
    dock: DockPanelState,
    /// The binding waiting for a key, by its place in the schema.
    listening: Option<usize>,
    /// A custom row to scroll into view once it is planned.
    reveal: Option<u64>,
    placed: Placed,
}

/// Where the last frame drew things, on the screen.
#[derive(Debug, Default)]
struct Placed {
    settings: Vec<PlacedSetting>,
    restore: Option<Rect>,
    /// The pane the page scrolls in.
    page: Option<Rect>,
    nav: Vec<Rect>,
    tabs: bool,
    search: Option<Rect>,
    /// The tooltip to show over the view, for the host to paint.
    tip: Option<Tip>,
}

/// A tooltip the last frame asked for: a browse key or a custom row's
/// widget, hovered or focused.
#[derive(Clone, Debug)]
struct Tip {
    label: String,
    /// The key, on the screen.
    anchor: Rect,
    /// What the tooltip is kept inside.
    viewport: Rect,
}

/// Where the last frame drew one setting's parts, on the screen.
#[derive(Debug)]
struct PlacedSetting {
    key: String,
    /// The whole control, a path's browse key included.
    control: Rect,
    /// Empty while the setting is at its default.
    reset: Rect,
    /// A path's browse key.
    browse: Option<Rect>,
}

impl Default for SettingsState {
    fn default() -> Self {
        Self::new()
    }
}

impl SettingsState {
    /// The first tab's first page, nothing searched.
    pub fn new() -> Self {
        Self {
            id_base: 0x5E77_0000,
            tab: 0,
            pages: Vec::new(),
            query: String::new(),
            scroll: ScrollState::new(),
            nav_scroll: ScrollState::new(),
            // The strip is never resized from an edge, so its extent is
            // never read.
            dock: DockPanelState::new(0.0),
            listening: None,
            reveal: None,
            placed: Placed::default(),
        }
    }

    /// The open tab's index.
    pub fn tab(&self) -> usize {
        self.tab
    }

    /// The index of the page open on tab `tab`.
    pub fn page(&self, tab: usize) -> usize {
        self.pages.get(tab).copied().unwrap_or(0)
    }

    /// The search's text.
    pub fn query(&self) -> &str {
        &self.query
    }

    /// Show the page `page_id`, ending any search. Returns false, changing
    /// nothing, when `schema` has no such page.
    pub fn show_page(&mut self, schema: &SettingsSchema, page_id: &str) -> bool {
        let Some((tab, page)) = schema.page_position(page_id) else {
            return false;
        };
        self.open(schema, tab, page);
        true
    }

    /// Search for `query`, as typing it into the field would.
    pub fn show_search(&mut self, query: &str) {
        query.clone_into(&mut self.query);
        self.scroll.reset();
        self.nav_scroll.reset();
    }

    /// Scroll the custom row `row_id` into view the next time it is planned:
    /// what [`CustomFrame::reveal`] asks from inside a page, asked from
    /// outside it.
    pub fn reveal(&mut self, row_id: u64) {
        self.reveal = Some(row_id);
    }

    /// The key of the binding waiting for a key.
    pub fn listening<'a>(&self, schema: &SettingsSchema<'a>) -> Option<&'a str> {
        let place = self.listening?;
        schema.settings().nth(place).map(|setting| setting.key)
    }

    /// Stop waiting for a binding's key, leaving the binding as it was.
    pub fn stop_listening(&mut self) {
        self.listening = None;
    }

    /// The focus id of `key`'s control, to focus it from outside. It is also
    /// a dropdown's [`DropdownId`] and a slider's drag id.
    pub fn field_id(&self, schema: &SettingsSchema, key: &str) -> Option<FocusId> {
        place_of(schema, key).map(|place| self.field(place))
    }

    /// The focus id of the search field.
    pub fn search_id(&self) -> FocusId {
        self.id_base + SEARCH_OFFSET
    }

    /// Where the last frame drew `key`'s control, on the screen.
    pub fn control_rect(&self, key: &str) -> Option<Rect> {
        self.placed_setting(key).map(|placed| placed.control)
    }

    /// Where the last frame drew `key`'s reset key; `None` while it had none.
    pub fn reset_rect(&self, key: &str) -> Option<Rect> {
        self.placed_setting(key)
            .map(|placed| placed.reset)
            .filter(|reset| reset.width > 0.0)
    }

    /// Where the last frame drew the path `key`'s browse key.
    pub fn browse_rect(&self, key: &str) -> Option<Rect> {
        self.placed_setting(key).and_then(|placed| placed.browse)
    }

    fn placed_setting(&self, key: &str) -> Option<&PlacedSetting> {
        self.placed.settings.iter().find(|placed| placed.key == key)
    }

    /// Paint the tooltip the last frame asked for (a path's browse key or a
    /// custom row's widget, hovered or focused) onto a tooltip layer of
    /// `layers`. Call it after the view is drawn, as a dropdown's list is.
    pub fn draw_tooltip_layer(&self, layers: &mut LayerStack, style: &StyleResolver) {
        if let Some(tip) = &self.placed.tip {
            TooltipHint::new(&tip.label).draw_into_layers(layers, style, tip.anchor, tip.viewport);
        }
    }

    /// Where the last frame drew the page's Restore Defaults key.
    pub fn restore_rect(&self) -> Option<Rect> {
        self.placed.restore
    }

    /// Where the last frame drew row `index` of the page list; `None` when
    /// the list is not shown.
    pub fn nav_rect(&self, index: usize) -> Option<Rect> {
        self.placed.nav.get(index).copied()
    }

    /// Whether the last frame drew the tab strip.
    pub fn tabs_shown(&self) -> bool {
        self.placed.tabs
    }

    /// Where the last frame drew tab `index`'s chip; `None` when it drew no
    /// tab strip.
    pub fn tab_rect(&self, index: usize) -> Option<Rect> {
        self.placed
            .tabs
            .then(|| self.dock.tab_rect(index))
            .flatten()
    }

    /// Where the last frame drew the search field; `None` when it drew no
    /// page list.
    pub fn search_rect(&self) -> Option<Rect> {
        self.placed.search
    }

    /// Where the last frame drew the pane the page scrolls in.
    pub fn page_rect(&self) -> Option<Rect> {
        self.placed.page
    }

    /// How far the page is scrolled: a custom row's
    /// [`PlacedRow::top`] less this is where it is on the screen.
    pub fn page_scroll(&self) -> f32 {
        self.scroll.offset[1]
    }

    fn open(&mut self, schema: &SettingsSchema, tab: usize, page: usize) {
        self.fit(schema);
        self.tab = tab.min(schema.tabs.len().saturating_sub(1));
        if let Some(open) = self.pages.get_mut(self.tab) {
            *open = page;
        }
        self.fit(schema);
        self.query.clear();
        self.scroll.reset();
    }

    /// Keep the tab and the pages within `schema`.
    fn fit(&mut self, schema: &SettingsSchema) {
        self.pages.resize(schema.tabs.len(), 0);
        self.tab = self.tab.min(schema.tabs.len().saturating_sub(1));
        for (open, tab) in self.pages.iter_mut().zip(schema.tabs) {
            *open = (*open).min(tab.pages.len().saturating_sub(1));
        }
        if let Some(place) = self.listening
            && schema
                .settings()
                .nth(place)
                .is_none_or(|setting| setting.kind != SettingKind::Binding)
        {
            self.listening = None;
        }
    }

    fn searching(&self) -> bool {
        !self.query.trim().is_empty()
    }

    pub(super) fn restore_id(&self) -> FocusId {
        self.id_base + RESTORE_OFFSET
    }

    pub(super) fn nav_id(&self, index: usize) -> FocusId {
        self.id_base + NAV_OFFSET + index as u64
    }

    fn field(&self, place: usize) -> FocusId {
        self.id_base + FIELD_OFFSET + place as u64
    }

    fn reset_id(&self, place: usize) -> FocusId {
        self.id_base + RESET_OFFSET + place as u64
    }

    fn browse_id(&self, place: usize) -> FocusId {
        self.id_base + BROWSE_OFFSET + place as u64
    }
}

/// What one frame of a [`SettingsView`] did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SettingsOutput<'a> {
    /// The settings whose value changed this frame, by key: the moment to
    /// save them, and to act on them.
    pub changed: Vec<&'a str>,
    /// The action pressed this frame, by key.
    pub activated: Option<&'a str>,
    /// The path whose browse key was pressed this frame, by key: the moment
    /// to open a file picker, and set what it picks.
    pub browse: Option<&'a str>,
    /// B or Escape was pressed with nothing left to step back from: the view
    /// asks to be closed.
    pub close: bool,
    /// The binding waiting for a key, by key, for a host showing a hint.
    pub listening: Option<&'a str>,
}

/// What one frame of a [`SettingsView`] is drawn with.
pub struct SettingsFrame<'f> {
    /// Where it is drawn.
    pub list: &'f mut DrawList,
    /// This frame's input, after [`UiState::begin_frame`]. On a layer, the
    /// layer's own ([`LayerStack::input_for_layer`](crate::LayerStack::input_for_layer)).
    pub input: &'f InputState,
    /// The screen's UI state: focus, dropdowns, drags.
    pub ui_state: &'f mut UiState,
    /// The theme.
    pub theme: &'f Theme,
    /// The layer it is drawn on, when it is not the base list.
    pub layer: Option<usize>,
    /// This frame's gamepad, so a binding can be set to a pad button.
    pub pad: Option<GamepadNav>,
}

impl<'f> SettingsFrame<'f> {
    /// A frame on the base list, with no gamepad.
    pub fn new(
        list: &'f mut DrawList,
        input: &'f InputState,
        ui_state: &'f mut UiState,
        theme: &'f Theme,
    ) -> Self {
        Self {
            list,
            input,
            ui_state,
            theme,
            layer: None,
            pad: None,
        }
    }

    /// Draw as layer `layer`'s widgets, into that layer's list.
    pub fn on_layer(mut self, layer: usize) -> Self {
        self.layer = Some(layer);
        self
    }

    /// Read `pad` when a binding waits for a key.
    pub fn with_pad(mut self, pad: Option<GamepadNav>) -> Self {
        self.pad = pad;
        self
    }
}

// ---------------------------------------------------------------------------
// Plan
// ---------------------------------------------------------------------------

/// One thing in the page pane.
#[derive(Clone, Copy)]
enum Item<'a> {
    /// The page's name, and its Restore Defaults key.
    Header(&'a SettingsPage<'a>),
    /// How many things a search found.
    Matches(usize),
    /// A section's head; a search result's names the tab and page of the
    /// rows under it.
    Section(SettingSection<'a>),
    /// A setting, with its place in the schema.
    Setting(usize, &'a Setting<'a>),
    /// A row of a custom page, with the page's tag and the row's
    /// [`CustomRow::id`].
    Custom(&'a SettingsPage<'a>, u32, u64),
}

struct Row<'a> {
    item: Item<'a>,
    /// Down from the top of the pane's content.
    y: f32,
    height: f32,
    /// What a gamepad steps onto in this row, left to right: a setting's
    /// field, a path's browse key and the reset key; the header's Restore
    /// Defaults; a custom row's own.
    stops: Vec<CustomStop>,
    /// The page list row it belongs to.
    nav: Option<usize>,
}

#[derive(Default)]
struct Plan<'a> {
    nav: Vec<NavRow<'a>>,
    rows: Vec<Row<'a>>,
    searching: bool,
}

impl Plan<'_> {
    fn content_height(&self) -> f32 {
        self.rows
            .last()
            .map_or(0.0, |row| row.y + row.height + PAGE_PAD_BOTTOM)
    }

    /// The page list row lit for the open page; in a search, none is.
    fn open_nav(&self, state: &SettingsState) -> Option<usize> {
        if self.searching {
            return None;
        }
        self.nav
            .iter()
            .position(|row| row.tab == state.tab && state.page(row.tab) == row.page)
    }

    /// The row a gamepad first lands on under page list row `nav` (any, for
    /// `None`): the first setting, or the header's key when there is none.
    fn first_stop(&self, nav: Option<usize>) -> Option<usize> {
        let under = |row: &&Row| !row.stops.is_empty() && (nav.is_none() || row.nav == nav);
        let rows = || self.rows.iter().enumerate().filter(|(_, row)| under(row));
        rows()
            .find(|(_, row)| !matches!(row.item, Item::Header(_)))
            .or_else(|| rows().next())
            .map(|(index, _)| index)
    }

    /// The row with a stop before (`step` -1) or after (+1) row `from`.
    fn next_stop(&self, from: usize, step: isize) -> Option<usize> {
        let mut index = from as isize + step;
        while index >= 0 && (index as usize) < self.rows.len() {
            if !self.rows[index as usize].stops.is_empty() {
                return Some(index as usize);
            }
            index += step;
        }
        None
    }
}

/// Plans the page pane's rows, top to bottom.
struct Planner<'p, 'a> {
    state: &'p SettingsState,
    values: &'p SettingsValues,
    layout: &'p Layout,
    styles: &'p StyleResolver<'p>,
    rows: Vec<Row<'a>>,
    y: f32,
}

impl<'a> Planner<'_, 'a> {
    /// A section's head, as tall as it is at the page's width.
    fn section(&mut self, head: SettingSection<'a>, nav: Option<usize>, list: &mut DrawList) {
        let (left, _, _, right) = self.layout.columns();
        let height = head.height(right - left, list, self.styles);
        self.push(Item::Section(head), height, Vec::new(), nav);
    }

    fn push(&mut self, item: Item<'a>, height: f32, stops: Vec<CustomStop>, nav: Option<usize>) {
        self.rows.push(Row {
            item,
            y: self.y,
            height,
            stops,
            nav,
        });
        self.y += height;
    }

    /// A custom page's rows.
    fn custom(
        &mut self,
        page: &'a SettingsPage<'a>,
        tag: u32,
        rows: Vec<CustomRow>,
        nav: Option<usize>,
    ) {
        for row in rows {
            self.push(Item::Custom(page, tag, row.id), row.height, row.stops, nav);
        }
    }

    fn setting(
        &mut self,
        place: usize,
        setting: &'a Setting<'a>,
        nav: Option<usize>,
        hooks: &dyn SettingsHooks,
        list: &mut DrawList,
    ) {
        let unavailable = hooks.unavailable(setting);
        let off = unavailable.is_some();
        let height = row_height(setting, unavailable, self.layout, list, self.styles);
        let mut stops = Vec::new();
        if !off {
            let field = self.state.field(place);
            stops.push(match setting.kind {
                SettingKind::Slider { .. } => CustomStop::own_arrows(field),
                SettingKind::Text { .. }
                | SettingKind::Path { .. }
                | SettingKind::Number { .. } => CustomStop::text(field),
                _ => CustomStop::new(field),
            });
            if matches!(setting.kind, SettingKind::Path { .. }) && hooks.can_browse(setting) {
                stops.push(CustomStop::new(self.state.browse_id(place)));
            }
            if setting.has_value() && self.values.is_changed(setting.key) {
                stops.push(CustomStop::new(self.state.reset_id(place)));
            }
        }
        self.push(Item::Setting(place, setting), height, stops, nav);
    }

    /// A page's sections and their settings, the first of which is at
    /// `place` in the schema.
    fn sections(
        &mut self,
        page: &'a SettingsPage<'a>,
        mut place: usize,
        nav: Option<usize>,
        hooks: &dyn SettingsHooks,
        list: &mut DrawList,
    ) {
        for section in page.sections {
            let first = place;
            place += section.settings.len();
            if section.settings.iter().all(|setting| hooks.hidden(setting)) {
                continue;
            }
            match section.title.is_empty() {
                true => self.y += SECTION_TOP,
                false => self.section(section.head(), nav, list),
            }
            for (offset, setting) in section.settings.iter().enumerate() {
                if !hooks.hidden(setting) {
                    self.setting(first + offset, setting, nav, hooks, list);
                }
            }
        }
    }
}

/// A page a search found something on.
struct Hit<'a> {
    tab: &'a SettingsTab<'a>,
    page: &'a SettingsPage<'a>,
    settings: Vec<(usize, &'a Setting<'a>)>,
    custom: Option<(u32, Vec<CustomRow>)>,
}

/// Work out what the page list and the pane show, and how tall each row of
/// the pane is. The search runs here, so the list and the pane agree.
fn plan<'a>(
    schema: SettingsSchema<'a>,
    state: &SettingsState,
    values: &SettingsValues,
    hooks: &mut dyn SettingsHooks,
    layout: &Layout,
    list: &mut DrawList,
    styles: &StyleResolver,
) -> Plan<'a> {
    let tabs: &'a [SettingsTab<'a>] = schema.tabs;
    let query = state.query.trim().to_lowercase();
    let (left, _, _, right) = layout.columns();
    let custom_layout = CustomLayout {
        left,
        right,
        styles,
    };
    let mut plan = Plan {
        searching: !query.is_empty(),
        ..Plan::default()
    };
    let mut planner = Planner {
        state,
        values,
        layout,
        styles,
        rows: Vec::new(),
        y: PAGE_PAD_TOP,
    };
    if query.is_empty() {
        let Some(tab) = tabs.get(state.tab) else {
            return plan;
        };
        for (index, page) in tab.pages.iter().enumerate() {
            plan.nav.push(NavRow {
                tab: state.tab,
                page: index,
                label: page.label,
                glyph: page.glyph,
                badge: page_badge(values, hooks, page),
            });
        }
        let open = state.page(state.tab);
        let Some(page) = tab.pages.get(open) else {
            return plan;
        };
        let nav = Some(open);
        let restore = restore_key(page, values, hooks) == Some(true);
        let stops = match restore {
            true => vec![CustomStop::new(state.restore_id())],
            false => Vec::new(),
        };
        planner.push(Item::Header(page), HEADER_H, stops, nav);
        // The sections first, then the app's rows.
        let place = first_place(schema, state.tab, open);
        planner.sections(page, place, nav, hooks, list);
        if let Some(tag) = page.custom {
            let rows = hooks.plan_custom(tag, None, &custom_layout, list).rows;
            planner.custom(page, tag, rows, nav);
        }
        plan.rows = planner.rows;
        return plan;
    }

    let mut hits: Vec<Hit<'a>> = Vec::new();
    let mut place = 0;
    let mut found = 0;
    for (tab_index, tab) in tabs.iter().enumerate() {
        for (page_index, page) in tab.pages.iter().enumerate() {
            let settings: Vec<(usize, &'a Setting<'a>)> = page
                .settings()
                .enumerate()
                .map(|(offset, setting)| (place + offset, setting))
                .filter(|(_, setting)| !hooks.hidden(setting) && setting.matches(&query))
                .collect();
            place += page.settings().count();
            let (custom, rows_found) = match page.custom {
                Some(tag) => {
                    let found = hooks.plan_custom(tag, Some(&query), &custom_layout, list);
                    (Some((tag, found.rows)), found.count)
                }
                None => (None, 0),
            };
            let count = settings.len() + rows_found;
            if count == 0 {
                continue;
            }
            plan.nav.push(NavRow {
                tab: tab_index,
                page: page_index,
                label: page.label,
                glyph: page.glyph,
                badge: Some(PageBadge::new(count.to_string(), PageBadgeTone::Match)),
            });
            found += count;
            hits.push(Hit {
                tab,
                page,
                settings,
                custom,
            });
        }
    }
    if hits.is_empty() {
        return plan;
    }
    planner.push(Item::Matches(found), HEADER_H, Vec::new(), None);
    for (nav, hit) in hits.into_iter().enumerate() {
        let nav = Some(nav);
        // One tab needs no naming: the crumb is the page alone.
        let crumb = match tabs.len() > 1 {
            true => SettingSection::new(hit.tab.label).crumb(hit.page.label),
            false => SettingSection::new(hit.page.label),
        };
        planner.section(crumb, nav, list);
        for (place, setting) in hit.settings {
            planner.setting(place, setting, nav, hooks, list);
        }
        if let Some((tag, rows)) = hit.custom {
            planner.custom(hit.page, tag, rows, nav);
        }
    }
    plan.rows = planner.rows;
    plan
}

/// `page`'s settings the app does not hide.
fn shown<'a>(
    hooks: &dyn SettingsHooks,
    page: &'a SettingsPage<'a>,
) -> impl Iterator<Item = &'a Setting<'a>> {
    page.settings()
        .filter(move |setting| !hooks.hidden(setting))
}

/// The keys of `page`'s shown settings that differ from their default.
fn shown_changed<'a>(
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
    page: &'a SettingsPage<'a>,
) -> Vec<&'a str> {
    shown(hooks, page)
        .filter(|setting| values.is_changed(setting.key))
        .map(|setting| setting.key)
        .collect()
}

/// How many things on `page` differ from their default.
fn page_changed(values: &SettingsValues, hooks: &dyn SettingsHooks, page: &SettingsPage) -> usize {
    shown_changed(values, hooks, page).len()
        + page.custom.map_or(0, |tag| hooks.custom_changed(tag))
}

/// What `page`'s row in the page list shows at its right: the app's badge,
/// or else how many of its settings changed (none while nothing did).
fn page_badge(
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
    page: &SettingsPage,
) -> Option<PageBadge> {
    hooks
        .page_badge(page)
        .filter(|badge| !badge.text.is_empty())
        .or_else(|| match page_changed(values, hooks, page) {
            0 => None,
            changed => Some(PageBadge::new(changed.to_string(), PageBadgeTone::Changed)),
        })
}

/// How many things under `tab` differ from their default.
fn tab_changed(values: &SettingsValues, hooks: &dyn SettingsHooks, tab: &SettingsTab) -> usize {
    tab.pages
        .iter()
        .map(|page| page_changed(values, hooks, page))
        .sum()
}

/// Whether `page` has a Restore Defaults key (`None` for none), and whether
/// it has anything to restore. A page of sections always has the key; the
/// app's rows have it when [`SettingsHooks::custom_restore`] says so.
fn restore_key(
    page: &SettingsPage,
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
) -> Option<bool> {
    let settings =
        (!page.sections.is_empty()).then(|| !shown_changed(values, hooks, page).is_empty());
    let rows = page.custom.and_then(|tag| hooks.custom_restore(tag));
    match (settings, rows) {
        (Some(settings), Some(rows)) => Some(settings || rows),
        (settings, rows) => settings.or(rows),
    }
}

/// The place in the schema of the first setting of page `page` on tab `tab`.
fn first_place(schema: SettingsSchema, tab: usize, page: usize) -> usize {
    let before_tabs: usize = schema.tabs[..tab]
        .iter()
        .flat_map(|tab| tab.pages)
        .map(|page| page.settings().count())
        .sum();
    let before_pages: usize = schema.tabs[tab].pages[..page]
        .iter()
        .map(|page| page.settings().count())
        .sum();
    before_tabs + before_pages
}

/// The place of `key` in the schema.
fn place_of(schema: &SettingsSchema, key: &str) -> Option<usize> {
    schema.settings().position(|setting| setting.key == key)
}

// ---------------------------------------------------------------------------
// Layout
// ---------------------------------------------------------------------------

/// Where the view's parts sit, on the screen.
#[derive(Clone, Copy)]
struct Layout {
    /// The tab strip and the panel under it: everything above the footer.
    panel: Rect,
    tabs: bool,
    /// The page list's column, when it shows.
    nav: Option<Rect>,
    search: Rect,
    nav_rows: Rect,
    page: Rect,
    footer: Option<Rect>,
}

impl Layout {
    /// `nav` is the page list's width, when it shows.
    fn new(rect: Rect, tab_h: Option<f32>, nav: Option<f32>, search_h: f32, footer: bool) -> Self {
        let footer_h = if footer {
            FOOTER_H.min(rect.height)
        } else {
            0.0
        };
        let panel = Rect::new(rect.x, rect.y, rect.width, rect.height - footer_h);
        let tab_h = tab_h.unwrap_or(0.0).min(panel.height);
        let top = panel.y + tab_h;
        let height = (panel.height - tab_h).max(0.0);
        let nav_w = nav.map_or(0.0, |width| width.clamp(0.0, rect.width));
        let column = Rect::new(rect.x, top, nav_w, height);
        let search = Rect::new(
            column.x + NAV_PAD_X,
            column.y + NAV_PAD_Y,
            (column.width - NAV_PAD_X * 2.0).max(0.0),
            search_h,
        );
        let rows_y = search.bottom() + NAV_PAD_Y;
        let nav_rows = Rect::new(
            search.x,
            rows_y,
            search.width,
            (column.bottom() - NAV_PAD_Y - rows_y).max(0.0),
        );
        Self {
            panel,
            tabs: tab_h > 0.0,
            nav: nav.map(|_| column),
            search,
            nav_rows,
            page: Rect::new(rect.x + nav_w, top, (rect.width - nav_w).max(0.0), height),
            footer: footer.then(|| Rect::new(rect.x, panel.bottom(), rect.width, footer_h)),
        }
    }

    /// `(left, control_x, reset_x, right)`: where labels start, where
    /// controls start, where reset keys sit, and the right edge.
    fn columns(&self) -> (f32, f32, f32, f32) {
        let left = self.page.x + PAGE_PAD_LEFT;
        let right = (self.page.right() - PAGE_PAD_RIGHT).max(left);
        let reset_x = right - RESET_W;
        let control_x = (reset_x - COLUMN_GAP - CONTROL_W).max(left);
        (left, control_x, reset_x, right)
    }

    fn control_width(&self) -> f32 {
        let (_, control_x, reset_x, _) = self.columns();
        (reset_x - COLUMN_GAP - control_x).max(1.0)
    }

    /// Where `setting`'s control starts and how wide it is: the control
    /// column, widened leftwards for a choice whose labels need more room,
    /// up to [`MAX_CONTROL_SHARE`] of the row.
    fn control_span(
        &self,
        setting: &Setting,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> (f32, f32) {
        let (left, control_x, reset_x, _) = self.columns();
        let end = reset_x - COLUMN_GAP;
        let width = self.control_width();
        let SettingKind::Choice(options) = setting.kind else {
            return (control_x, width);
        };
        let tabs: Vec<SpanTab> = options.iter().map(|o| SpanTab::new(o.label)).collect();
        let most = ((end - left) * MAX_CONTROL_SHARE).max(width);
        let width = SpanTabs::new(&tabs)
            .natural_width(list, styles)
            .clamp(width, most);
        (end - width, width)
    }

    /// How wide `setting`'s label and the lines under it may run.
    fn setting_label_width(
        &self,
        setting: &Setting,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> f32 {
        let (left, ..) = self.columns();
        let (control_x, _) = self.control_span(setting, list, styles);
        (control_x - COLUMN_GAP - left).max(1.0)
    }

    /// Where page list row `index` sits under the list's scroll.
    fn nav_row(&self, index: usize) -> Rect {
        Rect::new(
            self.nav_rows.x,
            self.nav_rows.y + index as f32 * (NAV_ROW_H + NAV_ROW_GAP),
            self.nav_rows.width,
            NAV_ROW_H,
        )
    }
}

/// The search field's height.
fn search_height(styles: &StyleResolver) -> f32 {
    #[cfg(feature = "phosphor-icons")]
    {
        let _ = styles;
        crate::SearchField::HEIGHT
    }
    #[cfg(not(feature = "phosphor-icons"))]
    {
        styles.scalar(StyleKey::InputHeight)
    }
}

// ---------------------------------------------------------------------------
// The view
// ---------------------------------------------------------------------------

/// Draws a [`SettingsSchema`] over a [`SettingsValues`]: tabs across the top,
/// the open tab's pages down the left under a search field, and the open
/// page's settings on the right, over a line saying how much differs from its
/// default. Built each frame: what lasts is in a [`SettingsState`].
///
/// A schema with one tab draws no tab strip, and a schema with one page in
/// all draws no page list, so a plain options screen is the same view with
/// less of it shown.
///
/// The search spans every tab: someone looking for "tearing" should not have
/// to know it is filed under Video. While it has text, the page list holds
/// the pages that matched, each with how many of its settings did.
///
/// The whole view can be driven from a gamepad or the arrow keys. Up and down
/// move through the page list, or through the open page's settings. Right
/// steps from the page list into the page, and on to a changed setting's
/// reset key; left steps back. B (Escape) leaves the page for its list, then
/// asks to close. L1 and R1 (Ctrl+Tab) switch tabs.
///
/// An open dropdown's list floats on its own layer, which the host draws with
/// [`UiState::draw_dropdown_layer`]; hand what it picks to
/// [`picked`](Self::picked).
pub struct SettingsView<'v, 'a> {
    schema: SettingsSchema<'a>,
    hooks: Option<&'v mut dyn SettingsHooks>,
    footer: bool,
    nav_width: f32,
}

/// What a steer asks of the plan after it.
#[derive(Clone, Copy, Debug, PartialEq)]
enum After {
    /// Plan again and leave focus where it is.
    Stay,
    /// Plan again and focus the open page's first setting.
    FirstStop,
    /// Plan again and focus the open page's row of the page list.
    OpenNav,
}

/// Where focus is, in the view.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Spot {
    Search,
    Nav(usize),
    /// A row of the page, and which of its stops.
    Row(usize, usize),
}

impl<'v, 'a> SettingsView<'v, 'a> {
    /// A view of `schema`, with the footer.
    pub fn new(schema: SettingsSchema<'a>) -> Self {
        Self {
            schema,
            hooks: None,
            footer: true,
            nav_width: NAV_W,
        }
    }

    /// Ask `hooks` what the schema cannot say.
    pub fn hooks(mut self, hooks: &'v mut dyn SettingsHooks) -> Self {
        self.hooks = Some(hooks);
        self
    }

    /// Draw the line along the bottom (default on).
    pub fn footer(mut self, footer: bool) -> Self {
        self.footer = footer;
        self
    }

    /// How wide the page list's column is (default 158).
    pub fn nav_width(mut self, width: f32) -> Self {
        self.nav_width = width;
        self
    }

    /// The dropdown `id` picked option `index` (from
    /// [`UiState::draw_dropdown_layer`]): set the setting it belongs to.
    /// Returns its key when that changed its value.
    pub fn picked(
        &self,
        id: DropdownId,
        index: usize,
        values: &mut SettingsValues,
        state: &SettingsState,
    ) -> Option<&'a str> {
        let setting = self
            .schema
            .settings()
            .enumerate()
            .find(|(place, _)| state.field(*place) == id)?
            .1;
        let value = match setting.kind {
            SettingKind::Dropdown(options) => options.get(index)?.value.to_owned(),
            SettingKind::DropdownFrom(tag) => {
                let hooks: &dyn SettingsHooks = match self.hooks.as_deref() {
                    Some(hooks) => hooks,
                    None => &NoHooks,
                };
                hooks.options(tag).get(index)?.value.to_owned()
            }
            _ => return None,
        };
        values
            .set(setting.key, SettingValue::Text(value))
            .then_some(setting.key)
    }

    /// Draw the view in `rect` for one frame.
    pub fn draw(
        &mut self,
        rect: Rect,
        values: &mut SettingsValues,
        state: &mut SettingsState,
        frame: SettingsFrame,
    ) -> SettingsOutput<'a> {
        let SettingsFrame {
            list,
            input,
            ui_state,
            theme,
            layer,
            pad,
        } = frame;
        // One area for all of it: the tab strip, the page list and the page
        // each read the pointer their own way, and never overlap.
        let covered = crate::sense::begin_area(
            Some(&mut ui_state.interactions),
            list,
            rect,
            crate::PointerPolicy::Target,
            layer,
            input,
        );
        let hidden = (covered && !input.mouse_consumed).then(|| input.without_pointer());
        let out = self.draw_in_area(
            rect,
            values,
            state,
            SettingsFrame {
                list,
                input: hidden.as_ref().unwrap_or(input),
                ui_state: &mut *ui_state,
                theme,
                layer,
                pad,
            },
        );
        ui_state.interactions.end_area();
        out
    }

    fn draw_in_area(
        &mut self,
        rect: Rect,
        values: &mut SettingsValues,
        state: &mut SettingsState,
        frame: SettingsFrame,
    ) -> SettingsOutput<'a> {
        let schema = self.schema;
        let mut none = NoHooks;
        let hooks: &mut dyn SettingsHooks = match self.hooks.as_deref_mut() {
            Some(hooks) => hooks,
            None => &mut none,
        };
        let SettingsFrame {
            list,
            input,
            ui_state,
            theme,
            layer,
            pad,
        } = frame;
        let styles = StyleResolver::new(theme);
        let mut out = SettingsOutput::default();
        if schema.tabs.is_empty() {
            return out;
        }
        state.fit(&schema);
        let pages: usize = schema.tabs.iter().map(|tab| tab.pages.len()).sum();
        let layout = Layout::new(
            rect,
            (schema.tabs.len() > 1).then(|| styles.scalar(StyleKey::DockTabHeight)),
            (pages > 1).then_some(self.nav_width),
            search_height(&styles),
            self.footer,
        );

        // A binding waiting for a key takes the frame's input whole: what is
        // pressed is the binding, not a move or a press of anything else.
        let spent = state.listening.is_some();
        if let Some(place) = state.listening {
            if input.key_escape {
                state.listening = None;
            } else if let Some(binding) = captured_binding(input, pad.as_ref()) {
                state.listening = None;
                if let Some(setting) = schema.settings().nth(place)
                    && values.set(setting.key, SettingValue::Binding(binding))
                {
                    out.changed.push(setting.key);
                }
            }
        }

        let mut plan = plan(schema, state, values, hooks, &layout, list, &styles);
        state.scroll.content_size = [layout.page.width, plan.content_height()];
        let mut steered = input.clone();
        if spent {
            steered = input.consumed();
            steered.nav = NavInput::default();
            let focus = &mut ui_state.focus;
            focus.claim_escape();
            focus.claim_tab();
            focus.claim_click();
        } else {
            let mut after = switch_tabs(schema, state, &mut steered.nav);
            if after.is_none() {
                after = steer(
                    state,
                    values,
                    &plan,
                    &layout,
                    &mut ui_state.focus,
                    &mut steered,
                    &mut out,
                );
            }
            if let Some(after) = after {
                plan = self::plan(schema, state, values, hooks, &layout, list, &styles);
                state.scroll.content_size = [layout.page.width, plan.content_height()];
                land(state, &plan, &layout, &mut ui_state.focus, after);
            }
        }
        if let Some(reveal) = state.reveal.take()
            && let Some(row) = plan
                .rows
                .iter()
                .find(|row| matches!(row.item, Item::Custom(_, _, id) if id == reveal))
        {
            state
                .scroll
                .scroll_range_into_view(1, row.y, row.y + row.height, layout.page.height);
        }

        // The tab strip, or the panel's plain face where there is none.
        let screen = ui_state.screen();
        {
            let mut cx = DrawContext::new(
                list,
                &mut ui_state.focus,
                theme,
                &steered,
                screen[0],
                screen[1],
            )
            .with_active_layer(layer);
            if layout.tabs {
                let tabs: Vec<DockTab> = schema
                    .tabs
                    .iter()
                    .map(|tab| DockTab::new(tab.label).dirty(tab_changed(values, hooks, tab) > 0))
                    .collect();
                // While a search runs no tab is the one looked at: the
                // results span them all.
                state.dock.active_tab = if state.searching() {
                    usize::MAX
                } else {
                    state.tab
                };
                let clicked = DockPanel::new(DockSide::Bottom, &tabs)
                    .draw(layout.panel, &mut state.dock, &mut cx)
                    .tab_clicked;
                if let Some(tab) = clicked {
                    state.tab = tab;
                    state.query.clear();
                    state.scroll.reset();
                    state.nav_scroll.reset();
                    plan = self::plan(schema, state, values, hooks, &layout, cx.draw_list, &styles);
                    state.scroll.content_size = [layout.page.width, plan.content_height()];
                }
            } else {
                cx.draw_list
                    .paint_background_opaque(layout.panel, styles.dock().body.background);
            }
        }
        state.placed.tabs = layout.tabs;

        if let Some(footer) = layout.footer {
            draw_footer(schema, state, values, hooks, footer, &styles, list);
        }

        let mut picked = None;
        if let Some(column) = layout.nav {
            let mut ui = UiContext::interactive(list, &steered, ui_state, theme);
            if let Some(layer) = layer {
                ui = ui.on_layer(layer);
            }
            let typed = draw_search(state, &layout, column, &styles, &mut ui);
            if typed {
                state.scroll.reset();
                state.nav_scroll.reset();
                plan = self::plan(schema, state, values, hooks, &layout, ui.list(), &styles);
                state.scroll.content_size = [layout.page.width, plan.content_height()];
            }
            picked = draw_nav(state, &plan, &layout, &styles, &steered, &mut ui);
            state.placed.search = Some(layout.search);
        } else {
            state.placed.nav.clear();
            state.placed.search = None;
        }

        let page = draw_page(
            state,
            values,
            hooks,
            &plan,
            &layout,
            &styles,
            PageFrame {
                list,
                input: &steered,
                ui_state,
                theme,
                layer,
            },
        );

        // What the frame asked for, now that it is drawn.
        let focus = &mut ui_state.focus;
        for (key, value) in page.set {
            if values.set(key, value) && !out.changed.contains(&key) {
                out.changed.push(key);
            }
        }
        if let Some((place, key)) = page.reset {
            if values.reset(key) {
                out.changed.push(key);
            }
            // The key goes with the change: focus moves to its field.
            if focus.is_focused(state.reset_id(place)) {
                focus.focus(state.field(place));
            }
        }
        if let Some(page) = page.restore {
            // What shows: a hidden setting keeps its value.
            let keys = shown_changed(values, hooks, page);
            for key in &keys {
                values.reset(key);
            }
            out.changed.extend(keys);
            if let Some(tag) = page.custom
                && hooks.custom_restore(tag) == Some(true)
            {
                hooks.restore_custom(tag);
            }
            // The key has nothing left to do: focus moves onto the page.
            if focus.is_focused(state.restore_id())
                && let Some(row) = plan.first_stop(None)
                && let Some(stop) = plan.rows[row].stops.first()
                && stop.id != state.restore_id()
            {
                focus.focus(stop.id);
            }
        }
        if let Some(place) = page.listen {
            state.listening = Some(place);
        }
        out.activated = page.activated;
        out.browse = page.browse;
        if let Some((tab, page)) = picked {
            state.open(&schema, tab, page);
        }
        if let Some(page) = page.show_page {
            state.show_page(&schema, &page);
        }
        if page.reveal.is_some() {
            state.reveal = page.reveal;
        }
        out.listening = state.listening(&schema);
        out
    }
}

/// L1 / R1 (Ctrl+Tab) switch tabs. Returns what the plan after the switch
/// should do; `None` when the tab stayed.
fn switch_tabs(
    schema: SettingsSchema,
    state: &mut SettingsState,
    nav: &mut NavInput,
) -> Option<After> {
    let count = schema.tabs.len();
    if count < 2 || nav.tab_next == nav.tab_prev {
        return None;
    }
    let step = if nav.tab_next { 1 } else { count - 1 };
    nav.tab_next = false;
    nav.tab_prev = false;
    state.tab = (state.tab + step) % count;
    state.query.clear();
    state.scroll.reset();
    state.nav_scroll.reset();
    Some(After::OpenNav)
}

/// Focus what `after` asks for, in the plan made after a steer.
fn land(
    state: &mut SettingsState,
    plan: &Plan,
    layout: &Layout,
    focus: &mut FocusState,
    after: After,
) {
    match after {
        After::Stay => {}
        After::FirstStop => {
            if let Some(row) = plan.first_stop(plan.open_nav(state)) {
                focus_row(state, plan, layout, focus, row);
            }
        }
        After::OpenNav => match plan.open_nav(state).filter(|_| layout.nav.is_some()) {
            Some(index) => focus_nav(state, layout, focus, index),
            None => {
                if let Some(row) = plan.first_stop(None) {
                    focus_row(state, plan, layout, focus, row);
                }
            }
        },
    }
}

/// Focus row `row`'s first stop and scroll it into view.
fn focus_row(
    state: &mut SettingsState,
    plan: &Plan,
    layout: &Layout,
    focus: &mut FocusState,
    row: usize,
) {
    let row = &plan.rows[row];
    if let Some(stop) = row.stops.first() {
        focus.focus(stop.id);
        focus.set_focus_visible(true);
    }
    state
        .scroll
        .scroll_range_into_view(1, row.y, row.y + row.height, layout.page.height);
}

/// Focus row `index` of the page list and scroll it into view.
fn focus_nav(state: &mut SettingsState, layout: &Layout, focus: &mut FocusState, index: usize) {
    focus.focus(state.nav_id(index));
    focus.set_focus_visible(true);
    let rect = layout.nav_row(index);
    let top = rect.y - layout.nav_rows.y;
    state
        .nav_scroll
        .scroll_range_into_view(1, top, top + rect.height, layout.nav_rows.height);
}

/// Where the focused widget is in the view.
fn locate(focus: &FocusState, state: &SettingsState, plan: &Plan) -> Option<Spot> {
    let id = focus.focused()?;
    if id == state.search_id() {
        return Some(Spot::Search);
    }
    if let Some(index) = (0..plan.nav.len()).find(|&index| state.nav_id(index) == id) {
        return Some(Spot::Nav(index));
    }
    plan.rows.iter().enumerate().find_map(|(index, row)| {
        let stop = row.stops.iter().position(|stop| stop.id == id)?;
        Some(Spot::Row(index, stop))
    })
}

/// Move focus the way this frame's directions, confirm and cancel ask, and
/// step a focused choice or number from a gamepad. What a steer uses is
/// taken out of `input`, so the widget focus lands on does not see it too.
/// Returns what the plan after it should do; `None` when it needs no new
/// plan.
fn steer<'a>(
    state: &mut SettingsState,
    values: &mut SettingsValues,
    plan: &Plan<'a>,
    layout: &Layout,
    focus: &mut FocusState,
    input: &mut InputState,
    out: &mut SettingsOutput<'a>,
) -> Option<After> {
    let nav = input.nav;
    let spot = locate(focus, state, plan);
    let has_nav = layout.nav.is_some() && !plan.nav.is_empty();
    // A setting's field, which is the first stop of its row.
    let focused = match spot {
        Some(Spot::Row(index, 0)) => match plan.rows[index].item {
            Item::Setting(_, setting) => Some(setting),
            _ => None,
        },
        _ => None,
    };
    let kind = focused.map(|setting| setting.kind);
    // The row's page list row, for stepping back to it.
    let home = |row: usize| plan.rows[row].nav.or_else(|| plan.open_nav(state));

    if nav.cancel {
        input.nav.cancel = false;
        focus.claim_escape();
        match spot {
            Some(Spot::Row(row, _)) if has_nav => {
                if let Some(index) = home(row) {
                    focus_nav(state, layout, focus, index);
                    return None;
                }
                out.close = true;
            }
            Some(Spot::Search) if state.searching() => {
                state.query.clear();
                state.scroll.reset();
                return Some(After::Stay);
            }
            _ => out.close = true,
        }
        return None;
    }

    // A gamepad steps a focused choice and number sideways; the arrow keys
    // move a number's caret instead.
    let pad_left = nav.left && !input.key_left;
    let pad_right = nav.right && !input.key_right;
    if let (Some(setting), Some(Spot::Row(row, _))) = (focused, spot) {
        match setting.kind {
            SettingKind::Choice(options) if nav.left != nav.right => {
                input.nav.left = false;
                input.nav.right = false;
                let at = options
                    .iter()
                    .position(|option| option.value == values.text(setting.key))
                    .unwrap_or(0);
                let to = if nav.right {
                    (at + 1 < options.len()).then_some(at + 1)
                } else {
                    at.checked_sub(1)
                };
                match to {
                    Some(to) => {
                        if values.set(
                            setting.key,
                            SettingValue::Text(options[to].value.to_owned()),
                        ) {
                            out.changed.push(setting.key);
                        }
                    }
                    None => {
                        return step_out(state, plan, layout, focus, (row, 0), nav.right, has_nav);
                    }
                }
                return None;
            }
            SettingKind::Number { min, max, step, .. } if pad_left != pad_right => {
                input.nav.left = false;
                input.nav.right = false;
                let delta = if pad_right { step } else { -step };
                let now = (values.number(setting.key) + delta).clamp(min, max);
                if values.set(setting.key, SettingValue::Number(now)) {
                    out.changed.push(setting.key);
                }
                return None;
            }
            _ => {}
        }
    }

    if nav.up != nav.down {
        let keyed_number =
            matches!(kind, Some(SettingKind::Number { .. })) && (input.key_up || input.key_down);
        if !keyed_number {
            input.nav.up = false;
            input.nav.down = false;
            let step: isize = if nav.down { 1 } else { -1 };
            return move_along(state, plan, layout, focus, spot, step, has_nav);
        }
    }

    // Sideways: the page list and a row's stops sit in a line. A stop says
    // whether the arrows are its own: a slider keeps both, a text field the
    // arrow keys for its caret.
    let keeps_sideways = match spot {
        Some(Spot::Search) => true,
        Some(Spot::Row(row, stop)) => match plan.rows[row].stops[stop].arrows {
            StopArrows::Step => false,
            StopArrows::Keys => input.key_left || input.key_right,
            StopArrows::Own => true,
        },
        _ => false,
    };
    if nav.left != nav.right && !keeps_sideways {
        input.nav.left = false;
        input.nav.right = false;
        match spot {
            Some(Spot::Nav(index)) if nav.right => {
                // Outside a search the page under a row is already open.
                let under = if plan.searching {
                    Some(index)
                } else {
                    plan.open_nav(state)
                };
                if let Some(row) = plan.first_stop(under) {
                    focus_row(state, plan, layout, focus, row);
                }
            }
            Some(Spot::Row(row, stop)) => {
                return step_out(state, plan, layout, focus, (row, stop), nav.right, has_nav);
            }
            _ => {}
        }
        return None;
    }

    if nav.confirm {
        match spot {
            Some(Spot::Nav(index)) => {
                input.nav.confirm = false;
                if plan.searching {
                    if let Some(row) = plan.first_stop(Some(index)) {
                        focus_row(state, plan, layout, focus, row);
                    }
                    return None;
                }
                let row = &plan.nav[index];
                state.tab = row.tab;
                if let Some(open) = state.pages.get_mut(row.tab) {
                    *open = row.page;
                }
                state.scroll.reset();
                return Some(After::FirstStop);
            }
            Some(Spot::Search) if plan.searching => {
                input.nav.confirm = false;
                if let Some(row) = plan.first_stop(None) {
                    focus_row(state, plan, layout, focus, row);
                }
            }
            _ => {}
        }
    }
    None
}

/// Step sideways from stop `at` (row, stop): along the row's stops, and
/// left of its first back to its page list row.
fn step_out(
    state: &mut SettingsState,
    plan: &Plan,
    layout: &Layout,
    focus: &mut FocusState,
    (row, stop): (usize, usize),
    right: bool,
    has_nav: bool,
) -> Option<After> {
    let stops = &plan.rows[row].stops;
    let to = match right {
        true => stops.get(stop + 1),
        false => stop.checked_sub(1).and_then(|to| stops.get(to)),
    };
    if let Some(to) = to {
        focus.focus(to.id);
        focus.set_focus_visible(true);
    } else if !right
        && has_nav
        && let Some(index) = plan.rows[row].nav.or_else(|| plan.open_nav(state))
    {
        focus_nav(state, layout, focus, index);
    }
    None
}

/// Move up (`step` -1) or down (+1) from `spot`: along the page list, or
/// along the page's rows.
fn move_along(
    state: &mut SettingsState,
    plan: &Plan,
    layout: &Layout,
    focus: &mut FocusState,
    spot: Option<Spot>,
    step: isize,
    has_nav: bool,
) -> Option<After> {
    match spot {
        None => {
            if has_nav {
                let index = plan.open_nav(state).unwrap_or(0);
                focus_nav(state, layout, focus, index);
            } else if let Some(row) = plan.first_stop(None) {
                focus_row(state, plan, layout, focus, row);
            }
            None
        }
        Some(Spot::Search) => {
            if step > 0 && has_nav {
                return onto_nav(state, plan, layout, focus, 0);
            }
            None
        }
        Some(Spot::Nav(index)) => {
            let to = index as isize + step;
            if to < 0 {
                focus.focus(state.search_id());
                focus.set_focus_visible(true);
                return None;
            }
            if (to as usize) < plan.nav.len() {
                return onto_nav(state, plan, layout, focus, to as usize);
            }
            None
        }
        Some(Spot::Row(row, _)) => {
            if let Some(to) = plan.next_stop(row, step) {
                focus_row(state, plan, layout, focus, to);
            }
            None
        }
    }
}

/// Focus row `index` of the page list. Outside a search the page under it
/// opens as focus lands, the way a game's menu shows the page it points at.
fn onto_nav(
    state: &mut SettingsState,
    plan: &Plan,
    layout: &Layout,
    focus: &mut FocusState,
    index: usize,
) -> Option<After> {
    focus_nav(state, layout, focus, index);
    if plan.searching {
        return None;
    }
    let row = &plan.nav[index];
    if state.page(row.tab) == row.page {
        return None;
    }
    if let Some(open) = state.pages.get_mut(row.tab) {
        *open = row.page;
    }
    state.scroll.reset();
    Some(After::Stay)
}

/// The binding this frame's input presses, if any, in the order named keys,
/// typed characters, mouse buttons, pad buttons. Escape is not among them:
/// it cancels.
fn captured_binding(input: &InputState, pad: Option<&GamepadNav>) -> Option<Binding> {
    const KEYS: &[KeyCode] = &[
        KeyCode::Tab,
        KeyCode::Space,
        KeyCode::Enter,
        KeyCode::Backspace,
        KeyCode::Left,
        KeyCode::Right,
        KeyCode::Up,
        KeyCode::Down,
        KeyCode::Home,
        KeyCode::End,
        KeyCode::Delete,
    ];
    const PADS: &[PadButton] = &[
        PadButton::DpadUp,
        PadButton::DpadDown,
        PadButton::DpadLeft,
        PadButton::DpadRight,
        PadButton::South,
        PadButton::East,
        PadButton::LeftShoulder,
        PadButton::RightShoulder,
        PadButton::StickUp,
        PadButton::StickDown,
        PadButton::StickLeft,
        PadButton::StickRight,
    ];
    if let Some(key) = KEYS.iter().find(|key| key.pressed(input)) {
        return Some(Binding::Key(*key));
    }
    if let Some(c) = input.text_input.chars().find(|c| !c.is_control()) {
        return Some(Binding::Char {
            c,
            ctrl: input.ctrl_pressed,
            shift: input.shift_pressed,
            alt: input.alt_down,
        });
    }
    if input.mouse_clicked {
        return Some(Binding::MouseLeft);
    }
    if input.mouse_right_clicked {
        return Some(Binding::MouseRight);
    }
    if input.mouse_middle_clicked {
        return Some(Binding::MouseMiddle);
    }
    let pad = pad?;
    PADS.iter()
        .find(|button| button.in_pad(pad))
        .map(|button| Binding::Pad(*button))
}

/// `input` with the pointer spent: nothing under it reacts, though a drag
/// already under way carries on.
fn spend_pointer(input: &InputState) -> InputState {
    let mut spent = input.clone();
    spent.mouse_consumed = true;
    spent.mouse_clicked = false;
    spent.mouse_double_clicked = false;
    spent.mouse_click_count = 0;
    spent.mouse_right_clicked = false;
    spent.mouse_middle_clicked = false;
    spent.scroll_delta = 0.0;
    spent.scroll_delta_x = 0.0;
    spent
}

// ---------------------------------------------------------------------------
// Drawing
// ---------------------------------------------------------------------------

/// Mono text at the metadata size, which every readout in the view is set
/// in.
fn mono(styles: &StyleResolver, text: &str, x: f32, y: f32) -> TextBlock {
    TextBlock::new(text, x, y)
        .with_size(styles.text_size(TextSize::Meta))
        .with_font_opt(styles.theme().mono_font.clone())
}

/// The sentence under a label, wrapped to the label's column; a section's
/// under its strip.
pub(super) fn description(
    styles: &StyleResolver,
    text: &str,
    width: f32,
    x: f32,
    y: f32,
) -> TextBlock {
    let size = styles.text_size(TextSize::Dense);
    TextBlock::new(text, x, y)
        .with_size(size)
        .with_line_height(size * DESCRIPTION_RATIO)
        .with_max_width(width)
}

/// How tall `setting`'s control is.
fn control_height(setting: &Setting, styles: &StyleResolver) -> f32 {
    match setting.kind {
        SettingKind::Toggle => styles.scalar(StyleKey::SwitchHeight),
        SettingKind::Choice(_) => SpanTabs::height(styles),
        _ => styles.scalar(StyleKey::InputHeight),
    }
}

/// How tall `setting`'s row is: its label and the lines under it, or its
/// control, whichever is taller, with the row's padding around them.
fn row_height(
    setting: &Setting,
    unavailable: Option<&str>,
    layout: &Layout,
    list: &mut DrawList,
    styles: &StyleResolver,
) -> f32 {
    let width = layout.setting_label_width(setting, list, styles);
    let mut text = styles.text_size(TextSize::Row) * 1.25;
    for line in [Some(setting.description), unavailable]
        .into_iter()
        .flatten()
    {
        if line.is_empty() {
            continue;
        }
        text += LABEL_GAP
            + list
                .measure_block(&description(styles, line, width, 0.0, 0.0))
                .1;
    }
    text.max(control_height(setting, styles)) + ROW_PAD_Y * 2.0
}

/// The footer: how much differs from its default, and the app's note.
#[allow(clippy::too_many_arguments)]
fn draw_footer(
    schema: SettingsSchema,
    state: &SettingsState,
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
    rect: Rect,
    styles: &StyleResolver,
    list: &mut DrawList,
) {
    let chrome = styles.status_bar();
    list.paint_background_opaque(rect, chrome.surface.background);
    for line in chrome.lines {
        let at = Rect::new(
            rect.x,
            rect.y + line.offset,
            rect.width,
            (rect.height - line.offset).max(0.0),
        );
        list.edge_line(at, line.edge, line.style.thickness, line.style.color);
    }
    let size = styles.text_size(TextSize::Meta);
    let y = rect.y + (rect.height - size * 1.25) / 2.0;
    let changed: usize = schema
        .tabs
        .iter()
        .flat_map(|tab| tab.pages)
        .map(|page| page_changed(values, hooks, page))
        .sum();
    let count = match changed {
        0 => "all defaults".to_owned(),
        1 => "1 changed from default".to_owned(),
        many => format!("{many} changed from default"),
    };
    list.text(
        mono(styles, &count, rect.x + FOOTER_PAD_X, y).with_color_f32(styles.ink(Ink::Muted)),
    );
    let tab = (!state.searching()).then(|| &schema.tabs[state.tab]);
    if let Some(note) = hooks.footer_note(tab) {
        let at = |x: f32| mono(styles, &note, x, y).with_color_f32(styles.ink(Ink::Dim));
        let width = list.measure_block(&at(0.0)).0;
        let x = (rect.right() - FOOTER_PAD_X - width).max(rect.x + FOOTER_PAD_X);
        list.text(at(x));
    }
}

/// The page list's column and the search field at its top. Returns whether
/// the search's text changed.
fn draw_search(
    state: &mut SettingsState,
    layout: &Layout,
    column: Rect,
    styles: &StyleResolver,
    ui: &mut UiContext,
) -> bool {
    ui.list().quad(
        column.x,
        column.y,
        column.width,
        column.height,
        styles.color(StyleKey::SideFill),
    );
    ui.list().quad(
        column.right() - 1.0,
        column.y,
        1.0,
        column.height,
        styles.color(StyleKey::PanelBorder),
    );
    ui.list().quad(
        column.right(),
        column.y,
        1.0,
        column.height,
        styles.color(StyleKey::PanelHighlight),
    );
    let id = state.search_id();
    ui.push();
    ui.translate(layout.search.x, layout.search.y);
    #[cfg(feature = "phosphor-icons")]
    let typed = ui.search_field(
        id,
        &mut state.query,
        "Search settings",
        Some(layout.search.width),
    );
    #[cfg(not(feature = "phosphor-icons"))]
    let typed = ui.text_input_with(
        id,
        &mut state.query,
        "Search settings",
        Some(layout.search.width),
        TextInputOptions::default(),
    );
    ui.pop();
    typed
}

/// The page list under the search field. Returns the page a click opened,
/// as `(tab, page)`.
fn draw_nav(
    state: &mut SettingsState,
    plan: &Plan,
    layout: &Layout,
    styles: &StyleResolver,
    input: &InputState,
    ui: &mut UiContext,
) -> Option<(usize, usize)> {
    let viewport = layout.nav_rows;
    let content = plan.nav.len() as f32 * (NAV_ROW_H + NAV_ROW_GAP);
    state.nav_scroll.content_size = [viewport.width, content];
    let view = ScrollView::new(viewport).vertical_only();
    let mut scroll_input = input.clone();
    let begun = view.begin(&mut state.nav_scroll, ui.list(), &mut scroll_input);
    let offset = state.nav_scroll.offset[1];
    let open = plan.open_nav(state);
    let inside = !scroll_input.mouse_consumed
        && begun
            .inner
            .contains(scroll_input.mouse_x, scroll_input.mouse_y);
    let mut picked = None;
    state.placed.nav.clear();
    for (index, row) in plan.nav.iter().enumerate() {
        let rect = layout.nav_row(index);
        let screen = Rect::new(rect.x, rect.y - offset, rect.width, rect.height);
        state.placed.nav.push(screen);
        let id = state.nav_id(index);
        let hovered = inside && screen.contains(scroll_input.mouse_x, scroll_input.mouse_y);
        let clicked = hovered && scroll_input.mouse_clicked;
        ui.with_draw_context(|cx| {
            cx.register_focus(id);
            if clicked {
                cx.focus.request(id);
            }
        });
        if clicked {
            picked = Some((row.tab, row.page));
        }
        if screen.bottom() < viewport.y || screen.y > viewport.bottom() {
            continue;
        }
        draw_nav_row(row, rect, Some(index) == open, hovered, ui.list(), styles);
        ui.with_draw_context(|cx| {
            if cx.focus.is_focused(id) {
                cx.draw_focus_ring(rect);
            }
        });
    }
    view.end(
        &mut state.nav_scroll,
        ui.list(),
        styles,
        &scroll_input,
        begun,
    );
    picked
}

/// What the page pane is drawn with.
struct PageFrame<'f> {
    list: &'f mut DrawList,
    input: &'f InputState,
    ui_state: &'f mut UiState,
    theme: &'f Theme,
    layer: Option<usize>,
}

/// What the page pane's rows asked for, applied once the frame is drawn.
#[derive(Default)]
struct PageOut<'a> {
    set: Vec<(&'a str, SettingValue)>,
    /// A reset key pressed: the setting's place and key.
    reset: Option<(usize, &'a str)>,
    restore: Option<&'a SettingsPage<'a>>,
    listen: Option<usize>,
    activated: Option<&'a str>,
    browse: Option<&'a str>,
    show_page: Option<String>,
    reveal: Option<u64>,
}

impl PageOut<'_> {
    /// What a custom frame asked for. The latest request wins; a tooltip it
    /// asked for goes in `tip`.
    fn take(&mut self, frame: CustomFrame, tip: &mut Option<Tip>) {
        self.show_page = frame.show_page.or(self.show_page.take());
        self.reveal = frame.reveal.or(self.reveal);
        if frame.tip.is_some() {
            *tip = frame.tip;
        }
    }
}

/// The page pane: the open page's rows, or a search's, scrolling.
#[allow(clippy::too_many_arguments)]
fn draw_page<'a>(
    state: &mut SettingsState,
    values: &SettingsValues,
    hooks: &mut dyn SettingsHooks,
    plan: &Plan<'a>,
    layout: &Layout,
    styles: &StyleResolver,
    frame: PageFrame,
) -> PageOut<'a> {
    let PageFrame {
        list,
        input,
        ui_state,
        theme,
        layer,
    } = frame;
    let mut out = PageOut::default();
    state.placed.settings.clear();
    state.placed.restore = None;
    state.placed.tip = None;
    let rect = layout.page;
    state.placed.page = Some(rect);
    if plan.searching && plan.nav.is_empty() {
        draw_nothing_found(state.query.trim(), rect, list, styles);
        return out;
    }
    let view = ScrollView::new(rect).vertical_only();
    let mut scroll_input = input.clone();
    let begun = view.begin(&mut state.scroll, list, &mut scroll_input);
    let inner = begun.inner;
    let offset = state.scroll.offset[1];
    // The page's widgets take the pointer only where the page shows.
    let page_input = if inner.contains(scroll_input.mouse_x, scroll_input.mouse_y) {
        scroll_input.clone()
    } else {
        spend_pointer(&scroll_input)
    };
    let mut pointer = page_input.clone();
    pointer.mouse_y += offset;
    let focused = ui_state.focus.focused();
    let focus_visible = ui_state.focus.focus_visible();
    let viewport = match ui_state.screen() {
        [width, height] if width > 0.0 && height > 0.0 => Rect::new(0.0, 0.0, width, height),
        _ => rect,
    };
    let query = state.query.trim().to_lowercase();
    let query = (!query.is_empty()).then_some(query.as_str());
    let (left, _, reset_x, right) = layout.columns();
    let shows = |row: &Row| {
        let visible = row.y + row.height >= offset && row.y <= offset + inner.height;
        let holds = row.stops.iter().any(|stop| Some(stop.id) == focused);
        let listens = matches!(row.item, Item::Setting(place, _) if state.listening == Some(place));
        visible || holds || listens
    };
    let placed: Vec<PlacedRow> = plan
        .rows
        .iter()
        .filter(|row| shows(row))
        .filter_map(|row| match row.item {
            Item::Custom(_, tag, id) => Some(PlacedRow {
                tag,
                id,
                top: inner.y + row.y,
                height: row.height,
            }),
            _ => None,
        })
        .collect();
    let custom_frame = |page: &'a SettingsPage<'a>| CustomFrame {
        page: page.id,
        query,
        left,
        right,
        input: &page_input,
        pointer: &pointer,
        rows: &placed,
        styles,
        show_page: None,
        reveal: None,
        offset,
        focused,
        focus_visible,
        viewport,
        tip: None,
    };
    let mut custom_pages: Vec<(&'a SettingsPage<'a>, u32)> = Vec::new();
    {
        let mut ui = UiContext::interactive(list, &page_input, ui_state, theme);
        if let Some(layer) = layer {
            ui = ui.on_layer(layer);
        }
        for row in plan.rows.iter().filter(|row| shows(row)) {
            let top = inner.y + row.y;
            match row.item {
                Item::Header(page) => {
                    let width = restore_width(ui.list(), styles);
                    let x = (right - width).max(left);
                    let key_y = top + (HEADER_H - RESTORE_H) / 2.0;
                    if restore_key(page, values, hooks).is_some() {
                        state.placed.restore = Some(Rect::new(x, key_y - offset, width, RESTORE_H));
                    }
                    if draw_header(
                        page,
                        values,
                        hooks,
                        state.restore_id(),
                        (left, right),
                        top,
                        styles,
                        &mut ui,
                    ) {
                        out.restore = Some(page);
                    }
                }
                Item::Matches(found) => {
                    let text = match found {
                        1 => format!("1 setting matches \u{201c}{}\u{201d}", state.query.trim()),
                        many => format!(
                            "{many} settings match \u{201c}{}\u{201d}",
                            state.query.trim()
                        ),
                    };
                    ui.list().text(
                        mono(styles, &text, left, top + PAGE_PAD_TOP + 4.0)
                            .with_color_f32(styles.ink(Ink::Muted)),
                    );
                }
                Item::Section(head) => {
                    head.draw((left, right), top, styles, &mut ui);
                }
                Item::Setting(place, setting) => {
                    let y = top + ROW_PAD_Y;
                    let (control_x, control_w) = layout.control_span(setting, ui.list(), styles);
                    let control =
                        Rect::new(control_x, y, control_w, control_height(setting, styles));
                    let key = match setting.has_value() && values.is_changed(setting.key) {
                        true => RESET_KEY,
                        false => 0.0,
                    };
                    let reset = Rect::new(reset_x, y + RESET_TOP - offset, key, key);
                    let on_screen =
                        |rect: Rect| Rect::new(rect.x, rect.y - offset, rect.width, rect.height);
                    let key = match setting.kind {
                        SettingKind::Path { kind, .. } => {
                            Some((kind, browse_rect(control, ui.list(), styles)))
                        }
                        _ => None,
                    };
                    let browse = key.map(|(_, key)| on_screen(key));
                    if let Some((kind, key)) = key
                        && hooks.unavailable(setting).is_none()
                    {
                        let can = hooks.can_browse(setting);
                        let hovered = key.contains(pointer.mouse_x, pointer.mouse_y);
                        let has_focus =
                            can && focus_visible && focused == Some(state.browse_id(place));
                        if hovered || has_focus {
                            let label = match (can, kind) {
                                (false, _) => NO_FILE_SYSTEM,
                                (true, PathKind::File) => CHOOSE_FILE,
                                (true, PathKind::Folder) => CHOOSE_FOLDER,
                            };
                            state.placed.tip = Some(Tip {
                                label: label.to_owned(),
                                anchor: on_screen(key),
                                viewport,
                            });
                        }
                    }
                    state.placed.settings.push(PlacedSetting {
                        key: setting.key.to_owned(),
                        control: on_screen(control),
                        reset,
                        browse,
                    });
                    let ids = RowIds {
                        field: state.field(place),
                        reset: state.reset_id(place),
                        browse: state.browse_id(place),
                        listening: state.listening == Some(place),
                    };
                    let row_rect = Rect::new(rect.x, top, rect.width, row.height);
                    match draw_setting(
                        setting, values, &*hooks, ids, layout, row_rect, control, query, styles,
                        &mut ui,
                    ) {
                        Some(Act::Set(value)) => out.set.push((setting.key, value)),
                        Some(Act::Reset) => out.reset = Some((place, setting.key)),
                        Some(Act::Listen) => out.listen = Some(place),
                        Some(Act::Activate) => out.activated = Some(setting.key),
                        Some(Act::Browse) => out.browse = Some(setting.key),
                        None => {}
                    }
                }
                Item::Custom(page, tag, id) => {
                    if !custom_pages.iter().any(|(_, seen)| *seen == tag) {
                        custom_pages.push((page, tag));
                    }
                    let placed_row = PlacedRow {
                        tag,
                        id,
                        top,
                        height: row.height,
                    };
                    let mut frame = custom_frame(page);
                    hooks.draw_custom(tag, &placed_row, &mut frame, &mut ui);
                    out.take(frame, &mut state.placed.tip);
                }
            }
        }
        for (page, tag) in custom_pages {
            let mut frame = custom_frame(page);
            hooks.finish_custom(tag, &mut frame, &mut ui);
            out.take(frame, &mut state.placed.tip);
        }
    }
    view.end(&mut state.scroll, list, styles, &scroll_input, begun);
    out
}

/// The Restore Defaults key's caption.
const RESTORE: &str = "Restore Defaults";

/// The Restore Defaults key's width: the design's, or wider where the theme's
/// text would not fit in it.
fn restore_width(list: &mut DrawList, styles: &StyleResolver) -> f32 {
    Button::new(RESTORE)
        .intrinsic_size(list, styles)
        .0
        .max(RESTORE_W)
}

/// The line naming the page, with the key that puts it back. Returns whether
/// the key was pressed.
#[allow(clippy::too_many_arguments)]
fn draw_header(
    page: &SettingsPage,
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
    restore_id: FocusId,
    (left, right): (f32, f32),
    top: f32,
    styles: &StyleResolver,
    ui: &mut UiContext,
) -> bool {
    ui.list().text(
        TextBlock::new(page.label, left, top + PAGE_PAD_TOP)
            .with_size(styles.text_size(TextSize::Menu))
            .with_weight(Weight::SEMIBOLD)
            .with_color_f32(styles.ink(Ink::Title)),
    );
    let Some(changed) = restore_key(page, values, hooks) else {
        return false;
    };
    let width = restore_width(ui.list(), styles);
    ui.push();
    ui.translate(
        (right - width).max(left),
        top + (HEADER_H - RESTORE_H) / 2.0,
    );
    let mut clicked = false;
    ui.enabled_scope(changed, |ui| {
        clicked = ui.button(
            Button::new(RESTORE)
                .tone(Tone::Ghost)
                .hollow(true)
                .enabled(changed)
                .focusable(restore_id),
            Some(width),
            Some(RESTORE_H),
        ) && changed;
    });
    ui.pop();
    clicked
}

/// Nothing matched: the pane says so where the settings would be.
fn draw_nothing_found(query: &str, rect: Rect, list: &mut DrawList, styles: &StyleResolver) {
    let text = format!("No settings match \u{201c}{query}\u{201d}");
    let size = styles.text_size(TextSize::Row);
    let y = rect.y + rect.height / 2.0;
    let at = |x: f32| {
        TextBlock::new(&text, x, y)
            .with_size(size)
            .with_color_f32(styles.ink(Ink::Dim))
    };
    let width = list.measure_block(&at(0.0)).0;
    list.text(
        TextBlock::new(
            "\u{2315}",
            rect.x + (rect.width - size) / 2.0,
            y - size * 2.0,
        )
        .with_size(size * 1.8)
        .with_color_f32(styles.ink(Ink::Empty)),
    );
    list.text(at(rect.x + (rect.width - width) / 2.0));
}

/// A setting row's ids, and whether its binding waits for a key.
#[derive(Clone, Copy)]
struct RowIds {
    field: FocusId,
    /// The reset key's: a gamepad steps onto it only while the plan has it
    /// as the row's [`reset`](Row::reset) stop.
    reset: FocusId,
    /// A path's browse key's.
    browse: FocusId,
    listening: bool,
}

/// What a setting's row asks for.
enum Act {
    Set(SettingValue),
    Reset,
    Listen,
    Activate,
    Browse,
}

/// A path's browse key: its "…" with Forge's 7 px either side, as tall as
/// the control and flush with its right edge.
fn browse_key() -> Button {
    Button::new("\u{2026}").pad_x(BROWSE_PAD_X)
}

/// Where a path's browse key sits in its `control`.
fn browse_rect(control: Rect, list: &mut DrawList, styles: &StyleResolver) -> Rect {
    let width = browse_key()
        .intrinsic_size(list, styles)
        .0
        .min(control.width);
    Rect::new(control.right() - width, control.y, width, control.height)
}

/// One setting's row: the changed dot, the label and the lines under it, the
/// control, and the reset key while it differs from its default.
#[allow(clippy::too_many_arguments)]
fn draw_setting(
    setting: &Setting,
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
    ids: RowIds,
    layout: &Layout,
    rect: Rect,
    control: Rect,
    query: Option<&str>,
    styles: &StyleResolver,
    ui: &mut UiContext,
) -> Option<Act> {
    let unavailable = hooks.unavailable(setting);
    let off = unavailable.is_some();
    let mut act = None;
    // An unavailable row is the same row at 0.45 of its alpha, deaf to
    // input; its inks stay its own (Forge's `opacity: 0.45`).
    ui.push();
    if off {
        ui.color_filter(1.0, 1.0, 1.0, UNAVAILABLE_ALPHA);
    }
    ui.inert_scope(off, |ui| {
        let reset = draw_setting_row(
            setting,
            values,
            unavailable,
            ids,
            layout,
            rect,
            query,
            styles,
            ui,
        );
        let control = draw_control(setting, values, hooks, ids, control, styles, ui);
        act = reset.or(control);
    });
    ui.pop();
    act.filter(|_| !off)
}

/// A setting row's own parts: the changed dot, the label (its match lit
/// while a search runs) and the lines under it, the rule along its foot and
/// the reset key. Returns [`Act::Reset`] when the key was pressed.
#[allow(clippy::too_many_arguments)]
fn draw_setting_row(
    setting: &Setting,
    values: &SettingsValues,
    unavailable: Option<&str>,
    ids: RowIds,
    layout: &Layout,
    rect: Rect,
    query: Option<&str>,
    styles: &StyleResolver,
    ui: &mut UiContext,
) -> Option<Act> {
    let (left, _, reset_x, right) = layout.columns();
    let changed = setting.has_value() && values.is_changed(setting.key);
    let width = layout.setting_label_width(setting, ui.list(), styles);
    let size = styles.text_size(TextSize::Row);
    let mut y = rect.y + ROW_PAD_Y + LABEL_TOP;
    if changed {
        let line = size * 1.25;
        let dot = Rect::new(left - DOT_OUT, y + (line - DOT) / 2.0, DOT, DOT);
        let radii = CornerRadii::uniform(DOT / 2.0);
        let glow = BoxShadow {
            blur: DOT_GLOW,
            color: styles.color(StyleKey::AccentGlow),
            ..BoxShadow::default()
        };
        let list = ui.list();
        list.box_shadow_outset(dot, radii, glow);
        list.rounded_rect(dot, DOT / 2.0, styles.color(StyleKey::AccentDirty));
    }
    let ink = if changed { Ink::Emph } else { Ink::Row };
    let mut label = TextBlock::new(setting.label, left, y)
        .with_size(size)
        .with_color_f32(styles.ink(ink))
        .with_max_width(width)
        .with_ellipsis();
    if let Some(range) = query.and_then(|query| matched(setting.label, query)) {
        label = label.with_style_ranges(vec![TextStyleRange {
            range,
            color: Some(styles.color(StyleKey::AccentMatch)),
            underline: Underline::None,
        }]);
    }
    ui.list().text(carved(label));
    y += size * 1.25;
    for (line, ink) in [
        (Some(setting.description), Ink::Muted),
        (unavailable, Ink::Caption),
    ] {
        let Some(line) = line.filter(|line| !line.is_empty()) else {
            continue;
        };
        y += LABEL_GAP;
        let block = description(styles, line, width, left, y).with_color_f32(styles.ink(ink));
        y += ui.list().measure_block(&block).1;
        ui.list().text(block);
    }
    ui.list().quad(
        left,
        rect.bottom() - 1.0,
        (right - left).max(0.0),
        1.0,
        styles.color(StyleKey::RowRule),
    );
    if !changed {
        return None;
    }
    ui.push();
    ui.translate(reset_x, rect.y + ROW_PAD_Y + RESET_TOP);
    let pressed = ui.button(
        Button::new("\u{21ba}")
            .tone(Tone::Ghost)
            .hollow(true)
            .focusable(ids.reset),
        Some(RESET_KEY),
        Some(RESET_KEY),
    );
    ui.pop();
    pressed.then_some(Act::Reset)
}

/// Where `query` (lowercase) first shows in `label`, ignoring case: the
/// bytes to light. `None` when it doesn't, or when lowercasing the label
/// moves its bytes (so the match can't be mapped back onto it).
fn matched(label: &str, query: &str) -> Option<std::ops::Range<usize>> {
    let lower = label.to_lowercase();
    if query.is_empty() || lower.len() != label.len() {
        return None;
    }
    let start = lower.find(query)?;
    let range = start..start + query.len();
    (label.is_char_boundary(range.start) && label.is_char_boundary(range.end)).then_some(range)
}

/// The control on the right of a setting's row.
fn draw_control(
    setting: &Setting,
    values: &SettingsValues,
    hooks: &dyn SettingsHooks,
    ids: RowIds,
    rect: Rect,
    styles: &StyleResolver,
    ui: &mut UiContext,
) -> Option<Act> {
    let id = ids.field;
    let at = |ui: &mut UiContext, x: f32| {
        ui.push();
        ui.translate(x, rect.y);
    };
    match setting.kind {
        SettingKind::Text {
            placeholder,
            mono,
            masked,
        } => {
            let mut text = values.text(setting.key).to_owned();
            at(ui, rect.x);
            let options = TextInputOptions {
                mono,
                mask: masked.then_some('•'),
                ..TextInputOptions::default()
            };
            let typed = ui.text_input_with(id, &mut text, placeholder, Some(rect.width), options);
            ui.pop();
            typed.then_some(Act::Set(SettingValue::Text(text)))
        }
        SettingKind::Path { placeholder, .. } => {
            let key = browse_rect(rect, ui.list(), styles);
            let field_w = (key.x - BROWSE_GAP - rect.x).max(0.0);
            let mut text = values.text(setting.key).to_owned();
            at(ui, rect.x);
            let options = TextInputOptions {
                mono: true,
                ..TextInputOptions::default()
            };
            let typed = ui.text_input_with(id, &mut text, placeholder, Some(field_w), options);
            ui.pop();
            at(ui, key.x);
            let browse = ui.button(
                browse_key()
                    .enabled(hooks.can_browse(setting))
                    .focusable(ids.browse),
                Some(key.width),
                Some(key.height),
            );
            ui.pop();
            if browse {
                Some(Act::Browse)
            } else {
                typed.then_some(Act::Set(SettingValue::Text(text)))
            }
        }
        SettingKind::Toggle => {
            let on = values.flag(setting.key);
            at(
                ui,
                (rect.right() - styles.scalar(StyleKey::SwitchWidth)).max(rect.x),
            );
            let now = ui.toggle_with(Toggle::new().focusable(id), on);
            ui.pop();
            (now != on).then_some(Act::Set(SettingValue::Flag(now)))
        }
        SettingKind::Number {
            min,
            max,
            step,
            decimals,
            unit,
        } => {
            let mut number = values.number(setting.key);
            let width = if unit.is_empty() {
                rect.width
            } else {
                (rect.width - UNIT_W).max(1.0)
            };
            at(ui, rect.x);
            let typed = ui.number_input(
                id,
                &mut number,
                min,
                max,
                step,
                usize::from(decimals),
                Some(width),
            );
            ui.pop();
            if !unit.is_empty() {
                let size = styles.text_size(TextSize::Meta);
                ui.list().text(
                    mono(
                        styles,
                        unit,
                        rect.x + width + UNIT_GAP,
                        rect.y + (rect.height - size * 1.25) / 2.0,
                    )
                    .with_color_f32(styles.ink(Ink::Dim)),
                );
            }
            typed.then_some(Act::Set(SettingValue::Number(number)))
        }
        SettingKind::Slider {
            min,
            max,
            decimals,
            unit,
        } => {
            let value = values.number(setting.key);
            let width = (rect.width - READOUT_W - READOUT_GAP).max(1.0);
            at(ui, rect.x);
            let now = ui.slider(id, value as f32, min as f32, max as f32, Some(width));
            ui.pop();
            let size = styles.text_size(TextSize::Meta);
            let text = format!("{:.*}{unit}", usize::from(decimals), now);
            let y = rect.y + (rect.height - size * 1.25) / 2.0;
            let readout = |x: f32| mono(styles, &text, x, y).with_color_f32(styles.ink(Ink::Value));
            let text_w = ui.list().measure_block(&readout(0.0)).0;
            ui.list().text(readout(rect.right() - text_w));
            (now != value as f32).then(|| Act::Set(SettingValue::Number(f64::from(now))))
        }
        SettingKind::Choice(options) => {
            let chosen = values.text(setting.key);
            let tabs: Vec<SpanTab> = options
                .iter()
                .map(|option| SpanTab::new(option.label))
                .collect();
            let active = options
                .iter()
                .position(|option| option.value == chosen)
                .unwrap_or(0);
            let picked = ui
                .with_draw_context(|cx| {
                    cx.register_focus(id);
                    let styles = cx.styles();
                    let picked =
                        SpanTabs::new(&tabs).draw(rect, active, cx.draw_list, &styles, cx.input);
                    if picked.is_some() {
                        cx.focus.request(id);
                    }
                    if cx.focus.is_focused(id) {
                        cx.draw_focus_ring(rect);
                    }
                    picked
                })
                .flatten();
            picked
                .and_then(|index| options.get(index))
                .map(|option| Act::Set(SettingValue::Text(option.value.to_owned())))
        }
        SettingKind::Dropdown(options) => {
            let labels: Vec<&str> = options.iter().map(|option| option.label).collect();
            let chosen = values.text(setting.key);
            let selected = options
                .iter()
                .position(|option| option.value == chosen)
                .unwrap_or(0);
            at(ui, rect.x);
            ui.dropdown(id, &labels, selected, Some(rect.width));
            ui.pop();
            // The list opens on its own layer; its pick comes back through
            // `SettingsView::picked`.
            None
        }
        SettingKind::DropdownFrom(tag) => {
            let options = hooks.options(tag);
            let labels: Vec<&str> = options.iter().map(|option| option.label).collect();
            let chosen = values.text(setting.key);
            let selected = options
                .iter()
                .position(|option| option.value == chosen)
                .unwrap_or(0);
            at(ui, rect.x);
            ui.dropdown(id, &labels, selected, Some(rect.width));
            ui.pop();
            None
        }
        SettingKind::Binding => {
            let label = match (ids.listening, values.binding(setting.key)) {
                (true, _) => LISTENING.to_owned(),
                (false, Some(binding)) => binding.label(),
                (false, None) => UNBOUND.to_owned(),
            };
            let tone = if ids.listening {
                Tone::Ghost
            } else {
                Tone::Default
            };
            at(ui, rect.x);
            let pressed = ui.button(
                Button::new(&label).tone(tone).focusable(id),
                Some(rect.width),
                Some(rect.height),
            );
            ui.pop();
            (pressed && !ids.listening).then_some(Act::Listen)
        }
        SettingKind::Action { caption } => {
            at(ui, rect.x);
            let pressed = ui.button(
                Button::new(caption).focusable(id),
                Some(rect.width),
                Some(rect.height),
            );
            ui.pop();
            pressed.then_some(Act::Activate)
        }
    }
}

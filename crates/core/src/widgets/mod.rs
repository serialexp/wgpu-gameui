//! UI widgets - buttons, text inputs, panels, etc.

mod alert_dialog;
mod app_shell;
mod asset_grid;
mod badge;
mod band;
mod banner;
mod bar_chart;
mod binding;
mod breadcrumb;
mod busy;
mod button;
mod chart;
mod chart_time;
mod checkbox;
mod choice_card;
mod color_picker;
mod combo_box;
mod confirm_dialog;
mod context_menu;
mod count_bubble;
#[cfg(test)]
mod covered_tests;
mod curve_editor;
mod data_grid;
mod doc_tabs;
mod dock_panel;
#[cfg(feature = "phosphor-icons")]
mod dock_stack;
mod drag;
mod drag_handle;
mod drag_list;
mod draw_list;
mod drop_zone;
mod dropdown;
mod empty_state;
mod field_label;
mod field_paragraphs;
#[cfg(feature = "phosphor-icons")]
mod file_dialog;
mod file_field;
mod filter_chip;
mod focus;
mod glyphs;
mod gradient_ramp;
mod group;
#[cfg(feature = "phosphor-icons")]
mod group_list;
mod hit_zone;
mod hud;
#[cfg(feature = "phosphor-icons")]
mod icon;
mod icon_key;
mod image;
mod inspector;
mod key_prompt;
mod line_chart;
mod list;
#[cfg(feature = "phosphor-icons")]
mod list_view;
mod material;
mod media;
mod menu_screens;
mod menubar;
mod meter;
mod modal;
mod number_input;
mod panel;
mod placeholder;
mod popover;
mod pressable;
mod progress_bar;
mod prompt_dialog;
mod property_group;
mod property_row;
mod radio;
mod row_heights;
mod scatter_plot;
mod scroll_view;
#[cfg(feature = "phosphor-icons")]
mod search_field;
mod separator;
mod settings;
mod sheet;
mod skeleton;
mod slider;
mod span_tabs;
mod splitter;
mod status_bar;
mod status_detail;
mod status_dot;
mod status_icon;
mod status_zones;
mod stroke;
mod table;
mod tabs;
mod tag_input;
mod text_history;
mod text_input;
#[cfg(all(test, feature = "bundled-font"))]
mod theme_font_tests;
#[cfg(test)]
mod theme_reach_tests;
#[cfg(feature = "phosphor-icons")]
mod thumb;
#[cfg(feature = "phosphor-icons")]
mod timeline;
mod title_bar;
mod toast;
mod toggle;
#[cfg(feature = "phosphor-icons")]
mod toolbar;
mod tooltip;
mod transform_gizmo;
mod tree;
mod vector_field;
mod view_gizmo;
mod viewport_overlays;
mod waffle;
mod well_chip;
mod window;

pub use alert_dialog::{ALERT_DIALOG_WIDTH, AlertDialog, AlertDialogState};
pub use app_shell::{
    AppShell, SHELL_DRAG_BOTTOM_SPLITTER, SHELL_DRAG_LEFT_SPLITTER, SHELL_DRAG_RIGHT_SPLITTER,
    ShellChromeOutput, ShellLayout,
};
#[cfg(feature = "phosphor-icons")]
pub use app_shell::{SHELL_DRAG_TOOLBAR_GRIP, SHELL_TOOLBAR_ID};
pub use asset_grid::{AssetGrid, AssetGridOutput};
pub use badge::{BADGE_COMPACT_HEIGHT, BADGE_HEIGHT, Badge, BadgeTone, keycap};
pub use band::toolbar_band;
pub use banner::{Banner, Severity};
pub use bar_chart::{Bar, BarChart, BarChartOutput, BarOverlay, BarSeries, BarTooltip, BarTrend};
pub use binding::{Binding, KeyCode, PadButton};
pub use breadcrumb::{Breadcrumb, Pager, PagerOutput};
pub use busy::{dots, skeleton, spinner};
pub use button::Button;
pub use chart::{CHART_HEIGHT, nice_max};
pub use checkbox::{CHECKBOX_CHECKED_ICON, CHECKBOX_ICON, Checkbox};
pub use choice_card::{ChoiceCard, ChoiceMark, ChoiceResponse};
pub use color_picker::{ColorPicker, ColorPickerOutput};
pub use combo_box::{
    ComboOutput, draw_list as draw_combo_list, draw_trigger as draw_combo_trigger,
};
pub use confirm_dialog::{
    CONFIRM_DIALOG_WIDTH, ConfirmChoice, ConfirmDialog, ConfirmDialogState, ConfirmOutcome,
};
pub use context_menu::{ContextMenu, ContextMenuState, place_context_menu};
pub use count_bubble::{COUNT_BUBBLE_HEIGHT, CountBubble};
pub use curve_editor::{CurveOutput, draw as draw_curve_editor};
pub use data_grid::{
    DATA_GRID_GUTTER_WIDTH, DATA_GRID_HEADER_HEIGHT, DATA_GRID_ROW_HEIGHT, DataGrid,
    DataGridOutput, DataGridState, GridCell, GridColumn, GridData, GridPick, GridSort,
    WIDTH_SAMPLE,
};
pub use doc_tabs::{DocTab, DocTabsOutput, draw as draw_doc_tabs};
pub use dock_panel::{DockPanel, DockPanelOutput, DockPanelState, DockSide, DockTab};
#[cfg(feature = "phosphor-icons")]
pub use dock_stack::{
    DockAction, DockSection, DockSectionOutput, DockStack, DockStackOutput, DockStackState,
};
pub use drag::{DragCapture, DragId};
pub use drag_handle::{DragHandle, DragHandleOutput};
pub use drag_list::{DRAG_ROW_HEIGHT, DragItem, DragList, DragListOutput, DragListState, DragMove};
#[cfg(feature = "phosphor-icons")]
pub use draw_list::IconMsdf;
pub(crate) use draw_list::{
    ANALYTIC_KIND_ARC, ANALYTIC_KIND_CHROME, ANALYTIC_KIND_SEGMENT, ANALYTIC_KIND_SHADOW,
    ANALYTIC_KIND_STRIPES,
};
pub use draw_list::{
    AnalyticInstance, ChromeInstance, CircleInstance, DebugScope, DrawList, IconDraw,
    NineSliceDraw, NineSliceId, Placed, PlacedLog, PrimCounts, RecordCounts, RecordSpan,
    StripeInstance, Stripes, Vertex,
};
pub(crate) use draw_list::{ListVersion, PaintCmd};
pub use drop_zone::{DROP_ZONE_SIZE, DropZone};
pub use dropdown::{Dropdown, DropdownId, DropdownOutput, DropdownState};
pub use empty_state::{EmptyGlyph, EmptyState};
pub use field_label::FieldLabel;
#[cfg(feature = "phosphor-icons")]
pub use file_dialog::{
    Clock, EntryThumb, FavouriteFolder, FileDialog, FileDialogEvent, FileDialogMode,
    FileDialogOutput, FileDialogState, FileEntry, FileKind, FilePlace, FileSource, FileView,
    Listing, SortBy, format_date, format_size,
};
pub use file_field::{FileField, FileFieldOutput, FileRef};
pub use filter_chip::FilterChip;
pub use focus::{FocusId, FocusState};
pub use gradient_ramp::{
    GradientStop, RampOutput, draw as draw_gradient_ramp, readout as gradient_ramp_readout,
    sample as sample_ramp,
};
pub use group::Group;
#[cfg(feature = "phosphor-icons")]
pub use group_list::{
    GROUP_DEPTH_INDENT, GROUP_HEADER_HEIGHT, GROUP_HEADER_MARK, GROUP_ITEM_HEIGHT,
    GROUP_LINE_HEIGHT, GROUP_MORE_HEIGHT, GroupHeader, GroupItem, GroupLayout, GroupLine,
    GroupList, GroupListOutput, GroupListState, GroupMenuRequest, GroupMore, GroupRow,
    GroupRowKind,
};
pub use hit_zone::{HitZone, HitZoneOutput};
pub use hud::{
    HudBar, HudBarId, HudBarOutput, HudChoice, HudItem, HudKey, HudOption, HudSelect, HudState,
    hud_glass,
};
#[cfg(feature = "phosphor-icons")]
pub use icon::Icon;
pub use icon_key::IconKey;
pub use image::{Image, ImageAlign, ImageFit};
pub use inspector::{
    INSPECTOR_MAX_BODY_HEIGHT, Inspector, InspectorOutput, InspectorSelection, InspectorState,
};
pub use key_prompt::KeyPrompt;
pub use line_chart::{
    LineChart, LineChartOutput, LineMarker, LineMarkerTooltip, LineSeries, LineTooltip,
};
pub use list::{List, ListItem, ListOutput, ListState, SelectionMode};
#[cfg(feature = "phosphor-icons")]
pub use list_view::{ListRow, ListView, ListViewOutput};
pub use scatter_plot::{
    SCATTER_HEIGHT, ScatterPlot, ScatterPlotOutput, ScatterPoint, ScatterTooltip,
};
// Used by `Thumb` and by tests outside `widgets`.
#[cfg(any(test, feature = "phosphor-icons"))]
pub(crate) use material::sheen_over;
pub use material::{Material, Tone, deep_well_ink, draw_deep_well};
pub use media::{
    MediaSource, Picture, PlayState, SPEEDS, Scrubber, ScrubberOutput, format_speed, format_time,
    next_speed, toggle as toggle_playback,
};
#[cfg(feature = "phosphor-icons")]
pub use media::{PlayButton, VideoPlayer, VideoPlayerOutput, VideoPlayerState};
pub use menu_screens::{MenuList, MenuListOutput, draw_scrim};
pub use menubar::{
    AccelPlatform, Accelerator, ActivatedItem, Key, MAX_MENU_DEPTH, Menu, MenuBar, MenuBarId,
    MenuBarOutput, MenuBarState, MenuDrawEnv, MenuItem, MenuItemId, MenuLayers, MenuTrigger,
    Modifiers, SubmenuSide, place_popup,
};
pub use meter::{
    BarSegment, INLINE_METER_HEIGHT, MINI_METER_WARN, MINI_METER_WIDTH, MeterFill, inline_meter,
    mini_meter, stacked_bar,
};
pub use modal::{MODAL_BACKDROP_BLUR, MODAL_WIDTH, Modal, ModalOutput, ModalState};
pub use number_input::{NumberInput, NumberOutput};
pub use panel::{Panel, label, label_at, label_centered_at, title, title_at};
pub use placeholder::Placeholder;
pub use popover::{
    POPOVER_CONTENT_TOP, POPOVER_PAD, POPOVER_TITLE_H, Popover, PopoverFrame, PopoverOutput,
    PopoverPlacement, PopoverSide, draw_frame as draw_popover_frame, measure_sheet_height,
    place_popover, popover_close_key,
};
pub use pressable::{PressState, Pressable};
pub use progress_bar::{
    INDETERMINATE_STEP, ProgressBar, ProgressFill, SLIM_HEIGHT, indeterminate_next_step,
    indeterminate_step,
};
pub use prompt_dialog::{PROMPT_DIALOG_WIDTH, PromptDialog, PromptDialogState, PromptOutcome};
pub use property_group::{
    PROPERTY_GROUP_HEADER_HEIGHT, PROPERTY_ROW_GAP, PropertyGroup, PropertyStack,
};
pub use property_row::{PROPERTY_ROW_HEIGHT, PropertyRow, PropertyRowOutput, PropertyScrub};
pub use radio::RadioGroup;
pub use row_heights::{Row, RowHeights, RowId, Ticket};
pub use scroll_view::{ScrollBegin, ScrollSmoothing, ScrollState, ScrollView};
#[cfg(feature = "phosphor-icons")]
pub use search_field::SearchField;
pub use separator::{Orientation, Separator};
pub use settings::{
    CustomFrame, CustomLayout, CustomPlan, CustomRow, CustomStop, FIELD_LABEL_W, PageBadge,
    PageBadgeTone, PathKind, PlacedRow, SETTINGS_WINDOW_MIN_SIZE, SETTINGS_WINDOW_SIZE, Setting,
    SettingDefault, SettingField, SettingKind, SettingList, SettingListAction, SettingListEditor,
    SettingListField, SettingListItem, SettingListPart, SettingListState, SettingOption,
    SettingSection, SettingStatus, SettingStatusTone, SettingValue, SettingsFrame, SettingsHooks,
    SettingsOutput, SettingsPage, SettingsSchema, SettingsSection, SettingsState, SettingsTab,
    SettingsValues, SettingsView, SettingsWindow, SettingsWindowState, StopArrows,
};
pub use sheet::{SHEET_BLUR, SHEET_WIDTH, Sheet, SheetAction, SheetAlign, SheetOutput, SheetSlot};
pub use skeleton::{SKELETON_LINE_H, Skeleton};
pub use slider::{Slider, SliderOutput};
pub use span_tabs::{SpanTab, SpanTabs};
pub use splitter::{SplitAxis, Splitter, SplitterOutput};
pub use status_bar::{StatusCell, draw as draw_status_bar, status_bar_height};
pub use status_detail::{
    DetailRow, DetailSpark, DetailTone, STATUS_DETAIL_WIDTH, StatusDetail, StatusSheet,
};
pub use status_dot::{STATUS_DOT_SIZE, Status, status_dot};
pub use status_icon::{STATUS_ICON_INLINE_SIZE, STATUS_ICON_SIZE, StatusIcon};
pub use status_zones::{
    StatusBarOutput, StatusPart, StatusToggle, StatusZone, ZoneAnchor, ZoneSide, ZonedStatusBar,
};
pub use stroke::{ArcInstance, Cap, Dash, Join, SegmentInstance, Stroke};
pub use table::{Align, ColumnWidth, Table, TableCell, TableColumn, TableOutput};
pub use tabs::{Tabs, TabsOutput};
pub use tag_input::{TagInput, TagOutput};
pub use text_input::{ClipboardGet, ClipboardSet, TextInput};
#[cfg(feature = "phosphor-icons")]
pub use thumb::{Thumb, hue_of, initials};
#[cfg(feature = "phosphor-icons")]
pub use timeline::{
    Interp, KeyRef, Keyframe, Marker, TIMELINE_DEFAULT_ZOOM, Timeline, TimelineEdit,
    TimelineOutput, TimelineState, Track, TrackId, timecode,
};
pub use title_bar::{
    CaptionKeys, FOCUS_LINE, FrameState, OWN_FRAME, RESIZE_BAND, ResizeEdge, TITLE_BAR_HEIGHT,
    TitleBar, TitleStrip, WindowControl, draw_focus_line, resize_edge_at,
};
pub use toast::{Corner, DEFAULT_TTL, Toast, ToastStack};
pub use toggle::Toggle;
#[cfg(feature = "phosphor-icons")]
pub use toolbar::{
    ToolDef, Toolbar, ToolbarEdge, ToolbarEvent, ToolbarId, ToolbarItem, ToolbarOutput,
    ToolbarState,
};
pub use tooltip::{HintState, TooltipContent, TooltipHint, TooltipLayer, TooltipSide};
pub use transform_gizmo::{
    GizmoCamera, GizmoHandle, GizmoMode, GizmoRay, GizmoValue, GizmoView, TransformEvent,
    TransformGizmo, TransformGizmoOutput, TransformGizmoState, TransformPhase, TransformSnap,
};
pub use tree::{TreeAction, TreeIcon, TreeId, TreeNode, TreeNodeOutput, TreeState};
pub use vector_field::{VectorField, VectorFieldOutput, VectorScrub};
pub use view_gizmo::{AxisDir, ViewGizmo, ViewGizmoOutput, ViewGizmoState, ViewRotation};
pub use viewport_overlays::{
    MarqueeMode, MeasureLine, SelectionMarquee, StatRow, StatValue, TransformReadout, ViewportStats,
};
pub use waffle::{
    WAFFLE_CELL, WAFFLE_LEGEND_ROW, Waffle, WaffleCategory, WaffleFill, WaffleOutput,
};
pub use well_chip::{WELL_CHIP_HEIGHT, WellChip, WellChipOutput, WellChipPart};
pub use window::{
    DEFAULT_WINDOW_MIN_SIZE, WINDOW_CLOSE_KEY_INSET, WINDOW_RESIZE_GRIP_SIZE, Window, WindowOutput,
    WindowState,
};

use crate::{
    AnimId, AnimSlot, AnimationState, Easing, InputState, StyleKey, StyleOverlay, StyleResolver,
    Theme,
};

/// Context for drawing UI elements.
///
/// Bundles the per-frame resources a widget needs: mutable draw list + focus
/// state, plus read-only theme, input, and screen dimensions. Callers construct
/// one per frame (or per layer dispatch) and pass it to every widget; Rust's
/// borrow checker tracks each field independently when they come from separate
/// originals, so `ctx.draw_list` and `ctx.focus` can be `.`-accessed freely.
///
/// When drawing into a modal/popup layer, set [`active_layer`](Self::active_layer)
/// to that layer's index so focus registration is automatically scoped.
pub struct DrawContext<'a> {
    /// Mutable draw list the widget emits geometry into.
    pub draw_list: &'a mut DrawList,
    /// Mutable focus/Tab-ring state for focusable widgets.
    pub focus: &'a mut FocusState,
    /// Read-only theme backing style resolution.
    pub theme: &'a Theme,
    /// Read-only per-frame input snapshot.
    pub input: &'a InputState,
    /// Screen width in pixels.
    pub screen_width: f32,
    /// Screen height in pixels.
    pub screen_height: f32,
    /// When drawing into a specific layer (modal/popup), set this to the
    /// layer index so [`register_focus`](Self::register_focus) automatically
    /// scopes the focusable to that layer's Tab ring, and
    /// [`interact`](Self::interact) hit-tests the widget as that layer's, above
    /// everything drawn on the layers below it.
    pub active_layer: Option<usize>,
    /// Optional scoped style overrides layered over [`theme`](Self::theme).
    /// `None` (the default) resolves every key straight from the theme; set via
    /// [`with_style`](Self::with_style) so a caller can recolor a subtree without
    /// cloning the theme. Widgets read styles through [`color`](Self::color) /
    /// [`scalar`](Self::scalar), which consult this first.
    pub style: Option<&'a StyleOverlay>,
    /// Optional caller-owned animation clock for smoothing hover/press color
    /// transitions. `None` (the default) makes every state change instant
    /// (byte-identical to the un-animated path); set via
    /// [`with_animations`](Self::with_animations). Widgets that take a stable id
    /// read eased values through [`animate_color`](Self::animate_color) /
    /// [`animate_scalar`](Self::animate_scalar).
    pub animations: Option<&'a mut AnimationState>,
    /// Optional caller-owned cursor-request accumulator. `None` (the default)
    /// makes [`request_cursor`](Self::request_cursor) a no-op; set via
    /// [`with_cursor`](Self::with_cursor) so hovered widgets can ask for an
    /// I-beam / hand / grab cursor. The application reads the resolved
    /// [`CursorIcon`](crate::CursorIcon) after the frame and applies it to its
    /// window.
    pub cursor: Option<&'a mut crate::CursorState>,
    /// Optional caller-owned [`HintState`] that [`tooltip`](Self::tooltip)
    /// leaves the frame's hint in. `None` (the default) shows no hints; set
    /// via [`with_hints`](Self::with_hints).
    pub hints: Option<&'a mut HintState>,
    /// Optional retained interaction scene. When attached, widgets with stable
    /// IDs register their local geometry here and receive topmost-first responses
    /// resolved against the previous completed frame.
    pub interactions: Option<&'a mut crate::InteractionScene>,
    /// Whether the widgets drawn through this context take input. `false`
    /// (set via [`with_enabled`](Self::with_enabled), as
    /// [`UiContext::enabled_scope`](crate::UiContext::enabled_scope) does)
    /// registers their hit regions disabled, so they neither react nor let
    /// the pointer through to what is under them, and leaves them out of
    /// the Tab ring. `true` by default.
    pub enabled: bool,
}

impl<'a> DrawContext<'a> {
    /// Create a new draw context with all required per-frame resources.
    pub fn new(
        draw_list: &'a mut DrawList,
        focus: &'a mut FocusState,
        theme: &'a Theme,
        input: &'a InputState,
        screen_width: f32,
        screen_height: f32,
    ) -> Self {
        Self {
            draw_list,
            focus,
            theme,
            input,
            screen_width,
            screen_height,
            active_layer: None,
            style: None,
            animations: None,
            cursor: None,
            hints: None,
            interactions: None,
            enabled: true,
        }
    }

    /// Layer `overlay` over the theme for this context: every [`color`](Self::color)
    /// / [`scalar`](Self::scalar) lookup consults the overlay first, so a caller
    /// can restyle the widgets drawn through this context without cloning the
    /// theme. Builder-style; chain after [`new`](Self::new).
    pub fn with_style(mut self, overlay: &'a StyleOverlay) -> Self {
        self.style = Some(overlay);
        self
    }

    /// Draw into overlay layer `layer`: sets [`active_layer`](Self::active_layer)
    /// so focusables join that layer's Tab ring. Builder-style; chain after
    /// [`new`](Self::new).
    pub fn with_layer(mut self, layer: usize) -> Self {
        self.active_layer = Some(layer);
        self
    }

    /// Draw into overlay layer `layer`, or the base list for `None`; see
    /// [`with_layer`](Self::with_layer). Builder-style; chain after
    /// [`new`](Self::new).
    pub fn with_active_layer(mut self, layer: Option<usize>) -> Self {
        self.active_layer = layer;
        self
    }

    /// Attach a caller-owned [`AnimationState`] so widgets that take a stable id
    /// ease their hover/press color changes instead of switching instantly.
    /// Builder-style; chain after [`new`](Self::new). The state must be
    /// [`tick`](AnimationState::tick)ed once per frame by the caller.
    pub fn with_animations(mut self, animations: &'a mut AnimationState) -> Self {
        self.animations = Some(animations);
        self
    }

    /// Attach a caller-owned [`CursorState`](crate::CursorState) so hovered
    /// widgets can request an OS cursor shape (I-beam over text, hand over
    /// buttons, grab over drag handles). Builder-style; chain after
    /// [`new`](Self::new). The caller [`begin_frame`](crate::CursorState::begin_frame)s
    /// it before drawing and applies [`resolve`](crate::CursorState::resolve)
    /// to its window afterwards.
    pub fn with_cursor(mut self, cursor: &'a mut crate::CursorState) -> Self {
        self.cursor = Some(cursor);
        self
    }

    /// Attach a caller-owned [`HintState`] so keys with a tooltip can ask for
    /// it. Builder-style; chain after [`new`](Self::new). The caller
    /// [`begin_frame`](HintState::begin_frame)s it before drawing and paints
    /// it with [`draw_into_layers`](HintState::draw_into_layers) afterwards.
    pub fn with_hints(mut self, hints: &'a mut HintState) -> Self {
        self.hints = Some(hints);
        self
    }

    /// Attach the retained interaction scene for this surface. Widgets that use
    /// [`interact`](Self::interact) then share their exact local allocation,
    /// active transform, clip, and layer ordering with hit testing.
    pub fn with_interactions(mut self, interactions: &'a mut crate::InteractionScene) -> Self {
        self.interactions = Some(interactions);
        self
    }

    /// Draw disabled (`false`) or enabled widgets; see
    /// [`enabled`](Self::enabled). Builder-style; chain after [`new`](Self::new).
    pub fn with_enabled(mut self, enabled: bool) -> Self {
        self.enabled = enabled;
        self
    }

    /// This context, reborrowed, reading `input` instead of its own. For
    /// content whose pointer lives in another space than the screen — rows
    /// drawn under a scroll offset hit-test against the pointer moved by
    /// that offset, since [`ScrollView`] translates the drawing but not the
    /// input.
    pub fn reborrow_with_input<'b>(&'b mut self, input: &'b InputState) -> DrawContext<'b> {
        DrawContext {
            draw_list: &mut *self.draw_list,
            focus: &mut *self.focus,
            theme: self.theme,
            input,
            screen_width: self.screen_width,
            screen_height: self.screen_height,
            active_layer: self.active_layer,
            style: self.style,
            animations: self.animations.as_deref_mut(),
            cursor: self.cursor.as_deref_mut(),
            hints: self.hints.as_deref_mut(),
            interactions: self.interactions.as_deref_mut(),
            enabled: self.enabled,
        }
    }

    /// Register a rectangular interactive allocation and return the response
    /// resolved from the same widget ID in the previous completed frame. The
    /// region is disabled when `enabled` is `false` or this context is.
    pub fn interact(
        &mut self,
        id: impl Into<crate::WidgetId>,
        rect: crate::layout::Rect,
        enabled: bool,
    ) -> crate::Response {
        let id = id.into();
        let transform = self.draw_list.current_transform();
        let clip = self.draw_list.current_clip();
        let layer = crate::sense::scene_layer(self.active_layer);
        match self.interactions.as_deref_mut() {
            Some(scene) => scene.register(
                id,
                crate::HitShape::Rect(rect),
                transform,
                clip,
                layer,
                enabled && self.enabled,
                crate::PointerPolicy::Target,
            ),
            None => crate::Response::idle(id, rect),
        }
    }

    /// Register `rect` (in this context's local space) as `id` and answer
    /// whether it is hovered, pressed or released this frame, the way
    /// [`Sensor::sense`](crate::Sensor::sense) does: from the scene when one is
    /// attached, honouring layer capture ([`InputState::mouse_consumed`]) and
    /// [`enabled`](Self::enabled). [`input`](Self::input) is taken to be in
    /// the same local space as `rect`, as every widget drawn through a context
    /// assumes. Use this rather than testing `input.mouse_x` by hand.
    pub fn sense(
        &mut self,
        id: impl Into<crate::WidgetId>,
        rect: crate::layout::Rect,
    ) -> crate::Response {
        self.sense_as(Some(id.into()), rect, true)
    }

    /// [`sense`](Self::sense) for an element with an enabled state of its
    /// own: it takes input only if it and the context are enabled. Disabled,
    /// it still keeps the pointer from what lies under it.
    pub fn sense_enabled(
        &mut self,
        id: impl Into<crate::WidgetId>,
        rect: crate::layout::Rect,
        enabled: bool,
    ) -> crate::Response {
        self.sense_as(Some(id.into()), rect, enabled)
    }

    /// [`sense_enabled`](Self::sense_enabled), for widgets that may have no
    /// stable id: those test the pointer themselves, in an
    /// [`area`](Self::area) of their own.
    pub(crate) fn sense_as(
        &mut self,
        id: Option<crate::WidgetId>,
        rect: crate::layout::Rect,
        enabled: bool,
    ) -> crate::Response {
        if id.is_none() && self.interactions.is_some() {
            return self.area(rect, |ctx| ctx.resolve_sense(None, rect, enabled));
        }
        self.resolve_sense(id, rect, enabled)
    }

    fn resolve_sense(
        &mut self,
        id: Option<crate::WidgetId>,
        rect: crate::layout::Rect,
        enabled: bool,
    ) -> crate::Response {
        let transform = self.draw_list.current_transform();
        let local = [self.input.mouse_x, self.input.mouse_y];
        crate::sense::resolve(
            self.interactions.as_deref_mut(),
            self.input,
            crate::sense::Pointer {
                local: Some(local),
                world: transform.transform_point(local),
            },
            crate::sense::Placement {
                transform,
                clip: self.draw_list.current_clip(),
                layer: crate::sense::scene_layer(self.active_layer),
            },
            id,
            rect,
            enabled && self.enabled,
        )
    }

    /// Draw a widget that tests the pointer itself, in `rect`: `draw` gets
    /// this context, with the pointer taken
    /// ([`InputState::mouse_consumed`]) while something drawn over the widget
    /// has it, so a click reaches only what is on top. The keyboard is left
    /// alone, and a press that began in the widget stays its own until let go.
    ///
    /// The other way round, the widget keeps the pointer from what was drawn
    /// under it. Everything `draw` senses or draws in an area of its own is
    /// part of the widget and never counts as covering it.
    ///
    /// Every widget of this crate that takes a context does this for itself;
    /// it is for ones an application writes, where [`sense`](Self::sense)
    /// doesn't fit. As with `sense`, the answer is from the frame before, so
    /// a widget takes no pointer input in the first frame it is drawn, and
    /// without a scene nothing is hidden from it.
    pub fn area<R>(
        &mut self,
        rect: crate::layout::Rect,
        draw: impl FnOnce(&mut DrawContext<'_>) -> R,
    ) -> R {
        self.area_as(
            crate::HitShape::Rect(rect),
            crate::PointerPolicy::Target,
            draw,
        )
    }

    /// [`area`](Self::area) in any shape. With
    /// [`PointerPolicy::PassThrough`](crate::PointerPolicy::PassThrough) what
    /// is drawn under it keeps the pointer.
    pub(crate) fn area_as<R>(
        &mut self,
        shape: crate::HitShape,
        policy: crate::PointerPolicy,
        draw: impl FnOnce(&mut DrawContext<'_>) -> R,
    ) -> R {
        let transform = self.draw_list.current_transform();
        let clip = self.draw_list.current_clip();
        let layer = crate::sense::scene_layer(self.active_layer);
        let pointer = transform.transform_point([self.input.mouse_x, self.input.mouse_y]);
        let Some(scene) = self.interactions.as_deref_mut() else {
            return draw(self);
        };
        let covered = scene.begin_area(shape, transform, clip, layer, policy, pointer);
        let out = if covered && !self.input.mouse_consumed {
            let input = self.input.without_pointer();
            draw(&mut self.reborrow_with_input(&input))
        } else {
            draw(self)
        };
        if let Some(scene) = self.interactions.as_deref_mut() {
            scene.end_area();
        }
        out
    }

    /// Whether this context has retained interaction dispatch attached.
    pub fn has_interactions(&self) -> bool {
        self.interactions.is_some()
    }

    /// Request an OS cursor shape for this frame on behalf of a hovered widget.
    /// No-op when no [`CursorState`](crate::CursorState) is attached (so the
    /// un-wired path is unaffected). Conflicts are arbitrated by
    /// [`CursorState::request`](crate::CursorState::request).
    pub fn request_cursor(&mut self, icon: crate::CursorIcon) {
        if let Some(cursor) = self.cursor.as_deref_mut() {
            cursor.request(icon);
        }
    }

    /// Show `hint` beside `rect` (in this context's local space) while the
    /// pointer rests on it, or while `id` has the focus from the keyboard or a
    /// gamepad. Call it after drawing what is in `rect`, enabled or not: a
    /// disabled key's hint is how a user learns what it is. A held button
    /// hides it, and so does anything drawn over the widget. No-op when no
    /// [`HintState`] is attached.
    pub fn tooltip(&mut self, rect: crate::layout::Rect, id: Option<FocusId>, hint: TooltipHint) {
        if self.hints.is_none() {
            return;
        }
        let transform = self.draw_list.current_transform();
        let clip = self.draw_list.current_clip();
        let shows = |x: f32, y: f32| clip.is_none_or(|clip| clip.contains(x, y));
        let pointed = self.area_as(
            crate::HitShape::Rect(rect),
            crate::PointerPolicy::PassThrough,
            |ctx| {
                let input = ctx.input;
                let [x, y] = transform.transform_point([input.mouse_x, input.mouse_y]);
                !input.mouse_down
                    && input.is_hovered(rect.x, rect.y, rect.width, rect.height)
                    && shows(x, y)
            },
        );
        let anchor = transform.transform_rect_aabb(rect);
        let focused = self.focus.focus_visible()
            && id.is_some_and(|id| self.focus.is_focused(id))
            && clip.is_none_or(|clip| clip.intersection(anchor).is_some());
        let cause = match (pointed, focused) {
            (true, _) => tooltip::HintCause::Pointer,
            (_, true) => tooltip::HintCause::Focus,
            _ => return,
        };
        if let Some(hints) = self.hints.as_deref_mut() {
            hints.request(hint, anchor, cause);
        }
    }

    /// Eased color to draw this frame for `(id, slot)` walking toward `target`,
    /// using the theme's [`AnimationDuration`](StyleKey::AnimationDuration) and a
    /// default ease-out curve. Returns `target` unchanged when no
    /// [`AnimationState`] is attached (so the un-animated path is byte-identical).
    ///
    /// Borrow note: this takes `&mut self`, so call it (and store the returned
    /// value) **before** taking `let list = &mut *ctx.draw_list` — never
    /// interleave it with a live mutable borrow of `draw_list`.
    pub fn animate_color(&mut self, id: AnimId, slot: AnimSlot, target: [f32; 4]) -> [f32; 4] {
        let duration = self.scalar(StyleKey::AnimationDuration);
        match self.animations.as_deref_mut() {
            Some(anim) => anim.animate_color(id, slot, target, duration, Easing::EaseOut),
            None => target,
        }
    }

    /// Scalar counterpart of [`animate_color`](Self::animate_color) (e.g. a hover
    /// overlay's alpha). Same borrow note applies.
    pub fn animate_scalar(&mut self, id: AnimId, slot: AnimSlot, target: f32) -> f32 {
        let duration = self.scalar(StyleKey::AnimationDuration);
        match self.animations.as_deref_mut() {
            Some(anim) => anim.animate_scalar(id, slot, target, duration, Easing::EaseOut),
            None => target,
        }
    }

    /// A [`StyleResolver`] bound to this context's theme + optional overlay — the
    /// single resolution path widgets read through.
    pub fn styles(&self) -> StyleResolver<'a> {
        StyleResolver::with_overlay_opt(self.theme, self.style)
    }

    /// Resolve a built-in color [`StyleKey`] (overlay → theme). Equivalent to the
    /// old direct `theme.<field>` read when no overlay is set.
    pub fn color(&self, key: StyleKey) -> [f32; 4] {
        self.styles().color(key)
    }

    /// Resolve a built-in scalar [`StyleKey`] (overlay → theme).
    pub fn scalar(&self, key: StyleKey) -> f32 {
        self.styles().scalar(key)
    }

    /// Resolve a color key, falling back to `default` when unset (for `Custom`
    /// keys).
    pub fn color_or(&self, key: StyleKey, default: [f32; 4]) -> [f32; 4] {
        self.styles().color_or(key, default)
    }

    /// Resolve a scalar key, falling back to `default` when unset (for `Custom`
    /// keys).
    pub fn scalar_or(&self, key: StyleKey, default: f32) -> f32 {
        self.styles().scalar_or(key, default)
    }

    /// Register `id` as focusable in the active layer (or base if no layer).
    /// Convenience that delegates to [`FocusState::register`] or
    /// [`FocusState::register_layer`] based on [`active_layer`](Self::active_layer).
    /// A disabled context registers nothing: Tab skips its widgets.
    pub fn register_focus(&mut self, id: FocusId) {
        if self.enabled {
            self.focus.register_in(id, self.active_layer);
        }
    }

    /// Draw the keyboard-focus ring around `rect`: a 2px rounded outline in
    /// [`Theme::focus_ring`]. Focusable widgets call this when they hold focus so
    /// every widget gets a consistent focus indicator from one place. Draws
    /// nothing unless focus is being moved from the keyboard
    /// ([`FocusState::focus_visible`]): a clicked widget shows no ring.
    pub fn draw_focus_ring(&mut self, rect: crate::layout::Rect) {
        if !self.focus.focus_visible() {
            return;
        }
        let radius = self.scalar(StyleKey::BorderRadius);
        let color = self.color(StyleKey::FocusRing);
        self.draw_list
            .rounded_rect_outline(rect, radius, 2.0, color);
    }

    /// Open a debug scope declaring the box this widget was allocated — see
    /// [`DrawList::push_debug_scope_rect`].
    ///
    /// Widgets call this with the `Rect` they were handed so the report can tell
    /// whether they stayed inside it. Applications never need to.
    pub fn push_debug_scope_rect(&mut self, name: impl Into<String>, rect: crate::layout::Rect) {
        self.draw_list.push_debug_scope_rect(name, rect);
    }

    /// Open a debug scope for a box that may stay empty — see
    /// [`DrawList::push_debug_region`].
    pub fn push_debug_region(&mut self, name: impl Into<String>, rect: crate::layout::Rect) {
        self.draw_list.push_debug_region(name, rect);
    }

    /// Open a debug scope for something that floats over what is there — see
    /// [`DrawList::push_debug_floating`].
    pub fn push_debug_floating(&mut self, name: impl Into<String>, rect: crate::layout::Rect) {
        self.draw_list.push_debug_floating(name, rect);
    }

    /// Close the innermost debug scope.
    pub fn pop_debug_scope(&mut self) {
        self.draw_list.pop_debug_scope();
    }
}

/// Build a widget scope name: the type name, plus the author-written label in
/// quotes when the widget has one (`Button "Save"`).
///
/// The type leads so names stay greppable and machine-splittable; the label is
/// what makes [`DebugReport::node`](crate::debug::DebugReport::node) — which is
/// first-match-wins — actually able to address one button out of thirty.
///
/// Only ever pass an author-written label (a title, a caption), never
/// content the user typed or a long message: scope names are not truncated.
pub(crate) fn scope_name(kind: &str, label: &str) -> String {
    if label.is_empty() {
        kind.to_string()
    } else {
        use std::fmt::Write;
        // Room for the space and quotes, so it is one allocation: a list
        // names every row it draws.
        let mut name = String::with_capacity(kind.len() + label.len() + 3);
        name.push_str(kind);
        let _ = write!(name, " {label:?}");
        name
    }
}

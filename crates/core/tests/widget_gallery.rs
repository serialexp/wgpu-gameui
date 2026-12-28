//! Headless offscreen render of all widgets → PNGs for visual inspection.
//!
//! Ignored by default (needs a GPU adapter). Run with:
//! ```
//! cargo test -p wgpu-gameui --test widget_gallery -- --ignored --nocapture
//! ```
//! Renders the gallery once per built-in theme, Overlay and Forge. Each
//! theme's images go under `test_output/widget_gallery/<theme>/`: one per
//! section (`<category>/<Component>.png`) and one per labeled cell
//! (`<category>/<Component>/<label>.png`). `test_output/widget_gallery/index.html`
//! browses them all, with a switch between the themes (or both side by side;
//! the T key flips).
//!
//! To render a theme preset, name the preset file:
//! ```
//! GAMEUI_PRESET=presets/aldermoor-hearth.toml \
//!     cargo test --features preset --test widget_gallery -- --ignored --nocapture
//! ```
//! That renders the preset and Forge, the template it re-skins, into
//! `test_output/widget_gallery-<file stem>/` instead.
//!
//! Layout is driven by [`Flow`] — a left-to-right, wrapping grid of labeled
//! cells. Each preview reserves a cell (which draws its label) and gets back a
//! content `Rect` to draw into, so adding a widget is one `flow.cell(...)` call
//! plus the widget's own draw call — no hand-placed coordinates.

use wgpu_gameui::debug::DebugReport;
use wgpu_gameui::layout::{Flow as LayoutFlow, HStack, LayoutNode, MainAlign, Rect};
use wgpu_gameui::{
    Accelerator, AssetGrid, Backdrop, Banner, BlurParams, Breadcrumb, Button, Checkbox,
    ColorEncoding, ColorPicker, ColumnWidth, ContextMenu, ContextMenuState, Corner, DocTab,
    DragCapture, DragHandle, DrawContext, DrawList, Dropdown, DropdownState, Easing, FocusState,
    GradientStop, Group, HintState, HitZone, Hsva, Image, ImageFit, InputState, InteractionScene,
    Key, LayerStack, List, ListItem, ListState, MeasureBuffer, MeasureConstraints, MeasuredChild,
    Menu, MenuBar, MenuBarState, MenuDrawEnv, MenuItem, NavInput, NumberInput, Pager, Popover,
    PopoverSide, PressState, Pressable, ProgressBar, ProgressFill, RadioGroup, ScrollState,
    ScrollView, SelectionMode, Separator, Severity, Slider, Splitter, Srgb, StatusCell, StyleKey,
    StyleOverlay, StyleResolver, Table, TableCell, TableColumn, Tabs, TextAlign, TextBlock,
    TextDirection, TextInput, TextSpan, Theme, Toast, ToastStack, Toggle, TooltipContent,
    TooltipLayer, TreeAction, TreeNode, TreeState, UiContext, UiRenderer, UiState, Underline,
    VectorField, VectorScrub, ease, lerp_color,
};
use wgpu_gameui::{
    AlertDialog, AlertDialogState, ConfirmDialog, ConfirmDialogState, Modal, ModalState,
    PromptDialog, PromptDialogState, Sheet, SheetAction,
};
use wgpu_gameui::{
    Align, DATA_GRID_GUTTER_WIDTH, DataGrid, DataGridState, GridCell, GridColumn, GridData,
    GridPick,
};
use wgpu_gameui::{
    AxisDir, GizmoCamera, GizmoHandle, GizmoMode, GizmoValue, GizmoView, HudBar, HudItem, HudKey,
    HudOption, HudSelect, HudState, MarqueeMode, MeasureLine, SelectionMarquee, StatRow,
    TransformGizmo, TransformGizmoState, TransformReadout, TransformSnap, ViewGizmo,
    ViewGizmoState, ViewRotation, ViewportStats,
};
use wgpu_gameui::{
    BADGE_HEIGHT, Badge, BadgeTone, Bar, BarChart, BarSegment, BarSeries, BarTooltip,
    COUNT_BUBBLE_HEIGHT, CountBubble, DROP_ZONE_SIZE, DropZone, EmptyState, FieldLabel, Ink,
    MINI_METER_WARN, MeterFill, Panel, Placeholder, STATUS_ICON_INLINE_SIZE, STATUS_ICON_SIZE,
    SpanTab, SpanTabs, Status, StatusIcon, StatusPart, StatusToggle, StatusZone, TagInput,
    TextSize, WELL_CHIP_HEIGHT, Waffle, WaffleCategory, WaffleFill, WellChip, WellChipPart,
    ZonedStatusBar, dots, draw_combo_trigger, draw_curve_editor, draw_doc_tabs, draw_gradient_ramp,
    draw_popover_frame, draw_status_bar, inline_meter, keycap, mini_meter, place_popover, skeleton,
    spinner, stacked_bar, status_bar_height, toolbar_band,
};
use wgpu_gameui::{
    BarOverlay, LineChart, LineSeries, SCATTER_HEIGHT, ScatterPlot, ScatterPoint, nice_max,
};
#[cfg(feature = "phosphor-icons")]
use wgpu_gameui::{Cap as StrokeCap, Stroke};
use wgpu_gameui::{
    Clock, FavouriteFolder, FileDialog, FileDialogMode, FileDialogState, FileEntry, FilePlace,
    FileSource, FileView, FilterChip, Listing,
};
use wgpu_gameui::{DRAG_ROW_HEIGHT, DragItem, DragList, DragListState};
use wgpu_gameui::{
    FileField, FileRef, Inspector, InspectorSelection, InspectorState,
    PROPERTY_GROUP_HEADER_HEIGHT, PROPERTY_ROW_GAP, PROPERTY_ROW_HEIGHT, PropertyGroup,
    PropertyRow, PropertyScrub, PropertyStack,
};
use wgpu_gameui::{Icon, PhosphorIcon};
#[cfg(feature = "phosphor-icons")]
use wgpu_gameui::{Interp, KeyRef, Keyframe, Marker, Timeline, TimelineState, Track};

/// Convenience: build a DrawContext for a single draw call in the gallery.
fn ctx<'a>(
    list: &'a mut DrawList,
    focus: &'a mut FocusState,
    theme: &'a Theme,
    input: &'a InputState,
) -> DrawContext<'a> {
    DrawContext::new(list, focus, theme, input, W as f32, 600.0)
}

/// A stage for a modal to cover, like the Forge dialogs card: a viewport-blue
/// ground, its name in the corner, and a card of content, so the backdrop's
/// dimming shows.
fn dialog_stage(list: &mut DrawList, s: &StyleResolver, r: Rect, name: &str) {
    list.paint_quad_background(
        r,
        wgpu_gameui::Background::LinearGradient {
            start: [0.17, 0.35, 0.4, 1.0],
            end: [0.05, 0.11, 0.14, 1.0],
            axis: wgpu_gameui::GradientAxis::Vertical,
        },
        wgpu_gameui::CornerRadii::uniform(2.0),
    );
    list.text(
        s.mono_block(
            name.to_uppercase(),
            r.x + 9.0,
            r.y + 7.0,
            TextSize::Caption,
            Ink::Glyph,
        )
        .with_color_f32([1.0, 1.0, 1.0, 0.45]),
    );
    let card = Rect::new(r.x + 12.0, r.y + 26.0, (r.width * 0.45).round(), 70.0);
    let body = Panel::new().padding(10.0).draw(card, list, s);
    Placeholder::text(3).draw(body, list, s);
}

/// A stand-in 3D scene for viewport overlays to float over, like the Forge
/// viewport card: a sky-to-floor gradient with a faint ground grid, so the
/// HUD glass reads against unknown pixels.
fn viewport_stage(list: &mut DrawList, r: Rect) {
    list.paint_quad_background(
        r,
        wgpu_gameui::Background::LinearGradient {
            start: [0.2, 0.27, 0.32, 1.0],
            end: [0.07, 0.09, 0.1, 1.0],
            axis: wgpu_gameui::GradientAxis::Vertical,
        },
        wgpu_gameui::CornerRadii::uniform(2.0),
    );
    let horizon = r.y + r.height * 0.45;
    let grid = [1.0, 1.0, 1.0, 0.05];
    let mut y = horizon;
    let mut step = 4.0;
    while y < r.bottom() {
        list.quad(r.x, y, r.width, 1.0, grid);
        y += step;
        step *= 1.45;
    }
    let cx = r.x + r.width * 0.5;
    list.push_clip(r);
    for i in -3..=3 {
        let x = cx + i as f32 * r.width * 0.16;
        list.line(
            [cx + i as f32 * r.width * 0.03, horizon],
            [x, r.bottom()],
            1.0,
            grid,
        );
    }
    list.pop_clip();
}

/// Shading modes for the HUD select previews.
const HUD_SHADING: &[HudOption<'static>] = &[
    HudOption::new("Lit").shortcut("Alt 1"),
    HudOption::new("Unlit").shortcut("Alt 2"),
    HudOption::new("Wireframe").shortcut("Alt 3"),
    HudOption::new("Lightmap density").short("Density"),
    HudOption::new("Path traced").disabled("Needs a ray-tracing GPU"),
];
/// Grid sizes for the HUD select previews.
const HUD_GRID: &[HudOption<'static>] = &[
    HudOption::new("0.25 m"),
    HudOption::new("1 m"),
    HudOption::new("4 m"),
];

/// The viewport HUD sections: bars over a stand-in scene, then the key,
/// separator and select on their own. Seeds one select's sheet open in
/// `hud`; the caller draws it on its layer after the base content.
fn hud_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
    hud: &mut HudState,
) {
    let s = StyleResolver::new(theme);

    flow.section(
        list,
        Category::Viewport,
        "HudBar",
        "over a scene, top + left rail",
    );
    {
        let r = flow.cell(list, "Viewport corner bars", 420.0, 200.0);
        viewport_stage(list, r);
        let top = [
            HudItem::Select(HudSelect::new(HUD_SHADING, 0).caption("View")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("#").on(true)),
            HudItem::Select(HudSelect::new(HUD_GRID, 1).caption("Grid")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("Snap")),
        ];
        let rail = [
            HudItem::Key(HudKey::new("Q").on(true)),
            HudItem::Key(HudKey::new("W")),
            HudItem::Key(HudKey::new("E")),
            HudItem::Key(HudKey::new("R")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("F")),
        ];
        let mut dctx = DrawContext::new(list, focus, theme, input, W as f32, 600.0);
        HudBar::new(1, &top).draw([r.x + 8.0, r.y + 8.0], hud, &mut dctx);
        let fps = [HudItem::Key(HudKey::new("62 fps").mono())];
        let bar = HudBar::new(3, &fps);
        let [w, _] = bar.size(dctx.draw_list, &s);
        bar.draw([r.right() - 8.0 - w, r.y + 8.0], hud, &mut dctx);
        HudBar::new(2, &rail)
            .vertical()
            .draw([r.x + 8.0, r.y + 44.0], hud, &mut dctx);
    }

    flow.section(
        list,
        Category::Viewport,
        "HudKey",
        "off / on / mono / disabled",
    );
    for (index, (label, key)) in [
        ("Off", HudKey::new("#")),
        ("On (latched)", HudKey::new("#").on(true)),
        ("Text", HudKey::new("Snap")),
        ("Text, on", HudKey::new("Snap").on(true)),
        ("Mono", HudKey::new("1.0 m").mono()),
        ("Disabled", HudKey::new("Bake").enabled(false)),
    ]
    .into_iter()
    .enumerate()
    {
        let items = [HudItem::Key(key)];
        let bar = HudBar::new(10 + index as u64, &items);
        let [w, h] = bar.size(list, &s);
        let r = flow.cell(list, label, w + 16.0, h + 16.0);
        viewport_stage(list, r);
        bar.draw(
            [r.x + 8.0, r.y + 8.0],
            hud,
            &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
        );
    }

    flow.section(list, Category::Viewport, "HudSep", "horizontal / vertical");
    {
        let keys = [
            HudItem::Key(HudKey::new("A")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("B")),
            HudItem::Separator,
            HudItem::Key(HudKey::new("C")),
        ];
        for (index, vertical) in [false, true].into_iter().enumerate() {
            let mut bar = HudBar::new(20 + index as u64, &keys);
            if vertical {
                bar = bar.vertical();
            }
            let [w, h] = bar.size(list, &s);
            let label = if vertical { "Vertical" } else { "Horizontal" };
            let r = flow.cell(list, label, w + 16.0, h + 16.0);
            viewport_stage(list, r);
            bar.draw(
                [r.x + 8.0, r.y + 8.0],
                hud,
                &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
            );
        }
    }

    flow.section(
        list,
        Category::Viewport,
        "HudSelect",
        "closed / caption / short / open",
    );
    for (index, (label, select)) in [
        ("Closed", HudSelect::new(HUD_SHADING, 0)),
        ("Caption", HudSelect::new(HUD_GRID, 1).caption("Grid")),
        ("Short label", HudSelect::new(HUD_SHADING, 3)),
        ("Open", HudSelect::new(HUD_SHADING, 2).caption("View")),
    ]
    .into_iter()
    .enumerate()
    {
        let items = [HudItem::Select(select)];
        let id = 30 + index as u64;
        let bar = HudBar::new(id, &items);
        let [w, h] = bar.size(list, &s);
        let open = label == "Open";
        let r = flow.cell(list, label, w.max(160.0) + 16.0, h + 16.0);
        viewport_stage(list, r);
        let origin = [r.x + 8.0, r.y + 8.0];
        if open {
            let key = Rect::new(origin[0] + 2.0, origin[1] + 2.0, w - 4.0, h - 4.0);
            hud.open_for_test(id, 0, &select, key);
            // The sheet floats on a layer drawn later; keep its footprint
            // inside the section.
            flow.reserve(h + 16.0 + 150.0);
        }
        bar.draw(
            origin,
            hud,
            &mut DrawContext::new(list, focus, theme, input, W as f32, 600.0),
        );
    }
}

/// The settings view's schema: two tabs, so the strip and the page list show.
mod gallery_settings {
    use wgpu_gameui::layout::Rect;
    use wgpu_gameui::{
        Binding, CustomFrame, CustomLayout, CustomPlan, CustomRow, CustomStop, DrawList, FocusId,
        Ink, KeyCode, PageBadge, PageBadgeTone, PlacedRow, Setting, SettingField, SettingList,
        SettingListEditor, SettingListItem, SettingListPart, SettingListState, SettingOption,
        SettingSection, SettingsHooks, SettingsPage, SettingsSchema, SettingsSection, SettingsTab,
        StyleKey, StyleResolver, TextBlock, TextInputOptions, TextSize, UiContext,
    };

    const QUALITY: &[SettingOption] = &[
        SettingOption::new("low", "Low"),
        SettingOption::new("medium", "Medium"),
        SettingOption::new("high", "High"),
    ];
    const MODES: &[SettingOption] = &[
        SettingOption::new("windowed", "Windowed"),
        SettingOption::new("borderless", "Borderless"),
        SettingOption::new("fullscreen", "Fullscreen"),
    ];
    const DISPLAY: &[Setting] = &[
        Setting::dropdown("mode", "Window mode", "borderless", MODES),
        Setting::toggle("vsync", "VSync", true).describe("Waits for the display; stops tearing"),
        Setting::number("fps", "Frame cap", 120.0, 30.0, 240.0, 10.0),
    ];
    const IMAGE: &[Setting] = &[
        Setting::slider("gamma", "Gamma", 2.2, 1.6, 2.8).decimals(1),
        Setting::choice("quality", "Texture quality", "medium", QUALITY),
    ];
    const VOLUME: &[Setting] = &[
        Setting::slider("master", "Master", 0.8, 0.0, 1.0).decimals(2),
        Setting::toggle("mute_unfocused", "Mute when unfocused", false),
    ];
    const SAVES: &[Setting] = &[Setting::toggle("cloud", "Cloud saves", true)
        .describe("Off: slots stay on this machine; the list is kept.")];
    const SAVE_FILES: &[Setting] = &[
        Setting::folder("save_dir", "Save folder", "~/saves"),
        Setting::file("import", "Import", "")
            .placeholder("/path/to/slot.sav")
            .accept(&["sav"]),
    ];
    /// The Saves page's own rows, drawn by [`Slots`].
    const SLOTS: u32 = 1;
    const MOVEMENT: &[Setting] = &[
        Setting::binding("jump", "Jump", Binding::Key(KeyCode::Space)),
        Setting::binding(
            "crouch",
            "Crouch",
            Binding::Char {
                c: 'c',
                ctrl: false,
                shift: false,
                alt: false,
            },
        ),
        Setting::action("reset", "Bindings", "Reset all"),
    ];
    const GAME: &[SettingsPage] = &[
        SettingsPage::new(
            "video",
            "Video",
            &[
                SettingsSection::new("Display", DISPLAY),
                SettingsSection::new("Image", IMAGE)
                    .describe("Applied from the next frame; no restart needed."),
            ],
        )
        .glyph("monitor"),
        SettingsPage::new("audio", "Audio", &[SettingsSection::new("Volume", VOLUME)])
            .glyph("speaker-high"),
        // A bare row and two paths, then the app's list: sections and
        // custom rows at once.
        SettingsPage::new(
            "saves",
            "Saves",
            &[
                SettingsSection::new("", SAVES),
                SettingsSection::new("Files", SAVE_FILES),
            ],
        )
        .custom_rows(SLOTS)
        .glyph("floppy-disk"),
    ];
    const INPUT: &[SettingsPage] = &[SettingsPage::new(
        "keys",
        "Keys",
        &[SettingsSection::new("Movement", MOVEMENT)],
    )
    .glyph("keyboard")];
    pub(super) const SCHEMA: SettingsSchema = SettingsSchema::new(&[
        SettingsTab::new("game", "Game", GAME),
        SettingsTab::new("input", "Input", INPUT),
    ]);

    /// Hooks that flag the Audio page, so a page's own badge shows; lock
    /// the (changed) VSync, so an unavailable row shows; and hide the frame
    /// cap.
    pub(super) struct Flagged;

    impl SettingsHooks for Flagged {
        fn page_badge(&self, page: &SettingsPage) -> Option<PageBadge> {
            (page.id == "audio").then(|| PageBadge::new("no device", PageBadgeTone::Danger))
        }

        fn unavailable(&self, setting: &Setting) -> Option<&str> {
            (setting.key == "vsync").then_some("Set by the benchmark preset")
        }

        fn hidden(&self, setting: &Setting) -> bool {
            setting.key == "fps"
        }
    }

    const NEW_SLOT: FocusId = 0x5107;
    const SLOT_NAMES: [&str; 2] = ["Chapter 4 · 12 h 40 min", "Chapter 1 · 38 min"];
    const SLOT_H: f32 = 28.0;

    /// The head of the Saves page's list.
    fn slots_head() -> SettingSection<'static> {
        SettingSection::new("Slots")
            .count(SLOT_NAMES.len())
            .action("New Slot", NEW_SLOT)
            .describe("Loaded top to bottom; the first that opens wins.")
    }

    /// Hooks that draw the Saves page's slots after its settings, and say
    /// whether a file system is there to browse.
    pub(super) struct Slots {
        pub(super) files: bool,
    }

    impl SettingsHooks for Slots {
        fn can_browse(&self, _setting: &Setting) -> bool {
            self.files
        }

        fn plan_custom(
            &mut self,
            _tag: u32,
            query: Option<&str>,
            layout: &CustomLayout,
            list: &mut DrawList,
        ) -> CustomPlan {
            if query.is_some() {
                return CustomPlan::default();
            }
            let width = layout.right - layout.left;
            let head = CustomRow {
                id: 0,
                height: slots_head().height(width, list, layout.styles),
                stops: vec![CustomStop::new(NEW_SLOT)],
            };
            let slots = (1..=SLOT_NAMES.len() as u64).map(|id| CustomRow {
                id,
                height: SLOT_H,
                stops: Vec::new(),
            });
            CustomPlan {
                rows: std::iter::once(head).chain(slots).collect(),
                count: 0,
            }
        }

        fn draw_custom(
            &mut self,
            _tag: u32,
            row: &PlacedRow,
            frame: &mut CustomFrame,
            ui: &mut UiContext,
        ) {
            let (left, right) = (frame.left, frame.right);
            match row.id {
                0 => {
                    slots_head().draw((left, right), row.top, frame.styles, ui);
                }
                id => {
                    let name = SLOT_NAMES[id as usize - 1];
                    let text = frame.styles.theme().text(name, left, row.top + 8.0);
                    let rule = frame.styles.color(StyleKey::RowRule);
                    let list = ui.list();
                    list.text(text);
                    list.quad(left, row.top + row.height - 1.0, right - left, 1.0, rule);
                }
            }
        }
    }

    /// The SettingList cases' own schema: a Network tab whose Servers and
    /// Rules pages the app draws.
    const SERVERS: u32 = 2;
    const RULES: u32 = 3;
    const NETWORK: &[SettingsPage] = &[
        SettingsPage::custom("servers", "Servers", SERVERS).glyph("hard-drives"),
        SettingsPage::custom("rules", "Rules", RULES).glyph("funnel"),
    ];
    pub(super) const LIST_SCHEMA: SettingsSchema =
        SettingsSchema::new(&[SettingsTab::new("network", "Network", NETWORK)]);

    const ADD_ITEM: FocusId = 0xADD;
    /// The focus id of an editor's field `i` is `FIELD + i`.
    const FIELD: FocusId = 0xF1E1D;
    /// The gap between a summary's name and its detail, as Forge's.
    const SUMMARY_GAP: f32 = 3.0;

    /// One item of a [`Listed`] page: its name, the mono line under it,
    /// and whether it is on (`None`: it can't be switched).
    pub(super) struct Entry {
        pub(super) key: u64,
        pub(super) name: &'static str,
        pub(super) detail: &'static str,
        pub(super) on: Option<bool>,
    }

    /// An editor's field: its label, value, hint and error.
    pub(super) struct Field {
        pub(super) label: &'static str,
        pub(super) value: &'static str,
        pub(super) hint: Option<&'static str>,
        pub(super) error: Option<&'static str>,
    }

    /// Hooks that draw a [`SettingList`] under a section head, the shape of
    /// cross-notifier's Servers and Rules pages.
    pub(super) struct Listed {
        pub(super) list: SettingList,
        pub(super) state: SettingListState,
        pub(super) head: SettingSection<'static>,
        pub(super) entries: Vec<Entry>,
        pub(super) editing: Option<u64>,
        pub(super) title: &'static str,
        pub(super) remove: &'static str,
        pub(super) fields: Vec<Field>,
        /// Where each summary was drawn last frame, by key.
        pub(super) summaries: Vec<(u64, Rect)>,
    }

    impl Listed {
        fn setting_field(field: &Field) -> SettingField<'_> {
            let mut out = SettingField::new(field.label);
            if let Some(hint) = field.hint {
                out = out.hint(hint);
            }
            if let Some(error) = field.error {
                out = out.error(error);
            }
            out
        }

        fn name(styles: &StyleResolver, text: &str, x: f32, y: f32) -> TextBlock {
            styles.theme().text(text, x, y)
        }

        fn detail(styles: &StyleResolver, text: &str, x: f32, y: f32) -> TextBlock {
            styles.mono_block(text, x, y, TextSize::Meta, Ink::Caption)
        }
    }

    impl SettingsHooks for Listed {
        fn plan_custom(
            &mut self,
            _tag: u32,
            _query: Option<&str>,
            layout: &CustomLayout,
            list: &mut DrawList,
        ) -> CustomPlan {
            let styles = layout.styles;
            let edges = (layout.left, layout.right);
            let width = edges.1 - edges.0;
            let head = CustomRow {
                id: 0,
                height: self.head.height(width, list, styles),
                stops: vec![CustomStop::new(ADD_ITEM)],
            };
            let summary_h = list.measure_block(&Self::name(styles, "A", 0.0, 0.0)).1
                + SUMMARY_GAP
                + list.measure_block(&Self::detail(styles, "A", 0.0, 0.0)).1;
            let control_h = styles.scalar(StyleKey::InputHeight);
            let field_w = SettingList::field_width(edges, styles);
            let items: Vec<SettingListItem> = self
                .entries
                .iter()
                .map(|entry| {
                    let mut item = SettingListItem::new(entry.key, summary_h);
                    if let Some(on) = entry.on {
                        item = item.on(on);
                    }
                    if self.editing != Some(entry.key) {
                        return item;
                    }
                    let editor = self.fields.iter().enumerate().fold(
                        SettingListEditor::new()
                            .title(self.title)
                            .remove_label(self.remove),
                        |editor, (i, field)| {
                            let height =
                                Self::setting_field(field).height(field_w, control_h, list, styles);
                            editor.field(height, vec![CustomStop::new(FIELD + i as FocusId)])
                        },
                    );
                    item.editing(editor)
                })
                .collect();
            let rows = self.list.plan(&items, &mut self.state, list, styles);
            CustomPlan {
                count: items.len(),
                rows: std::iter::once(head).chain(rows).collect(),
            }
        }

        fn draw_custom(
            &mut self,
            _tag: u32,
            row: &PlacedRow,
            frame: &mut CustomFrame,
            ui: &mut UiContext,
        ) {
            let styles = frame.styles;
            if row.id == 0 {
                self.head
                    .draw((frame.left, frame.right), row.top, styles, ui);
                return;
            }
            let (entries, fields, summaries) = (&self.entries, &self.fields, &mut self.summaries);
            let list = self.list;
            list.draw(row, &mut self.state, frame, ui, |part, ui| match part {
                SettingListPart::Summary { key, rect, .. } => {
                    summaries.retain(|(each, _)| *each != key);
                    summaries.push((key, rect));
                    let Some(entry) = entries.iter().find(|entry| entry.key == key) else {
                        return;
                    };
                    let list = ui.list();
                    let name = Self::name(styles, entry.name, rect.x, rect.y)
                        .with_max_width(rect.width)
                        .with_ellipsis();
                    let below = rect.y + list.measure_block(&name).1 + SUMMARY_GAP;
                    list.text(name);
                    list.text(
                        Self::detail(styles, entry.detail, rect.x, below)
                            .with_max_width(rect.width)
                            .with_ellipsis(),
                    );
                }
                SettingListPart::Field {
                    field, edges, top, ..
                } => {
                    let Some(spec) = fields.get(field) else {
                        return;
                    };
                    let setting = Self::setting_field(spec);
                    let control_h = styles.scalar(StyleKey::InputHeight);
                    let control = setting.draw(edges, top, control_h, ui.list(), styles);
                    ui.push();
                    ui.translate(control.x, control.y);
                    let mut text = spec.value.to_owned();
                    let options = TextInputOptions {
                        mono: true,
                        invalid: setting.invalid(),
                        ..TextInputOptions::default()
                    };
                    let _ = ui.text_input_with(
                        FIELD + field as FocusId,
                        &mut text,
                        "",
                        Some(control.width),
                        options,
                    );
                    ui.pop();
                }
            });
        }

        fn finish_custom(&mut self, _tag: u32, frame: &mut CustomFrame, ui: &mut UiContext) {
            let _ = self.list.finish(&mut self.state, frame, ui);
        }
    }
}

/// The settings view in its states, and the window that hosts it over a
/// screen.
///
/// Returns the states of the cases whose browse key is hovered, for their
/// tooltips to paint on a layer after the base pass, as a host's would.
#[must_use]
fn settings_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    theme: &Theme,
) -> Vec<wgpu_gameui::SettingsState> {
    use gallery_settings::SCHEMA;
    use wgpu_gameui::{
        KeyboardNav, SettingSection, SettingsFrame, SettingsState, SettingsValues, SettingsView,
        SettingsWindow, SettingsWindowState, UiContext,
    };

    // Two settings off their defaults, so the dots, reset keys, live Restore
    // Defaults key and footer count show.
    let values = || {
        let mut values = SettingsValues::new(SCHEMA);
        values.set("vsync", false.into());
        values.set("quality", "high".into());
        values.set("save_dir", "~/Games/saves".into());
        values
    };
    let frame_input = |ui_state: &mut UiState, input: &mut InputState| {
        ui_state.set_screen(W as f32, 600.0);
        ui_state.begin_frame(input, theme, 0.0, &KeyboardNav);
    };

    flow.section(
        list,
        Category::Settings,
        "SettingsView",
        "tabs, page list and search over one schema",
    );
    // Forge's SettingsPanel, drawn from its SettingRows.
    flow.claim("settings/SettingsPanel");
    flow.claim("settings/SettingRow");
    type Setup = fn(&mut SettingsState);
    /// Which hooks a case draws with.
    #[derive(Clone, Copy, PartialEq)]
    enum Hooks {
        None,
        /// Flags a page, locks a row, hides another, and narrows the list.
        Flagged,
        /// Draws the Saves page's slots.
        Slots,
    }
    let cases: [(&str, Setup, Hooks); 5] = [
        ("Video page · two changed", |_| {}, Hooks::None),
        (
            "Search \"mute\" across tabs",
            |state| state.show_search("mute"),
            Hooks::None,
        ),
        (
            "Input tab",
            |state| {
                state.show_page(&SCHEMA, "keys");
            },
            Hooks::None,
        ),
        (
            "Flagged page, locked row, hidden cap · 150 list",
            |_| {},
            Hooks::Flagged,
        ),
        (
            "Saves: a row, two paths, then the app's slots",
            |state| {
                state.show_page(&SCHEMA, "saves");
            },
            Hooks::Slots,
        ),
    ];
    for (label, setup, which) in cases {
        let r = flow.cell(list, label, 560.0, 340.0);
        let mut values = values();
        let mut state = SettingsState::new();
        setup(&mut state);
        let mut ui_state = UiState::new();
        let mut input = InputState::default();
        frame_input(&mut ui_state, &mut input);
        let frame = SettingsFrame::new(list, &input, &mut ui_state, theme);
        let mut flagged = gallery_settings::Flagged;
        let mut slots = gallery_settings::Slots { files: true };
        let view = SettingsView::new(SCHEMA);
        let mut view = match which {
            Hooks::None => view,
            Hooks::Flagged => view.hooks(&mut flagged).nav_width(150.0),
            Hooks::Slots => view.hooks(&mut slots),
        };
        let out = view.draw(r, &mut values, &mut state, frame);
        assert!(out.changed.is_empty(), "an idle view writes nothing");
        ui_state.end_frame(&[]);
    }

    // The Saves page with the pointer on the Save folder's browse key: a
    // first frame on a scratch list places the key, the second hovers it.
    // Without a file system the key is off but still says why.
    let mut tips = Vec::new();
    for (label, files) in [
        ("Saves · browse key hovered", true),
        ("Saves · no file system, key hovered", false),
    ] {
        let r = flow.cell(list, label, 560.0, 340.0);
        let mut values = values();
        let mut state = SettingsState::new();
        state.show_page(&SCHEMA, "saves");
        let mut slots = gallery_settings::Slots { files };
        let mut ui_state = UiState::new();
        let mut scratch = DrawList::new();
        let mut input = InputState::default();
        // A screen as tall as the page, so the tooltip isn't kept above
        // a cell far down the gallery.
        ui_state.set_screen(W as f32, 100_000.0);
        ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
        let frame = SettingsFrame::new(&mut scratch, &input, &mut ui_state, theme);
        SettingsView::new(SCHEMA)
            .hooks(&mut slots)
            .draw(r, &mut values, &mut state, frame);
        ui_state.end_frame(&[]);
        let key = state
            .browse_rect("save_dir")
            .expect("the Save folder's browse key");
        let mut input = InputState {
            mouse_x: key.x + key.width * 0.5,
            mouse_y: key.y + key.height * 0.5,
            ..InputState::default()
        };
        ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
        let frame = SettingsFrame::new(list, &input, &mut ui_state, theme);
        SettingsView::new(SCHEMA)
            .hooks(&mut slots)
            .draw(r, &mut values, &mut state, frame);
        ui_state.end_frame(&[]);
        tips.push(state);
    }

    flow.section(
        list,
        Category::Settings,
        "SettingsWindow",
        "the view in a movable window over a scrim",
    );
    let r = flow.cell(list, "Open over a screen", 760.0, 580.0);
    dialog_stage(list, &StyleResolver::new(theme), r, "Game");
    let mut values = values();
    let mut state = SettingsWindowState::new();
    state.open();
    let mut ui_state = UiState::new();
    let mut input = InputState::default();
    frame_input(&mut ui_state, &mut input);
    let frame = SettingsFrame::new(list, &input, &mut ui_state, theme);
    let out = SettingsWindow::new(SCHEMA, "Settings").draw(r, &mut values, &mut state, frame);
    assert!(!out.close, "an idle window stays open");
    ui_state.end_frame(&[]);

    flow.section(
        list,
        Category::Settings,
        "SettingSection",
        "a section's head: title, count, key and sentence",
    );
    let styles = StyleResolver::new(theme);
    let heads = [
        ("Title", SettingSection::new("Display")),
        (
            "Count and key",
            SettingSection::new("Notification servers")
                .count(2)
                .action("Add Server", 1),
        ),
        (
            "Sentence",
            SettingSection::new("Calendar feeds from servers")
                .count(2)
                .describe("Pushed by the Work server. Change them in the server's config."),
        ),
        (
            "Long title",
            SettingSection::new("A title far longer than the strip has room for")
                .count(12)
                .action("Add Rule", 2),
        ),
    ];
    for (label, head) in heads {
        let width = 300.0;
        let height = head.height(width, list, &styles);
        let r = flow.cell(list, label, width + 24.0, height + 20.0);
        let mut ui_state = UiState::new();
        let mut input = InputState::default();
        frame_input(&mut ui_state, &mut input);
        let mut ui = UiContext::interactive(list, &input, &mut ui_state, theme);
        head.draw(
            (r.x + 12.0, r.x + 12.0 + width),
            r.y + 4.0,
            &styles,
            &mut ui,
        );
        drop(ui);
        ui_state.end_frame(&[]);
    }

    flow.section(
        list,
        Category::Settings,
        "SettingStatus",
        "a status line: dot, mono word in the tone's ink, wrapped detail",
    );
    use wgpu_gameui::{SettingStatus, SettingStatusTone};
    let lines = [
        (
            "Ok",
            SettingStatus::new(SettingStatusTone::Ok).label("connected"),
        ),
        (
            "Waiting",
            SettingStatus::new(SettingStatusTone::Waiting)
                .label("connecting")
                .detail("Second try in 4 s."),
        ),
        (
            "Running",
            SettingStatus::new(SettingStatusTone::Running)
                .label("testing")
                .detail("wss://notify.example.com/ws"),
        ),
        (
            "Error, wrapping",
            SettingStatus::new(SettingStatusTone::Error)
                .label("down")
                .detail("Connection refused by notify.example.com:9876. Retrying every 30 s."),
        ),
        (
            "Off",
            SettingStatus::new(SettingStatusTone::Off)
                .label("not saved")
                .detail("Connects when you press Done."),
        ),
        (
            "Idle, no word",
            SettingStatus::new(SettingStatusTone::Idle).detail("Not checked yet."),
        ),
    ];
    for (label, status) in lines {
        let width = 260.0;
        let height = status.height(width, list, &styles);
        let r = flow.cell(list, label, width + 24.0, height + 20.0);
        status.draw((r.x + 12.0, r.x + 12.0 + width), r.y + 4.0, list, &styles);
    }

    flow.section(
        list,
        Category::Settings,
        "SettingField",
        "an editor's field: carved label, the control, a hint or the errors under it",
    );
    use wgpu_gameui::{SettingField, StyleKey, TextInputOptions};
    let fields = [
        (
            "Hint",
            SettingField::new("Address").hint("ws:// or wss://, with the port."),
            "wss://notify.example.com/ws",
        ),
        (
            "Errors replace the hint",
            SettingField::new("Address")
                .hint("ws:// or wss://, with the port.")
                .error("Needs ws:// or wss:// in front.")
                .error("The port has to be 1 to 65535."),
            "notify.example.com:99999",
        ),
        (
            "Long label",
            SettingField::new("Shared secret for the server"),
            "",
        ),
    ];
    let control_h = styles.scalar(StyleKey::InputHeight);
    for (index, (label, field, text)) in fields.into_iter().enumerate() {
        let width = 340.0;
        let height = field.height(width, control_h, list, &styles);
        let r = flow.cell(list, label, width + 24.0, height + 20.0);
        let control = field.draw(
            (r.x + 12.0, r.x + 12.0 + width),
            r.y + 4.0,
            control_h,
            list,
            &styles,
        );
        let mut ui_state = UiState::new();
        let mut input = InputState::default();
        frame_input(&mut ui_state, &mut input);
        let mut ui = UiContext::interactive(list, &input, &mut ui_state, theme);
        ui.push();
        ui.translate(control.x, control.y);
        let mut text = text.to_owned();
        let options = TextInputOptions {
            mono: true,
            invalid: field.invalid(),
            ..TextInputOptions::default()
        };
        let _ = ui.text_input_with(
            900 + index as u64,
            &mut text,
            "secret",
            Some(control.width),
            options,
        );
        ui.pop();
        drop(ui);
        ui_state.end_frame(&[]);
    }

    setting_list_section(flow, list, theme);
    tips
}

/// The SettingList section: the Servers and Rules shapes on their custom
/// pages, an editor showing an error, and a drag on its way.
fn setting_list_section(flow: &mut Flow, list: &mut DrawList, theme: &Theme) {
    use gallery_settings::{Entry, Field, LIST_SCHEMA, Listed};
    use wgpu_gameui::{
        KeyboardNav, SettingList, SettingListState, SettingSection, SettingsFrame, SettingsState,
        SettingsValues, SettingsView,
    };

    flow.section(
        list,
        Category::Settings,
        "SettingList",
        "an ordered list edited in place: rows, an open editor, a drag",
    );
    let servers = |editing: Option<u64>, error: bool| Listed {
        list: SettingList::new(0x5E_0000)
            .numbered(false)
            .reorderable(false),
        state: SettingListState::new(),
        head: SettingSection::new("Notification servers")
            .count(2)
            .action("Add Server", 0xADD),
        entries: vec![
            Entry {
                key: 1,
                name: "Work",
                detail: "wss://notify.example.com/ws",
                on: Some(true),
            },
            Entry {
                key: 2,
                name: "Home lab",
                detail: "ws://10.0.0.12:9876/ws",
                on: Some(false),
            },
        ],
        editing,
        title: "server",
        remove: "Remove",
        fields: vec![
            Field {
                label: "Name",
                value: "Work",
                hint: None,
                error: None,
            },
            Field {
                label: "Address",
                value: if error {
                    "notify.example.com:99999"
                } else {
                    "wss://notify.example.com/ws"
                },
                hint: Some("ws:// or wss://, with the port."),
                error: error.then_some("Needs ws:// or wss:// in front."),
            },
        ],
        summaries: Vec::new(),
    };
    let rules = |editing: Option<u64>| Listed {
        list: SettingList::new(0x5F_0000),
        state: SettingListState::new(),
        head: SettingSection::new("Rules")
            .count(4)
            .action("Add Rule", 0xADD)
            .describe("Checked top to bottom; the first that matches wins."),
        entries: vec![
            Entry {
                key: 1,
                name: "Deploys",
                detail: "source = ci · sound: chime",
                on: Some(true),
            },
            Entry {
                key: 2,
                name: "Pager",
                detail: "title ~ /^PAGE/ · keep on screen",
                on: Some(true),
            },
            Entry {
                key: 3,
                name: "Newsletters",
                detail: "source = mail · suppress",
                on: Some(false),
            },
            Entry {
                key: 4,
                name: "Everything else",
                detail: "* · default",
                on: Some(true),
            },
        ],
        editing,
        title: "rule",
        remove: "Remove rule",
        fields: vec![
            Field {
                label: "Name",
                value: "Pager",
                hint: None,
                error: None,
            },
            Field {
                label: "Title",
                value: "^PAGE",
                hint: Some("A regular expression."),
                error: None,
            },
        ],
        summaries: Vec::new(),
    };
    // Each case: its label, the page, the hooks, and where a drag goes
    // (from an item's summary to a point in another's).
    type Drag = Option<(u64, u64)>;
    let cases: [(&str, &str, Listed, Drag); 5] = [
        ("Servers · collapsed", "servers", servers(None, false), None),
        (
            "Servers · editing",
            "servers",
            servers(Some(1), false),
            None,
        ),
        (
            "Servers · an error",
            "servers",
            servers(Some(1), true),
            None,
        ),
        ("Rules · editing the second", "rules", rules(Some(2)), None),
        (
            "Rules · dragging the first",
            "rules",
            rules(None),
            Some((1, 3)),
        ),
    ];
    for (label, page, mut hooks, drag) in cases {
        let r = flow.cell(list, label, 560.0, 400.0);
        let mut values = SettingsValues::new(LIST_SCHEMA);
        let mut state = SettingsState::new();
        state.show_page(&LIST_SCHEMA, page);
        let mut ui_state = UiState::new();
        ui_state.set_screen(W as f32, 100_000.0);
        // The frames before the one shown go to a scratch list: one to
        // place the rows, then the drag's press and its moves.
        let mut inputs = vec![InputState::default()];
        if let Some((from, to)) = drag {
            let mut scratch = DrawList::new();
            let mut input = InputState::default();
            ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
            let frame = SettingsFrame::new(&mut scratch, &input, &mut ui_state, theme);
            SettingsView::new(LIST_SCHEMA).hooks(&mut hooks).draw(
                r,
                &mut values,
                &mut state,
                frame,
            );
            ui_state.end_frame(&[]);
            let at = |key: u64| {
                let rect = hooks
                    .summaries
                    .iter()
                    .find(|(each, _)| *each == key)
                    .map(|(_, rect)| *rect)
                    .expect("a summary");
                (rect.x + rect.width * 0.3, rect.y + rect.height * 0.5)
            };
            let (start, end) = (at(from), at(to));
            let pressed = InputState {
                mouse_x: start.0,
                mouse_y: start.1,
                mouse_down: true,
                mouse_clicked: true,
                ..InputState::default()
            };
            // Below the middle of the target: the slot after it.
            let held = InputState {
                mouse_x: end.0,
                mouse_y: end.1 + 6.0,
                mouse_down: true,
                ..InputState::default()
            };
            inputs = vec![pressed, held.clone(), held];
        }
        let last = inputs.len() - 1;
        for (i, mut input) in inputs.into_iter().enumerate() {
            let mut scratch = DrawList::new();
            let target = if i == last { &mut *list } else { &mut scratch };
            ui_state.begin_frame(&mut input, theme, 0.0, &KeyboardNav);
            let frame = SettingsFrame::new(target, &input, &mut ui_state, theme);
            SettingsView::new(LIST_SCHEMA).hooks(&mut hooks).draw(
                r,
                &mut values,
                &mut state,
                frame,
            );
            ui_state.end_frame(&[]);
        }
    }
}

/// The ViewGizmo section: orbit and axis views over a stand-in scene, and the
/// two hover states (a positive knob, a negative knob showing its name).
fn view_gizmo_section(flow: &mut Flow, list: &mut DrawList, focus: &mut FocusState, theme: &Theme) {
    let s = StyleResolver::new(theme);
    flow.section(
        list,
        Category::Viewport,
        "ViewGizmo",
        "orbit / axis views / hover",
    );
    let orbit = ViewRotation::from_yaw_pitch(35.0, 25.0);
    let below = ViewRotation::from_yaw_pitch(200.0, -30.0);
    let top = AxisDir::PosY.rotation();
    let cells: [(&str, ViewGizmo, Option<[f32; 2]>); 6] = [
        ("Orbit 35° / 25°", ViewGizmo::new(1, orbit), None),
        (
            "Top · Ortho",
            ViewGizmo::new(2, top)
                .ortho(true)
                .view(top.aligned_axis(0.01).map(AxisDir::view_name)),
            None,
        ),
        (
            "Front",
            ViewGizmo::new(3, ViewRotation::IDENTITY).view(Some("Front")),
            None,
        ),
        ("From below", ViewGizmo::new(4, below), None),
        // Pointer offsets from the disc centre: onto the +X knob, and onto
        // the −X knob, of the front view.
        (
            "Hover +X",
            ViewGizmo::new(5, ViewRotation::IDENTITY),
            Some([31.0, 0.0]),
        ),
        (
            "Hover −X",
            ViewGizmo::new(6, ViewRotation::IDENTITY),
            Some([-31.0, 0.0]),
        ),
    ];
    for (label, gizmo, hover) in cells {
        let [w, h] = gizmo.outer_size(list, &s);
        let r = flow.cell(list, label, w + 24.0, h + 20.0);
        viewport_stage(list, r);
        let at = Rect::new(r.x + 12.0, r.y + 10.0, w, h);
        let centre = [at.x + w * 0.5, at.y + 42.0];
        let input = match hover {
            Some([dx, dy]) => InputState {
                mouse_x: centre[0] + dx,
                mouse_y: centre[1] + dy,
                ..InputState::default()
            },
            None => InputState::default(),
        };
        gizmo.draw(
            at,
            &mut ViewGizmoState::new(),
            &mut DragCapture::new(),
            &mut DrawContext::new(list, focus, theme, &input, W as f32, 600.0),
        );
    }
}

/// The TransformGizmo section: each mode at rest, hovered, and mid-drag
/// (the move ghost, the rotate wedge), over a stand-in scene. A drag is set
/// up by replaying its gesture into a scratch list first.
fn transform_gizmo_section(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
) {
    flow.section(
        list,
        Category::Viewport,
        "TransformGizmo",
        "move / rotate / scale, hover, mid-drag",
    );
    const ARM: f32 = 60.0;
    let orbit = ViewRotation::from_yaw_pitch(35.0, 25.0);
    let tilted = {
        // A local gizmo on an object turned 30° about Y.
        let (s, c) = 30.0f32.to_radians().sin_cos();
        [[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]]
    };
    let gizmo = |mode| {
        TransformGizmo::new(1)
            .mode(mode)
            .size(ARM)
            .snap(TransformSnap {
                rotate: Some(15.0),
                ..TransformSnap::default()
            })
    };
    // (label, gizmo, gesture as offsets from the pivot: press, then moves;
    // the last point is where the pointer rests).
    let cells: [(&str, TransformGizmo, &[[f32; 2]]); 7] = [
        ("Move", gizmo(GizmoMode::Move), &[]),
        ("Move · hover X", gizmo(GizmoMode::Move), &[[30.0, 9.0]]),
        (
            "Move · dragging X",
            gizmo(GizmoMode::Move),
            &[[30.0, 9.0], [55.0, 16.0]],
        ),
        (
            "Move · local basis",
            gizmo(GizmoMode::Move).basis(tilted),
            &[],
        ),
        ("Rotate", gizmo(GizmoMode::Rotate), &[]),
        (
            "Rotate · dragging view",
            gizmo(GizmoMode::Rotate),
            &[[ARM + 14.0, 0.0], [0.0, -(ARM + 14.0)], [-52.0, -52.0]],
        ),
        (
            "Scale · hover centre",
            gizmo(GizmoMode::Scale),
            &[[0.0, 0.0]],
        ),
    ];
    for (label, gizmo, gesture) in cells {
        let half = ARM + 26.0;
        let r = flow.cell(list, label, half * 2.0, half * 2.0);
        viewport_stage(list, r);
        let pivot = [r.x + half, r.y + half];
        let point = |o: [f32; 2]| InputState {
            mouse_x: pivot[0] + o[0],
            mouse_y: pivot[1] + o[1],
            ..InputState::default()
        };
        let mut frames: Vec<InputState> = Vec::new();
        match gesture {
            [] => frames.push(InputState::default()),
            [only] => frames.push(point(*only)),
            [press, moves @ ..] => {
                frames.push(InputState {
                    mouse_down: true,
                    mouse_clicked: true,
                    ..point(*press)
                });
                for m in moves {
                    frames.push(InputState {
                        mouse_down: true,
                        ..point(*m)
                    });
                }
            }
        }
        let view = GizmoView::Screen {
            pivot,
            rotation: orbit,
        };
        replay_gizmo(list, focus, theme, &gizmo, view, &frames);
    }

    // Through a perspective camera, over a projected ground grid: the
    // handles must run along the grid's lines wherever the pivot sits.
    struct CameraCell {
        label: &'static str,
        gizmo: TransformGizmo,
        eye: [f32; 3],
        pivot: [f32; 3],
        drag_x: bool,
    }
    let camera_cells = [
        CameraCell {
            label: "Camera · off-centre",
            gizmo: gizmo(GizmoMode::Move),
            eye: [7.0, 4.5, 8.0],
            pivot: [2.2, 0.0, -1.2],
            drag_x: false,
        },
        CameraCell {
            label: "Camera · dragging X",
            gizmo: gizmo(GizmoMode::Move),
            eye: [7.0, 4.5, 8.0],
            pivot: [-1.6, 0.0, 0.8],
            drag_x: true,
        },
        CameraCell {
            label: "Camera · rotate",
            gizmo: gizmo(GizmoMode::Rotate),
            eye: [-6.0, 3.0, 7.0],
            pivot: [1.4, 0.0, -0.6],
            drag_x: false,
        },
        CameraCell {
            label: "Camera · scale, local basis",
            gizmo: gizmo(GizmoMode::Scale).basis(tilted),
            eye: [5.0, 2.0, 9.0],
            pivot: [-1.8, 0.0, 0.4],
            drag_x: false,
        },
    ];
    for CameraCell {
        label,
        gizmo,
        eye,
        pivot,
        drag_x,
    } in camera_cells
    {
        let r = flow.cell(list, label, 300.0, 200.0);
        let camera = gallery_camera(eye, r);
        camera_stage(list, r, &camera, theme);
        let view = GizmoView::Camera { pivot, camera };
        let mut frames = vec![InputState::default()];
        if drag_x {
            // Press 40 px out along X's arm, then pull it a unit and a half.
            let on = |w: [f32; 3]| {
                let [x, y, _] = camera.project(w).expect("in view");
                [x, y]
            };
            let c = on(pivot);
            let d = on([pivot[0] + 0.01, pivot[1], pivot[2]]);
            let len = (d[0] - c[0]).hypot(d[1] - c[1]);
            let press = [
                c[0] + (d[0] - c[0]) / len * 40.0,
                c[1] + (d[1] - c[1]) / len * 40.0,
            ];
            let to = on([pivot[0] + 1.5, pivot[1], pivot[2]]);
            let to = [to[0] + press[0] - c[0], to[1] + press[1] - c[1]];
            frames = vec![
                InputState {
                    mouse_x: press[0],
                    mouse_y: press[1],
                    mouse_down: true,
                    mouse_clicked: true,
                    ..InputState::default()
                },
                InputState {
                    mouse_x: to[0],
                    mouse_y: to[1],
                    mouse_down: true,
                    ..InputState::default()
                },
            ];
        }
        list.push_clip(r);
        replay_gizmo(list, focus, theme, &gizmo, view, &frames);
        list.pop_clip();
    }
}

/// Draw `gizmo` through `frames`, every frame but the last into a scratch
/// list, so a drag is set up and only its last frame shows.
fn replay_gizmo(
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    gizmo: &TransformGizmo,
    view: GizmoView,
    frames: &[InputState],
) {
    let mut state = TransformGizmoState::new();
    let mut drag = DragCapture::new();
    let (last, earlier) = frames.split_last().expect("one frame");
    for input in earlier {
        let mut scratch = DrawList::new();
        gizmo.draw(
            view,
            &mut state,
            &mut drag,
            &mut DrawContext::new(&mut scratch, focus, theme, input, W as f32, 600.0),
        );
    }
    gizmo.draw(
        view,
        &mut state,
        &mut drag,
        &mut DrawContext::new(list, focus, theme, last, W as f32, 600.0),
    );
}

/// A 50° perspective camera at `eye` looking at the origin, rendering into
/// `viewport` (wgpu's 0..1 depth).
fn gallery_camera(eye: [f32; 3], viewport: Rect) -> GizmoCamera {
    use nalgebra::{Matrix4, Perspective3, Point3, Vector3};
    let view = Matrix4::look_at_rh(&Point3::from(eye), &Point3::origin(), &Vector3::y());
    let proj = Perspective3::new(
        viewport.width / viewport.height,
        50f32.to_radians(),
        0.1,
        100.0,
    );
    let gl_to_wgpu = Matrix4::new(
        1.0, 0.0, 0.0, 0.0, //
        0.0, 1.0, 0.0, 0.0, //
        0.0, 0.0, 0.5, 0.5, //
        0.0, 0.0, 0.0, 1.0,
    );
    GizmoCamera::new((gl_to_wgpu * proj.to_homogeneous() * view).into(), viewport)
}

/// A dark stage with the ground's unit grid (y = 0) projected through
/// `camera`; the X and Z lines through the origin in their axis tints.
fn camera_stage(list: &mut DrawList, r: Rect, camera: &GizmoCamera, theme: &Theme) {
    list.paint_quad_background(
        r,
        wgpu_gameui::Background::LinearGradient {
            start: [0.2, 0.27, 0.32, 1.0],
            end: [0.07, 0.09, 0.1, 1.0],
            axis: wgpu_gameui::GradientAxis::Vertical,
        },
        wgpu_gameui::CornerRadii::uniform(2.0),
    );
    list.push_clip(r);
    let on = |w: [f32; 3]| camera.project(w).map(|[x, y, _]| [x, y]);
    for i in -5..=5 {
        let k = i as f32;
        let (x_color, z_color) = if i == 0 {
            (
                [theme.axis_z[0], theme.axis_z[1], theme.axis_z[2], 0.6],
                [theme.axis_x[0], theme.axis_x[1], theme.axis_x[2], 0.6],
            )
        } else {
            ([1.0, 1.0, 1.0, 0.09], [1.0, 1.0, 1.0, 0.09])
        };
        // A line of constant x runs along Z, and of constant z along X.
        if let (Some(a), Some(b)) = (on([k, 0.0, -5.0]), on([k, 0.0, 5.0])) {
            list.line(a, b, 1.0, x_color);
        }
        if let (Some(a), Some(b)) = (on([-5.0, 0.0, k]), on([5.0, 0.0, k])) {
            list.line(a, b, 1.0, z_color);
        }
    }
    list.pop_clip();
}

/// The passive viewport overlays, each over a stand-in scene: the transform
/// readout, the selection marquee, the measure line and the stats panel.
/// A cutscene's tracks: a door (summed up), its lights, a camera.
#[cfg(feature = "phosphor-icons")]
fn timeline_tracks(theme: &Theme) -> Vec<Track> {
    let ease = Keyframe::new;
    let linear = |t| Keyframe::new(t).interp(Interp::Linear);
    let hold = |t| Keyframe::new(t).interp(Interp::Hold);
    vec![
        Track::group(1, "Door").color(theme.accent),
        Track::new(2, "Position")
            .depth(1)
            .color(theme.axis_x)
            .keys([ease(0), linear(12), hold(24), ease(48), ease(72)]),
        Track::new(3, "Rotation")
            .depth(1)
            .color(theme.axis_y)
            .keys([ease(12), ease(36), ease(60), ease(84)]),
        Track::new(4, "Creak")
            .depth(1)
            .muted(true)
            .keys([ease(30), ease(62)]),
        Track::group(5, "Lights"),
        Track::new(6, "Lamp A · intensity")
            .depth(1)
            .locked(true)
            .keys([ease(0), ease(40), ease(80)]),
        Track::new(7, "Lamp B · colour")
            .depth(1)
            .keys([hold(20), ease(50), ease(90)]),
        Track::new(8, "Camera").keys([linear(0), linear(96)]),
    ]
}

/// The Forge Timeline: a dock-sized dope sheet in its states, each cell
/// replaying its pointer frames into a scratch list and drawing the last.
#[cfg(feature = "phosphor-icons")]
fn timeline_section(flow: &mut Flow, list: &mut DrawList, focus: &mut FocusState, theme: &Theme) {
    flow.section(
        list,
        Category::Timeline,
        "Timeline",
        "range, markers, selection, playback, drag, marquee",
    );
    let s = StyleResolver::new(theme);
    let strip = 4.0 + 19.0 + Pressable::new().travel_px(&s) + 4.0;
    // The narrow cells' label column.
    const NARROW: f32 = 120.0;
    // Where frame `t` of row `row` sits, at `ppf` px a frame, no scroll.
    let key = |r: Rect, header: f32, row: usize, t: u32, ppf: f32| {
        (
            r.x + header + 10.0 + (t as f32 + 0.5) * ppf,
            r.y + strip + 24.0 + row as f32 * 20.0 + 10.0,
        )
    };
    let pointer = |(x, y): (f32, f32)| InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    };
    let pressed = |at| InputState {
        mouse_down: true,
        mouse_clicked: true,
        ..pointer(at)
    };
    let held = |at| InputState {
        mouse_down: true,
        ..pointer(at)
    };
    let dock = |list: &mut DrawList, r: Rect| {
        list.paint_quad_background(
            r,
            s.dock().body.background,
            wgpu_gameui::CornerRadii::uniform(0.0),
        );
    };
    let draw = |list: &mut DrawList,
                focus: &mut FocusState,
                r: Rect,
                timeline: Timeline,
                tracks: &mut Vec<Track>,
                markers: &mut Vec<Marker>,
                state: &mut TimelineState,
                frames: &[InputState]| {
        dock(list, r);
        let mut drag = DragCapture::new();
        let (last, earlier) = frames.split_last().expect("one frame");
        for input in earlier {
            let mut scratch = DrawList::new();
            focus.begin_frame(input);
            timeline.draw(
                r,
                tracks,
                markers,
                state,
                &mut drag,
                &mut DrawContext::new(&mut scratch, focus, theme, input, W as f32, 600.0),
            );
            focus.end_frame(None);
        }
        focus.begin_frame(last);
        timeline.draw(
            r,
            tracks,
            markers,
            state,
            &mut drag,
            &mut DrawContext::new(list, focus, theme, last, W as f32, 600.0),
        );
        focus.end_frame(None);
        focus.blur();
    };
    let markers = || vec![Marker::new(40, "door opens"), Marker::new(72, "lights up")];

    {
        let r = flow.cell(
            list,
            "Range, markers, selection, hovered track",
            760.0,
            236.0,
        );
        let mut tracks = timeline_tracks(theme);
        let mut marks = markers();
        let mut state = TimelineState::new();
        state.range = Some([12, 96]);
        state.frame = 52;
        state.marker_selected = Some(1);
        state.selection = [KeyRef::new(2, 48), KeyRef::new(3, 36)]
            .into_iter()
            .collect();
        let hover = pointer((r.x + 60.0, key(r, 176.0, 2, 0, 6.0).1));
        let timeline = Timeline::new(1).length(120);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[hover],
        );
    }
    {
        let r = flow.cell(
            list,
            "Playing · 1.5 px/frame · Lights collapsed · loop off",
            760.0,
            176.0,
        );
        let mut tracks = timeline_tracks(theme);
        let mut marks = markers();
        let mut state = TimelineState::new();
        state.zoom = 1.5;
        state.frame = 130;
        state.playing = true;
        state.looping = false;
        state.collapsed.insert(5);
        let timeline = Timeline::new(2).length(240);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[InputState::default()],
        );
    }
    {
        let r = flow.cell(list, "Dragging two keys +6 frames", 368.0, 150.0);
        let mut tracks = timeline_tracks(theme);
        let mut marks = Vec::new();
        let mut state = TimelineState::new();
        state.zoom = 9.0;
        state.frame = 8;
        state.selection = [KeyRef::new(3, 12)].into_iter().collect();
        let from = key(r, NARROW, 1, 12, 9.0);
        let mut shift = pressed(from);
        shift.shift_pressed = true;
        let to = (from.0 + 6.0 * 9.0, from.1);
        let timeline = Timeline::new(3).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[shift, held(to)],
        );
    }
    {
        let r = flow.cell(list, "Marquee across the door's tracks", 368.0, 150.0);
        let mut tracks = timeline_tracks(theme);
        let mut marks = Vec::new();
        let mut state = TimelineState::new();
        state.zoom = 9.0;
        let from = key(r, NARROW, 1, 9, 9.0);
        let to = key(r, NARROW, 3, 27, 9.0);
        let timeline = Timeline::new(4).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[pressed((from.0, from.1 - 6.0)), held((to.0, to.1 + 6.0))],
        );
    }
    {
        let r = flow.cell(list, "Renaming a new marker (M)", 368.0, 110.0);
        let mut tracks = vec![Track::new(8, "Camera").keys([Keyframe::new(0), Keyframe::new(30)])];
        let mut marks = markers();
        let mut state = TimelineState::new();
        state.zoom = 9.0;
        state.frame = 8;
        let corner = (r.x + 20.0, r.y + strip + 8.0);
        let mut m = InputState::default();
        m.keys.key_event(Key::Char('M'), true);
        let timeline = Timeline::new(5).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[pressed(corner), pointer(corner), m, InputState::default()],
        );
    }
    {
        let r = flow.cell(list, "Read-only · 24 px/frame", 368.0, 110.0);
        let mut tracks = vec![
            Track::new(8, "Camera").keys([
                Keyframe::new(2).interp(Interp::Linear),
                Keyframe::new(5).interp(Interp::Hold),
                Keyframe::new(9),
            ]),
            Track::new(9, "Focus")
                .locked(true)
                .keys([Keyframe::new(4), Keyframe::new(7)]),
        ];
        let mut marks = vec![Marker::new(6, "cut")];
        let mut state = TimelineState::new();
        state.zoom = 24.0;
        state.frame = 3;
        state.range = Some([1, 8]);
        let timeline = Timeline::new(6)
            .length(24)
            .header_width(NARROW)
            .editable(false)
            .markers_editable(false)
            .range_editable(false);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut tracks,
            &mut marks,
            &mut state,
            &[InputState::default()],
        );
    }
    {
        let r = flow.cell(list, "No tracks", 368.0, 140.0);
        let mut state = TimelineState::new();
        let timeline = Timeline::new(7).length(120).header_width(NARROW);
        draw(
            list,
            focus,
            r,
            timeline,
            &mut Vec::new(),
            &mut Vec::new(),
            &mut state,
            &[InputState::default()],
        );
    }
}

/// A made-up 16:9 picture as a YUV sprite: a dusk sky over dark ground, so
/// the player's fitting and colour show.
#[cfg(feature = "phosphor-icons")]
fn gallery_picture(ui: &mut UiRenderer) -> wgpu_gameui::Picture {
    use wgpu_gameui::{YuvColour, YuvPlanes};
    const PW: u32 = 320;
    const PH: u32 = 180;
    let (cw, ch) = (PW / 2, PH / 2);
    let horizon = PH * 2 / 3;
    let y: Vec<u8> = (0..PH)
        .flat_map(|row| {
            let luma = if row < horizon {
                40 + (row * 120 / horizon) as u8
            } else {
                30
            };
            std::iter::repeat_n(luma, PW as usize)
        })
        .collect();
    // Blue above fading to orange at the horizon; neutral below.
    let chroma = |sky: fn(u32) -> u8| -> Vec<u8> {
        (0..ch)
            .flat_map(|row| {
                let code = if row * 2 < horizon { sky(row * 2) } else { 128 };
                std::iter::repeat_n(code, cw as usize)
            })
            .collect()
    };
    let u = chroma(|row| (170 - row * 70 / 120) as u8);
    let v = chroma(|row| (110 + row * 60 / 120) as u8);
    let sprite = ui
        .create_yuv_sprite(
            "gallery-video",
            PW,
            PH,
            YuvPlanes::packed(PW, y, u, v),
            YuvColour::assumed_for(PW, PH),
        )
        .expect("make the video picture");
    wgpu_gameui::Picture {
        sprite,
        width: PW,
        height: PH,
    }
}

/// A media source standing still, for the gallery's media widgets.
#[cfg(feature = "phosphor-icons")]
struct StillSource {
    state: wgpu_gameui::PlayState,
    time: f32,
    muted: bool,
    volume: f32,
    error: Option<&'static str>,
    picture: Option<wgpu_gameui::Picture>,
}

#[cfg(feature = "phosphor-icons")]
impl StillSource {
    fn new(state: wgpu_gameui::PlayState, picture: Option<wgpu_gameui::Picture>) -> Self {
        Self {
            state,
            time: 83.0,
            muted: false,
            volume: 0.7,
            error: None,
            picture,
        }
    }
}

#[cfg(feature = "phosphor-icons")]
impl wgpu_gameui::MediaSource for StillSource {
    fn state(&self) -> wgpu_gameui::PlayState {
        self.state
    }
    fn time(&self) -> std::time::Duration {
        std::time::Duration::from_secs_f32(self.time)
    }
    fn length(&self) -> Option<std::time::Duration> {
        Some(std::time::Duration::from_secs(214))
    }
    fn buffered(&self) -> Option<std::time::Duration> {
        Some(std::time::Duration::from_secs(120))
    }
    fn volume(&self) -> f32 {
        self.volume
    }
    fn muted(&self) -> bool {
        self.muted
    }
    fn speed(&self) -> f64 {
        1.0
    }
    fn error(&self) -> Option<String> {
        self.error.map(str::to_owned)
    }
    fn picture(&self) -> Option<wgpu_gameui::Picture> {
        self.picture
    }
    fn next_change(&self) -> Option<std::time::Duration> {
        None
    }
    fn play(&mut self) {}
    fn pause(&mut self) {}
    fn seek(&mut self, _: std::time::Duration) {}
    fn set_volume(&mut self, _: f32) {}
    fn set_muted(&mut self, _: bool) {}
    fn set_speed(&mut self, _: f64) {}
}

/// Scrubber, PlayButton and VideoPlayer.
#[cfg(feature = "phosphor-icons")]
fn media_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    picture: wgpu_gameui::Picture,
) {
    use wgpu_gameui::{PlayButton, PlayState, Scrubber, VideoPlayer, VideoPlayerState};
    let input = InputState::default();
    let s = StyleResolver::new(theme);

    flow.section(
        list,
        Category::Media,
        "Scrubber",
        "played over buffered / hovered / volume / bare / disabled",
    );
    let percent = |v: f32| format!("{}%", (v * 100.0).round());
    let scrubbers = [
        (
            "Played, buffered",
            Scrubber::new(214.0).buffered(140.0),
            83.0,
            None,
        ),
        (
            "Hovered",
            Scrubber::new(214.0).buffered(140.0),
            83.0,
            Some((0.75, 0.5)),
        ),
        ("Volume", Scrubber::new(1.0).format(&percent), 0.6, None),
        ("Bare meter", Scrubber::new(1.0).knob(false), 0.4, None),
        ("Disabled", Scrubber::new(214.0).enabled(false), 83.0, None),
    ];
    for (label, scrubber, value, pointer) in scrubbers {
        let r = flow.cell(list, label, 180.0, 40.0);
        let track = Rect::new(r.x + 8.0, r.y + 22.0, r.width - 16.0, 12.0);
        let input = match pointer {
            Some((fx, fy)) => InputState {
                mouse_x: track.x + track.width * fx,
                mouse_y: track.y + track.height * fy,
                ..InputState::default()
            },
            None => InputState::default(),
        };
        let mut capture = DragCapture::new();
        let mut ctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
        scrubber.draw(value, 1, &mut capture, track, &mut ctx);
    }

    flow.section(
        list,
        Category::Media,
        "PlayButton",
        "paused / playing / loading / ended / error / progress",
    );
    let buttons = [
        ("Paused", PlayButton::new(PlayState::Paused)),
        ("Playing", PlayButton::new(PlayState::Playing)),
        ("Loading", PlayButton::new(PlayState::Loading).phase(0.2)),
        ("Ended", PlayButton::new(PlayState::Ended)),
        ("Error", PlayButton::new(PlayState::Error)),
        (
            "Progress",
            PlayButton::new(PlayState::Playing).progress(0.4),
        ),
        ("Large", PlayButton::new(PlayState::Paused).size(40.0)),
    ];
    for (label, button) in buttons {
        let [w, h] = button.outer_size(&s);
        let r = flow.cell(list, label, w.max(56.0), h);
        let mut ctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
        button.draw(Rect::new(r.x, r.y, w, h), &mut ctx);
    }

    flow.section(
        list,
        Category::Media,
        "VideoPlayer",
        "playing with a title / before its picture / can't play",
    );
    let width = 340.0;
    let mut quiet = StillSource::new(PlayState::Paused, None);
    quiet.muted = true;
    let players: [(&str, VideoPlayer, StillSource); 3] = [
        (
            "Playing",
            VideoPlayer::new(500).title("dusk-timelapse.mp4"),
            StillSource::new(PlayState::Playing, Some(picture)),
        ),
        ("Before its picture, muted", VideoPlayer::new(510), quiet),
        (
            "Can't play",
            VideoPlayer::new(520),
            StillSource {
                error: Some("10-bit H.264 isn't supported"),
                ..StillSource::new(PlayState::Error, None)
            },
        ),
    ];
    for (label, player, mut source) in players {
        let height = player.height_for(width, 16.0 / 9.0, &s);
        let r = flow.cell(list, label, width, height);
        let mut state = VideoPlayerState::new();
        let mut ctx = DrawContext::new(list, focus, theme, &input, W as f32, 600.0);
        player.draw(&mut source, &mut state, r, &mut ctx);
    }
}

fn viewport_overlay_sections(flow: &mut Flow, list: &mut DrawList, theme: &Theme) {
    let s = StyleResolver::new(theme);

    flow.section(
        list,
        Category::Viewport,
        "TransformReadout",
        "axis / plane / rotate / scale / typed",
    );
    let readouts: [(&str, TransformReadout); 5] = [
        (
            "Move on X, snapped",
            TransformReadout::new(GizmoHandle::X, GizmoValue::Translate([1.5, 0.0, 0.0]))
                .snap(Some("0.5 m")),
        ),
        (
            "Move on the XZ plane",
            TransformReadout::new(GizmoHandle::XZ, GizmoValue::Translate([0.84, 0.0, -2.1])),
        ),
        (
            "Rotate about Y",
            TransformReadout::new(GizmoHandle::Y, GizmoValue::Rotate(-45.0)).precision(1),
        ),
        (
            "Uniform scale",
            TransformReadout::new(GizmoHandle::Uniform, GizmoValue::Scale([1.25; 3])),
        ),
        (
            "Typing a value",
            TransformReadout::new(GizmoHandle::Z, GizmoValue::Translate([0.0, 0.0, 0.4]))
                .typed(Some("2.5")),
        ),
    ];
    for (label, readout) in readouts {
        let [w, h] = readout.size(list, &s);
        let r = flow.cell(list, label, w + 30.0, h + 28.0);
        viewport_stage(list, r);
        // The pointer the readout trails, with a crosshair to show it.
        let pointer = [r.x + 6.0, r.y + 6.0];
        list.line(
            [pointer[0] - 4.0, pointer[1]],
            [pointer[0] + 4.0, pointer[1]],
            1.0,
            [1.0; 4],
        );
        list.line(
            [pointer[0], pointer[1] - 4.0],
            [pointer[0], pointer[1] + 4.0],
            1.0,
            [1.0; 4],
        );
        readout.draw(list, &s, pointer, r);
    }

    flow.section(
        list,
        Category::Viewport,
        "SelectionMarquee",
        "replace / add / subtract",
    );
    // (label, drag start, pointer, mode, objects inside), in cell coordinates.
    for (label, from, to, mode, count) in [
        (
            "Replace, 4 objects",
            [20.0, 16.0],
            [150.0, 86.0],
            MarqueeMode::Replace,
            4,
        ),
        (
            "Add (⇧), dragged up-left",
            [210.0, 104.0],
            [86.0, 34.0],
            MarqueeMode::Add,
            1,
        ),
        (
            "Subtract (Ctrl)",
            [20.0, 16.0],
            [150.0, 86.0],
            MarqueeMode::Subtract,
            2,
        ),
    ] {
        let r = flow.cell(list, label, 240.0, 120.0);
        viewport_stage(list, r);
        let at = |p: [f32; 2]| [p[0] + r.x, p[1] + r.y];
        SelectionMarquee::new(at(from), at(to))
            .mode(mode)
            .count(count)
            .draw(list, &s);
    }

    flow.section(
        list,
        Category::Viewport,
        "MeasureLine",
        "free / snapped ends",
    );
    for (label, a, b, text, snapped) in [
        (
            "Free ends",
            [20.0, 90.0],
            [220.0, 30.0],
            "6.32 m",
            [false, false],
        ),
        (
            "Snapped ends",
            [30.0, 30.0],
            [210.0, 100.0],
            "4.25 m",
            [true, true],
        ),
        (
            "One end snapped",
            [24.0, 60.0],
            [216.0, 60.0],
            "12.00 m",
            [true, false],
        ),
    ] {
        let r = flow.cell(list, label, 240.0, 120.0);
        viewport_stage(list, r);
        MeasureLine::new([r.x + a[0], r.y + a[1]], [r.x + b[0], r.y + b[1]])
            .label(text)
            .snapped(snapped[0], snapped[1])
            .draw(list, &s);
    }

    flow.section(
        list,
        Category::Viewport,
        "ViewportStats",
        "in budget / over budget",
    );
    let calm = [
        StatRow::text("Frame", "8.4 ms"),
        StatRow::number("Draw calls", 1840.0).budget(4000.0),
        StatRow::number("Tris", 642_118.0).budget(1_000_000.0),
        StatRow::text("Selected", "3 objects"),
    ];
    let busy = [
        StatRow::text("Frame", "21.7 ms").warn(true),
        StatRow::number("Draw calls", 5212.0).budget(4000.0),
        StatRow::number("Tris", 1_204_330.0).budget(1_000_000.0),
        StatRow::number("Lights", 6.0).budget(8.0),
    ];
    for (label, stats) in [
        ("In budget", ViewportStats::new(&calm)),
        (
            "Over budget, titled",
            ViewportStats::new(&busy).title("Scene"),
        ),
    ] {
        let [w, h] = stats.size(list, &s);
        let r = flow.cell(list, label, w + 24.0, h + 24.0);
        viewport_stage(list, r);
        stats.draw(list, &s, [r.x + 12.0, r.y + 12.0]);
    }
}

/// Reserve a cell for a free-standing `w`×`h` sheet that takes in its drop
/// shadow, so the shadow doesn't fall on the neighbouring cells; returns the
/// sheet's rect inside the cell.
fn sheet_cell(
    flow: &mut Flow,
    list: &mut DrawList,
    s: &StyleResolver,
    label: &str,
    w: f32,
    h: f32,
) -> Rect {
    shadowed_cell(flow, list, &s.sheet().shadows, label, w, h)
}

/// Reserve a cell for a free-standing `w`×`h` surface casting `shadows`,
/// taking the shadows in so they don't fall on the neighbouring cells;
/// returns the surface's rect inside the cell.
fn shadowed_cell(
    flow: &mut Flow,
    list: &mut DrawList,
    shadows: &[wgpu_gameui::BoxShadow],
    label: &str,
    w: f32,
    h: f32,
) -> Rect {
    let surface = Rect::new(0.0, 0.0, w, h);
    let ink = shadows
        .iter()
        .fold(surface, |area, shadow| area.union(shadow.ink_rect(surface)));
    let cell = flow.cell(list, label, ink.width, ink.height);
    Rect::new(cell.x - ink.x, cell.y - ink.y, w, h)
}

/// Forge's inspector card content: Transform, Material and Physics groups
/// for a bridge, or for three bridges at once when `mixed`.
fn inspector_body(mixed: bool) -> impl Fn(&mut PropertyStack, &mut DrawContext) {
    move |body, ctx| {
        let mut scrub = PropertyScrub::new();
        let mut capture = DragCapture::default();
        let mut open = true;
        let summary = |one| if mixed { "—" } else { one };
        PropertyGroup::new("Transform")
            .summary(summary("3"))
            .draw_in(body, &mut open, ctx, |rows, ctx| {
                for (i, (axis, v)) in [("X", 12.4), ("Y", 0.0), ("Z", -3.25)]
                    .into_iter()
                    .enumerate()
                {
                    PropertyRow::new(axis)
                        .label_width(11.0)
                        .unit("m")
                        .mixed(mixed)
                        .draw(700 + i as u64, rows.row(), v, &mut scrub, &mut capture, ctx);
                }
            });
        let mut open = true;
        PropertyGroup::new("Material")
            .summary(summary("lit · 0.42"))
            .draw_in(body, &mut open, ctx, |rows, ctx| {
                let s = ctx.styles();
                let file = FileRef {
                    name: "brick_wall_02.ktx2",
                    meta: "2048 × 2048 · BC7 · 4.1 MB",
                };
                let h = FileField::height(ctx.draw_list, &s);
                FileField::new("Albedo")
                    .file((!mixed).then_some(file))
                    .mixed(mixed)
                    .mixed_count(3)
                    .draw(rows.take(h), ctx);
                let slot = PropertyRow::new("Rough").draw_slot(rows.row(), ctx);
                let slider = Rect::new(
                    slot.x,
                    slot.y + (slot.height - 16.0) * 0.5,
                    slot.width,
                    16.0,
                );
                Slider::new(0.0, 1.0)
                    .mixed(mixed)
                    .draw(0.42, 710, &mut capture, slider, ctx);
                let slot = PropertyRow::new("Shadow").draw_slot(rows.row(), ctx);
                let check = Rect::new(
                    slot.x,
                    slot.y + (slot.height - 20.0) * 0.5,
                    slot.width,
                    20.0,
                );
                Checkbox::new().mixed(mixed).draw(true, "Cast", check, ctx);
            });
        let mut open = true;
        PropertyGroup::new("Physics")
            .summary(summary("72 kg"))
            .draw_in(body, &mut open, ctx, |rows, ctx| {
                PropertyRow::new("Mass")
                    .unit("kg")
                    .step(1.0)
                    .precision(1)
                    .mixed(mixed)
                    .draw(720, rows.row(), 72.0, &mut scrub, &mut capture, ctx);
            });
    }
}

/// A small disk for the FileDialog gallery cells.
struct GalleryDisk {
    folders: Vec<(Vec<String>, Vec<FileEntry>)>,
}

impl FileSource for GalleryDisk {
    fn list(&mut self, path: &[String]) -> Listing<'_> {
        match self.folders.iter().find(|(p, _)| p == path) {
            Some((_, entries)) => Listing::Entries {
                entries,
                generation: 0,
            },
            None => Listing::Failed("No such folder"),
        }
    }
}

fn gallery_disk() -> GalleryDisk {
    const DAY: i64 = 86_400;
    let now = 1_791_468_120;
    let folder = |name: &str, age: i64, count: u64| FileEntry {
        modified: Some(now - age),
        count: Some(count),
        ..FileEntry::folder(name)
    };
    let file = |name: &str, age: i64, size: u64| FileEntry {
        modified: Some(now - age),
        size: Some(size),
        hidden: name.starts_with('.'),
        ..FileEntry::file(name)
    };
    let projects = vec![
        folder("assets", 2 * 3_600, 14),
        folder("city-builder", 3 * DAY, 9),
        folder("forge-editor", 3_600, 22),
        folder("level-tools", 40 * DAY, 6),
        folder("shaders", 400 * DAY, 31),
        file("notes.md", 5 * DAY, 2_310),
        file(".DS_Store", DAY, 6_148),
    ];
    let assets = vec![
        folder("audio", 6 * DAY, 18),
        folder("textures", 2 * DAY, 64),
        file("city_block_07.lvl", 3_600, 482_113),
        file("city_block_08.lvl", 2 * DAY, 391_870),
        file("lamp_post.prefab", 9 * DAY, 12_004),
        file("terrain.png", 4 * 3_600, 2_402_331),
        file("water_normal.png", 12 * DAY, 1_048_576),
        file("ambience.ogg", 30 * DAY, 3_811_002),
        file("readme.txt", 90 * DAY, 812),
    ];
    GalleryDisk {
        folders: vec![
            (
                Vec::new(),
                vec![folder("Projects", DAY, 5), folder("Downloads", DAY, 40)],
            ),
            (vec!["Projects".into()], projects),
            (vec!["Projects".into(), "assets".into()], assets),
        ],
    }
}

const W: u32 = 800;
/// The whole gallery page, for the tooltips drawn over it to stay inside:
/// across its width, and as far down as it goes.
const PAGE: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: W as f32,
    height: f32::MAX,
};
const LABEL_H: f32 = 16.0;
const LABEL_SIZE: f32 = 11.0;
/// Rough advance width per character at `LABEL_SIZE`, used so a long label
/// reserves enough horizontal room to not collide with the next cell.
const LABEL_CHAR_W: f32 = 6.0;

/// A category of the gallery catalogue. The component categories are the
/// Forge Design System's groups (its `components/<group>/` folders, checked
/// against `forge/manifest.json`); `Foundations` holds type, text and icons,
/// and `Engine` holds rendering and layout machinery Forge has no component
/// for. Add a variant when a section first needs a Forge category that has
/// none yet; the index page lists every Forge category either way.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
enum Category {
    Foundations,
    Chrome,
    Data,
    Dialogs,
    Editors,
    Feedback,
    Forms,
    Inspector,
    Keys,
    Layout,
    Media,
    Mobile,
    Palette,
    Settings,
    Sidebar,
    Timeline,
    Viewport,
    Windows,
    Engine,
}

impl Category {
    /// Every category, in index-page order.
    const ALL: [Category; 19] = [
        Category::Foundations,
        Category::Chrome,
        Category::Data,
        Category::Dialogs,
        Category::Editors,
        Category::Feedback,
        Category::Forms,
        Category::Inspector,
        Category::Keys,
        Category::Layout,
        Category::Media,
        Category::Mobile,
        Category::Palette,
        Category::Settings,
        Category::Sidebar,
        Category::Timeline,
        Category::Viewport,
        Category::Windows,
        Category::Engine,
    ];

    /// The category's name: its directory under each theme's directory in
    /// `test_output/widget_gallery/`, and (for the component categories)
    /// Forge's folder name.
    fn name(self) -> &'static str {
        match self {
            Category::Foundations => "foundations",
            Category::Chrome => "chrome",
            Category::Data => "data",
            Category::Dialogs => "dialogs",
            Category::Editors => "editors",
            Category::Feedback => "feedback",
            Category::Forms => "forms",
            Category::Inspector => "inspector",
            Category::Keys => "keys",
            Category::Layout => "layout",
            Category::Media => "media",
            Category::Mobile => "mobile",
            Category::Palette => "palette",
            Category::Settings => "settings",
            Category::Sidebar => "sidebar",
            Category::Timeline => "timeline",
            Category::Viewport => "viewport",
            Category::Windows => "windows",
            Category::Engine => "engine",
        }
    }
}

/// The Forge components both galleries count coverage against:
/// `forge/manifest.json`, which `pnpm manifest` (in `web/`) generates from the
/// Forge DS snapshot in `forge/upstream/`. See `docs/design/forge-web.md`.
struct ForgeManifest {
    /// The sha256 the manifest carries. `coverage.json` records it, so the
    /// coverage report can tell a stale gallery run from a current one.
    digest: String,
    /// The DS categories (its `components/<folder>/`s), in manifest order.
    categories: Vec<String>,
    /// Every component, in manifest order (by category, then name).
    components: Vec<ForgeComponent>,
}

/// One Forge component in the manifest.
struct ForgeComponent {
    /// `<category>/<Name>`, e.g. `keys/Key`.
    id: String,
    name: String,
    category: String,
}

impl ForgeManifest {
    fn parse(json: &str) -> Self {
        let value: serde_json::Value =
            serde_json::from_str(json).expect("forge/manifest.json is JSON");
        let text = |v: &serde_json::Value, key: &str| -> String {
            v[key]
                .as_str()
                .unwrap_or_else(|| panic!("forge/manifest.json: `{key}` is not a string in {v}"))
                .to_owned()
        };
        let list = |key: &str| -> &Vec<serde_json::Value> {
            value[key]
                .as_array()
                .unwrap_or_else(|| panic!("forge/manifest.json: `{key}` is not an array"))
        };
        Self {
            digest: text(&value, "digest"),
            categories: list("categories").iter().map(|c| text(c, "id")).collect(),
            components: list("components")
                .iter()
                .map(|c| ForgeComponent {
                    id: text(c, "id"),
                    name: text(c, "name"),
                    category: text(c, "category"),
                })
                .collect(),
        }
    }

    /// Whether `id` (`<category>/<Name>`) is a Forge component.
    fn contains(&self, id: &str) -> bool {
        self.components.iter().any(|c| c.id == id)
    }

    /// Forge's components in `category`, in manifest order.
    fn in_category<'a>(&'a self, category: &'a str) -> impl Iterator<Item = &'a ForgeComponent> {
        self.components
            .iter()
            .filter(move |c| c.category == category)
    }
}

/// The manifest, read at compile time so a regenerated manifest rebuilds the
/// gallery.
static FORGE: std::sync::LazyLock<ForgeManifest> =
    std::sync::LazyLock::new(|| ForgeManifest::parse(include_str!("../../../forge/manifest.json")));

/// A gallery category other than `Foundations` and `Engine` is a Forge DS
/// category, so a section filed under it can claim that category's
/// components and the index page can list the ones still missing.
#[test]
fn gallery_categories_are_forge_categories() {
    for category in Category::ALL {
        if matches!(category, Category::Foundations | Category::Engine) {
            continue;
        }
        assert!(
            FORGE.categories.iter().any(|c| c == category.name()),
            "gallery category {:?} is not in forge/manifest.json",
            category.name()
        );
    }
    assert!(
        !FORGE
            .categories
            .iter()
            .any(|c| c == "foundations" || c == "engine"),
        "the gallery's own categories must not collide with Forge's"
    );
}

/// A wrapping grid of labeled preview cells.
///
/// `cell` reserves a `w`×`h` content box, draws its label just above it, and
/// returns the content `Rect`. Cells flow left-to-right and wrap when they run
/// past `max_x`. `section` breaks to a new row and draws a header.
struct Flow {
    x0: f32,
    y0: f32,
    max_x: f32,
    cur_x: f32,
    cur_y: f32,
    row_h: f32,
    col_gap: f32,
    row_gap: f32,
    /// Index into `sections` of the section cells go to.
    current_section: Option<usize>,
    sections: Vec<GallerySection>,
    cells: Vec<GalleryCell>,
}

impl Flow {
    fn new(x0: f32, y0: f32, max_x: f32) -> Self {
        Self {
            x0,
            y0,
            max_x,
            cur_x: x0,
            cur_y: y0,
            row_h: 0.0,
            col_gap: 22.0,
            row_gap: 16.0,
            current_section: None,
            sections: Vec::new(),
            cells: Vec::new(),
        }
    }

    /// Break to a new row and draw a section header for one catalogue entry:
    /// `component` in `category`, with an optional one-line `subtitle` (`""`
    /// for none). Use Forge's component name where Forge has the component:
    /// the section then claims the manifest id `<category>/<component>`, and
    /// the index page and `coverage.json` count it as covered. Each
    /// `(category, component)` gets exactly one section. A section that also
    /// shows other Forge components claims them with [`Flow::claim`].
    fn section(
        &mut self,
        list: &mut DrawList,
        category: Category,
        component: &'static str,
        subtitle: &'static str,
    ) -> f32 {
        if self.cur_x > self.x0 {
            self.cur_y += self.row_h;
        }
        // Extra gap above a header (except the very first one).
        if self.cur_y > self.y0 {
            self.cur_y += self.row_gap * 1.5;
        }
        self.cur_x = self.x0;
        self.row_h = 0.0;
        let heading = TextBlock::new(component, self.x0, self.cur_y)
            .with_size(15.0)
            .with_color(120, 180, 255);
        let (heading_w, _) = list.measure_block(&heading);
        list.text(heading);
        let tag = if subtitle.is_empty() {
            category.name().to_owned()
        } else {
            format!("{} · {subtitle}", category.name())
        };
        list.text(
            TextBlock::new(tag, self.x0 + heading_w + 10.0, self.cur_y + 3.0)
                .with_size(LABEL_SIZE)
                .with_color(110, 120, 135),
        );
        let section_top = self.cur_y;
        if let Some(previous) = self.sections.last_mut() {
            previous.bottom = section_top - self.row_gap * 1.5;
        }
        self.current_section = Some(self.sections.len());
        self.sections.push(GallerySection {
            category,
            component,
            subtitle,
            claims: Vec::new(),
            top: section_top,
            bottom: section_top,
        });
        self.cur_y += 24.0;
        section_top
    }

    /// Claim the Forge component `id` (`<category>/<Name>`, from
    /// `forge/manifest.json`) for the current section as well as its own: for
    /// a section that shows a Forge component other than the one it is named
    /// after. Several sections may claim one id.
    fn claim(&mut self, id: &'static str) {
        assert!(
            FORGE.contains(id),
            "gallery claims {id:?}, which is not in forge/manifest.json"
        );
        let section = self
            .current_section
            .expect("a claim must belong to a section");
        self.sections[section].claims.push(id);
    }

    fn finish_sections(&mut self) {
        let bottom = self.bottom();
        if let Some(last) = self.sections.last_mut() {
            last.bottom = bottom;
        }
    }

    /// Reserve a labeled `w`×`h` content cell; returns the content rect.
    fn cell(&mut self, list: &mut DrawList, label: &str, w: f32, h: f32) -> Rect {
        // A cell is as wide as its content or its label, whichever is larger,
        // so labels never overlap the neighbouring cell.
        let cell_w = w.max(label.chars().count() as f32 * LABEL_CHAR_W);
        if self.cur_x + cell_w > self.max_x && self.cur_x > self.x0 {
            self.cur_x = self.x0;
            self.cur_y += self.row_h + self.row_gap;
            self.row_h = 0.0;
        }
        list.text(
            TextBlock::new(label, self.cur_x, self.cur_y)
                .with_size(LABEL_SIZE)
                .with_color(150, 160, 180),
        );
        let content = Rect::new(self.cur_x, self.cur_y + LABEL_H, w, h);
        let section = self
            .current_section
            .expect("gallery cells must belong to a section");
        if !label.is_empty() {
            self.cells
                .push(GalleryCell::new(section, label, content, cell_w));
        }
        self.cur_x += cell_w + self.col_gap;
        self.row_h = self.row_h.max(LABEL_H + h);
        content
    }

    /// Reserve at least `content_h` of vertical space (measured from the last
    /// cell's content-rect top) for the current row. Use this for content that
    /// *paints taller than the `cell` rect it was handed* — an open `Dropdown`
    /// overlay or an auto-advancing `UiContext` verb stack — so the following
    /// row starts below it instead of underneath it.
    fn reserve(&mut self, content_h: f32) {
        self.row_h = self.row_h.max(LABEL_H + content_h);
        if let Some(cell) = self.cells.last_mut() {
            cell.rect.height = cell.rect.height.max(LABEL_H + content_h);
        }
    }

    /// The y just below all content drawn so far.
    fn bottom(&self) -> f32 {
        self.cur_y + self.row_h
    }
}

/// One catalogue entry: a component's section of the canvas.
struct GallerySection {
    category: Category,
    component: &'static str,
    subtitle: &'static str,
    /// Forge component ids claimed by [`Flow::claim`], beyond the section's own.
    claims: Vec<&'static str>,
    top: f32,
    bottom: f32,
}

/// One labeled preview cell inside a section.
struct GalleryCell {
    /// Index of the section the cell belongs to.
    section: usize,
    /// The cell label, as drawn.
    label: String,
    file_stem: String,
    rect: Rect,
}

impl GalleryCell {
    /// `cell_w` is the cell's full width: its content's or its label's,
    /// whichever is wider, so the crop never cuts the label off.
    fn new(section: usize, label: &str, content: Rect, cell_w: f32) -> Self {
        Self {
            section,
            label: label.to_owned(),
            file_stem: file_stem(label),
            rect: Rect::new(
                content.x,
                content.y - LABEL_H,
                cell_w,
                content.height + LABEL_H,
            ),
        }
    }
}

/// A lowercase, dash-separated file name for `title`.
fn file_stem(title: &str) -> String {
    let mut stem = String::with_capacity(title.len());
    let mut needs_separator = false;
    for ch in title.chars() {
        if ch.is_ascii_alphanumeric() {
            if needs_separator && !stem.is_empty() {
                stem.push('-');
            }
            stem.push(ch.to_ascii_lowercase());
            needs_separator = false;
        } else {
            needs_separator = true;
        }
    }
    stem
}

/// Most canvas rows rendered in one page. Well inside every adapter's texture
/// limit, and pages split between sections, so the gallery can grow without
/// bound as long as no single section is taller than this.
const PAGE_MAX: u32 = 4096;
/// Margin around a section image, in pixels.
const SECTION_MARGIN: u32 = 10;
/// Margin around a cell image, in pixels. Smaller than `SECTION_MARGIN`, so a
/// cell's image fits in its section's page.
const CELL_MARGIN: u32 = 6;

/// One rendered horizontal strip of the canvas, starting `top` rows down.
struct GalleryPage {
    top: u32,
    img: image::RgbaImage,
}

/// Keep an exact component name for focused visual verification. Remap cell
/// section indexes so the same save path works for filtered and full galleries.
fn filter_gallery(sections: &mut Vec<GallerySection>, cells: &mut Vec<GalleryCell>, name: &str) {
    let mut remap = vec![None; sections.len()];
    let mut next = 0;
    for (i, section) in sections.iter().enumerate() {
        if section.component == name {
            remap[i] = Some(next);
            next += 1;
        }
    }
    assert!(next > 0, "unknown gallery component {name:?}");
    sections.retain(|section| section.component == name);
    cells.retain_mut(|cell| {
        if let Some(index) = remap[cell.section] {
            cell.section = index;
            true
        } else {
            false
        }
    });
}

#[test]
fn component_filter_matches_exactly_and_remaps_cells() {
    let mut sections = vec![
        GallerySection {
            category: Category::Data,
            component: "LineChartExtra",
            subtitle: "",
            claims: Vec::new(),
            top: 0.0,
            bottom: 10.0,
        },
        GallerySection {
            category: Category::Data,
            component: "LineChart",
            subtitle: "",
            claims: Vec::new(),
            top: 10.0,
            bottom: 20.0,
        },
    ];
    let mut cells = vec![
        GalleryCell::new(0, "other", Rect::new(0.0, 0.0, 10.0, 10.0), 10.0),
        GalleryCell::new(1, "kept", Rect::new(0.0, 10.0, 10.0, 10.0), 10.0),
    ];
    filter_gallery(&mut sections, &mut cells, "LineChart");
    assert_eq!(sections.len(), 1);
    assert_eq!(sections[0].component, "LineChart");
    assert_eq!(cells.len(), 1);
    assert_eq!((cells[0].section, cells[0].label.as_str()), (0, "kept"));
}

/// Everything `render_gallery_page` draws: the widget layers, plus the
/// backdrop-blur demo (a stand-in game scene blurred into `blur_rect`, with a
/// crisp panel on top).
struct GalleryScene<'a> {
    device: &'a wgpu::Device,
    queue: &'a wgpu::Queue,
    format: wgpu::TextureFormat,
    /// The theme background, as a clear value for this renderer's target.
    clear: Srgb,
    layers: &'a LayerStack,
    backdrop: &'a DrawList,
    blur_rect: Rect,
    panel: &'a DrawList,
}

/// The canvas area a section's image shows, before its margin.
fn section_rect(section: &GallerySection) -> Rect {
    Rect::new(
        20.0,
        section.top,
        (W - 40) as f32,
        section.bottom - section.top,
    )
}

/// The canvas rows a section's image covers, margin included — the same rows
/// `crop_with_margin` cuts.
fn section_rows(section: &GallerySection) -> (u32, u32) {
    let rect = section_rect(section);
    let top = (rect.y.floor().max(0.0) as u32).saturating_sub(SECTION_MARGIN);
    let bottom = rect.bottom().ceil().max(0.0) as u32 + SECTION_MARGIN;
    (top, bottom)
}

/// Split the canvas into pages of at most `PAGE_MAX` rows, each holding whole
/// sections: `(top, bottom)` row ranges, in canvas order.
fn page_spans(sections: &[GallerySection]) -> Vec<(u32, u32)> {
    let mut spans = Vec::new();
    let mut page: Option<(u32, u32)> = None;
    for section in sections {
        let (top, bottom) = section_rows(section);
        assert!(
            bottom - top <= PAGE_MAX,
            "gallery section {}/{} is {}px tall, over the {PAGE_MAX}px page; split it",
            section.category.name(),
            section.component,
            bottom - top
        );
        page = Some(match page {
            Some((page_top, page_bottom)) if bottom - page_top <= PAGE_MAX => {
                (page_top, page_bottom.max(bottom))
            }
            Some(full) => {
                spans.push(full);
                (top, bottom)
            }
            None => (top, bottom),
        });
    }
    spans.extend(page);
    spans
}

/// A `W`-wide render target (or backdrop) texture, `height` rows tall.
fn page_texture(
    scene: &GalleryScene,
    label: &str,
    height: u32,
    usage: wgpu::TextureUsages,
) -> wgpu::Texture {
    scene.device.create_texture(&wgpu::TextureDescriptor {
        label: Some(label),
        size: wgpu::Extent3d {
            width: W,
            height,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: scene.format,
        usage: wgpu::TextureUsages::RENDER_ATTACHMENT | usage,
        view_formats: &[],
    })
}

/// Clear `view` to `clear` (the renderer loads, rather than clears, its
/// target). The gallery's targets are all `Rgba8Unorm`, so they take an
/// [`Srgb`] and a value built for a linear-light target won't compile here.
fn clear_view(encoder: &mut wgpu::CommandEncoder, view: &wgpu::TextureView, clear: Srgb) {
    let color = clear.color();
    encoder.begin_render_pass(&wgpu::RenderPassDescriptor {
        label: Some("gallery clear"),
        color_attachments: &[Some(wgpu::RenderPassColorAttachment {
            view,
            depth_slice: None,
            resolve_target: None,
            ops: wgpu::Operations {
                load: wgpu::LoadOp::Clear(color),
                store: wgpu::StoreOp::Store,
            },
        })],
        depth_stencil_attachment: None,
        timestamp_writes: None,
        occlusion_query_set: None,
        multiview_mask: None,
    });
}

/// Render canvas rows `top..bottom` through the renderer's view origin and
/// read them back.
fn render_gallery_page(
    ui: &mut UiRenderer,
    scene: &GalleryScene,
    top: u32,
    bottom: u32,
) -> GalleryPage {
    let (device, queue) = (scene.device, scene.queue);
    let h = bottom - top;
    let viewport = (W, h);
    ui.set_view_origin(0.0, top as f32);

    let target = page_texture(scene, "gallery page", h, wgpu::TextureUsages::COPY_SRC);
    let view = target.create_view(&wgpu::TextureViewDescriptor::default());

    // The blur demo, when its cell is on this page: render the stand-in scene
    // first. It is its own submission, so its own frame for the renderer's
    // arenas.
    let blur = scene.blur_rect;
    let backdrop = (blur.y < bottom as f32 && blur.bottom() > top as f32).then(|| {
        let tex = page_texture(scene, "blur scene", h, wgpu::TextureUsages::TEXTURE_BINDING);
        let backdrop_view = tex.create_view(&wgpu::TextureViewDescriptor::default());
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("scene encoder"),
        });
        ui.begin_frame();
        clear_view(
            &mut encoder,
            &backdrop_view,
            Srgb::new([0.05, 0.06, 0.10, 1.0]),
        );
        ui.render(
            device,
            queue,
            &mut encoder,
            &backdrop_view,
            viewport,
            1.0,
            scene.backdrop,
        );
        queue.submit(Some(encoder.finish()));
        backdrop_view
    });

    // bytes_per_row must be 256-aligned for wgpu copy.
    let row_stride = W * 4;
    let bytes_per_row = (row_stride + 255) & !255;
    let readback = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("gallery readback"),
        size: (bytes_per_row * h) as u64,
        usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
        mapped_at_creation: false,
    });

    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("gallery encoder"),
    });
    // Everything from here to the `queue.submit` below — the widget stack, the
    // blurred backdrop and the PAUSED panel — is one submission, hence one
    // frame (see `UiRenderer::begin_frame`).
    ui.begin_frame();
    clear_view(&mut encoder, &view, scene.clear);
    ui.render_layers(
        device,
        queue,
        &mut encoder,
        &view,
        viewport,
        1.0,
        scene.layers,
    );
    if let Some(backdrop_view) = &backdrop {
        // Blur the scene into the reserved cell (a darkening scrim tint), then
        // draw the crisp panel on top.
        ui.blur_backdrop(
            device,
            queue,
            &mut encoder,
            &view,
            &Backdrop {
                view: backdrop_view,
                size: viewport,
                encoding: ColorEncoding::Srgb,
            },
            blur,
            viewport,
            1.0,
            &BlurParams {
                radius: 9.0,
                downsample: 2,
                tint: [0.62, 0.64, 0.72, 1.0],
            },
        );
        ui.render(
            device,
            queue,
            &mut encoder,
            &view,
            viewport,
            1.0,
            scene.panel,
        );
    }
    encoder.copy_texture_to_buffer(
        wgpu::TexelCopyTextureInfo {
            texture: &target,
            mip_level: 0,
            origin: wgpu::Origin3d::ZERO,
            aspect: wgpu::TextureAspect::All,
        },
        wgpu::TexelCopyBufferInfo {
            buffer: &readback,
            layout: wgpu::TexelCopyBufferLayout {
                offset: 0,
                bytes_per_row: Some(bytes_per_row),
                rows_per_image: Some(h),
            },
        },
        wgpu::Extent3d {
            width: W,
            height: h,
            depth_or_array_layers: 1,
        },
    );
    queue.submit(Some(encoder.finish()));
    ui.set_view_origin(0.0, 0.0);

    let slice = readback.slice(..);
    slice.map_async(wgpu::MapMode::Read, |r| r.expect("map"));
    device
        .poll(wgpu::PollType::wait_indefinitely())
        .expect("failed to wait for the GPU");
    let data = slice
        .get_mapped_range()
        .expect("failed to read the mapped readback buffer");

    // De-pad: the GPU buffer rows are 256-aligned (`bytes_per_row`), but a
    // tightly-packed RGBA image expects `row_stride` (W*4) per row. Copy each
    // row's real bytes, dropping the alignment padding — otherwise every row
    // drifts by the padding amount and the image shears diagonally.
    let row_stride = row_stride as usize;
    let bpr = bytes_per_row as usize;
    let mut pixels = Vec::with_capacity(row_stride * h as usize);
    for row in 0..h as usize {
        let start = row * bpr;
        pixels.extend_from_slice(&data[start..start + row_stride]);
    }
    let img = image::RgbaImage::from_raw(W, h, pixels).expect("image from raw");
    GalleryPage { top, img }
}

/// Cut canvas `rect`, grown by `margin`, out of the page that holds it.
fn crop_with_margin(pages: &[GalleryPage], rect: Rect, margin: u32) -> image::RgbaImage {
    let left = (rect.x.floor().max(0.0) as u32).saturating_sub(margin);
    let top = (rect.y.floor().max(0.0) as u32).saturating_sub(margin);
    let right = (rect.right().ceil().max(0.0) as u32 + margin).min(W);
    let bottom = rect.bottom().ceil().max(0.0) as u32 + margin;
    assert!(right > left && bottom > top, "gallery crop is empty");
    let page = pages
        .iter()
        .find(|page| page.top <= top && bottom <= page.top + page.img.height())
        .unwrap_or_else(|| panic!("gallery crop rows {top}..{bottom} span two pages"));
    image::imageops::crop_imm(&page.img, left, top - page.top, right - left, bottom - top)
        .to_image()
}

/// One theme the gallery renders in.
struct GalleryTheme {
    /// Its directory under the output directory, and its key on the index
    /// page: lowercase ASCII.
    dir: &'static str,
    /// Its name as the index page shows it.
    label: String,
    theme: Theme,
}

/// The themes the gallery renders in, the first being the one the index
/// page opens on: Overlay (the default) and Forge, or the theme preset in the
/// TOML file `GAMEUI_PRESET` names (which needs `--features preset`) and
/// Forge, the template every preset re-skins.
fn gallery_themes() -> Vec<GalleryTheme> {
    let forge = GalleryTheme {
        dir: "forge",
        label: "Forge".to_owned(),
        theme: Theme::forge(),
    };
    let first = match std::env::var_os("GAMEUI_PRESET") {
        None => GalleryTheme {
            dir: "overlay",
            label: "Overlay".to_owned(),
            theme: Theme::overlay(),
        },
        Some(path) => {
            let (label, theme) = load_preset(std::path::Path::new(&path));
            GalleryTheme {
                dir: "preset",
                label,
                theme,
            }
        }
    };
    vec![first, forge]
}

/// The preset in the TOML file at `path`: its name and its theme.
#[cfg(feature = "preset")]
fn load_preset(path: &std::path::Path) -> (String, Theme) {
    let text = std::fs::read_to_string(path)
        .unwrap_or_else(|e| panic!("read GAMEUI_PRESET {}: {e}", path.display()));
    let preset = wgpu_gameui::ThemePreset::from_toml(&text)
        .unwrap_or_else(|e| panic!("GAMEUI_PRESET {}: {e}", path.display()));
    eprintln!(
        "rendering in preset {:?} from {}",
        preset.name,
        path.display()
    );
    let theme = preset.resolve();
    (preset.name, theme)
}

#[cfg(not(feature = "preset"))]
fn load_preset(path: &std::path::Path) -> (String, Theme) {
    panic!(
        "GAMEUI_PRESET={} needs the preset feature: add `--features preset`",
        path.display()
    )
}

/// Where under `test_output/` the gallery writes: `widget_gallery` for the
/// built-in themes, `widget_gallery-<file stem>` for a preset, so rendering a
/// preset never replaces their images.
fn gallery_output_name() -> String {
    match std::env::var_os("GAMEUI_PRESET") {
        None => "widget_gallery".to_owned(),
        Some(path) => {
            let path = std::path::Path::new(&path);
            let stem = path.file_stem().unwrap_or(path.as_os_str());
            format!("widget_gallery-{}", stem.to_string_lossy())
        }
    }
}

/// Cut one theme's rendered pages into one image per section
/// (`<group>/<Component>.png`) and one per labeled cell
/// (`<group>/<Component>/<label>.png`) under `output_dir`, and return what
/// was saved for the index page.
fn save_gallery_images(
    output_dir: &str,
    pages: &[GalleryPage],
    sections: &[GallerySection],
    cells: &[GalleryCell],
) -> Vec<IndexEntry> {
    let mut seen = std::collections::HashSet::with_capacity(sections.len());
    let mut entries = Vec::with_capacity(sections.len());
    for section in sections {
        let (category, component) = (section.category.name(), section.component);
        assert!(
            section.bottom > section.top,
            "gallery section {category}/{component} is empty"
        );
        assert!(
            seen.insert((section.category, component)),
            "two gallery sections are both {category}/{component}; merge them"
        );
        assert!(
            !component.is_empty() && component.chars().all(|c| c.is_ascii_alphanumeric()),
            "gallery component {component:?} must be a PascalCase name"
        );
        std::fs::create_dir_all(format!("{output_dir}/{category}/{component}"))
            .expect("create gallery image directories");
        let section_img = crop_with_margin(pages, section_rect(section), SECTION_MARGIN);
        let file = format!("{category}/{component}.png");
        section_img
            .save(format!("{output_dir}/{file}"))
            .expect("save gallery section PNG");
        let own = format!("{category}/{component}");
        let mut forge_ids: Vec<String> = FORGE.contains(&own).then_some(own).into_iter().collect();
        for id in &section.claims {
            if !forge_ids.iter().any(|claimed| claimed == id) {
                forge_ids.push((*id).to_owned());
            }
        }
        entries.push(IndexEntry {
            category: section.category,
            component,
            subtitle: section.subtitle,
            forge_ids,
            file,
            size: section_img.dimensions(),
            cells: Vec::new(),
        });
    }

    // Per section, a repeated label gets a `-2`, `-3`, … suffix.
    let mut stem_counts = std::collections::HashMap::new();
    for cell in cells {
        let entry = &mut entries[cell.section];
        let count = stem_counts
            .entry((cell.section, cell.file_stem.as_str()))
            .or_insert(0usize);
        *count += 1;
        let stem = if *count == 1 {
            cell.file_stem.clone()
        } else {
            format!("{}-{}", cell.file_stem, *count)
        };
        let file = format!("{}/{}/{stem}.png", entry.category.name(), entry.component);
        let cell_img = crop_with_margin(pages, cell.rect, CELL_MARGIN);
        cell_img
            .save(format!("{output_dir}/{file}"))
            .expect("save gallery cell PNG");
        entry.cells.push(IndexCell {
            label: cell.label.clone(),
            file,
            size: cell_img.dimensions(),
        });
    }

    let claimed: std::collections::HashSet<&str> = entries
        .iter()
        .flat_map(|e| e.forge_ids.iter().map(String::as_str))
        .collect();
    let covered = claimed.len();
    let forge_total = FORGE.components.len();
    eprintln!(
        "wrote {} section and {} cell images to {output_dir} \
         ({covered} of {forge_total} Forge components)",
        sections.len(),
        cells.len()
    );
    entries
}

/// One theme's images on the gallery index page.
struct ThemeImages {
    /// [`GalleryTheme::dir`]: the images' directory, relative to the page.
    dir: &'static str,
    label: String,
    entries: Vec<IndexEntry>,
}

impl ThemeImages {
    /// This theme's image of the section `component` in `category`.
    fn entry(&self, category: Category, component: &str) -> Option<&IndexEntry> {
        self.entries
            .iter()
            .find(|e| e.category == category && e.component == component)
    }
}

/// One section on the gallery index page, with its images in one theme.
struct IndexEntry {
    category: Category,
    component: &'static str,
    subtitle: &'static str,
    /// The Forge components (manifest ids) the section claims: its own, if
    /// Forge has it, and any it claims with [`Flow::claim`].
    forge_ids: Vec<String>,
    /// Section image path, relative to its theme's directory.
    file: String,
    /// Section image size in pixels.
    size: (u32, u32),
    cells: Vec<IndexCell>,
}

/// One cell image on the gallery index page, in one theme.
struct IndexCell {
    label: String,
    /// Path relative to its theme's directory; the same in every theme.
    file: String,
    /// Image size in pixels.
    size: (u32, u32),
}

/// Write one image in every theme into `out`: a figure per theme, each
/// hidden unless its theme is the one shown (or all are, side by side).
/// `image` finds a theme's file and size; a theme that didn't draw it gets a
/// note instead.
fn theme_figures<'t>(
    out: &mut String,
    themes: &'t [ThemeImages],
    alt: &str,
    image: impl Fn(&'t ThemeImages) -> Option<(&'t str, (u32, u32))>,
) {
    use std::fmt::Write as _;
    out.push_str(r#"<div class="themes">"#);
    for theme in themes {
        let (dir, label) = (theme.dir, html_escape(&theme.label));
        match image(theme) {
            Some((file, (w, h))) => writeln!(
                out,
                r#"<figure class="t t-{dir}"><img src="{dir}/{file}" loading="lazy" style="--w:{w};--h:{h}" alt="{alt} · {label}"><figcaption class="theme-name">{label}</figcaption></figure>"#
            ),
            None => writeln!(
                out,
                r#"<figure class="t t-{dir}"><p class="absent">Not drawn in {label}</p></figure>"#
            ),
        }
        .unwrap();
    }
    out.push_str("</div>\n");
}

/// Escape text for HTML element content and quoted attribute values.
fn html_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

/// A self-contained page for browsing the gallery. On the left, a
/// filterable list of the groups and their components, with Forge's missing
/// ones greyed out, and the theme to show; on the right, each component's
/// section image with its cell images (folded), at a chosen pixel zoom. The
/// first theme's sections make the list.
fn gallery_index_html(themes: &[ThemeImages]) -> String {
    use std::fmt::Write as _;

    let entries = &themes[0].entries;
    let claimed: std::collections::HashSet<&str> = entries
        .iter()
        .flat_map(|e| e.forge_ids.iter().map(String::as_str))
        .collect();
    // The gallery's own Foundations first, then every Forge category (whether
    // the gallery has a section in it or not), then Engine.
    let groups = std::iter::once(Category::Foundations.name())
        .chain(FORGE.categories.iter().map(String::as_str))
        .chain(std::iter::once(Category::Engine.name()));
    let mut nav = String::new();
    let mut body = String::new();
    let mut missing_total = Vec::new();
    for g in groups {
        let forge: Vec<&str> = FORGE.in_category(g).map(|c| c.name.as_str()).collect();
        let mut in_group: Vec<&IndexEntry> =
            entries.iter().filter(|e| e.category.name() == g).collect();
        // Forge's components in Forge's order, then gameui's own by name.
        in_group.sort_by_key(|e| {
            let forge_index = forge.iter().position(|name| *name == e.component);
            (forge_index.unwrap_or(usize::MAX), e.component)
        });
        let missing: Vec<&str> = FORGE
            .in_category(g)
            .filter(|c| !claimed.contains(c.id.as_str()))
            .map(|c| c.name.as_str())
            .collect();
        if in_group.is_empty() && missing.is_empty() {
            continue;
        }
        missing_total.extend(missing.iter().map(|name| (g, *name)));

        let count = if forge.is_empty() {
            in_group.len().to_string()
        } else {
            format!("{} / {}", forge.len() - missing.len(), forge.len())
        };
        writeln!(
            nav,
            r##"<div class="group"><h3><a href="#{g}">{g}</a> <span class="count">{count}</span></h3><ul>"##
        )
        .unwrap();
        writeln!(body, r#"<div class="group" id="{g}"><h2>{g}</h2>"#).unwrap();
        for entry in &in_group {
            let c = entry.component;
            let id = format!("{g}-{c}");
            let own = !forge.is_empty() && !forge.contains(&c);
            let tag = if own {
                r#" <span class="tag">not in Forge</span>"#
            } else {
                ""
            };
            writeln!(nav, r##"<li><a href="#{id}">{c}</a>{tag}</li>"##).unwrap();

            let mut search = format!("{g} {c} {}", entry.subtitle);
            for cell in &entry.cells {
                search.push(' ');
                search.push_str(&cell.label);
            }
            let search = html_escape(&search);
            let subtitle = html_escape(entry.subtitle);
            writeln!(
                body,
                r##"<section id="{id}" data-search="{search}">
<h3><a href="#{id}">{c}</a> <span class="subtitle">{subtitle}</span>{tag}</h3>"##
            )
            .unwrap();
            theme_figures(&mut body, themes, c, |theme| {
                theme
                    .entry(entry.category, c)
                    .map(|e| (e.file.as_str(), e.size))
            });
            if !entry.cells.is_empty() {
                writeln!(
                    body,
                    "<details><summary>{} cells</summary><div class=\"grid\">",
                    entry.cells.len()
                )
                .unwrap();
                for cell in &entry.cells {
                    let label = html_escape(&cell.label);
                    body.push_str("<figure>");
                    theme_figures(&mut body, themes, &label, |theme| {
                        let cells = &theme.entry(entry.category, c)?.cells;
                        let same = cells.iter().find(|other| other.file == cell.file)?;
                        Some((same.file.as_str(), same.size))
                    });
                    writeln!(body, "<figcaption>{label}</figcaption></figure>").unwrap();
                }
                body.push_str("</div></details>\n");
            }
            body.push_str("</section>\n");
        }
        for name in &missing {
            writeln!(nav, r#"<li class="missing">{name}</li>"#).unwrap();
        }
        if !missing.is_empty() {
            writeln!(
                body,
                r#"<p class="missing">Missing Forge components: {}</p>"#,
                missing.join(", ")
            )
            .unwrap();
        }
        nav.push_str("</ul></div>\n");
        body.push_str("</div>\n");
    }

    let forge_total = FORGE.components.len();
    let covered = forge_total - missing_total.len();
    let missing_list = missing_total
        .iter()
        .map(|(g, name)| format!(r##"<a href="#{g}">{g}</a>/{name}"##))
        .collect::<Vec<_>>()
        .join(", ");
    let summary = format!(
        r#"<p class="summary">Forge coverage: <b>{covered} of {forge_total}</b> components. Missing: {missing_list}</p>"#
    );

    // One theme shows at a time, or all of them side by side.
    let mut theme_options = String::new();
    let mut theme_css = String::new();
    for theme in themes {
        let (dir, label) = (theme.dir, html_escape(&theme.label));
        writeln!(
            theme_options,
            r#"<option value="{dir}">Theme: {label}</option>"#
        )
        .unwrap();
        writeln!(
            theme_css,
            r#"body[data-theme="{dir}"] .t:not(.t-{dir}) {{ display: none; }}"#
        )
        .unwrap();
    }
    if themes.len() > 1 {
        theme_options.push_str(r#"<option value="all">Themes side by side</option>"#);
    }
    let theme_dirs = themes
        .iter()
        .map(|theme| format!("\"{}\"", theme.dir))
        .collect::<Vec<_>>()
        .join(", ");
    let first_dir = themes[0].dir;

    format!(
        r##"<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>wgpu-gameui widget gallery</title>
<style>
:root {{ --zoom: 1; color-scheme: dark; }}
body {{ margin: 0; display: flex; background: #0b0d10; color: #c8d0d8;
  font: 13px/1.4 system-ui, sans-serif; }}
nav {{ position: sticky; top: 0; height: 100vh; overflow-y: auto; flex: none;
  width: 280px; padding: 12px; box-sizing: border-box; border-right: 1px solid #222; }}
nav input, nav select {{ width: 100%; box-sizing: border-box; margin-bottom: 8px; }}
nav h3 {{ font-size: 12px; margin: 12px 0 2px; text-transform: uppercase; letter-spacing: 0.08em; }}
nav h3 a {{ color: #c8d0d8; text-decoration: none; }}
nav ul {{ list-style: none; margin: 0; padding: 0; }}
nav li {{ display: flex; align-items: baseline; gap: 6px; }}
nav li a {{ padding: 1px 4px; color: #9ab; text-decoration: none; }}
nav li a:hover {{ background: #1a1f25; color: #def; }}
nav li.missing {{ padding: 1px 4px; color: #5a636c; text-decoration: line-through; }}
.count {{ color: #6a737b; font-weight: normal; letter-spacing: 0; }}
.tag {{ font-size: 10px; color: #8a7a55; border: 1px solid #4a4030; border-radius: 3px;
  padding: 0 4px; font-weight: normal; }}
main {{ flex: 1; padding: 12px 24px; min-width: 0; }}
.summary {{ color: #9ab; margin: 0 0 16px; }}
.summary a {{ color: #9ab; }}
h2 {{ font-size: 13px; margin: 24px 0 12px; padding-bottom: 4px; border-bottom: 1px solid #222;
  text-transform: uppercase; letter-spacing: 0.08em; color: #c8d0d8; scroll-margin-top: 12px; }}
section {{ margin-bottom: 28px; scroll-margin-top: 12px; }}
h3 {{ font-size: 15px; margin: 0 0 8px; }}
h3 a {{ color: #78b4ff; text-decoration: none; }}
.subtitle {{ color: #8a96a3; font-size: 12px; font-weight: normal; }}
p.missing {{ color: #6a737b; }}
main img {{ display: block; image-rendering: pixelated; cursor: zoom-in;
  width: calc(var(--w) * var(--zoom) * 1px); height: calc(var(--h) * var(--zoom) * 1px); }}
#lightbox {{ position: fixed; inset: 0; z-index: 10; display: flex; flex-direction: column;
  align-items: center; justify-content: center; gap: 8px; background: rgb(0 0 0 / 0.88);
  cursor: zoom-out; }}
#lightbox.hidden {{ display: none; }}
#lightbox img {{ image-rendering: pixelated; }}
#lightbox p {{ margin: 0; color: #9ab; }}
details {{ margin-top: 8px; }}
summary {{ cursor: pointer; color: #9ab; }}
.grid {{ display: flex; flex-wrap: wrap; gap: 16px; margin-top: 8px; align-items: flex-start; }}
figure {{ margin: 0; }}
figcaption {{ color: #8a96a3; font-size: 12px; margin-top: 4px; }}
.hidden {{ display: none; }}
.themes {{ display: flex; flex-wrap: wrap; gap: 16px; align-items: flex-start; }}
.themes > figure {{ margin: 0; }}
.theme-name {{ display: none; color: #8a96a3; font-size: 11px; margin-top: 2px; }}
body[data-theme="all"] .theme-name {{ display: block; }}
p.absent {{ margin: 0; color: #6a737b; font-style: italic; }}
{theme_css}</style>
</head>
<body data-theme="{first_dir}">
<nav>
<input id="filter" type="search" placeholder="Filter components" autofocus>
<select id="theme" title="T flips between the themes">
{theme_options}</select>
<select id="zoom">
<option value="1">Zoom 1×</option><option value="2">Zoom 2×</option>
<option value="3">Zoom 3×</option><option value="4">Zoom 4×</option>
</select>
{nav}</nav>
<main>
{summary}
{body}</main>
<div id="lightbox" class="hidden"><img alt=""><p></p></div>
<script>
const filter = document.getElementById("filter");
filter.addEventListener("input", () => {{
  const query = filter.value.toLowerCase();
  for (const section of document.querySelectorAll("main section")) {{
    const hide = !section.dataset.search.toLowerCase().includes(query);
    section.classList.toggle("hidden", hide);
    document.querySelector(`nav a[href="#${{section.id}}"]`).parentElement
      .classList.toggle("hidden", hide);
  }}
  for (const item of document.querySelectorAll("nav li.missing")) {{
    item.classList.toggle("hidden", !item.textContent.toLowerCase().includes(query));
  }}
  // A group with nothing left to show folds away while filtering.
  for (const group of document.querySelectorAll(".group")) {{
    const empty = !group.querySelector("section:not(.hidden), li:not(.hidden)");
    group.classList.toggle("hidden", query !== "" && empty);
  }}
}});
document.getElementById("zoom").addEventListener("change", (event) => {{
  document.documentElement.style.setProperty("--zoom", event.target.value);
}});
// The theme shown, remembered across reloads where the browser lets us. T
// (outside the filter box) flips to the next theme.
const themes = [{theme_dirs}];
const themeSelect = document.getElementById("theme");
function showTheme(theme) {{
  document.body.dataset.theme = theme;
  themeSelect.value = theme;
  try {{ localStorage.setItem("gallery-theme", theme); }} catch {{}}
}}
try {{
  const saved = localStorage.getItem("gallery-theme");
  if (saved && [...themeSelect.options].some((o) => o.value === saved)) showTheme(saved);
}} catch {{}}
themeSelect.addEventListener("change", () => showTheme(themeSelect.value));
document.addEventListener("keydown", (event) => {{
  if (event.key !== "t" && event.key !== "T") return;
  if (event.ctrlKey || event.metaKey || event.altKey) return;
  if (event.target.matches("input, select, textarea")) return;
  const at = themes.indexOf(document.body.dataset.theme);
  showTheme(themes[(at + 1) % themes.length]);
}});
// Clicking an image shows it big on this page (never a new tab). It is
// scaled to fit the window: whole-number steps when it fits at 1× or more so
// the pixels stay crisp, shrunk to fit otherwise. Click or Escape closes it.
const lightbox = document.getElementById("lightbox");
const lightboxImg = lightbox.querySelector("img");
const lightboxCaption = lightbox.querySelector("p");
function openLightbox(img) {{
  const w = img.naturalWidth, h = img.naturalHeight;
  let scale = Math.min((innerWidth - 48) / w, (innerHeight - 72) / h);
  if (scale >= 1) scale = Math.floor(scale);
  lightboxImg.src = img.src;
  lightboxImg.style.width = `${{w * scale}}px`;
  lightboxImg.style.height = `${{h * scale}}px`;
  lightboxCaption.textContent = `${{img.alt}} · ${{w}}×${{h}} at ${{Math.round(scale * 100)}}%`;
  lightbox.classList.remove("hidden");
}}
document.querySelector("main").addEventListener("click", (event) => {{
  if (event.target.tagName === "IMG") openLightbox(event.target);
}});
lightbox.addEventListener("click", () => lightbox.classList.add("hidden"));
document.addEventListener("keydown", (event) => {{
  if (event.key === "Escape") lightbox.classList.add("hidden");
}});
</script>
</body>
</html>
"##
    )
}

/// Size of the axis-aligned box around a `size` rect rotated by `angle`, plus
/// 2px for the anti-aliased edge — the cell a rotated sample needs.
fn rotated_bounds(size: [f32; 2], angle: f32) -> [f32; 2] {
    let (s, c) = angle.sin_cos();
    let (s, c) = (s.abs(), c.abs());
    [
        size[0] * c + size[1] * s + 2.0,
        size[0] * s + size[1] * c + 2.0,
    ]
}

fn solid_with_border(size: u32, fill: [u8; 4], border: [u8; 4], thickness: u32) -> Vec<u8> {
    let mut out = vec![0u8; (size * size * 4) as usize];
    for y in 0..size {
        for x in 0..size {
            let on_border =
                x < thickness || y < thickness || x >= size - thickness || y >= size - thickness;
            let c = if on_border { border } else { fill };
            let idx = ((y * size + x) * 4) as usize;
            out[idx..idx + 4].copy_from_slice(&c);
        }
    }
    out
}

#[test]
#[ignore = "needs a GPU adapter; writes PNGs and an index page for manual inspection"]
fn render_widget_gallery() {
    let output_dir = format!("test_output/{}", gallery_output_name());
    // Start from an empty directory so a renamed or removed section or cell
    // never leaves a stale PNG behind.
    match std::fs::remove_dir_all(&output_dir) {
        Ok(()) => {}
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => {}
        Err(err) => panic!("wipe {output_dir}: {err}"),
    }
    let themes: Vec<ThemeImages> = gallery_themes()
        .into_iter()
        .map(|GalleryTheme { dir, label, theme }| {
            eprintln!("rendering the gallery in {label}");
            let theme_dir = format!("{output_dir}/{dir}");
            let (pages, sections, cells) = render_gallery(theme, &theme_dir);
            let entries = save_gallery_images(&theme_dir, &pages, &sections, &cells);
            ThemeImages {
                dir,
                label,
                entries,
            }
        })
        .collect();
    let index = format!("{output_dir}/index.html");
    std::fs::write(&index, gallery_index_html(&themes)).expect("write gallery index");
    eprintln!("browse the gallery at {index}");
    // A filtered run draws one component, so its coverage would be wrong.
    if std::env::var_os("GAMEUI_GALLERY_COMPONENT").is_none() {
        let coverage = format!("{output_dir}/coverage.json");
        std::fs::write(&coverage, coverage_json(&themes, &git_rev())).expect("write coverage.json");
        eprintln!("wrote {coverage}");
    }
}

/// The gallery's Forge coverage, for `web/scripts/coverage.ts` to set beside
/// the web gallery's: for every manifest id a section claims, the sections
/// that claim it and their images in every theme (paths relative to the
/// output directory). `manifestDigest` and `gitRev` say which manifest and
/// which source the run drew, so a stale report shows as stale, not as
/// missing components.
fn coverage_json(themes: &[ThemeImages], git_rev: &str) -> String {
    let mut ids = serde_json::Map::new();
    for entry in &themes[0].entries {
        let section = format!("{}/{}", entry.category.name(), entry.component);
        let images: Vec<String> = themes
            .iter()
            .filter_map(|theme| {
                let file = &theme.entry(entry.category, entry.component)?.file;
                Some(format!("{}/{file}", theme.dir))
            })
            .collect();
        for id in &entry.forge_ids {
            let slot = ids
                .entry(id.clone())
                .or_insert_with(|| serde_json::json!({ "sections": [], "images": [] }));
            slot["sections"]
                .as_array_mut()
                .unwrap()
                .push(section.clone().into());
            let slot_images = slot["images"].as_array_mut().unwrap();
            slot_images.extend(images.iter().cloned().map(serde_json::Value::from));
        }
    }
    let report = serde_json::json!({
        "manifestDigest": FORGE.digest,
        "gitRev": git_rev,
        "themes": themes.iter().map(|t| t.dir).collect::<Vec<_>>(),
        "ids": ids,
    });
    serde_json::to_string_pretty(&report).unwrap() + "\n"
}

#[test]
fn coverage_lists_each_claimed_id_with_its_sections_and_images() {
    let entry = |category, component: &'static str, forge_ids: &[&str]| IndexEntry {
        category,
        component,
        subtitle: "",
        forge_ids: forge_ids.iter().map(|id| (*id).to_owned()).collect(),
        file: format!("{}/{component}.png", category.name()),
        size: (1, 1),
        cells: Vec::new(),
    };
    let theme = |dir| ThemeImages {
        dir,
        label: dir.to_owned(),
        entries: vec![
            entry(Category::Keys, "Key", &["keys/Key"]),
            entry(Category::Keys, "WellChip", &[]),
            entry(Category::Forms, "Checkbox", &["forms/Checkbox", "keys/Key"]),
        ],
    };
    let json = coverage_json(&[theme("overlay"), theme("forge")], "abc123");
    let report: serde_json::Value = serde_json::from_str(&json).unwrap();
    assert_eq!(report["manifestDigest"], FORGE.digest.as_str());
    assert_eq!(report["gitRev"], "abc123");
    assert_eq!(report["themes"], serde_json::json!(["overlay", "forge"]));
    assert_eq!(
        report["ids"]["keys/Key"],
        serde_json::json!({
            "sections": ["keys/Key", "forms/Checkbox"],
            "images": [
                "overlay/keys/Key.png", "forge/keys/Key.png",
                "overlay/forms/Checkbox.png", "forge/forms/Checkbox.png",
            ],
        })
    );
    assert_eq!(
        report["ids"].as_object().unwrap().len(),
        2,
        "WellChip claims nothing"
    );
}

/// The repository's `HEAD` commit, or `"unknown"` outside a git checkout.
fn git_rev() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|out| out.status.success())
        .and_then(|out| String::from_utf8(out.stdout).ok())
        .map_or_else(|| "unknown".to_owned(), |rev| rev.trim().to_owned())
}

/// Draw the whole gallery in `theme` and render it in pages, writing its
/// layout report as `<theme_dir>.debug.{txt,json}`. Returns the pages and
/// where on them each section and cell is.
fn render_gallery(
    theme: Theme,
    theme_dir: &str,
) -> (Vec<GalleryPage>, Vec<GallerySection>, Vec<GalleryCell>) {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle());
    let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::default(),
        compatible_surface: None,
        force_fallback_adapter: false,
        apply_limit_buckets: false,
    }))
    .expect("no GPU adapter available");

    // The canvas is rendered in pages of at most `PAGE_MAX` rows, so the
    // portable default limits are enough however tall the gallery grows.
    let (device, queue) = pollster::block_on(adapter.request_device(&wgpu::DeviceDescriptor {
        label: Some("gallery device"),
        ..Default::default()
    }))
    .expect("request device");

    // A non-sRGB target takes the renderer's direct path, where every blend
    // happens in sRGB space exactly like the browser — so this PNG is directly
    // comparable with the DesignSync cards.
    let format = wgpu::TextureFormat::Rgba8Unorm;
    let font_system = wgpu_gameui::shared_font_system();
    let mut ui = UiRenderer::new(&device, &queue, format, font_system.clone());
    // Every page's batches are checked against the brute-force oracle as they
    // are planned: the gallery is the widest set of real lists there is.
    ui.set_check_plan(true);

    // Real PNG art from assets/ — decoded through the same `load_image_file`
    // path the game uses, so the gallery doubles as a smoke test for it.
    let load = |ui: &mut UiRenderer, name: &str| {
        ui.load_image_file(format!("assets/{name}.png"), wgpu_gameui::Placement::Own)
            .unwrap_or_else(|e| panic!("load assets/{name}.png: {e:?}"))
    };
    let duck = load(&mut ui, "rubberduck");
    let ball = load(&mut ui, "soccerball");
    let car = load(&mut ui, "toycar");
    let board = load(&mut ui, "skateboard");
    let snow = load(&mut ui, "snowflake");
    let suitcase = load(&mut ui, "suitcase");

    // Synthetic sprites for primitives that show off tinting / nine-slice.
    let frame_pixels = solid_with_border(32, [180, 180, 200, 255], [60, 60, 90, 255], 4);
    let frame_sprite = ui
        .load_sprite_rgba8("frame", 32, 32, &frame_pixels, wgpu_gameui::Placement::Own)
        .expect("load the frame sprite");
    let nine_slice_id = ui.register_nine_slice("frame", frame_sprite, [4, 4, 4, 4]);
    #[cfg(feature = "phosphor-icons")]
    let video_picture = gallery_picture(&mut ui);
    // Every Forge cursor at 1×, and a few at 2× (what a Retina screen gets).
    #[cfg(feature = "forge-cursors")]
    let cursor_sprites = {
        let mut load = |icon: wgpu_gameui::CursorIcon, scale: f32| {
            let image = icon.image(scale);
            let sprite = ui
                .load_sprite_rgba8(
                    &format!("cursor-{}-{scale}", icon.name()),
                    image.width.into(),
                    image.height.into(),
                    image.rgba,
                    wgpu_gameui::Placement::Own,
                )
                .unwrap_or_else(|e| panic!("load the {} cursor: {e:?}", icon.name()));
            (icon, sprite, image.hotspot)
        };
        let one: Vec<_> = wgpu_gameui::CursorIcon::ALL
            .iter()
            .map(|&icon| load(icon, 1.0))
            .collect();
        let two: Vec<_> = [
            wgpu_gameui::CursorIcon::Default,
            wgpu_gameui::CursorIcon::Pointer,
            wgpu_gameui::CursorIcon::Text,
            wgpu_gameui::CursorIcon::ColResize,
            wgpu_gameui::CursorIcon::Build,
        ]
        .into_iter()
        .map(|icon| load(icon, 2.0))
        .collect();
        (one, two)
    };

    // (Slider needs no assets — it renders procedurally from the theme.)

    let mut layers = LayerStack::new();
    let mut input = InputState::default();
    let mut gallery_sections;
    let mut gallery_cells;

    // Focus owner for the text inputs. Seed the first as focused so the rendered
    // PNG shows a caret; `begin_frame`/`end_frame` bracket the draws below.
    let mut focus = FocusState::new();
    focus.focus(0);
    focus.begin_frame(&input);

    // Dropdown owner, seeded OPEN so the PNG shows the floating option list.
    const DROPDOWN_ID: u64 = 100;
    const DROPDOWN_ITEMS: [&str; 4] = ["Red", "Green", "Blue", "Alpha"];
    let mut dropdowns = DropdownState::new();

    // HUD select owner; `hud_sections` seeds one sheet open.
    let mut hud = HudState::new();

    // Menubar owner. Seeded OPEN through the real input path (an Alt tap arms the
    // bar, Down opens the highlighted menu) so the PNG shows the strip with its
    // open menu highlighted and the dropped column: accelerators, a submenu
    // chevron, a check mark, a separator and a disabled row.
    const MENU_BAR_ID: u64 = 300;
    const RECENT_GROUPS: &[MenuItem<'static>] = &[
        MenuItem::new("Today")
            .with_children(&[MenuItem::new("spaceship.gui"), MenuItem::new("terrain.gui")]),
        MenuItem::new("Earlier").with_children(&[MenuItem::new("prototype.gui")]),
    ];
    const FILE_ITEMS: &[MenuItem<'static>] = &[
        MenuItem::new("New").accel(Accelerator::primary(Key::Char('N'))),
        MenuItem::new("Open…").shortcut("Ctrl+O"),
        MenuItem::new("Open Recent").with_children(RECENT_GROUPS),
        MenuItem::separator(),
        MenuItem::new("Auto-save").checked(true),
        MenuItem::new("Locked").enabled(false),
        MenuItem::new("Quit").accel(Accelerator::primary_shift(Key::Char('Q'))),
    ];
    const MENUS: &[Menu<'static>] = &[
        Menu::new("File").with_items(FILE_ITEMS),
        Menu::new("Edit").with_items(&[MenuItem::new("Undo"), MenuItem::new("Redo")]),
        Menu::new("View")
            .enabled(false)
            .with_items(&[MenuItem::new("Zoom")]),
    ];
    let menu_bar = MenuBar::new(MENU_BAR_ID, MENUS);
    let mut menu_state = MenuBarState::new();
    const CONTEXT_CREATE: &[MenuItem<'static>] = &[
        MenuItem::new("Mesh").with_children(&[MenuItem::new("Cube"), MenuItem::new("Sphere")]),
        MenuItem::new("Light"),
    ];
    const CONTEXT_ITEMS: &[MenuItem<'static>] = &[
        MenuItem::new("Frame Selection").shortcut("F"),
        MenuItem::new("Create").with_children(CONTEXT_CREATE),
        MenuItem::separator(),
        MenuItem::new("Copy").shortcut("Ctrl C"),
        MenuItem::new("Duplicate").shortcut("Ctrl D"),
        MenuItem::separator(),
        MenuItem::new("Delete").shortcut("Del"),
    ];
    // Narrow enough that three levels fit side by side in every theme.
    let context_menu = ContextMenu::new(CONTEXT_ITEMS).with_min_width(200.0);
    let mut context_state = ContextMenuState::new();
    // The frame-2 input (and the one the chain is drawn with): no edges, so nothing
    // the gallery did to open the menu is replayed.
    let mut menu_input = InputState::default();

    // Reserved by the flow inside the scope below, used afterwards. The scope
    // runs unconditionally, so deferred init is sound (and avoids a dead store).
    let tooltip_rect;
    // The hovered key's hint, painted with the other layers.
    let mut key_hints = HintState::new();
    let content_bottom;
    // Hovered toolbars whose tooltips paint after the base layer, through the
    // toolbar's own overlay step (`draw_open_layer`) exactly as a host would —
    // so the items and states outlive the base scope. One docked left (tooltip
    // to the right), one docked top (tooltip below).
    #[cfg(feature = "phosphor-icons")]
    let tip_toolbar_items = [
        wgpu_gameui::ToolbarItem::tool(1, Icon::new(PhosphorIcon::Diamond), "Select", "Q"),
        wgpu_gameui::ToolbarItem::tool(2, Icon::new(PhosphorIcon::ArrowClockwise), "Move", "W"),
        wgpu_gameui::ToolbarItem::separator(),
        wgpu_gameui::ToolbarItem::toggle(
            5,
            Icon::new(PhosphorIcon::Eraser),
            "Snap to grid",
            "Shift+G",
        ),
    ];
    #[cfg(feature = "phosphor-icons")]
    let mut tip_toolbars = [
        wgpu_gameui::ToolbarState::new(wgpu_gameui::ToolbarEdge::Left),
        wgpu_gameui::ToolbarState::new(wgpu_gameui::ToolbarEdge::Top),
    ];
    // Reserved cell for the backdrop-blur demo; filled after layout (the blur is
    // a renderer pass, not a DrawList record, so it runs in the encoder below).
    let blur_rect;

    // The drag list's rows, and its mid-drag state and pointer, kept past the
    // base pass so its ghost can go on a tooltip layer like a host's would.
    let drag_items: Vec<DragItem> = ["Sky", "Hills", "Trees", "Player", "HUD"]
        .iter()
        .map(|l| DragItem::new(l))
        .collect();
    let drag_ghost: (DragListState, InputState);
    // The settings cases whose browse key is hovered; their tooltips paint
    // after the base pass.
    let settings_tips: Vec<wgpu_gameui::SettingsState>;

    // =====================================================================
    // Build the base layer. The `list` borrow on `layers` is released at the
    // end of this scope so we can add tooltip layers afterwards.
    // =====================================================================
    {
        let list = layers.base_mut();

        list.text(
            TextBlock::new("wgpu-gameui Widget Gallery", 20.0, 16.0)
                .with_size(24.0)
                .with_color(255, 255, 255),
        );

        let mut flow = Flow::new(20.0, 56.0, (W as f32) - 20.0);

        // ---- Menubar ----------------------------------------------------
        // Chrome goes first, at the top: that is where a menubar lives, and its
        // open column then drops into the empty space the flow reserves for it.
        //
        // A chain's geometry is measured while the bar draws and promoted at the
        // next frame-top (a popup layer only blocks input if it is pushed before
        // the base layer resolves), so the bar is drawn twice: once into a scratch
        // list to stage the chain, then for real with that geometry promoted. The
        // open menu comes from the real input path — an Alt tap plus Down — so the
        // PNG exercises arming and opening rather than a seam.
        flow.section(list, Category::Chrome, "MenuBar", "01-menu-bar.html states");

        let resting_rect = flow.cell(list, "Resting", 220.0, 26.0);
        let mut resting_state = MenuBarState::new();
        menu_bar.draw(
            resting_rect,
            &mut resting_state,
            &mut DrawContext::new(
                list,
                &mut focus,
                &theme,
                &InputState::default(),
                W as f32,
                600.0,
            ),
        );

        let armed_rect = flow.cell(list, "Title hover / armed", 220.0, 26.0);
        let mut armed_state = MenuBarState::new();
        let mut armed_input = InputState {
            alt_pressed: true,
            ..InputState::default()
        };
        armed_state.begin_frame(&mut armed_input);
        menu_bar.draw(
            armed_rect,
            &mut armed_state,
            &mut DrawContext::new(list, &mut focus, &theme, &armed_input, W as f32, 600.0),
        );

        // As the window's title bar: the leading end left clear for the
        // platform's window buttons (macOS's traffic lights).
        let title_bar_rect = flow.cell(list, "Title bar, leading inset", 300.0, 26.0);
        let mut title_bar_state = MenuBarState::new();
        MenuBar::new(MENU_BAR_ID, MENUS).leading_inset(72.0).draw(
            title_bar_rect,
            &mut title_bar_state,
            &mut DrawContext::new(
                list,
                &mut focus,
                &theme,
                &InputState::default(),
                W as f32,
                600.0,
            ),
        );

        flow.section(
            list,
            Category::Chrome,
            "MenuSheet",
            "02-menu-sheet.html, opened from the bar",
        );
        let menu_rect = flow.cell(list, "Title open + menu sheet", 220.0, 26.0);
        {
            let mut scratch = DrawList::new();
            let mut opening = InputState {
                alt_pressed: true,
                nav: NavInput {
                    down: true,
                    ..Default::default()
                },
                ..InputState::default()
            };
            menu_state.begin_frame(&mut opening);
            menu_bar.draw(
                menu_rect,
                &mut menu_state,
                &mut DrawContext::new(&mut scratch, &mut focus, &theme, &opening, W as f32, 600.0),
            );
        }
        // Frame 2: the staged chain is promoted, and this frame re-measures it for
        // the next one.
        menu_state.begin_frame(&mut menu_input);
        menu_state.set_highlighted_item(MENUS, Some(2));
        menu_state.set_open_path(MENUS, &[2, 0]);
        // Re-measure after seeding the recursive path, then promote all three
        // columns before the real gallery draw.
        {
            let mut scratch = DrawList::new();
            menu_bar.draw(
                menu_rect,
                &mut menu_state,
                &mut DrawContext::new(
                    &mut scratch,
                    &mut focus,
                    &theme,
                    &menu_input,
                    W as f32,
                    600.0,
                ),
            );
        }
        menu_state.begin_frame(&mut menu_input);
        menu_bar.draw(
            menu_rect,
            &mut menu_state,
            &mut DrawContext::new(list, &mut focus, &theme, &menu_input, W as f32, 600.0),
        );
        // The column paints taller than the 26px strip, so the flow has to know how
        // far it drops or the next row would sit underneath it.
        if let Some((column, _, _)) = menu_state.debug_geometry() {
            flow.reserve(column.bottom() - menu_rect.y + 22.0);
        }

        // ---- Primitives -------------------------------------------------
        flow.section(
            list,
            Category::Engine,
            "Primitives",
            "DrawList shapes, nine-slice, sprites",
        );

        let r = flow.cell(list, "Rounded rect", 120.0, 44.0);
        list.rounded_rect(r, 8.0, [0.25, 0.40, 0.65, 1.0]);

        let r = flow.cell(list, "Line", 90.0, 44.0);
        list.line(
            [r.x, r.y + r.height],
            [r.x + r.width, r.y],
            3.0,
            [0.95, 0.65, 0.25, 1.0],
        );

        let r = flow.cell(list, "Circle", 50.0, 50.0);
        list.circle(
            (r.x + r.width / 2.0, r.y + r.height / 2.0),
            r.width / 2.0,
            [0.30, 0.70, 0.40, 1.0],
        );

        let r = flow.cell(list, "Circle outline", 50.0, 50.0);
        list.circle_outline(
            (r.x + r.width / 2.0, r.y + r.height / 2.0),
            r.width / 2.0,
            3.0,
            [0.70, 0.30, 0.40, 1.0],
        );

        // Arcs are one analytic record each: a butt-capped arc as wide as a
        // band is an annular wedge, so five of them with gaps are a radial
        // menu's ring, the hovered one in its own colour.
        let r = flow.cell(list, "Arc (wedges)", 64.0, 64.0);
        let centre = [r.x + r.width / 2.0, r.y + r.height / 2.0];
        let step = std::f32::consts::TAU / 5.0;
        for i in 0..5 {
            let colour = if i == 1 {
                [0.95, 0.65, 0.25, 1.0]
            } else {
                [0.25, 0.30, 0.40, 1.0]
            };
            let start = -std::f32::consts::FRAC_PI_2 - step / 2.0 + i as f32 * step;
            list.stroke_arc(
                centre,
                22.0,
                start + 0.04,
                step - 0.08,
                &Stroke::new(18.0),
                colour,
            );
        }

        // A gauge: a dashed track under a round-capped value arc, drawn
        // counter-clockwise from the right.
        let r = flow.cell(list, "Arc (gauge)", 64.0, 64.0);
        let centre = [r.x + r.width / 2.0, r.y + r.height / 2.0];
        let track = Stroke::new(2.0).dashed(3.0, 3.0);
        list.stroke_arc(
            centre,
            26.0,
            0.75 * std::f32::consts::PI,
            1.5 * std::f32::consts::PI,
            &track,
            [0.45, 0.5, 0.6, 1.0],
        );
        list.stroke_arc(
            centre,
            20.0,
            2.25 * std::f32::consts::PI,
            -std::f32::consts::PI,
            &Stroke::new(6.0).cap(StrokeCap::Round),
            [0.30, 0.70, 0.40, 1.0],
        );

        // Under a rotation and a non-uniform scale the record keeps the whole
        // transform: an elliptical arc, still smooth.
        let r = flow.cell(list, "Arc (transformed)", 90.0, 56.0);
        list.push_transform();
        list.translate(r.x + r.width / 2.0, r.y + r.height / 2.0);
        list.rotate(0.3);
        list.scale(1.6, 1.0);
        list.stroke_arc(
            [0.0, 0.0],
            20.0,
            -2.5,
            3.6,
            &Stroke::new(5.0).cap(StrokeCap::Square),
            [0.55, 0.75, 0.95, 1.0],
        );
        list.pop_transform();

        // Rect outline routes through the SDF chrome instance (transparent fill,
        // border-only band) when translate-only.
        let r = flow.cell(list, "Rect outline", 120.0, 44.0);
        list.rect_outline(r, 2.0, [0.55, 0.75, 0.95, 1.0]);

        // Rotated rounded rect: still one SDF instance — the shader applies the
        // rotation, so the edges stay anti-aliased. The cell fits the rotated
        // bounds so the shape doesn't cover its label.
        let (angle, size) = (0.18, [120.0, 44.0]);
        let bounds = rotated_bounds(size, angle);
        let r = flow.cell(list, "Rounded rect (rotated)", bounds[0], bounds[1]);
        list.push_transform();
        list.translate(r.x + r.width / 2.0, r.y + r.height / 2.0);
        list.rotate(angle);
        list.rounded_rect(
            Rect::new(-size[0] / 2.0, -size[1] / 2.0, size[0], size[1]),
            8.0,
            [0.25, 0.40, 0.65, 1.0],
        );
        list.pop_transform();

        let r = flow.cell(list, "Nine-slice", 64.0, 44.0);
        list.nine_slice_id(nine_slice_id, r.x, r.y, r.width, r.height, [1.0; 4]);

        // Rotated nine-slice: unlike chrome, the instanced nine-slice bakes the
        // full affine into the instance (UV mapping is local-space), so rotation
        // is exact with no fallback — strictly more capable than the old soup.
        let r = flow.cell(list, "Nine-slice (rotated)", 64.0, 44.0);
        list.push_transform();
        list.translate(r.x + r.width / 2.0, r.y + r.height / 2.0);
        list.rotate(0.18);
        list.nine_slice_id(
            nine_slice_id,
            -r.width / 2.0,
            -r.height / 2.0,
            r.width,
            r.height,
            [1.0; 4],
        );
        list.pop_transform();

        let r = flow.cell(list, "Icon sprite", 40.0, 40.0);
        list.icon_sprite(ball, r.x, r.y, r.width, r.height, [1.0; 4]);

        let r = flow.cell(list, "Image", 40.0, 40.0);
        list.image(car, r, [1.0; 4]);

        let r = flow.cell(list, "Image (cropped)", 40.0, 40.0);
        list.image_cropped(snow, r, [0.0, 0.0, 0.5, 0.5], [1.0; 4]);

        let r = flow.cell(list, "Rect outline", 100.0, 32.0);
        list.rect_outline(r, 2.0, [0.70, 0.30, 0.40, 1.0]);

        // ---- Phosphor MSDF icons ---------------------------------------
        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(list, Category::Foundations, "Icons", "Phosphor, MSDF");
            flow.claim("keys/Icon");

            // A sample spread across the whole set at a single readable size:
            // all of Phosphor's icons would make the section several pages tall.
            let every = PhosphorIcon::ALL.len().div_ceil(64);
            for &icon in PhosphorIcon::ALL.iter().step_by(every) {
                let r = flow.cell(list, icon.name(), 32.0, 32.0);
                Icon::new(icon).draw(r, list);
            }

            // A few sizes of one icon to eyeball crispness across scales.
            for px in [16.0_f32, 24.0, 48.0] {
                let r = flow.cell(list, &format!("Gear {}px", px as u32), px, px);
                Icon::new(PhosphorIcon::Gear).draw(r, list);
            }

            // Tinted.
            let r = flow.cell(list, "Trash (red)", 32.0, 32.0);
            Icon::new(PhosphorIcon::Trash)
                .tint([0.90, 0.25, 0.25, 1.0])
                .draw(r, list);
        }

        // ---- Forge cursors ----------------------------------------------
        #[cfg(feature = "forge-cursors")]
        {
            flow.section(
                list,
                Category::Foundations,
                "Cursor",
                "Forge set, 1× and 2×, hotspot dotted",
            );
            flow.claim("cursor/Cursor");
            let (one, two) = &cursor_sprites;
            for &(icon, sprite, _) in one {
                let r = flow.cell(list, icon.name(), 32.0, 32.0);
                list.image(sprite, r, [1.0; 4]);
            }
            // The 2× art drawn 64 logical pixels square, so it shows pixel for
            // pixel; the dot marks the hotspot.
            for &(icon, sprite, [hx, hy]) in two {
                let r = flow.cell(list, &format!("{} 2×", icon.name()), 64.0, 64.0);
                list.image(sprite, r, [1.0; 4]);
                list.quad(
                    r.x + f32::from(hx) - 1.0,
                    r.y + f32::from(hy) - 1.0,
                    2.0,
                    2.0,
                    [0.95, 0.2, 0.3, 1.0],
                );
            }
        }

        // ---- Text -------------------------------------------------------
        flow.section(
            list,
            Category::Foundations,
            "Text",
            "outline, shadow, glow, alignment",
        );

        let r = flow.cell(list, "Plain", 190.0, 20.0);
        list.text(
            TextBlock::new("The quick brown fox", r.x, r.y)
                .with_size(16.0)
                .with_color(200, 210, 230),
        );

        let r = flow.cell(list, "Outline", 130.0, 24.0);
        list.text(
            TextBlock::new("Outlined", r.x, r.y)
                .with_size(20.0)
                .with_color(255, 255, 255)
                .with_outline(10, 12, 18, 255, 2.0),
        );

        let r = flow.cell(list, "Shadow", 120.0, 20.0);
        list.text(
            TextBlock::new("Shadowed", r.x, r.y)
                .with_size(16.0)
                .with_color(200, 220, 255)
                .with_shadow(0, 0, 0, 200, 1.0, 1.0, 1.0),
        );

        let r = flow.cell(list, "Glow", 120.0, 26.0);
        list.text(
            TextBlock::new("Glow", r.x, r.y)
                .with_size(24.0)
                .with_color(255, 255, 200)
                .with_glow(80, 200, 255, 255, 3.0),
        );

        let r = flow.cell(list, "Align right", 150.0, 20.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("Right", r.x, r.y + 2.0)
                .with_size(14.0)
                .with_color(180, 190, 210)
                .with_max_width(r.width)
                .with_align(TextAlign::Right),
        );

        let r = flow.cell(list, "Align center", 150.0, 20.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("Center", r.x, r.y + 2.0)
                .with_size(14.0)
                .with_color(180, 190, 210)
                .with_max_width(r.width)
                .with_align(TextAlign::Center),
        );

        // ---- RTL / bidi ------------------------------------------------
        // cosmic-text already runs the Unicode bidi algorithm, so Arabic/Hebrew
        // shape and lay out right-to-left automatically (via system fallback
        // faces — the glyphs only render where those faces are installed). The
        // public knobs added on top are: a forced base `TextDirection` (for
        // direction-neutral content that would otherwise auto-resolve LTR) and
        // direction-relative `TextAlign::{Start, End}`.
        flow.section(
            list,
            Category::Foundations,
            "Bidi",
            "RTL / bidi text and input",
        );

        let r = flow.cell(list, "Arabic (auto)", 200.0, 22.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("مرحبا بالعالم", r.x, r.y + 2.0)
                .with_size(16.0)
                .with_color(210, 220, 240)
                .with_max_width(r.width),
        );

        let r = flow.cell(list, "Hebrew (auto)", 200.0, 22.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("שלום עולם", r.x, r.y + 2.0)
                .with_size(16.0)
                .with_color(210, 220, 240)
                .with_max_width(r.width),
        );

        // Direction-neutral content (digits + punctuation) auto-resolves LTR;
        // forcing the base direction to RTL right-flushes and reorders it.
        let r = flow.cell(list, "Neutral: Auto", 200.0, 22.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("12:34 + 56", r.x, r.y + 2.0)
                .with_size(15.0)
                .with_color(200, 210, 230)
                .with_max_width(r.width),
        );

        let r = flow.cell(list, "Neutral: forced RTL", 200.0, 22.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("12:34 + 56", r.x, r.y + 2.0)
                .with_size(15.0)
                .with_color(200, 210, 230)
                .with_max_width(r.width)
                .with_direction(TextDirection::Rtl),
        );

        // Direction-relative alignment over RTL content: Start = reading start
        // (right edge for RTL), End = reading end (left); Left/Right stay
        // absolute regardless of direction.
        for (label, align) in [
            ("RTL Start", TextAlign::Start),
            ("RTL End", TextAlign::End),
            ("RTL Left", TextAlign::Left),
            ("RTL Right", TextAlign::Right),
        ] {
            let r = flow.cell(list, label, 120.0, 20.0);
            list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
            list.text(
                TextBlock::new("שלום", r.x, r.y + 2.0)
                    .with_size(14.0)
                    .with_color(180, 190, 210)
                    .with_max_width(r.width)
                    .with_align(align),
            );
        }

        // A focused LTR text input with the whole value selected — the LTR
        // counterpart to the RTL field below. Both show the single-line selection
        // band + caret centred on the box (not riding high at the line-box top).
        let r = flow.cell(list, "Input (selected)", 200.0, 28.0);
        {
            const SEL_ID: u64 = 204;
            let sel_input = InputState::default();
            let mut sel_focus = FocusState::new();
            sel_focus.focus(SEL_ID);
            sel_focus.begin_frame(&sel_input);
            let mut field = TextInput::new(r.x, r.y, r.width, r.height).with_value("Hello, world");
            field.cursor_pos = field.value.len();
            field.selection_start = Some(0);
            field.draw(
                SEL_ID,
                &mut DrawContext::new(list, &mut sel_focus, &theme, &sel_input, W as f32, 600.0),
            );
        }

        // A focused, forced-RTL text input with an active selection — exercises
        // the bidi selection rectangles and edge-correct caret. Local
        // focus/input so it doesn't disturb the shared owner above.
        let r = flow.cell(list, "RTL input (selected)", 200.0, 28.0);
        {
            const RTL_ID: u64 = 203;
            let rtl_input = InputState::default();
            let mut rtl_focus = FocusState::new();
            rtl_focus.focus(RTL_ID);
            rtl_focus.begin_frame(&rtl_input);
            let mut field = TextInput::new(r.x, r.y, r.width, r.height)
                .with_direction(TextDirection::Rtl)
                .with_value("שלום עולם");
            field.cursor_pos = field.value.len();
            field.selection_start = Some(0);
            field.draw(
                RTL_ID,
                &mut DrawContext::new(list, &mut rtl_focus, &theme, &rtl_input, W as f32, 600.0),
            );
        }

        // ---- Vertical (stacked) text -----------------------------------
        // `TextBlock::with_vertical` stacks each grapheme cluster on its own row,
        // top-to-bottom, centered within the column — the casual upright look for
        // Japanese game labels (not true CJK `vertical-rl`). Shown beside the same
        // phrase laid out horizontally for contrast.
        flow.section(list, Category::Foundations, "VerticalText", "");

        let r = flow.cell(list, "Stacked JP", 40.0, 160.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("こんにちは", r.x, r.y + 2.0)
                .with_size(22.0)
                .with_color(210, 220, 240)
                .with_max_width(r.width)
                .with_align(TextAlign::Center)
                .with_vertical(),
        );

        let r = flow.cell(list, "vs horizontal", 200.0, 28.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("こんにちは", r.x + 4.0, r.y + 4.0)
                .with_size(22.0)
                .with_color(210, 220, 240),
        );

        // Mixed full-width kana + Latin digits: each cluster stacks individually
        // (per-letter for the Latin run — the documented label-scope behaviour).
        let r = flow.cell(list, "Mixed JP+digits", 56.0, 200.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        list.text(
            TextBlock::new("レベル99", r.x, r.y + 2.0)
                .with_size(24.0)
                .with_color(255, 240, 200)
                .with_max_width(r.width)
                .with_align(TextAlign::Center)
                .with_vertical(),
        );

        // Tighter row pitch (line_height = font_size) reads better for full-width
        // kana than the default 1.25× airy spacing.
        let r = flow.cell(list, "Tight pitch", 40.0, 160.0);
        list.rect_outline(r, 1.0, [0.3, 0.34, 0.42, 1.0]);
        let mut tight = TextBlock::new("たてがき", r.x, r.y + 2.0)
            .with_size(24.0)
            .with_color(200, 230, 210)
            .with_max_width(r.width)
            .with_align(TextAlign::Center)
            .with_vertical();
        tight.line_height = 24.0;
        list.text(tight);

        flow.reserve(200.0);

        // ---- Vertical centering (debug) --------------------------------
        // Visualises the per-label optical centerer (`DrawList::vcentered_text_y`).
        // The band it centres is chosen from the *text*: a label with lowercase
        // letters centres on the x-height body; an all-caps/numeric label centres
        // on the taller cap height. For each sample we draw the container box, the
        // centred text, and guide lines:
        //   • GREEN  = the box's geometric centre.
        //   • RED (two lines) = the band the centerer actually chose (its top and
        //     the baseline) — its midpoint should sit on the green line.
        //   • dim GREY = the *other*, non-chosen band top (reference only).
        // Correct centring ⇒ the red band straddles the green line: for "Hxngy"
        // the lowercase body sits centred (caps overshoot up, descenders hang
        // below); for "HX100%" the cap/digit body sits centred.
        flow.section(
            list,
            Category::Engine,
            "TextCentering",
            "vertical centering debug",
        );
        let samples: [&str; 2] = ["Hxngy", "HX100%"];
        for sample in samples {
            for size in [15.0f32, 24.0] {
                let box_h = (size * 1.25 + 20.0).max(36.0);
                let has_lc = sample.chars().any(|c| c.is_lowercase());
                let label = format!(
                    "{sample} ({}) @ {size:.0}px",
                    if has_lc { "x" } else { "cap" }
                );
                let r = flow.cell(list, &label, 150.0, box_h);
                // Container.
                list.rect_outline(r, 1.0, [0.30, 0.34, 0.42, 1.0]);
                // Centre this exact sample, then recover the band it chose.
                let ty = list.vcentered_text_y(r.y, r.height, size, theme.font.as_ref(), sample);
                let m = list.font_vmetrics(theme.font.as_ref());
                let baseline = ty + m.baseline_ratio * size;
                let chosen = if has_lc { m.x_ratio } else { m.cap_ratio };
                let other = if has_lc { m.cap_ratio } else { m.x_ratio };
                let chosen_top = baseline - chosen * size;
                let other_top = baseline - other * size;
                // Green: box centre.
                list.quad(
                    r.x,
                    r.y + r.height / 2.0 - 0.5,
                    r.width,
                    1.0,
                    [0.25, 1.0, 0.45, 0.7],
                );
                // Grey (reference): the non-chosen band top.
                list.quad(r.x, other_top - 0.5, r.width, 1.0, [0.55, 0.58, 0.64, 0.6]);
                // Red: the chosen band (its top + the baseline) — the centring target.
                list.quad(r.x, chosen_top - 0.5, r.width, 1.0, [1.0, 0.25, 0.25, 0.95]);
                list.quad(r.x, baseline - 0.5, r.width, 1.0, [1.0, 0.25, 0.25, 0.95]);
                list.text(
                    TextBlock::new(sample, r.x + 6.0, ty)
                        .with_size(size)
                        .with_color(228, 232, 240),
                );
            }
        }
        // CJK centres on the ideographic ink centre: ideographs overhang the em
        // square and dip below the baseline, so neither the x- nor cap-band
        // applies. Here RED = the computed visual centre, which should land on the
        // GREEN box centre with the ideograph optically centred on it. (If no CJK
        // font is installed the glyphs render as tofu and this falls back to the
        // cap-band centre.)
        for sample in ["中字", "あ漢A"] {
            for size in [15.0f32, 24.0] {
                let box_h = (size * 1.25 + 20.0).max(36.0);
                let label = format!("{sample} (cjk) @ {size:.0}px");
                let r = flow.cell(list, &label, 150.0, box_h);
                list.rect_outline(r, 1.0, [0.30, 0.34, 0.42, 1.0]);
                let ty = list.vcentered_text_y(r.y, r.height, size, theme.font.as_ref(), sample);
                let m = list.font_vmetrics(theme.font.as_ref());
                let visual_center = ty + m.visual_center_ratio(sample) * size;
                // Green: box centre.
                list.quad(
                    r.x,
                    r.y + r.height / 2.0 - 0.5,
                    r.width,
                    1.0,
                    [0.25, 1.0, 0.45, 0.7],
                );
                // Red: computed ideographic visual centre (should coincide with green).
                list.quad(
                    r.x,
                    visual_center - 0.5,
                    r.width,
                    1.0,
                    [1.0, 0.25, 0.25, 0.95],
                );
                list.text(
                    TextBlock::new(sample, r.x + 6.0, ty)
                        .with_size(size)
                        .with_color(228, 232, 240),
                );
            }
        }
        // Numeric readout of the resolved per-font ratios.
        let font_name = theme
            .font
            .as_ref()
            .map(|f| f.family().to_string())
            .unwrap_or_else(|| "default sans (IBM Plex Sans)".to_string());
        let m = list.font_vmetrics(theme.font.as_ref());
        let r = flow.cell(list, "resolved ratios", 440.0, 36.0);
        list.text(
            TextBlock::new(
                format!(
                    "{font_name}: baseline {:.3} · x-height {:.3} · cap {:.3} · cjk-baseline {:.3} · cjk-centre {:.3}  (×font_size)",
                    m.baseline_ratio, m.x_ratio, m.cap_ratio, m.cjk_baseline_ratio, m.cjk_center_ratio
                ),
                r.x,
                r.y + 9.0,
            )
            .with_size(13.0)
            .with_color(200, 210, 230),
        );

        // ---- Fonts ------------------------------------------------------
        // The bundled IBM Plex Sans family (registered by `shared_font_system`)
        // resolves the default sans-serif and provides real bold/italic faces.
        flow.section(list, Category::Foundations, "Fonts", "weights and styles");

        let r = flow.cell(list, "Regular", 130.0, 24.0);
        list.text(
            TextBlock::new("Regular", r.x, r.y)
                .with_size(22.0)
                .with_color(220, 225, 235),
        );

        let r = flow.cell(list, "Bold", 130.0, 24.0);
        list.text(
            TextBlock::new("Bold", r.x, r.y)
                .with_size(22.0)
                .with_color(220, 225, 235)
                .bold(),
        );

        let r = flow.cell(list, "Italic", 130.0, 24.0);
        list.text(
            TextBlock::new("Italic", r.x, r.y)
                .with_size(22.0)
                .with_color(220, 225, 235)
                .italic(),
        );

        let r = flow.cell(list, "Bold Italic", 140.0, 24.0);
        list.text(
            TextBlock::new("Bold Italic", r.x, r.y)
                .with_size(22.0)
                .with_color(220, 225, 235)
                .bold()
                .italic(),
        );

        // ---- Span-coloured text ----------------------------------------
        flow.section(
            list,
            Category::Foundations,
            "TextSpans",
            "span colour + underline",
        );

        let r = flow.cell(list, "Colour spans", 200.0, 24.0);
        list.text(
            TextBlock::new("", r.x, r.y)
                .with_size(20.0)
                .with_color(255, 255, 255)
                .with_spans(vec![
                    TextSpan {
                        text: "Red".into(),
                        color: Some([1.0, 0.2, 0.2, 1.0]),
                        underline: Underline::None,
                    },
                    TextSpan {
                        text: " · ".into(),
                        color: Some([0.8, 0.8, 0.8, 1.0]),
                        underline: Underline::None,
                    },
                    TextSpan {
                        text: "Green".into(),
                        color: Some([0.2, 1.0, 0.4, 1.0]),
                        underline: Underline::None,
                    },
                    TextSpan {
                        text: " · ".into(),
                        color: Some([0.8, 0.8, 0.8, 1.0]),
                        underline: Underline::None,
                    },
                    TextSpan {
                        text: "Blue".into(),
                        color: Some([0.3, 0.6, 1.0, 1.0]),
                        underline: Underline::None,
                    },
                ]),
        );

        let r = flow.cell(list, "Underline", 200.0, 28.0);
        list.text(
            TextBlock::new("", r.x, r.y)
                .with_size(20.0)
                .with_color(220, 225, 235)
                .with_spans(vec![
                    TextSpan {
                        text: "normal ".into(),
                        color: None,
                        underline: Underline::None,
                    },
                    TextSpan {
                        text: "underlined".into(),
                        color: Some([1.0, 0.9, 0.3, 1.0]),
                        // Inherit → the underline tracks the glyph colour (the
                        // common case); use `Underline::Color` for a contrast rule.
                        underline: Underline::Inherit,
                    },
                    TextSpan {
                        text: " end".into(),
                        color: None,
                        underline: Underline::None,
                    },
                ]),
        );

        // ---- Interactive verbs (UiContext) ------------------------------
        // The crate-side stateful façade: each verb places + localizes the raw
        // widget and auto-advances a vertical cursor. Rendered at rest (the
        // static InputState isn't interacting), so this just eyeballs layout +
        // crispness of the verb stack.
        flow.section(list, Category::Engine, "UiContext", "interactive verbs");
        {
            let r = flow.cell(list, "Stacked verbs", 200.0, 168.0);
            let mut vstate = UiState::new();
            // Static render: dt = 0 freezes the animation clock so the verbs draw
            // their resolved (settled) colors, keeping the PNG deterministic.
            vstate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
            let mut buf = String::from("editable");
            // Scope the `ui.translate` to this block: `UiContext::translate`
            // mutates the shared list's transform-stack top in place and is not
            // restored on drop, so without a push/pop bracket the translate
            // leaks and shifts every later base-layer cell (the whole Widgets
            // section) off-position.
            list.push_transform();
            {
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                ui.text("text() label");
                ui.text_button("text_button()", Some(200.0), None);
                let _ = ui.slider(0, 0.6, 0.0, 1.0, Some(200.0));
                let _ = ui.checkbox("checkbox()", true);
                let _ = ui.text_input(1, &mut buf, "type…", Some(200.0));
            }
            // The verbs auto-advanced the transform cursor down from `r.y`; the
            // delta is the stack's true painted height. Reserve it so the cell's
            // 168px nominal height doesn't let the next section overlap (the
            // stack is taller than that). Read before `pop_transform` restores it.
            let stack_h = list.current_transform().ty - r.y;
            list.pop_transform();
            flow.reserve(stack_h);
            vstate.end_frame(&[]);
        }

        // enabled_scope(): an enabled block beside a disabled_scope block — same
        // widgets, the right one grayed and inert. Visual check for the dim tint.
        {
            let r = flow.cell(list, "enabled_scope() / disabled_scope()", 200.0, 96.0);
            let mut estate = UiState::new();
            estate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
            list.push_transform();
            {
                let mut ui = UiContext::interactive(list, &input, &mut estate, &theme);
                ui.translate(r.x, r.y);
                // Enabled block: a button + checkbox at full colour.
                ui.text_button("Enabled", Some(200.0), None);
                let _ = ui.checkbox("on", true);
                // Disabled block: same widgets, grayed + inert.
                ui.disabled_scope(|ui| {
                    ui.text_button("Disabled", Some(200.0), None);
                    let _ = ui.checkbox("off", true);
                });
            }
            list.pop_transform();
            estate.end_frame(&[]);
        }

        // ---- Non-interactive themed verbs --------------------------------
        {
            let r = flow.cell(list, "separator()", 200.0, 12.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                ui.separator();
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "progress_bar()", 200.0, 30.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                ui.progress_bar(0.65, Some(200.0));
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "banner()", 200.0, 50.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                ui.banner(
                    &Banner::warning("Banner message").action("Retry"),
                    Some(200.0),
                );
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "group_begin()", 200.0, 80.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                // `group_begin` auto-advances the layout cursor past the group,
                // so wrap it in push/pop to discard that advance — `inner` is
                // local to the *pre*-group transform, and the label belongs
                // inside the group, not after it.
                ui.push();
                let inner = ui.group_begin("Group Title", Some(200.0), 80.0);
                ui.pop();
                ui.push();
                ui.translate(inner.x, inner.y);
                ui.text("Content");
                ui.pop();
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "panel()", 200.0, 50.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                // Same as the group above: discard `panel`'s auto-advance so the
                // label lands inside the panel rather than below it.
                ui.push();
                ui.panel(Some(200.0), 50.0);
                ui.pop();
                ui.push();
                ui.translate(12.0, 14.0);
                ui.text("Inside panel");
                ui.pop();
            }
            list.pop_transform();
        }

        // ---- More interactive verbs --------------------------------------
        {
            let r = flow.cell(list, "tabs()", 240.0, 32.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                vstate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
                {
                    let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                    ui.translate(r.x, r.y);
                    let _ = ui.tabs(&["Tab A", "Tab B", "Tab C"], 0);
                }
                vstate.end_frame(&[]);
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "pressable() + Image", 40.0, 40.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                ui.translate(r.x, r.y);
                // An image button: the "eye" icon key the gallery renderer has,
                // in a pressable.
                let _ = ui.pressable(Pressable::new(), 32.0, 34.0, |key, ctx| {
                    Image::key("eye")
                        .fit(ImageFit::Contain)
                        .natural_size(32.0, 32.0)
                        .draw(key.face.inset(6.0), ctx.draw_list);
                });
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "color_picker()", 200.0, 180.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                vstate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
                {
                    let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                    ui.translate(r.x, r.y);
                    let mut hsva = Hsva {
                        h: 200.0,
                        s: 0.8,
                        v: 0.9,
                        a: 1.0,
                    };
                    let _ = ui.color_picker(100, &mut hsva, Some(200.0));
                }
                vstate.end_frame(&[]);
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "drag_handle()", 200.0, 24.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                vstate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
                {
                    let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                    ui.translate(r.x, r.y);
                    let _ = ui.drag_handle(200, Some(200.0), 24.0);
                }
                vstate.end_frame(&[]);
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "scroll_begin()/end()", 200.0, 100.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                vstate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
                // The content is taller than the viewport, so scrollbars appear.
                vstate.scroll.content_size = [200.0, 200.0];
                {
                    let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                    ui.translate(r.x, r.y);
                    let inner = ui.scroll_begin(Some(200.0), 100.0);
                    // `inner` is local to the caller's transform, so no
                    // compensation for the translate above is needed.
                    ui.push();
                    ui.translate(inner.x, inner.y);
                    ui.text("Row 1");
                    ui.text("Row 2");
                    ui.text("Row 3");
                    ui.text("Row 4");
                    ui.text("Row 5");
                    ui.pop();
                    ui.scroll_end();
                }
                vstate.end_frame(&[]);
            }
            list.pop_transform();
        }

        {
            let r = flow.cell(list, "dropdown()", 160.0, 30.0);
            list.push_transform();
            {
                let mut vstate = UiState::new();
                vstate.begin_frame(&mut input, &theme, 0.0, &wgpu_gameui::ManualNav);
                {
                    let mut ui = UiContext::interactive(list, &input, &mut vstate, &theme);
                    ui.translate(r.x, r.y);
                    ui.dropdown(300, &["Alpha", "Beta", "Gamma"], 0, Some(160.0));
                }
                vstate.end_frame(&[]);
            }
            list.pop_transform();
        }

        flow.section(list, Category::Keys, "Button", "");

        let r = flow.cell(list, "Button", 100.0, 32.0);
        Button::draw_at(
            "Button",
            r,
            true,
            &mut ctx(list, &mut focus, &theme, &input),
        );

        let r = flow.cell(list, "Button (bare)", 100.0, 32.0);
        Button::new("Bare")
            .bare()
            .draw(r, &mut ctx(list, &mut focus, &theme, &input));

        let r = flow.cell(list, "Button (disabled)", 110.0, 32.0);
        Button::draw_at(
            "Disabled",
            r,
            false,
            &mut ctx(list, &mut focus, &theme, &input),
        );

        // Forge Key tones: the accent and danger keys, enabled and disabled.
        for (label, caption, tone, enabled) in [
            ("Button (accent)", "Send", wgpu_gameui::Tone::Accent, true),
            ("Button (danger)", "Stop", wgpu_gameui::Tone::Danger, true),
            (
                "Button (accent, disabled)",
                "Send",
                wgpu_gameui::Tone::Accent,
                false,
            ),
            (
                "Button (danger, disabled)",
                "Stop",
                wgpu_gameui::Tone::Danger,
                false,
            ),
        ] {
            let r = flow.cell(list, label, 100.0, 32.0);
            Button::new(caption)
                .tone(tone)
                .enabled(enabled)
                .draw(r, &mut ctx(list, &mut focus, &theme, &input));
        }

        // Keyboard-focused button: seed a local focus owner so the focus ring is
        // visible in the PNG without disturbing the shared focus state.
        let r = flow.cell(list, "Button (focused)", 110.0, 32.0);
        {
            const FOCUSED_BTN: u64 = 300;
            let btn_idle = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            let mut btn_focus = FocusState::new();
            btn_focus.focus(FOCUSED_BTN);
            Button::new("Focused").focusable(FOCUSED_BTN).draw(
                r,
                &mut DrawContext::new(list, &mut btn_focus, &theme, &btn_idle, W as f32, 600.0),
            );
        }

        flow.section(list, Category::Forms, "Checkbox", "");
        let cb = Checkbox::new();
        let r = flow.cell(list, "Checkbox", 120.0, 20.0);
        cb.draw(false, "Off", r, &mut ctx(list, &mut focus, &theme, &input));

        let r = flow.cell(list, "Checkbox (checked)", 120.0, 20.0);
        cb.draw(true, "On", r, &mut ctx(list, &mut focus, &theme, &input));

        let r = flow.cell(list, "Checkbox (mixed)", 120.0, 20.0);
        Checkbox::new().mixed(true).draw(
            false,
            "Some",
            r,
            &mut ctx(list, &mut focus, &theme, &input),
        );

        flow.section(list, Category::Forms, "Radio", "");
        // Ask the group how big it needs to be rather than guessing: a
        // hand-written 76.0 here used to clip the third option's row.
        let radio_opts = ["Low", "Medium", "High"];
        let vertical = RadioGroup::new(&radio_opts);
        let (rw, rh) = vertical.measure(list, &StyleResolver::new(&theme));
        let r = flow.cell(list, "Radio group", rw, rh);
        vertical.draw(1, r, &mut ctx(list, &mut focus, &theme, &input));

        let horizontal = RadioGroup::new(&radio_opts).horizontal();
        let (rw, rh) = horizontal.measure(list, &StyleResolver::new(&theme));
        let r = flow.cell(list, "Radio (horizontal)", rw, rh);
        horizontal.draw(0, r, &mut ctx(list, &mut focus, &theme, &input));

        flow.section(list, Category::Forms, "ChoiceCard", "answers to pick");
        {
            use wgpu_gameui::{ChoiceCard, ChoiceMark};
            let s = StyleResolver::new(&theme);
            let cards = [
                ChoiceCard::new("Postgres")
                    .description("Runs as its own service, and keeps every write.")
                    .selected(true),
                ChoiceCard::new("SQLite").description("One file next to the app."),
                ChoiceCard::new("Other")
                    .description("Provide a custom answer")
                    .dashed(true),
            ];
            let w = 260.0;
            let heights: Vec<f32> = cards.iter().map(|c| c.height(w, list, &s)).collect();
            let total = heights.iter().sum::<f32>() + 4.0 * (cards.len() - 1) as f32;
            let r = flow.cell(list, "Pick one · picked · other", w, total);
            let mut y = r.y;
            for (card, h) in cards.iter().zip(&heights) {
                card.draw(Rect::new(r.x, y, w, *h), list, &s, &input);
                y += h + 4.0;
            }
            let checks = [
                ChoiceCard::new("Linux")
                    .mark(ChoiceMark::Check)
                    .selected(true),
                ChoiceCard::new("macOS")
                    .mark(ChoiceMark::Check)
                    .selected(true),
                ChoiceCard::new("Windows").mark(ChoiceMark::Check),
            ];
            let heights: Vec<f32> = checks.iter().map(|c| c.height(w, list, &s)).collect();
            let total = heights.iter().sum::<f32>() + 4.0 * (checks.len() - 1) as f32;
            let r = flow.cell(list, "Pick any", w, total);
            let mut y = r.y;
            for (card, h) in checks.iter().zip(&heights) {
                card.draw(Rect::new(r.x, y, w, *h), list, &s, &input);
                y += h + 4.0;
            }
        }

        flow.section(list, Category::Forms, "ProgressBar", "");
        let r = flow.cell(list, "Progress bar", 150.0, 20.0);
        ProgressBar::new(0.65).draw(r, list, &StyleResolver::new(&theme));

        // Stat banding (caller-owned policy): low/medium/high pick distinct colors.
        let r = flow.cell(list, "Progress (stat: low)", 150.0, 20.0);
        ProgressBar::new(0.15).draw(r, list, &StyleResolver::new(&theme));
        let r = flow.cell(list, "Progress (stat: med)", 150.0, 20.0);
        ProgressBar::new(0.40).draw(r, list, &StyleResolver::new(&theme));

        // Solid fill: neutral progress where "low" isn't bad.
        let r = flow.cell(list, "Progress (solid accent)", 150.0, 20.0);
        ProgressBar::new(0.30)
            .with_fill(ProgressFill::Solid(StyleKey::Accent))
            .draw(r, list, &StyleResolver::new(&theme));

        // Busy with no known end: a sweep stepped by the caller's clock
        // (`indeterminate_step`); frozen at a step for the PNG.
        let r = flow.cell(list, "Progress (indeterminate)", 150.0, 7.0);
        ProgressBar::indeterminate(12).draw(r, list, &StyleResolver::new(&theme));

        flow.section(list, Category::Forms, "Slider", "");
        let r = flow.cell(list, "Slider", 160.0, 24.0);
        let mut capture = DragCapture::default();
        Slider::new(0.0, 100.0).draw(
            40.0,
            0,
            &mut capture,
            r,
            &mut ctx(list, &mut focus, &theme, &input),
        );
        for (label, id, mixed) in [("With value", 1, false), ("Mixed", 2, true)] {
            let r = flow.cell(list, label, 200.0, 24.0);
            Slider::new(0.0, 100.0)
                .with_value_display(true)
                .mixed(mixed)
                .draw(
                    40.0,
                    id,
                    &mut capture,
                    r,
                    &mut ctx(list, &mut focus, &theme, &input),
                );
        }

        // Drag handle / window-mover: a labelled title bar and a bare grip
        // handle. Static (idle) here — the live delta comes from a DragTracker.
        flow.section(list, Category::Windows, "DragHandle", "window mover");
        let r = flow.cell(list, "Drag handle (title bar)", 200.0, 24.0);
        let mut dh_cap = DragCapture::default();
        DragHandle::new().with_label("Inspector").draw(
            10,
            &mut dh_cap,
            r,
            &mut ctx(list, &mut focus, &theme, &input),
        );

        let r = flow.cell(list, "Drag handle (grip)", 64.0, 24.0);
        DragHandle::new().draw(
            11,
            &mut dh_cap,
            r,
            &mut ctx(list, &mut focus, &theme, &input),
        );

        flow.section(list, Category::Layout, "SegmentedTabs", "Tabs");
        let r = flow.cell(list, "Tabs", 240.0, 30.0);
        Tabs::new(&["Tab A", "Tab B", "Tab C"]).draw(
            r,
            0,
            list,
            &StyleResolver::new(&theme),
            &input,
            None,
        );

        flow.section(list, Category::Forms, "TextField", "TextInput");
        let r = flow.cell(list, "Text input", 200.0, 28.0);
        TextInput::new(r.x, r.y, r.width, r.height)
            .with_value("Hello, wgpu-gameui!")
            .draw(0, &mut ctx(list, &mut focus, &theme, &input));

        let r = flow.cell(list, "Unicode replacement + typing", 200.0, 28.0);
        {
            let mut field = TextInput::new(r.x, r.y, r.width, r.height).with_value("a");
            field.set_value("é · 界 · 🦀");
            field.process_keyboard(&InputState {
                text_input: "x".into(),
                ..Default::default()
            });
            field.draw(202, &mut ctx(list, &mut focus, &theme, &input));
        }

        let r = flow.cell(list, "Text input (empty)", 200.0, 28.0);
        TextInput::new(r.x, r.y, r.width, r.height)
            .with_placeholder("Placeholder...")
            .draw(1, &mut ctx(list, &mut focus, &theme, &input));

        let r = flow.cell(list, "Password (masked)", 200.0, 28.0);
        TextInput::new(r.x, r.y, r.width, r.height)
            .with_value("hunter2")
            .password()
            .draw(201, &mut ctx(list, &mut focus, &theme, &input));

        // Text input mid-IME-composition: focused, with a non-empty preedit
        // spliced into the value at the caret and rendered underlined. Uses a
        // local focus+input so it doesn't disturb the shared focus owner above.
        let r = flow.cell(list, "Text input (composing)", 200.0, 28.0);
        {
            const COMPOSE_ID: u64 = 200;
            let compose_input = InputState {
                preedit: "nihongo".to_string(),
                ..Default::default()
            };
            let mut compose_focus = FocusState::new();
            compose_focus.focus(COMPOSE_ID);
            compose_focus.begin_frame(&compose_input);
            let mut field = TextInput::new(r.x, r.y, r.width, r.height).with_value("ab cd");
            field.cursor_pos = 3; // caret after "ab ", before "cd"
            field.draw(
                COMPOSE_ID,
                &mut DrawContext::new(
                    list,
                    &mut compose_focus,
                    &theme,
                    &compose_input,
                    W as f32,
                    600.0,
                ),
            );
        }

        // Multi-line text area: focused, with two hard newlines and one line long
        // enough to wrap at the field width. Uses a local focus+input so it
        // doesn't disturb the shared focus owner above.
        flow.section(list, Category::Forms, "TextArea", "multiline TextInput");
        let r = flow.cell(list, "Text area (multiline)", 200.0, 86.0);
        {
            const AREA_ID: u64 = 201;
            let area_input = InputState::default();
            let mut area_focus = FocusState::new();
            area_focus.focus(AREA_ID);
            area_focus.begin_frame(&area_input);
            let mut field = TextInput::new(r.x, r.y, r.width, r.height)
                .with_multiline(true)
                .with_value("line one\nsecond line\nthis third line is long enough to wrap");
            field.cursor_pos = field.value.len();
            field.draw(
                AREA_ID,
                &mut DrawContext::new(list, &mut area_focus, &theme, &area_input, W as f32, 600.0),
            );
        }

        // Number input / spin box: a focused float field showing the +/- step
        // buttons in the right column and an editable value.
        flow.section(list, Category::Forms, "NumberField", "NumberInput");
        let r = flow.cell(list, "Number input", 140.0, 28.0);
        {
            const NUM_ID: u64 = 202;
            let num_input = InputState::default();
            let mut num_focus = FocusState::new();
            num_focus.focus(NUM_ID);
            num_focus.begin_frame(&num_input);
            let mut field = TextInput::new(r.x, r.y, r.width, r.height);
            NumberInput::new()
                .with_range(0.0, 100.0)
                .with_step(1.0)
                .with_decimals(1)
                .draw(
                    42.5,
                    NUM_ID,
                    &mut field,
                    r,
                    &mut DrawContext::new(
                        list,
                        &mut num_focus,
                        &theme,
                        &num_input,
                        W as f32,
                        600.0,
                    ),
                );
        }

        // Number input with a custom formatter: zero-padded HH:MM fields, the
        // shape a daily-summary time picker needs. Both fields are unfocused so
        // the formatter owns the displayed text ("07" / "30", not "7" / "30").
        let r = flow.cell(list, "Number input (zero-pad HH:MM)", 150.0, 28.0);
        {
            let num_input = InputState::default();
            let mut num_focus = FocusState::new();
            num_focus.begin_frame(&num_input);
            let hh = |v: f64| format!("{:02}", v.round() as i64);
            let colon_w = 8.0;
            let field_w = (r.width - colon_w) / 2.0;
            let hh_rect = Rect::new(r.x, r.y, field_w, r.height);
            let mm_rect = Rect::new(r.x + field_w + colon_w, r.y, field_w, r.height);
            let mut hh_field = TextInput::new(hh_rect.x, hh_rect.y, hh_rect.width, hh_rect.height);
            let mut mm_field = TextInput::new(mm_rect.x, mm_rect.y, mm_rect.width, mm_rect.height);
            let mut draw = |id, value, field, rect| {
                NumberInput::new()
                    .with_range(0.0, 59.0)
                    .with_step(1.0)
                    .with_formatter(hh)
                    .draw(
                        value,
                        id,
                        field,
                        rect,
                        &mut DrawContext::new(
                            list,
                            &mut num_focus,
                            &theme,
                            &num_input,
                            W as f32,
                            600.0,
                        ),
                    )
            };
            draw(203, 7.0, &mut hh_field, hh_rect);
            draw(204, 30.0, &mut mm_field, mm_rect);
            // The ":" separator between the two fields.
            list.text(TextBlock::new(":", r.x + field_w, r.y + 4.0).with_size(theme.font_size));
        }

        // Drag list: reorderable rows. At rest, then mid-drag — "Hills"
        // pressed and pulled down, dimmed in place, the accent line on the
        // slot under "Player", and the ghost following the pointer (drawn on
        // its tooltip layer after the base pass).
        flow.section(list, Category::Data, "DragList", "at rest, mid-drag");
        {
            let drag_list = DragList::new(&drag_items);
            let s = StyleResolver::new(&theme);
            let list_h = DragList::height(drag_items.len(), &s);

            let r = flow.cell(list, "At rest", 200.0, list_h);
            drag_list.draw(
                300,
                r,
                &mut DragListState::new(),
                &mut DragCapture::default(),
                &mut ctx(list, &mut focus, &theme, &input),
            );

            // Room under the list for the ghost's drop shadow.
            let r = flow.cell(list, "Dragging", 200.0, list_h + 40.0);
            let rows = Rect::new(r.x, r.y, r.width, list_h);
            let row_y = |i: f32| rows.y + 1.0 + 3.0 + (i + 0.5) * DRAG_ROW_HEIGHT;
            let mut state = DragListState::new();
            let mut capture = DragCapture::default();
            let press = InputState {
                mouse_x: rows.x + 40.0,
                mouse_y: row_y(1.0),
                mouse_down: true,
                mouse_clicked: true,
                ..InputState::default()
            };
            let mut scratch = DrawList::new();
            drag_list.draw(
                301,
                rows,
                &mut state,
                &mut capture,
                &mut ctx(&mut scratch, &mut focus, &theme, &press),
            );
            let held = InputState {
                mouse_y: row_y(3.0) + 4.0,
                mouse_clicked: false,
                ..press.clone()
            };
            drag_list.draw(
                301,
                rows,
                &mut state,
                &mut capture,
                &mut ctx(list, &mut focus, &theme, &held),
            );
            drag_ghost = (state, held);
        }

        // Tree view (outliner): a seeded hierarchy — an expanded branch with
        // indented children (one selected), a collapsed branch, and a root leaf.
        // Each row carries a leading "visibility" icon plus trailing
        // rename/delete icons (their own hit targets), demonstrating the
        // scene/layer-outliner shape. Idle input, so nothing toggles.
        flow.section(list, Category::Data, "Tree", "");
        let r = flow.cell(list, "Tree view (outliner)", 200.0, 110.0);
        {
            const VIS: u32 = 1;
            const RENAME: u32 = 2;
            const DEL: u32 = 3;
            let mut tree = TreeState::new();
            tree.set_expanded(1, true); // "Materials" expanded
            tree.set_expanded(4, false); // "Foliage" collapsed
            tree.select(3); // "Metal" selected
            let idle = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            let leading = [TreeAction::sprite(VIS, ball)];
            let trailing = [
                TreeAction::sprite(RENAME, board),
                TreeAction::sprite(DEL, suitcase),
            ];
            let rows: [(u64, &str, bool, usize); 5] = [
                (1, "Materials", false, 0),
                (2, "Wood", true, 1),
                (3, "Metal", true, 1),
                (4, "Foliage", false, 0),
                (5, "Stone", true, 0),
            ];
            for (i, (id, label, leaf, depth)) in rows.iter().enumerate() {
                let row = Rect::new(r.x, r.y + i as f32 * 22.0, r.width, 22.0);
                let mut tctx = DrawContext::new(list, &mut focus, &theme, &idle, W as f32, 600.0);
                TreeNode::new(label)
                    .with_leaf(*leaf)
                    .with_depth(*depth)
                    .with_leading(&leading)
                    .with_trailing(&trailing)
                    .draw(*id, row, &mut tree, &mut tctx);
            }
        }

        // The Forge tree: Phosphor glyphs per node, a trailing eye, the
        // accent selection ("Metal"), a disabled leaf ("locked.mat", with its
        // dim glyph) and the hover wash ("Foliage", under the pointer).
        #[cfg(feature = "phosphor-icons")]
        {
            use wgpu_gameui::{Ink, TreeIcon};
            let r = flow.cell(
                list,
                "Tree — glyphs · selected · disabled · hovered",
                220.0,
                132.0,
            );
            {
                list.quad(r.x, r.y, r.width, r.height, theme.panel);
                const VIS: u32 = 1;
                let mut tree = TreeState::new();
                tree.set_expanded(1, true);
                tree.select(3);
                let rows: [(u64, &str, bool, usize, bool); 6] = [
                    (1, "Materials", false, 0, false),
                    (2, "wood.mat", true, 1, false),
                    (3, "metal.mat", true, 1, false),
                    (4, "locked.mat", true, 1, true),
                    (5, "Foliage", false, 0, false),
                    (6, "stone.mat", true, 0, false),
                ];
                let hover = InputState {
                    mouse_x: r.x + 80.0,
                    mouse_y: r.y + 4.0 * 22.0 + 11.0,
                    ..InputState::default()
                };
                let eye_tint = StyleResolver::new(&theme).ink(Ink::Empty);
                let trailing = [TreeAction::phosphor(VIS, PhosphorIcon::Eye).with_tint(eye_tint)];
                for (i, &(id, label, leaf, depth, disabled)) in rows.iter().enumerate() {
                    let glyph = match (leaf, tree.is_expanded(id)) {
                        (true, _) => PhosphorIcon::File,
                        (false, true) => PhosphorIcon::FolderOpen,
                        (false, false) => PhosphorIcon::Folder,
                    };
                    let row = Rect::new(r.x, r.y + i as f32 * 22.0, r.width, 22.0);
                    let mut tctx =
                        DrawContext::new(list, &mut focus, &theme, &hover, W as f32, 600.0);
                    TreeNode::new(label)
                        .with_leaf(leaf)
                        .with_depth(depth)
                        .with_glyph(TreeIcon::Phosphor(glyph))
                        .with_disabled(disabled)
                        .with_slot_size(14.0)
                        .with_trailing(&trailing)
                        .draw(id, row, &mut tree, &mut tctx);
                }
            }
        }

        // The V2 Disk tab: project folders under "Projects" carry their
        // monogram thumb, the selected one ("agent-ui") in its accent look,
        // a disabled one faded.
        #[cfg(feature = "phosphor-icons")]
        {
            use wgpu_gameui::{Thumb, TreeIcon};
            let r = flow.cell(list, "Tree — project thumbs", 220.0, 110.0);
            list.quad(r.x, r.y, r.width, r.height, theme.panel);
            let mut tree = TreeState::new();
            tree.set_expanded(1, true);
            tree.select(2);
            let idle = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            let rows: [(u64, &str, usize, bool, bool); 5] = [
                (1, "Projects", 0, false, false),
                (2, "agent-ui", 1, true, false),
                (3, "wgpu-gameui", 1, true, false),
                (4, "archived", 1, true, true),
                (5, ".dotfiles", 0, false, false),
            ];
            for (i, &(id, label, depth, project, disabled)) in rows.iter().enumerate() {
                let row = Rect::new(r.x, r.y + i as f32 * 22.0, r.width, 22.0);
                let mut tctx = DrawContext::new(list, &mut focus, &theme, &idle, W as f32, 600.0);
                let mut node = TreeNode::new(label)
                    .with_depth(depth)
                    .with_disabled(disabled);
                node = if project {
                    node.with_thumb(Thumb::new().name(label))
                } else {
                    node.with_glyph(TreeIcon::Phosphor(PhosphorIcon::Folder))
                };
                node.draw(id, row, &mut tree, &mut tctx);
            }
        }

        // Context menu state, shown over a viewport swatch. Its modal layer is
        // drawn after the base scope, matching the production integration path.
        flow.section(
            list,
            Category::Chrome,
            "ContextMenu",
            "05-context-menu.html",
        );
        let context_area = flow.cell(list, "Context menu (cursor anchored)", 700.0, 150.0);
        list.vertical_gradient(
            context_area,
            [0.03, 0.12, 0.16, 1.0],
            [0.08, 0.24, 0.28, 1.0],
        );
        context_state.open_at(context_area.x + 18.0, context_area.y + 14.0);
        assert!(context_state.set_open_path(&context_menu, &[1, 0]));
        flow.reserve(170.0);

        // Dropdown, seeded open: the floating list (drawn after the base scope)
        // renders above whatever cells sit below it.
        flow.section(list, Category::Forms, "Dropdown", "");
        let r = flow.cell(list, "Dropdown (open)", 160.0, 28.0);
        dropdowns.open_for_test(DROPDOWN_ID, r, &DROPDOWN_ITEMS, 2);
        let dropdown = Dropdown::new(&DROPDOWN_ITEMS, 2);
        // The open list is an overlay (drawn later into a popup layer), so the
        // cell only nominally reserves the 28px button. Reserve its full open
        // footprint too, so the floating list doesn't paint over the rows below.
        // The gallery is one tall page: room below, whatever the cell's y.
        let menu = dropdown.open_list_rect(r, Rect::new(0.0, 0.0, W as f32, f32::INFINITY));
        flow.reserve(menu.y + menu.height - r.y);
        dropdown.draw(
            DROPDOWN_ID,
            r,
            &mut dropdowns,
            &mut DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0),
        );

        // The same 12 overflowing rows, drawn twice: at rest, and scrolled to a
        // target, so the clip and the moved scrubber are visible in a still
        // image. (The *easing* itself is motion and cannot show up in a PNG —
        // `scroll_view`'s unit tests cover the glide.)
        let scroll_rows = |list: &mut DrawList, vp: Rect| {
            for i in 0..12usize {
                let y = vp.y + i as f32 * 22.0;
                let bg = if i % 2 == 0 {
                    [0.16, 0.18, 0.24, 1.0]
                } else {
                    [0.10, 0.12, 0.18, 1.0]
                };
                // `vp` already excludes the scrollbar gutter, so fill it
                // edge-to-edge; the row only pads its own text.
                list.quad(vp.x, y + 2.0, vp.width, 18.0, bg);
                list.text(
                    TextBlock::new(format!("Item #{:02}", i), vp.x + 8.0, y + 3.0)
                        .with_size(12.0)
                        .with_color(180, 190, 210),
                );
            }
        };

        flow.section(list, Category::Layout, "ScrollArea", "ScrollView");
        let r = flow.cell(list, "Scroll view", 180.0, 100.0);
        list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
        let mut scroll_state = ScrollState::default();
        scroll_state.content_size = [160.0, 300.0];
        ScrollView::new(r).vertical_only().draw(
            &mut scroll_state,
            list,
            &StyleResolver::new(&theme),
            &mut input,
            scroll_rows,
        );

        let r = flow.cell(list, "Scroll view (scrolled)", 180.0, 100.0);
        list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
        let mut scrolled_state = ScrollState::default();
        scrolled_state.content_size = [160.0, 300.0];
        // `snap_to`, not a bare `offset` write: the drawn offset eases toward its
        // target, so a one-frame render has to seed both to sit still.
        scrolled_state.snap_to(1, 66.0);
        ScrollView::new(r).vertical_only().draw(
            &mut scrolled_state,
            list,
            &StyleResolver::new(&theme),
            &mut input,
            scroll_rows,
        );

        let columns = &[
            TableColumn::new("Name", ColumnWidth::Fixed(100.0)),
            TableColumn::new("Score", ColumnWidth::Fixed(60.0)),
            TableColumn::new("Status", ColumnWidth::Flex(1.0)),
        ];
        let rows = vec![
            vec![
                TableCell::new("Alice"),
                TableCell::new("95"),
                TableCell::new("Pass"),
            ],
            vec![
                TableCell::new("Bob"),
                TableCell::new("72"),
                TableCell::new("Pass"),
            ],
            vec![
                TableCell::new("Charlie"),
                TableCell::new("48"),
                TableCell::new("Fail"),
            ],
        ];
        flow.section(list, Category::Data, "Table", "");
        let r = flow.cell(list, "Table", 270.0, 88.0);
        list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
        Table::new(columns).draw(
            r,
            &rows,
            &mut ScrollState::default(),
            list,
            &StyleResolver::new(&theme),
            &mut input,
        );
        let r = flow.cell(list, "Striped · first row hovered", 270.0, 92.0);
        let mut over = InputState {
            mouse_x: r.x + 60.0,
            mouse_y: r.y + 34.0,
            ..InputState::default()
        };
        Table::new(columns).with_zebra_stripe(true).draw(
            r,
            &rows,
            &mut ScrollState::default(),
            list,
            &StyleResolver::new(&theme),
            &mut over,
        );

        // A query result: columns the caller keeps however it likes, only
        // the cells in view drawn. Numbers right, flags centred, NULL chips,
        // a sort on `total` and a selected cell; then an empty result.
        flow.section(
            list,
            Category::Data,
            "DataGrid",
            "sorted, a cell selected; 0 rows",
        );
        {
            struct Orders;
            const IDS: [i64; 6] = [4127, 4130, 4128, 4131, 4129, 4132];
            const WHO: [Option<&str>; 6] = [
                Some("ada@example.com"),
                Some("lin@example.com"),
                None,
                Some("kim@example.com"),
                Some(""),
                Some("ray@example.com"),
            ];
            const TOTAL: [Option<i64>; 6] =
                [Some(1250), Some(80), Some(4400), None, Some(310), Some(99)];
            const PAID: [bool; 6] = [true, false, true, false, true, true];
            impl GridData for Orders {
                fn rows(&self) -> usize {
                    6
                }
                fn columns(&self) -> usize {
                    4
                }
                fn column(&self, column: usize) -> GridColumn<'_> {
                    let (name, detail, align) = [
                        ("id", "int8", Align::Right),
                        ("email", "text", Align::Left),
                        ("total", "numeric", Align::Right),
                        ("paid", "bool", Align::Center),
                    ][column];
                    GridColumn {
                        name,
                        detail,
                        align,
                        min_width: 56.0,
                        max_width: 240.0,
                    }
                }
                fn cell(&self, row: usize, column: usize, _: usize, out: &mut String) -> GridCell {
                    let number = wgpu_gameui::color::oklch(0.83, 0.07, 230.0, 1.0);
                    match column {
                        0 => {
                            out.push_str(&IDS[row].to_string());
                            GridCell::Text(Some(number))
                        }
                        1 => match WHO[row] {
                            None => GridCell::Null,
                            Some("") => {
                                out.push_str("''");
                                GridCell::Text(Some(wgpu_gameui::color::oklch(0.5, 0.0, 0.0, 1.0)))
                            }
                            Some(who) => {
                                out.push_str(who);
                                GridCell::Text(None)
                            }
                        },
                        2 => match TOTAL[row] {
                            None => GridCell::Null,
                            Some(n) => {
                                out.push_str(&format!("{}.{:02}", n / 100, n % 100));
                                GridCell::Text(Some(number))
                            }
                        },
                        _ => GridCell::Check(PAID[row]),
                    }
                }
                fn is_null(&self, row: usize, column: usize) -> bool {
                    match column {
                        1 => WHO[row].is_none(),
                        2 => TOTAL[row].is_none(),
                        _ => false,
                    }
                }
                fn compare(&self, column: usize, a: usize, b: usize) -> std::cmp::Ordering {
                    match column {
                        0 => IDS[a].cmp(&IDS[b]),
                        1 => WHO[a].cmp(&WHO[b]),
                        2 => TOTAL[a].cmp(&TOTAL[b]),
                        _ => PAID[a].cmp(&PAID[b]),
                    }
                }
            }
            let r = flow.cell(list, "Sorted by total, descending", 330.0, 190.0);
            let mut grid = DataGridState::default();
            let idle = || InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            let style = StyleResolver::new(&theme);
            let mut scratch = DrawList::new();
            DataGrid::new(&Orders, 1).draw(r, &mut grid, &mut scratch, &style, &mut idle());
            let header = InputState {
                mouse_x: r.x + DATA_GRID_GUTTER_WIDTH + grid.widths()[0] + grid.widths()[1] + 10.0,
                mouse_y: r.y + 10.0,
                mouse_clicked: true,
                ..idle()
            };
            // Two clicks on `total`'s header: descending.
            for _ in 0..2 {
                DataGrid::new(&Orders, 1).draw(
                    r,
                    &mut grid,
                    &mut scratch,
                    &style,
                    &mut header.clone(),
                );
            }
            grid.select(Some(GridPick { row: 0, column: 2 }));
            DataGrid::new(&Orders, 1).draw(r, &mut grid, list, &style, &mut idle());

            struct Nothing;
            impl GridData for Nothing {
                fn rows(&self) -> usize {
                    0
                }
                fn columns(&self) -> usize {
                    3
                }
                fn column(&self, column: usize) -> GridColumn<'_> {
                    let name = ["shipment_id", "status", "created_at"][column];
                    let detail = ["int8", "text", "timestamptz"][column];
                    GridColumn {
                        name,
                        detail,
                        align: Align::Left,
                        min_width: 64.0,
                        max_width: 240.0,
                    }
                }
                fn cell(&self, _: usize, _: usize, _: usize, _: &mut String) -> GridCell {
                    GridCell::Null
                }
                fn is_null(&self, _: usize, _: usize) -> bool {
                    true
                }
                fn compare(&self, _: usize, _: usize, _: usize) -> std::cmp::Ordering {
                    std::cmp::Ordering::Equal
                }
            }
            let r = flow.cell(list, "0 rows", 330.0, 190.0);
            DataGrid::new(&Nothing, 2)
                .with_empty_hint("The query ran and matched nothing.")
                .draw(r, &mut DataGridState::default(), list, &style, &mut idle());
        }

        // Forge's `Key` is our `Pressable`: the key every clickable key is
        // built on, with the content drawn by the caller. An image button is
        // an `Image` in a pressable.
        flow.section(list, Category::Keys, "Key", "Pressable, holding an Image");
        {
            let image = |sprite| {
                move |key: &PressState, ctx: &mut DrawContext| {
                    Image::sprite(sprite)
                        .fit(ImageFit::Contain)
                        .natural_size(48.0, 48.0)
                        .draw(key.face.inset(4.0), ctx.draw_list);
                }
            };
            for (label, key, sprite) in [
                ("Default", Pressable::new(), duck),
                (
                    "Ghost",
                    Pressable::new().tone(wgpu_gameui::Tone::Ghost),
                    board,
                ),
                ("Held", Pressable::new().held(true), suitcase),
                ("Disabled", Pressable::new().enabled(false), suitcase),
                ("Bare", Pressable::new().bare(), board),
            ] {
                let r = flow.cell(list, label, 40.0, 42.0);
                key.draw(r, &mut ctx(list, &mut focus, &theme, &input), image(sprite));
            }
            // The pointer over the key: the face lightens, and a bare key
            // gets its wash over the image.
            for (label, key, sprite) in [
                ("Default, hovered", Pressable::new(), duck),
                ("Bare, hovered", Pressable::new().bare(), board),
            ] {
                let r = flow.cell(list, label, 40.0, 42.0);
                let hover = InputState {
                    mouse_x: r.x + 20.0,
                    mouse_y: r.y + 20.0,
                    ..InputState::default()
                };
                key.draw(r, &mut ctx(list, &mut focus, &theme, &hover), image(sprite));
            }
        }

        // ---- Lists / Grids (virtualized) --------------------------------
        flow.section(list, Category::Data, "List", "virtualized list and grid");

        // (a) Vertical list: 12 rows, one selected + one hovered (seeded by
        // pointing the idle mouse at row 4 so the hover background shows).
        {
            let items: [&str; 12] = [
                "Sword", "Shield", "Potion", "Bow", "Arrow", "Helmet", "Gauntlet", "Boots", "Ring",
                "Amulet", "Scroll", "Torch",
            ];
            let r = flow.cell(list, "List (selectable)", 150.0, 150.0);
            list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
            let hover = InputState {
                mouse_x: r.x + 20.0,
                mouse_y: r.y + 22.0 * 4.0 + 8.0,
                ..InputState::default()
            };
            let mut state = ListState::new();
            state.select_one(1); // "Shield" selected
            let mut hover_in = hover;
            List::new()
                .with_item_height(22.0)
                .with_zebra(true)
                .selection(SelectionMode::Single)
                .draw(
                    r,
                    items.len(),
                    &mut state,
                    list,
                    &StyleResolver::new(&theme),
                    &mut hover_in,
                    |list, cell, it: ListItem| {
                        // Debug: outline the cell rect handed to the closure, so
                        // the item's content padding is visible.
                        list.rect_outline(cell, 1.0, [1.0, 0.25, 0.8, 0.9]);
                        // Dark ink only on the focused accent fill; the held
                        // (unfocused) selection is a light wash.
                        let c = if it.selected && it.focused {
                            (20, 24, 34)
                        } else {
                            (200, 210, 230)
                        };
                        list.text(
                            TextBlock::new(items[it.index], cell.x + 8.0, cell.y + 4.0)
                                .with_size(13.0)
                                .with_color(c.0, c.1, c.2),
                        );
                    },
                );
        }

        // (b) Grid: 4 columns of colored tiles with an index label.
        {
            let r = flow.cell(list, "Grid (4 cols)", 150.0, 150.0);
            list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
            let mut state = ListState::new();
            state.select_one(5);
            let mut idle_in = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            List::new()
                .with_item_height(32.0)
                .columns(4)
                .with_gap(6.0, 6.0)
                .selection(SelectionMode::Multi)
                .draw(
                    r,
                    24,
                    &mut state,
                    list,
                    &StyleResolver::new(&theme),
                    &mut idle_in,
                    |list, cell, it: ListItem| {
                        // Debug: outline the cell rect handed to the closure.
                        list.rect_outline(cell, 1.0, [1.0, 0.25, 0.8, 0.9]);
                        // Tile fill: a hue ramp so the grid reads as distinct cells.
                        let t = it.index as f32 / 24.0;
                        let fill = if it.selected {
                            [0.95, 0.85, 0.30, 1.0]
                        } else {
                            [0.20 + 0.5 * t, 0.30, 0.55 - 0.3 * t, 1.0]
                        };
                        list.rounded_rect(
                            Rect::new(
                                cell.x + 2.0,
                                cell.y + 2.0,
                                cell.width - 4.0,
                                cell.height - 4.0,
                            ),
                            3.0,
                            fill,
                        );
                        list.text(
                            TextBlock::new(format!("{}", it.index), cell.x + 6.0, cell.y + 9.0)
                                .with_size(12.0)
                                .with_color(240, 245, 255),
                        );
                    },
                );
        }

        // (c) Tall list in a short cell: shows the scrollbar + virtualization
        // (1000 items, scrolled partway down).
        {
            let r = flow.cell(list, "Virtualized (1000)", 150.0, 110.0);
            list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
            let mut state = ListState::new();
            state.scroll_to_row(21, 0.0); // scrolled partway, 420 px down
            let mut idle_in = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            List::new().with_item_height(20.0).draw(
                r,
                1000,
                &mut state,
                list,
                &StyleResolver::new(&theme),
                &mut idle_in,
                |list, cell, it: ListItem| {
                    // Debug: outline the cell rect handed to the closure. The
                    // cell already excludes the scrollbar gutter (ScrollView
                    // reserves it), so the item fills the cell edge-to-edge and
                    // only pads its *own* text.
                    list.rect_outline(cell, 1.0, [1.0, 0.25, 0.8, 0.9]);
                    let bg = if it.index.is_multiple_of(2) {
                        [0.13, 0.15, 0.20, 1.0]
                    } else {
                        [0.09, 0.11, 0.16, 1.0]
                    };
                    list.quad(cell.x, cell.y, cell.width, cell.height, bg);
                    list.text(
                        TextBlock::new(format!("Row #{:04}", it.index), cell.x + 8.0, cell.y + 3.0)
                            .with_size(12.0)
                            .with_color(180, 190, 210),
                    );
                },
            );
        }

        // ---- ListView (the design's dense sidebar list) -----------------
        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(
                list,
                Category::Data,
                "ListView",
                "highlight · focus-aware selection · two-line · empty",
            );
            use wgpu_gameui::{ListRow, ListView};

            let projects = [
                ListRow::new("agent-ui"),
                ListRow::new("claude-code-ui"),
                ListRow::new("wgpu-gameui"),
                ListRow::new("magic-agents"),
                ListRow::new("old-agent-prototype").disabled(true),
                ListRow::new("serialexp"),
            ];
            let sessions = [
                ListRow::new("Fix websocket reconnect")
                    .subtitle("01a01043 · 38 msgs")
                    .meta("2h"),
                ListRow::new("Port the sidebar to gameui")
                    .subtitle("7c2e91f0 · 112 msgs")
                    .meta("1d"),
                ListRow::new("Untitled")
                    .subtitle("e41b77aa · 0 msgs")
                    .meta("3w"),
            ];
            let folders = [
                ListRow::new("crates")
                    .glyph(PhosphorIcon::Folder)
                    .mono(true),
                ListRow::new("docs").glyph(PhosphorIcon::Folder).mono(true),
                ListRow::new("Cargo.toml")
                    .glyph(PhosphorIcon::File)
                    .mono(true),
            ];
            // (label, rows, view, selected, hovered row)
            type Case<'a> = (
                &'a str,
                &'a [ListRow<'a>],
                ListView<'a>,
                Option<usize>,
                Option<usize>,
            );
            let cases: [Case; 5] = [
                (
                    "Focused · highlight \"ag\" · hover",
                    &projects,
                    ListView::new().highlight("ag").focused(true),
                    Some(0),
                    Some(3),
                ),
                (
                    "Unfocused (held selection)",
                    &projects,
                    ListView::new().highlight("ag"),
                    Some(0),
                    None,
                ),
                (
                    "Two-line (sessions)",
                    &sessions,
                    ListView::new().two_line(true).focused(true),
                    Some(1),
                    None,
                ),
                ("Glyphs · mono", &folders, ListView::new(), Some(0), None),
                (
                    "Empty",
                    &[],
                    ListView::new().empty("No projects match \"zz\""),
                    None,
                    None,
                ),
            ];
            for (label, rows, view, selected, hover) in cases {
                let r = flow.cell(list, label, 200.0, 140.0);
                list.rounded_rect(r, 2.0, [0.06, 0.07, 0.085, 1.0]);
                let row_h = view.row_height(&StyleResolver::new(&theme));
                let mut view_input = InputState {
                    mouse_x: hover.map_or(-1.0, |_| r.x + 40.0),
                    mouse_y: hover.map_or(-1.0, |i| r.y + (i as f32 + 0.5) * row_h),
                    ..InputState::default()
                };
                view.draw(
                    r,
                    rows.len(),
                    selected,
                    &mut ListState::new(),
                    list,
                    &StyleResolver::new(&theme),
                    &mut view_input,
                    |i| rows[i],
                );
            }
        }

        // ---- GroupList · Thumb · status dot · hue chip (V2 sidebar) -----
        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(list, Category::Sidebar, "GroupList", "grouped sessions");
            use wgpu_gameui::{
                GroupHeader, GroupItem, GroupLayout, GroupList, GroupListState, GroupMore,
                GroupRow, Status, Thumb, status_dot,
            };
            let s = StyleResolver::new(&theme);
            let rows = [
                GroupRow::Header(
                    GroupHeader::new("agent-ui")
                        .count("3 / 5")
                        .thumb(Thumb::new().name("agent-ui")),
                ),
                GroupRow::Item(
                    GroupItem::new("Session context menu close option")
                        .subtitle("@merry-tiger · 447 msgs · 1 comp")
                        .chip("claude opus", 45.0)
                        .meta("now")
                        .status(Status::Running),
                ),
                GroupRow::Item(
                    GroupItem::new("README repo description")
                        .subtitle("@warm-otter · 6002 msgs · 15 comp")
                        .chip("claude opus", 45.0)
                        .meta("40m"),
                ),
                GroupRow::Item(
                    GroupItem::new("Async I/O audit (all kinds)")
                        .subtitle("@brisk-lynx · 1204 msgs · 3 comp")
                        .chip("gothab · codex", 255.0)
                        .meta("1h")
                        .status(Status::Unread),
                ),
                GroupRow::More(GroupMore::new("2 older", "3d – 8d")),
                GroupRow::Header(
                    GroupHeader::new("AJME-54")
                        .count("2 / 2")
                        .asking("1")
                        .thumb(Thumb::new().name("AJME-54")),
                ),
                GroupRow::Item(
                    GroupItem::new("The human has a comment on PR 12")
                        .subtitle("@calm-fox · 1169 msgs · 9 comp")
                        .chip("claude opus", 45.0)
                        .meta("6m")
                        .status(Status::Waiting),
                ),
                GroupRow::Item(
                    GroupItem::new("Pick a storage engine")
                        .subtitle("@keen-heron · 88 msgs")
                        .notice("2 questions · Which database should it use?")
                        .chip("codex", 160.0)
                        .meta("2m")
                        .status(Status::Asking),
                ),
                GroupRow::Header(
                    GroupHeader::new("quiet projects")
                        .count("2")
                        .thumb(Thumb::new().glyph(PhosphorIcon::Rows))
                        .mono(false)
                        .dim(true),
                ),
                GroupRow::Header(
                    GroupHeader::new("claude-code-ui")
                        .count("1")
                        .open(true)
                        .depth(1)
                        .thumb(Thumb::new().name("claude-code-ui")),
                ),
                GroupRow::Item(
                    GroupItem::new("86d6a50a")
                        .subtitle("@wise-otter · 197 msgs")
                        .chip("claude opus", 45.0)
                        .meta("9d")
                        .dim(true)
                        .depth(1),
                ),
                GroupRow::Header(
                    GroupHeader::new("dotfiles")
                        .count("1")
                        .open(false)
                        .depth(1)
                        .thumb(Thumb::new().name("dotfiles")),
                ),
            ];
            let layout = GroupLayout::from_kinds(rows.iter().map(GroupRow::kind));
            // (label, selected, hovered row)
            let cases = [
                (
                    "Sidebar · selected · running · waiting · asking · unread",
                    Some(2),
                    None,
                ),
                ("Hovered row (⋯ key)", Some(1), Some(3)),
            ];
            for (label, selected, hover) in cases {
                let r = flow.cell(list, label, 272.0, layout.height());
                list.rounded_rect(r, 0.0, [0.06, 0.07, 0.085, 1.0]);
                let mut input = InputState {
                    mouse_x: hover.map_or(-1.0, |_| r.x + 120.0),
                    mouse_y: hover.map_or(-1.0, |i| r.y + layout.top(i) + 10.0),
                    ..InputState::default()
                };
                GroupList::new().draw(
                    r,
                    &layout,
                    selected,
                    &mut GroupListState::new(),
                    list,
                    &s,
                    &mut input,
                    |i| rows[i],
                );
            }

            // An item heading nested items (a steering session and its
            // sub-sessions): its fold in the gutter, theirs on a rail.
            let family = [
                GroupRow::Header(
                    GroupHeader::new("agent-ui")
                        .count("4")
                        .asking("1")
                        .thumb(Thumb::new().name("agent-ui")),
                ),
                GroupRow::Item(
                    GroupItem::new("Ship steering sessions")
                        .notice("@keen-heron · pick a migration order")
                        .chip_tone("steers 3", BadgeTone::Hue(230.0))
                        .meta("now")
                        .status(Status::Running)
                        .fold(true),
                ),
                GroupRow::Item(
                    GroupItem::new("Sidebar families")
                        .subtitle("@calm-otter · running")
                        .meta("now")
                        .status(Status::Running)
                        .depth(1)
                        .rail(false),
                ),
                GroupRow::Item(
                    GroupItem::new("Migrations")
                        .notice("@keen-heron · needs you")
                        .meta("2m")
                        .status(Status::Asking)
                        .depth(1)
                        .rail(false),
                ),
                GroupRow::Item(
                    GroupItem::new("Server routes")
                        .subtitle("@warm-fox · done")
                        .chip_tone("gothab", BadgeTone::Draft)
                        .meta("1h")
                        .depth(1)
                        .rail(true),
                ),
                GroupRow::Item(
                    GroupItem::new("Release notes")
                        .subtitle("2 done")
                        .chip_tone("steers 2", BadgeTone::Hue(230.0))
                        .meta("1d")
                        .fold(false),
                ),
            ];
            let layout = GroupLayout::from_kinds(family.iter().map(GroupRow::kind));
            let r = flow.cell(
                list,
                "Nested · fold · rail · neutral chip",
                272.0,
                layout.height(),
            );
            list.rounded_rect(r, 0.0, [0.06, 0.07, 0.085, 1.0]);
            GroupList::new().draw(
                r,
                &layout,
                Some(3),
                &mut GroupListState::new(),
                list,
                &s,
                &mut InputState::default(),
                |i| family[i],
            );

            // Thin lines under an item (its pull requests), and a forge
            // chip on the header; the second line is selected.
            let danger = s.color(wgpu_gameui::StyleKey::DangerHint);
            let warn = s.color(wgpu_gameui::StyleKey::WarnMeta);
            let soft = s.color(wgpu_gameui::StyleKey::WarnSoftInk);
            let pulls =
                [
                    GroupRow::Header(
                        GroupHeader::new("agent-ui")
                            .count("2")
                            .chip("github", BadgeTone::Muted(250.0))
                            .thumb(Thumb::new().name("agent-ui")),
                    ),
                    GroupRow::Item(
                        GroupItem::new("Revert store I/O to sync")
                            .subtitle("@brisk-lynx · 3 PRs")
                            .chip("claude opus", 45.0)
                            .meta("6m"),
                    ),
                    GroupRow::Line(
                        wgpu_gameui::GroupLine::new("#31", "Store I/O back to sync for 0.4")
                            .status("✗", "Failing checks", danger),
                    ),
                    GroupRow::Line(
                        wgpu_gameui::GroupLine::new("#33", "hooks: map stdin write errors").status(
                            "●",
                            "With agent",
                            warn,
                        ),
                    ),
                    GroupRow::Line(
                        wgpu_gameui::GroupLine::new("#29", "Cache shaped runs in the transcript")
                            .status("◆", "Ready to merge", soft)
                            .last(true),
                    ),
                    GroupRow::Item(
                        GroupItem::new("README for 0.4")
                            .subtitle("@warm-otter · 12 msgs")
                            .chip("claude opus", 45.0)
                            .meta("now")
                            .status(Status::Running),
                    ),
                ];
            let layout = GroupLayout::from_kinds(pulls.iter().map(GroupRow::kind));
            let r = flow.cell(list, "Lines · rail · forge chip", 272.0, layout.height());
            list.rounded_rect(r, 0.0, [0.06, 0.07, 0.085, 1.0]);
            GroupList::new().draw(
                r,
                &layout,
                Some(3),
                &mut GroupListState::new(),
                list,
                &s,
                &mut InputState::default(),
                |i| pulls[i],
            );

            flow.section(
                list,
                Category::Data,
                "Thumb",
                "leading row visual; project thumbs also show under Tree",
            );
            let r = flow.cell(
                list,
                "Monogram 10/14/24 · swatch · glyph · slot",
                240.0,
                60.0,
            );
            let mut x = r.x;
            for size in [10.0, 14.0, 24.0] {
                Thumb::new()
                    .name("agent-ui")
                    .size(size)
                    .draw(x, r.y, list, &s);
                x += size + 8.0;
            }
            Thumb::new()
                .color([0.8, 0.4, 0.2, 1.0])
                .draw(x, r.y, list, &s);
            x += 22.0;
            Thumb::new()
                .glyph(PhosphorIcon::Rows)
                .draw(x, r.y, list, &s);
            x += 22.0;
            Thumb::new().size(24.0).draw(x, r.y, list, &s);
            // On a selected row.
            let accent = Rect::new(r.x, r.y + 34.0, 240.0, 22.0);
            list.quad(
                accent.x,
                accent.y,
                accent.width,
                accent.height,
                theme.selection,
            );
            let mut x = accent.x + 6.0;
            for thumb in [
                Thumb::new().name("sorry-pulumi2"),
                Thumb::new().glyph(PhosphorIcon::Folder),
                Thumb::new(),
            ] {
                thumb.selected(true).draw(x, accent.y + 4.0, list, &s);
                x += 22.0;
            }

            flow.section(
                list,
                Category::Feedback,
                "StatusDot",
                "session state on a row",
            );
            // Idle deliberately draws no dot; it holds the fourth slot empty.
            let r = flow.cell(
                list,
                "Running · waiting · asking · unread · (idle)",
                200.0,
                16.0,
            );
            let mut x = r.x + 4.0;
            for status in [
                Status::Running,
                Status::Waiting,
                Status::Asking,
                Status::Unread,
                Status::Idle,
            ] {
                status_dot(list, &s, (x, r.y + 8.0), status);
                x += 16.0;
            }
            // Hue dots: the badge hues (provider chips), at the same
            // lightness and chroma whatever the hue.
            let r = flow.cell(list, "Hue 25 · 80 · 145 · 200 · 255 · 300", 200.0, 16.0);
            let mut x = r.x + 4.0;
            for hue in [25.0, 80.0, 145.0, 200.0, 255.0, 300.0] {
                status_dot(list, &s, (x, r.y + 8.0), Status::Hue(hue));
                x += 16.0;
            }
        }

        // ---- Instanced chrome (SDF rounded-rect) ------------------------
        // Every `Button` already routes its background+border through the
        // instanced `chrome_rect` path; this section makes the batching
        // explicit (a strip of same-shape buttons collapses to one base mesh +
        // N instances) and shows rotated chrome staying one smooth instance.
        flow.section(
            list,
            Category::Engine,
            "InstancedChrome",
            "SDF rounded-rect batching",
        );

        for i in 0..6 {
            let r = flow.cell(list, "", 70.0, 30.0);
            Button::new(format!("#{i}")).draw(r, &mut ctx(list, &mut focus, &theme, &input));
        }

        // Rotated chrome: the instance carries the whole transform and the
        // shader rotates it, so edges stay anti-aliased and the gradient stays
        // inside the rounded corners. The cell fits the rotated bounds.
        let (angle, size) = (0.18, [80.0, 40.0]);
        let bounds = rotated_bounds(size, angle);
        let r = flow.cell(list, "Rotated, gradient", bounds[0], bounds[1]);
        list.push_transform();
        list.translate(r.x + r.width / 2.0, r.y + r.height / 2.0);
        list.rotate(angle);
        list.chrome_rect_gradient(
            Rect::new(-size[0] / 2.0, -size[1] / 2.0, size[0], size[1]),
            8.0,
            2.0,
            [0.40, 0.65, 0.45, 1.0],
            [0.20, 0.42, 0.26, 1.0],
            [0.80, 0.90, 0.80, 1.0],
        );
        list.pop_transform();

        // ---- Hit zone (draw-free sensor) --------------------------------
        // `HitZone` draws NOTHING — it only senses pointer interaction over a
        // rect (Teardown's UiMakeInteractive), for sensors over things the UI
        // didn't draw (3D viewports, world-projected regions). The gallery
        // can't show "nothing", so each cell paints its own outline + a caption
        // reporting the state `HitZone::test` returns for a synthetic pointer.
        flow.section(list, Category::Engine, "HitZone", "invisible sensor");

        // Idle: pointer parked far away → not hovered.
        let r = flow.cell(list, "Idle (no pointer)", 150.0, 44.0);
        {
            let away = InputState {
                mouse_x: -1.0,
                mouse_y: -1.0,
                ..InputState::default()
            };
            let out = HitZone::new().test(r, &away);
            list.rounded_rect_outline(r, 4.0, 1.5, [0.40, 0.45, 0.55, 1.0]);
            list.text(
                TextBlock::new(
                    if out.hovered { "hovered" } else { "idle" },
                    r.x + 10.0,
                    r.y + 14.0,
                )
                .with_size(12.0)
                .with_color(150, 160, 180),
            );
        }

        // Hovered + clicked: synthetic pointer at the cell centre with a click.
        let r = flow.cell(list, "Hovered + click", 150.0, 44.0);
        {
            let over = InputState {
                mouse_x: r.x + r.width / 2.0,
                mouse_y: r.y + r.height / 2.0,
                mouse_down: true,
                mouse_clicked: true,
                ..InputState::default()
            };
            let out = HitZone::new().test(r, &over);
            // Highlight to reflect the sensed hover (the widget itself draws
            // none of this — the gallery does, from the returned state).
            let glow = if out.hovered {
                [0.20, 0.55, 0.95, 0.18]
            } else {
                [0.0, 0.0, 0.0, 0.0]
            };
            list.rounded_rect(r, 4.0, glow);
            list.rounded_rect_outline(r, 4.0, 1.5, [0.35, 0.65, 1.0, 1.0]);
            let caption = if out.clicked {
                "hovered + clicked"
            } else if out.hovered {
                "hovered"
            } else {
                "idle"
            };
            list.text(
                TextBlock::new(caption, r.x + 10.0, r.y + 14.0)
                    .with_size(12.0)
                    .with_color(200, 215, 240),
            );
        }

        // --- Styling / overrides -------------------------------------------
        // Per-widget restyling with NO theme clone: a scoped `StyleOverlay`
        // layered over the theme via `DrawContext::with_style`, plus a custom
        // (mod-defined) key resolved by name.
        flow.section(
            list,
            Category::Engine,
            "Styling",
            "theme, overlay and custom keys",
        );

        // Baseline button — straight theme colors.
        let r = flow.cell(list, "Button (theme)", 120.0, 32.0);
        Button::new("Normal").draw(r, &mut ctx(list, &mut focus, &theme, &input));

        // Same widget under an overlay — recolored fill/border/text only.
        let mut overlay = StyleOverlay::new();
        overlay
            .set_color(StyleKey::Button, [0.45, 0.12, 0.55, 1.0])
            .set_color(StyleKey::ButtonBorder, [0.85, 0.55, 0.95, 1.0])
            .set_color(StyleKey::Text, [1.0, 0.92, 1.0, 1.0]);
        let r = flow.cell(list, "Button (overlay)", 120.0, 32.0);
        {
            let mut octx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
                .with_style(&overlay);
            Button::new("Restyled").draw(r, &mut octx);
        }

        // Custom key: a mod-defined style resolved through the overlay (a custom
        // widget can carry its own style with zero core changes). Swatch + name.
        let mut custom = StyleOverlay::new();
        let glow_key = StyleKey::custom("mywidget.glow");
        custom.set_color(glow_key, [0.20, 0.85, 0.65, 1.0]);
        let r = flow.cell(list, "Custom key", 170.0, 32.0);
        let resolver = StyleResolver::with_overlay(&theme, &custom);
        let c = resolver.color_or(glow_key, [1.0, 0.0, 1.0, 1.0]);
        list.rounded_rect(Rect::new(r.x, r.y, 28.0, 28.0), 6.0, c);
        list.text(
            TextBlock::new("mywidget.glow", r.x + 36.0, r.y + 8.0)
                .with_size(12.0)
                .with_color(200, 210, 230),
        );

        // --- Layout primitives (weighted + flow) ---------------------------
        // The declarative layout engine (`wgpu_gameui::layout`), not widgets:
        // a weighted `HStack` Fill split and the wrapping `Flow` grid. Each
        // computed `Rect` is painted as a plain rounded rect so the split ratios
        // and the row-wrapping are eyeballable.
        flow.section(
            list,
            Category::Engine,
            "Layout",
            "weighted HStack + Flow grid",
        );

        // Weighted HStack — remaining width split 2:1:1 across three Fill cells.
        {
            let r = flow.cell(list, "HStack weight 2:1:1", 300.0, 36.0);
            let split = HStack::new(6.0)
                .child_fill(0.0)
                .weight(2.0)
                .child_fill(0.0)
                .weight(1.0)
                .child_fill(0.0)
                .weight(1.0);
            let res = split.layout(r);
            let colors = [
                [0.30, 0.50, 0.90, 1.0],
                [0.30, 0.75, 0.55, 1.0],
                [0.85, 0.55, 0.30, 1.0],
            ];
            for (i, c) in colors.iter().enumerate() {
                list.rounded_rect(res.get(i + 1), 4.0, *c);
            }
        }

        // Flow grid — nine uniform 40px tiles wrapping within a fixed width.
        {
            let grid_w = 200.0;
            let mut grid = LayoutFlow::new(8.0);
            for _ in 0..9 {
                grid = grid.item(40.0, 40.0);
            }
            let grid_h = grid.measure_height(grid_w);
            let r = flow.cell(list, "Flow grid (wraps)", grid_w, grid_h);
            let res = grid.layout(r);
            for (i, rc) in res.children().enumerate() {
                let t = i as f32 / 8.0;
                list.rounded_rect(rc, 6.0, [0.25 + 0.5 * t, 0.45, 0.85 - 0.4 * t, 1.0]);
            }
        }

        // Main-axis justification (justify-content) — the same three fixed-size
        // cells distributed six ways across a fixed-width track, so the spacing
        // policies are eyeballable stacked vertically.
        flow.section(list, Category::Engine, "Justify", "main-axis distribution");
        for (label, mode) in [
            ("Start", MainAlign::Start),
            ("Center", MainAlign::Center),
            ("End", MainAlign::End),
            ("SpaceBetween", MainAlign::SpaceBetween),
            ("SpaceAround", MainAlign::SpaceAround),
            ("SpaceEvenly", MainAlign::SpaceEvenly),
        ] {
            let track_w = 300.0;
            let r = flow.cell(list, label, track_w, 28.0);
            // Faint track backing so empty space reads as "the container".
            list.rounded_rect(r, 4.0, [0.16, 0.16, 0.20, 1.0]);
            let row = HStack::new(0.0)
                .justify(mode)
                .child(44.0, 24.0)
                .child(44.0, 24.0)
                .child(44.0, 24.0);
            let res = row.layout(r);
            for rc in res.children() {
                list.rounded_rect(rc, 4.0, [0.30, 0.55, 0.90, 1.0]);
            }
        }

        // --- Separators / dividers -----------------------------------------
        // Thin rules, centered in their cell. Defaults pull thickness from the
        // theme border width and color from the panel-border; the third row
        // overrides both. The vertical demo splits a cell into two columns.
        flow.section(list, Category::Layout, "Separator", "");
        {
            let style = StyleResolver::new(&theme);

            // Plain horizontal rule (theme defaults), centered in a tall cell.
            let r = flow.cell(list, "horizontal", 200.0, 20.0);
            Separator::horizontal().draw(r, list, &style);

            // Inset horizontal rule between two faux text lines.
            let r = flow.cell(list, "inset 16px", 200.0, 40.0);
            list.text(TextBlock::new("above", r.x, r.y).with_size(13.0));
            Separator::horizontal().with_inset(16.0).draw(
                Rect::new(r.x, r.y + 18.0, r.width, 4.0),
                list,
                &style,
            );
            list.text(TextBlock::new("below", r.x, r.y + 24.0).with_size(13.0));

            // Thick accent rule (overridden thickness + color).
            let r = flow.cell(list, "thick accent", 200.0, 20.0);
            Separator::horizontal()
                .with_thickness(4.0)
                .with_color(theme.accent)
                .draw(r, list, &style);

            // Vertical divider splitting a cell into two columns.
            let r = flow.cell(list, "vertical", 120.0, 48.0);
            list.text(TextBlock::new("L", r.x + 16.0, r.y + 16.0).with_size(13.0));
            Separator::vertical().with_inset(6.0).draw(
                Rect::new(r.x + r.width * 0.5 - 2.0, r.y, 4.0, r.height),
                list,
                &style,
            );
            list.text(TextBlock::new("R", r.x + r.width - 28.0, r.y + 16.0).with_size(13.0));
        }

        // --- Splitter ------------------------------------------------------
        flow.section(
            list,
            Category::Layout,
            "Splitter",
            "Forge dark chrome states",
        );
        {
            // Vertical idle / hover / captured-drag states plus the rotated
            // horizontal variant. The pointer leaves the dragging strip to
            // exercise capture-persistent feedback in the static gallery.
            for (index, label) in ["Vertical idle", "Vertical hover", "Vertical dragging"]
                .iter()
                .enumerate()
            {
                let r = flow.cell(list, label, 72.0, 80.0);
                let strip = Rect::new(r.x + 33.0, r.y, 6.0, r.height);
                let mut splitter_input = InputState::default();
                let mut capture = DragCapture::new();
                if index == 1 {
                    splitter_input.mouse_x = strip.x + 3.0;
                    splitter_input.mouse_y = strip.y + 40.0;
                } else if index == 2 {
                    capture.try_begin(0x5A10 + index as u64);
                    splitter_input.mouse_x = strip.right() + 20.0;
                    splitter_input.mouse_y = strip.y + 40.0;
                    splitter_input.mouse_down = true;
                    splitter_input.is_dragging = true;
                }
                let mut sctx =
                    DrawContext::new(list, &mut focus, &theme, &splitter_input, W as f32, 600.0);
                Splitter::vertical(6.0).draw(0x5A10 + index as u64, &mut capture, strip, &mut sctx);
            }

            let r = flow.cell(list, "Horizontal idle", 80.0, 72.0);
            let strip = Rect::new(r.x, r.y + 33.0, r.width, 6.0);
            let mut capture = DragCapture::new();
            let splitter_input = InputState::default();
            let mut sctx =
                DrawContext::new(list, &mut focus, &theme, &splitter_input, W as f32, 600.0);
            Splitter::horizontal(6.0).draw(0x5A20, &mut capture, strip, &mut sctx);
        }

        // --- Color picker --------------------------------------------------
        // SV square (white→hue across, →black down) + vertical hue spectrum,
        // optionally an alpha bar (checkerboard under an opaque→transparent
        // fade). Cursors sit at the fixed sample colors below.
        flow.section(list, Category::Editors, "ColorPicker", "");
        {
            let mut cap = DragCapture::new();

            // HSV only — a warm orange.
            let r = flow.cell(list, "HSV (no alpha)", 220.0, 120.0);
            {
                let mut c = ctx(list, &mut focus, &theme, &input);
                ColorPicker::new().draw(Hsva::opaque(28.0, 0.85, 0.95), 900, &mut cap, r, &mut c);
            }

            // HSVA — a half-transparent teal, showing the alpha bar.
            let r = flow.cell(list, "HSVA (alpha bar)", 248.0, 120.0);
            {
                let mut c = ctx(list, &mut focus, &theme, &input);
                ColorPicker::new().with_alpha(true).draw(
                    Hsva::new(175.0, 0.7, 0.8, 0.5),
                    901,
                    &mut cap,
                    r,
                    &mut c,
                );
            }
        }

        // --- Gradients -----------------------------------------------------
        // Linear (horizontal / vertical / arbitrary angle) and radial fills,
        // built straight on the DrawList's per-vertex color path.
        flow.section(list, Category::Engine, "Gradients", "");
        {
            let h = 80.0;
            let r = flow.cell(list, "Horizontal", 150.0, h);
            list.horizontal_gradient(r, [0.95, 0.30, 0.35, 1.0], [0.20, 0.45, 0.95, 1.0]);

            let r = flow.cell(list, "Vertical", 150.0, h);
            list.vertical_gradient(r, [0.26, 0.72, 0.42, 1.0], [0.09, 0.10, 0.13, 1.0]);

            let r = flow.cell(list, "Linear 135°", 150.0, h);
            list.linear_gradient(
                r,
                [0.95, 0.70, 0.20, 1.0],
                [0.55, 0.20, 0.75, 1.0],
                wgpu_gameui::GradientAxis::Angle(135.0),
            );

            // The chrome path: rounded and bordered, at a CSS angle.
            let r = flow.cell(list, "Rounded 45°", 150.0, h);
            list.paint_quad(
                r,
                wgpu_gameui::QuadStyle {
                    background: wgpu_gameui::Background::LinearGradient {
                        start: [0.20, 0.45, 0.95, 1.0],
                        end: [0.26, 0.72, 0.42, 1.0],
                        axis: wgpu_gameui::GradientAxis::Angle(45.0),
                    },
                    border_widths: wgpu_gameui::EdgeWidths::uniform(1.0),
                    border_color: [1.0, 1.0, 1.0, 0.25],
                    corner_radii: wgpu_gameui::CornerRadii::uniform(14.0),
                },
            );

            let r = flow.cell(list, "Radial", 150.0, h);
            list.radial_gradient(r, [1.0, 1.0, 1.0, 1.0], [0.09, 0.10, 0.13, 1.0], 64);
        }

        // --- Contextual measured layout ------------------------------------
        // Text and button are measured once under the active style/font, then a
        // reusable plain-data HStack aligns their first baselines. Each arranged
        // body is drawn once through `draw_in_rect`.
        flow.section(
            list,
            Category::Engine,
            "MeasuredLayout",
            "contextual measured layout",
        );
        {
            let r = flow.cell(list, "Measured baseline row", 360.0, 54.0);
            let mut state = UiState::new();
            let mut layout = wgpu_gameui::layout::LayoutResult::default();
            let mut measured = MeasureBuffer::new();
            let mut ui = UiContext::interactive(list, &input, &mut state, &theme);
            let label = ui.measure(
                MeasureConstraints::UNBOUNDED,
                1.0,
                wgpu_gameui::WrapMode::None,
                |cx| cx.measure_text(cx.text_block("Player name")).measurement,
            );
            let save = ui.measure_text_button("Save", MeasureConstraints::UNBOUNDED, 1.0);
            measured.push(
                MeasuredChild::fit(label)
                    .align(wgpu_gameui::layout::CrossAlign::Baseline)
                    .id(1),
            );
            measured.push(
                MeasuredChild::fit(save)
                    .align(wgpu_gameui::layout::CrossAlign::Baseline)
                    .id(2),
            );
            measured
                .arrange_hstack_into(r, 12.0, 0.0, MainAlign::Start, &mut layout)
                .unwrap();
            ui.draw_in_rect_named(
                "MeasuredLabel",
                layout.get_by_id(1_u64).unwrap(),
                false,
                |ui| {
                    ui.text("Player name");
                },
            );
            ui.draw_in_rect_named(
                "MeasuredSave",
                layout.get_by_id(2_u64).unwrap(),
                false,
                |ui| {
                    ui.text_button("Save", Some(save.preferred[0]), Some(save.preferred[1]));
                },
            );
        }

        // --- Group / titled panel ------------------------------------------
        // A bordered container with a header strip; `draw` returns the inner
        // content rect, which we fill with a couple of child widgets.
        flow.section(list, Category::Layout, "Group", "titled panel");
        {
            let style = StyleResolver::new(&theme);
            let r = flow.cell(list, "Group", 240.0, 130.0);
            let content = Group::new("Inventory").draw(r, list, &style);
            // Place children inside the returned content rect.
            Separator::horizontal().draw(
                Rect::new(content.x, content.y + 24.0, content.width, 2.0),
                list,
                &style,
            );
            list.text(
                TextBlock::new("12 items · 3.4 kg", content.x, content.y)
                    .with_size(13.0)
                    .with_color(190, 200, 220),
            );
            list.text(
                TextBlock::new("Capacity: 60%", content.x, content.y + 34.0)
                    .with_size(13.0)
                    .with_color(150, 160, 180),
            );
        }

        // --- 4a design additions --------------------------------------------
        // The new widgets ported from the "4a" UI design folder, one section
        // per component; every widget is drawn from its public API.
        let s = StyleResolver::new(&theme);

        flow.section(list, Category::Forms, "Switch", "Toggle");
        {
            let labeled = Toggle::new().label("shadows");
            let (w, h) = Toggle::new().intrinsic_size(list, &s);
            let off = flow.cell(list, "Off", w, h);
            let (w, h) = labeled.intrinsic_size(list, &s);
            let on = flow.cell(list, "On, labeled", w, h);
            let mut tctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            Toggle::new().draw(false, off, &mut tctx);
            labeled.draw(true, on, &mut tctx);
        }

        flow.section(
            list,
            Category::Feedback,
            "Badge",
            "status tones, any hue, compact",
        );
        {
            let tones = [
                ("queued", BadgeTone::Draft),
                ("exit 0", BadgeTone::Baked),
                ("killed", BadgeTone::Stale),
                ("exit 101", BadgeTone::Error),
                ("running", BadgeTone::Live),
            ];
            let hues = [
                ("claude opus", BadgeTone::Hue(45.0)),
                ("vertex", BadgeTone::Hue(230.0)),
                ("codex", BadgeTone::Hue(160.0)),
                ("gothab · codex", BadgeTone::Hue(255.0)),
            ];
            // A row of badges from the left of `r`, 6px apart.
            let row = |list: &mut DrawList,
                       r: Rect,
                       badges: &[(&str, BadgeTone)],
                       compact: bool,
                       on_selection: bool| {
                let mut x = r.x;
                for &(text, tone) in badges {
                    let mut badge = Badge::new(tone).on_selection(on_selection);
                    if compact {
                        badge = badge.compact();
                    }
                    x = badge.draw(list, &s, x, r.y, text).right() + 6.0;
                }
            };
            // Forge Badge's status tones, one cell each.
            let labels = [
                "Tone: draft",
                "Tone: baked",
                "Tone: stale",
                "Tone: error",
                "Tone: live",
            ];
            for (label, (text, tone)) in labels.into_iter().zip(tones) {
                let w = Badge::new(tone).width(list, &s, text);
                let r = flow.cell(list, label, w.max(70.0), BADGE_HEIGHT);
                Badge::new(tone).draw(list, &s, r.x, r.y, text);
            }
            let r = flow.cell(list, "Status tones, compact", 280.0, BADGE_HEIGHT);
            row(list, r, &tones, true, false);
            let r = flow.cell(list, "Any hue", 400.0, BADGE_HEIGHT);
            row(list, r, &hues, false, false);
            let r = flow.cell(list, "Any hue, compact", 300.0, BADGE_HEIGHT);
            row(list, r, &hues, true, false);
            // On a selected row the plate goes flat to read on its fill.
            let r = flow.cell(list, "On selection: regular, then compact", 460.0, 20.0);
            list.quad(r.x, r.y, r.width, r.height, theme.selection);
            let inner = Rect::new(r.x + 4.0, r.y + 2.5, r.width - 8.0, BADGE_HEIGHT);
            let pair = [hues[0], tones[4]];
            row(list, inner, &pair, false, true);
            let compact_x = inner.x + 240.0;
            let inner = Rect::new(compact_x, r.y + 3.5, r.right() - compact_x, BADGE_HEIGHT);
            row(list, inner, &pair, true, true);
        }

        flow.section(
            list,
            Category::Data,
            "CountBubble",
            "raised: an arriving quantity",
        );
        {
            for count in [3, 12, 128] {
                let w = CountBubble::new(count).width(list, &s);
                let r = flow.cell(list, &count.to_string(), w.max(40.0), COUNT_BUBBLE_HEIGHT);
                CountBubble::new(count).draw(list, &s, r.x, r.y);
            }
            // Beside a label, where it usually lives.
            let r = flow.cell(list, "Beside a row label", 140.0, 22.0);
            let mut label = s.sans_block("Problems", r.x, r.y, TextSize::Row, Ink::Row);
            let (label_w, label_h) = list.measure_block(&label);
            label.y = r.y + (r.height - label_h) * 0.5;
            list.text(label);
            let y = r.y + (r.height - COUNT_BUBBLE_HEIGHT) * 0.5;
            CountBubble::new(7).draw(list, &s, r.x + label_w + 6.0, y);
        }

        flow.section(
            list,
            Category::Feedback,
            "StatusIcon",
            "tone by glyph and colour · 22 px and 14 px",
        );
        {
            let tones = [
                ("Info", Severity::Info),
                ("Success", Severity::Success),
                ("Warning", Severity::Warning),
                ("Error", Severity::Error),
            ];
            for (label, tone) in tones {
                let r = flow.cell(list, label, 50.0, STATUS_ICON_SIZE);
                StatusIcon::new(tone).draw(list, &s, r.x, r.y);
                StatusIcon::new(tone).size(STATUS_ICON_INLINE_SIZE).draw(
                    list,
                    &s,
                    r.x + STATUS_ICON_SIZE + 8.0,
                    r.y + (STATUS_ICON_SIZE - STATUS_ICON_INLINE_SIZE) * 0.5,
                );
            }
            let r = flow.cell(list, "Inline in a 22 px row", 200.0, 22.0);
            let icon_y = r.y + (22.0 - STATUS_ICON_INLINE_SIZE) * 0.5;
            StatusIcon::new(Severity::Warning)
                .size(STATUS_ICON_INLINE_SIZE)
                .draw(list, &s, r.x, icon_y);
            let text = s.sans_block("3 missing textures", 0.0, 0.0, TextSize::Row, Ink::Row);
            let text_h = list.measure_block(&text).1;
            list.text(TextBlock {
                x: r.x + STATUS_ICON_INLINE_SIZE + 6.0,
                y: r.y + (22.0 - text_h) * 0.5,
                ..text
            });
        }

        flow.section(
            list,
            Category::Feedback,
            "Placeholder",
            "static stand-in: image · round · text",
        );
        {
            let r = flow.cell(list, "Image 16:9", 192.0, 108.0);
            Placeholder::image()
                .label("Level preview · 16:9")
                .draw(r, list, &s);
            let r = flow.cell(list, "Image, no caption", 64.0, 64.0);
            Placeholder::image().label("").draw(r, list, &s);
            let r = flow.cell(list, "Round", 64.0, 64.0);
            Placeholder::image().round(true).label("").draw(r, list, &s);
            let text = Placeholder::text(3).label("Description");
            let h = text.height(list, &s);
            let r = flow.cell(list, "Text, 3 lines", 180.0, h);
            text.draw(r, list, &s);
            let bare = Placeholder::text(5);
            let h = bare.height(list, &s);
            let r = flow.cell(list, "Text, 5 lines", 180.0, h);
            bare.draw(r, list, &s);
        }

        flow.section(
            list,
            Category::Data,
            "DropZone",
            "outline, not fill · idle / active",
        );
        {
            let (w, h) = DROP_ZONE_SIZE;
            let r = flow.cell(list, "Idle", w, h);
            DropZone::new("Drop to group").draw(r, list, &s);
            let r = flow.cell(list, "Active (drag over)", w, h);
            DropZone::new("Drop to group")
                .active(true)
                .draw(r, list, &s);
            let r = flow.cell(list, "Wide, over content", 260.0, h);
            Placeholder::text(4).draw(r.inset(6.0), list, &s);
            DropZone::new("Drop textures here to import them")
                .active(true)
                .draw(r, list, &s);
        }

        flow.section(
            list,
            Category::Forms,
            "FieldLabel",
            "mono caps above the well · optional readout",
        );
        {
            let label_h = FieldLabel::height(list, &s);
            let r = flow.cell(list, "Label", 160.0, label_h);
            FieldLabel::new("Albedo").draw(list, &s, r.x, r.y, r.width);
            let r = flow.cell(list, "With readout", 160.0, label_h);
            FieldLabel::new("Roughness")
                .value("0.42")
                .draw(list, &s, r.x, r.y, r.width);
            // Above its field, as it's used.
            let r = flow.cell(list, "Over a slider", 180.0, label_h + 4.0 + 16.0);
            let line = FieldLabel::new("Metallic")
                .value("0.80")
                .draw(list, &s, r.x, r.y, r.width);
            let slider_r = Rect::new(r.x, line.bottom() + 4.0, r.width, 16.0);
            let mut capture = DragCapture::default();
            Slider::new(0.0, 1.0).draw(
                0.8,
                0,
                &mut capture,
                slider_r,
                &mut ctx(list, &mut focus, &theme, &input),
            );
        }

        flow.section(
            list,
            Category::Layout,
            "Panel",
            "card on the app ground · mono caption",
        );
        {
            let r = flow.cell(list, "Captioned, with aside", 220.0, 110.0);
            let body = Panel::new().title("Physics").aside("3").draw(r, list, &s);
            for (i, (name, value)) in [("Mass", "72 kg"), ("Drag", "0.05"), ("Bounce", "0.3")]
                .into_iter()
                .enumerate()
            {
                let y = body.y + i as f32 * 20.0;
                list.text(s.sans_block(name, body.x, y, TextSize::Row, Ink::Row));
                let v = s.mono_block(value, 0.0, y, TextSize::Dense, Ink::Second);
                let vw = list.measure_block(&v).0;
                list.text(TextBlock {
                    x: body.right() - vw,
                    ..v
                });
            }
            let r = flow.cell(list, "No caption", 160.0, 110.0);
            let body = Panel::new().draw(r, list, &s);
            Placeholder::text(3).draw(body, list, &s);
        }

        flow.section(
            list,
            Category::Layout,
            "Sheet",
            "raised surface · header, body, footer keys",
        );
        {
            use wgpu_gameui::Tone;
            let keys = [
                SheetAction::new("Cancel"),
                SheetAction::new("Export").tone(Tone::Accent),
            ];
            let sheet = Sheet::new()
                .title("Export level")
                .description("Bakes lighting and packs every asset the level uses.")
                .body(46.0)
                .meta("~38 MB")
                .actions(&keys)
                .width(300.0);
            let h = sheet.height(300.0, list, &s);
            let r = sheet_cell(&mut flow, list, &s, "Body and meta", 300.0, h);
            sheet.draw_with(
                r,
                &mut ctx(list, &mut focus, &theme, &input),
                |_, body, ctx| {
                    let s = ctx.styles();
                    let label = FieldLabel::new("Target").value("PC · x64").draw(
                        ctx.draw_list,
                        &s,
                        body.x,
                        body.y,
                        body.width,
                    );
                    let rest = Rect::new(
                        body.x,
                        label.bottom() + 6.0,
                        body.width,
                        body.bottom() - label.bottom() - 6.0,
                    );
                    Placeholder::text(2).draw(rest, ctx.draw_list, &s);
                },
            );

            let keys = [
                SheetAction::new("Don't save").leading(true),
                SheetAction::new("Cancel"),
                SheetAction::new("Save").tone(Tone::Accent),
            ];
            let sheet = Sheet::new()
                .tone(Severity::Warning)
                .title("Unsaved changes")
                .description("city_block_07 has edits that haven't been saved.")
                .actions(&keys)
                .width(320.0);
            let h = sheet.height(320.0, list, &s);
            let r = sheet_cell(&mut flow, list, &s, "Tone, leading key", 320.0, h);
            sheet.draw(r, &mut ctx(list, &mut focus, &theme, &input));
        }

        flow.section(
            list,
            Category::Layout,
            "Modal",
            "sheet over a dimmed backdrop",
        );
        {
            let r = flow.cell(list, "Over a scene", 380.0, 230.0);
            dialog_stage(list, &s, r, "Level view");
            let keys = [
                SheetAction::new("Keep editing"),
                SheetAction::new("Discard").tone(wgpu_gameui::Tone::Danger),
            ];
            let mut state = ModalState::new();
            state.open();
            let mut modal_focus = FocusState::new();
            Modal::new()
                .tone(Severity::Warning)
                .title("Discard changes?")
                .message("Your terrain edits since the last save will be lost.")
                .actions(&keys)
                .focusable(900)
                .autofocus(None)
                .draw(
                    r,
                    &mut state,
                    &mut ctx(list, &mut modal_focus, &theme, &input),
                );
        }

        flow.section(
            list,
            Category::Dialogs,
            "AlertDialog",
            "one message, one key · mono detail",
        );
        {
            let r = flow.cell(list, "Error with detail", 340.0, 300.0);
            dialog_stage(list, &s, r, "AlertDialog · error");
            let mut state = AlertDialogState::new();
            state.open();
            let mut dialog_focus = FocusState::new();
            AlertDialog::new("Couldn't open level")
                .tone(Severity::Error)
                .message("Another editor has this level open. Close it there, then try again.")
                .detail("EBUSY: city_block_07.lvl\nlocked by pid 48213 (forge-editor)")
                .width(290.0)
                .draw(
                    910,
                    r,
                    &mut state,
                    &mut ctx(list, &mut dialog_focus, &theme, &input),
                );
        }

        flow.section(
            list,
            Category::Dialogs,
            "ConfirmDialog",
            "destructive · focus starts on Cancel",
        );
        {
            let r = flow.cell(list, "Destructive, don't ask", 340.0, 300.0);
            dialog_stage(list, &s, r, "ConfirmDialog · destructive");
            let mut state = ConfirmDialogState::new();
            state.open();
            let mut dialog_focus = FocusState::new();
            ConfirmDialog::new("Delete 3 prefabs?")
                .destructive(true)
                .message("Instances in open levels become unlinked meshes. This can't be undone.")
                .confirm_label("Delete")
                .dont_ask_label("Don't ask again")
                .width(300.0)
                .draw(
                    920,
                    r,
                    &mut state,
                    &mut ctx(list, &mut dialog_focus, &theme, &input),
                );
        }

        flow.section(
            list,
            Category::Dialogs,
            "PromptDialog",
            "one value · validated after the first edit",
        );
        {
            let taken = |v: &str| {
                let v = v.trim();
                if v != "Props" && ["Terrain", "Props", "Lighting"].contains(&v) {
                    Some("A layer with that name already exists".to_owned())
                } else if v.contains(['/', '\\']) {
                    Some("Names can't contain / or \\".to_owned())
                } else {
                    None
                }
            };
            let prompt = PromptDialog::new("Rename layer")
                .label("Name")
                .ok_label("Rename")
                .description("Scripts that look this layer up by name will need updating.")
                .hint("Shown in the outliner and layer menus.")
                .validate(&taken)
                .width(290.0);
            for (label, typed) in [("Opened", None), ("Invalid name", Some("Terrain"))] {
                let r = flow.cell(list, label, 340.0, 300.0);
                dialog_stage(list, &s, r, "PromptDialog · validated");
                let mut state = PromptDialogState::new();
                state.open("Props");
                let mut dialog_focus = FocusState::new();
                if let Some(text) = typed {
                    // A frame of typing, off-screen, so the error shows.
                    let mut scratch = DrawList::new();
                    let typing = InputState {
                        text_input: text.to_owned(),
                        ..InputState::default()
                    };
                    prompt.draw(
                        930,
                        r,
                        &mut state,
                        &mut ctx(&mut scratch, &mut dialog_focus, &theme, &typing),
                    );
                }
                prompt.draw(
                    930,
                    r,
                    &mut state,
                    &mut ctx(list, &mut dialog_focus, &theme, &input),
                );
            }
        }

        flow.section(
            list,
            Category::Dialogs,
            "FileDialog",
            "open · save · choose folder, over the caller's disk",
        );
        {
            let mut disk = gallery_disk();
            let clock = Clock {
                now: 1_791_468_120,
                utc_offset: 0,
            };
            let places = [
                FilePlace::new("Projects", vec!["Projects".into()]),
                FilePlace::new("Home", Vec::new()).icon(PhosphorIcon::House),
            ];
            let mut recent = FileEntry::folder("forge-editor");
            recent.dir = Some(vec!["Projects".into()]);
            recent.modified = Some(clock.now - 3_600);
            let recent = [recent];
            let favourites = vec![FavouriteFolder {
                path: vec!["Projects".into(), "assets".into()],
                label: None,
            }];

            let r = flow.cell(
                list,
                "Choose folder · list, a folder selected",
                780.0,
                540.0,
            );
            dialog_stage(list, &s, r, "FileDialog · folder");
            let mut state = FileDialogState::new();
            state.set_favourites(favourites.clone());
            state.open(vec!["Projects".into()]);
            state.select("city-builder");
            let mut dialog_focus = FocusState::new();
            FileDialog::new(FileDialogMode::Folder)
                .title("Choose project")
                .places(&places)
                .recent(&recent)
                .clock(clock)
                .draw(
                    940,
                    r,
                    &mut state,
                    &mut disk,
                    &mut ctx(list, &mut dialog_focus, &theme, &input),
                );

            let r = flow.cell(list, "Open · grid, type chips", 780.0, 540.0);
            dialog_stage(list, &s, r, "FileDialog · open");
            let mut state = FileDialogState::new();
            state.set_favourites(favourites.clone());
            state.set_view(FileView::Grid);
            state.open(vec!["Projects".into(), "assets".into()]);
            state.select("terrain.png");
            let mut dialog_focus = FocusState::new();
            FileDialog::new(FileDialogMode::Open)
                .title("Open asset")
                .places(&places)
                .recent(&recent)
                .accept(&["png", "lvl", "prefab", "ogg"])
                .clock(clock)
                .draw(
                    940,
                    r,
                    &mut state,
                    &mut disk,
                    &mut ctx(list, &mut dialog_focus, &theme, &input),
                );

            let r = flow.cell(list, "Save · a name that exists", 780.0, 540.0);
            dialog_stage(list, &s, r, "FileDialog · save");
            let mut state = FileDialogState::new();
            state.set_favourites(favourites);
            state.open_with_name(
                vec!["Projects".into(), "assets".into()],
                "city_block_07.lvl",
            );
            let mut dialog_focus = FocusState::new();
            FileDialog::new(FileDialogMode::Save)
                .title("Save level as")
                .places(&places)
                .accept(&["lvl"])
                .save_ext("lvl")
                .clock(clock)
                .draw(
                    940,
                    r,
                    &mut state,
                    &mut disk,
                    &mut ctx(list, &mut dialog_focus, &theme, &input),
                );
        }

        flow.section(
            list,
            Category::Inspector,
            "PropertyRow",
            "scrub the label · step ▴▾ · mixed",
        );
        {
            let mut scrub = PropertyScrub::new();
            let mut capture = DragCapture::default();
            let rows = [
                (
                    "Value",
                    PropertyRow::new("Mass").unit("kg").step(1.0).precision(1),
                    72.0,
                ),
                (
                    "Mixed",
                    PropertyRow::new("Mass").unit("kg").mixed(true),
                    72.0,
                ),
                (
                    "Read only",
                    PropertyRow::new("Mass").unit("kg").read_only(),
                    72.0,
                ),
            ];
            for (i, (label, row, value)) in rows.into_iter().enumerate() {
                let r = flow.cell(list, label, 220.0, PROPERTY_ROW_HEIGHT);
                row.draw(
                    730 + i as u64,
                    r,
                    value,
                    &mut scrub,
                    &mut capture,
                    &mut ctx(list, &mut focus, &theme, &input),
                );
            }

            // A press on the label, then 24 px of drag: the label lights
            // and the value follows at 0.1 per px.
            let r = flow.cell(list, "Scrubbing", 220.0, PROPERTY_ROW_HEIGHT);
            let row = PropertyRow::new("Pos X").unit("m");
            let press = InputState {
                mouse_x: r.x + 15.0,
                mouse_y: r.y + PROPERTY_ROW_HEIGHT * 0.5,
                mouse_down: true,
                mouse_clicked: true,
                ..InputState::default()
            };
            let mut scratch = DrawList::new();
            row.draw(
                740,
                r,
                12.4,
                &mut scrub,
                &mut capture,
                &mut ctx(&mut scratch, &mut focus, &theme, &press),
            );
            let held = InputState {
                mouse_x: press.mouse_x + 24.0,
                mouse_clicked: false,
                ..press.clone()
            };
            row.draw(
                740,
                r,
                12.4,
                &mut scrub,
                &mut capture,
                &mut ctx(list, &mut focus, &theme, &held),
            );
        }

        flow.section(
            list,
            Category::Inspector,
            "PropertyGroup",
            "open · closed · hovered header",
        );
        {
            let mut scrub = PropertyScrub::new();
            let mut capture = DragCapture::default();
            let mut group = |list: &mut DrawList, r: Rect, open: bool, input: &InputState| {
                let mut stack = PropertyStack::new(r.x, r.y, r.width, 0.0);
                let mut open = open;
                PropertyGroup::new("Transform").summary("2").draw_in(
                    &mut stack,
                    &mut open,
                    &mut ctx(list, &mut focus, &theme, input),
                    |rows, ctx| {
                        for (i, (axis, v)) in [("X", 12.4), ("Y", 0.0)].into_iter().enumerate() {
                            PropertyRow::new(axis).label_width(11.0).unit("m").draw(
                                750 + i as u64,
                                rows.row(),
                                v,
                                &mut scrub,
                                &mut capture,
                                ctx,
                            );
                        }
                    },
                );
                stack.bottom() - r.y
            };
            let open_h = group(
                &mut DrawList::new(),
                Rect::new(0.0, 0.0, 240.0, 0.0),
                true,
                &input,
            );
            assert_eq!(
                open_h,
                PROPERTY_GROUP_HEADER_HEIGHT + 5.0 + 2.0 * PROPERTY_ROW_HEIGHT + PROPERTY_ROW_GAP
            );
            let r = flow.cell(list, "Open", 240.0, open_h);
            group(list, r, true, &input);
            let r = flow.cell(list, "Closed", 240.0, PROPERTY_GROUP_HEADER_HEIGHT);
            group(list, r, false, &input);
            let r = flow.cell(list, "Hovered", 240.0, PROPERTY_GROUP_HEADER_HEIGHT);
            let hover = InputState {
                mouse_x: r.x + 120.0,
                mouse_y: r.y + 10.0,
                ..InputState::default()
            };
            group(list, r, false, &hover);
        }

        flow.section(
            list,
            Category::Inspector,
            "FileField",
            "linked · mixed · empty",
        );
        {
            let file = FileRef {
                name: "brick_wall_02.ktx2",
                meta: "2048 × 2048 · BC7 · 4.1 MB",
            };
            let h = FileField::height(list, &s);
            let fields = [
                ("Linked", FileField::new("Albedo").file(Some(file))),
                ("Mixed", FileField::new("Albedo").mixed(true).mixed_count(3)),
                ("Empty", FileField::new("Normal")),
            ];
            for (label, field) in fields {
                let r = flow.cell(list, label, 250.0, h);
                field.draw(r, &mut ctx(list, &mut focus, &theme, &input));
            }
        }

        flow.section(
            list,
            Category::Inspector,
            "Inspector",
            "one · three · none selected · scrolled",
        );
        {
            let bridge = InspectorSelection::Single {
                name: "Bridge_A",
                path: Some("Level_01 / Bridge_A"),
            };
            let cases = [
                (
                    "One object, edited",
                    Inspector::new(bridge).dirty(true),
                    false,
                    0.0,
                ),
                (
                    "Three objects",
                    Inspector::new(InspectorSelection::Multi { count: 3 }),
                    true,
                    0.0,
                ),
                (
                    "Nothing selected",
                    Inspector::new(InspectorSelection::None),
                    false,
                    0.0,
                ),
                (
                    "Scrolled",
                    Inspector::new(bridge).max_body_height(160.0),
                    false,
                    90.0,
                ),
            ];
            let shadows = s.inspector().shadows;
            for (label, inspector, mixed, scroll) in cases {
                let body = inspector_body(mixed);
                let mut state = InspectorState::new();
                // A frame off-screen measures the body, as the first frame
                // of a live inspector would.
                let mut scratch = DrawList::new();
                inspector.draw_with(
                    Rect::new(0.0, 0.0, theme.inspector_width, 600.0),
                    &mut state,
                    &mut ctx(&mut scratch, &mut focus, &theme, &input),
                    &body,
                );
                state.scroll.snap_to(1, scroll);
                let h = inspector.height(theme.inspector_width, &state, list, &s);
                let r = shadowed_cell(&mut flow, list, &shadows, label, theme.inspector_width, h);
                inspector.draw_with(
                    r,
                    &mut state,
                    &mut ctx(list, &mut focus, &theme, &input),
                    &body,
                );
            }
        }

        flow.section(list, Category::Keys, "Keycap", "");
        {
            let r = flow.cell(list, "⇧ · Ctrl · F", 150.0, 22.0);
            let mut kx = r.x;
            for cap in ["⇧", "Ctrl", "F"] {
                kx = keycap(list, &s, Rect::new(kx, r.y, 200.0, 22.0), cap, 18.0).right() + 4.0;
            }
        }

        flow.section(
            list,
            Category::Keys,
            "FilterChip",
            "latching pill · optional count",
        );
        {
            // A filter row: first on, rest off.
            let r = flow.cell(list, "On · off · off", 200.0, FilterChip::height(&s));
            let mut cx = r.x;
            for (j, label) in ["info", "warn", "verbose"].iter().enumerate() {
                let chip = FilterChip::new(label).on(j == 0);
                let w = chip.width(list, &s);
                chip.draw(
                    Rect::new(cx, r.y, w, FilterChip::height(&s)),
                    &mut ctx(list, &mut focus, &theme, &input),
                );
                cx += w + 4.0;
            }
            let r = flow.cell(list, "With counts", 200.0, FilterChip::height(&s));
            let mut cx = r.x;
            for (j, (label, n)) in [(".png", 12), (".lvl", 3), (".ogg", 7)].iter().enumerate() {
                let chip = FilterChip::new(label).count(*n).on(j != 1);
                let w = chip.width(list, &s);
                chip.draw(
                    Rect::new(cx, r.y, w, FilterChip::height(&s)),
                    &mut ctx(list, &mut focus, &theme, &input),
                );
                cx += w + 4.0;
            }
        }

        flow.section(list, Category::Layout, "Breadcrumb", "");
        {
            let r = flow.cell(list, "Three segments", 300.0, 20.0);
            let segs = ["World", "Region", "Forest"];
            Breadcrumb::new(&segs).draw(r, &mut {
                DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
            });
        }

        flow.section(list, Category::Layout, "Pager", "");
        {
            let r = flow.cell(list, "Arrows", 150.0, 20.0);
            Pager::new().draw(2, 12, r, &mut {
                DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
            });

            let r = flow.cell(list, "Numeric", 300.0, 18.0);
            Pager::new().numeric().draw(0, 4, r, &mut {
                DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
            });
        }

        flow.section(list, Category::Chrome, "StatusBar", "06-status-bar.html");
        {
            let r = flow.cell(
                list,
                "Text cells, highlight, spacer",
                400.0,
                status_bar_height(&s),
            );
            draw_status_bar(
                r,
                &[
                    StatusCell::text("Ready"),
                    StatusCell::text("118 fps").highlight(),
                    StatusCell::text(" tri 18,204"),
                    StatusCell::spacer(24.0),
                ],
                &mut DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0),
            );

            // Zoned: dock toggles, clickable zones (one pressed), and a right
            // group of meters, a status dot and plain text.
            let toggles = [
                StatusToggle {
                    glyph: "◧",
                    on: true,
                },
                StatusToggle {
                    glyph: "◨",
                    on: false,
                },
            ];
            let row = s.ink(Ink::Row);
            let path = [StatusPart::Text("~/Projects/agent-ui")];
            let last = [StatusPart::Text("last:"), StatusPart::Tinted("send", row)];
            let bg = [
                StatusPart::Dot(Status::Running),
                StatusPart::Tinted("1 bg +2", row),
            ];
            let server = [
                StatusPart::Text("server"),
                StatusPart::Meter(36.0, MeterFill::neutral(0.3, &s)),
                StatusPart::Value("612 MB", row, 44.0),
            ];
            let connected = [
                StatusPart::Dot(Status::Running),
                StatusPart::Text("connected"),
            ];
            let left = [
                StatusZone::new(&path),
                StatusZone::new(&last),
                StatusZone::new(&bg).button(true),
            ];
            let right = [StatusZone::new(&server), StatusZone::new(&connected)];
            let r = flow.cell(
                list,
                "Zoned: toggles, zones, right group",
                760.0,
                status_bar_height(&s),
            );
            ZonedStatusBar::new(&toggles, &left, &right).draw(r, list, &s, &input);
        }

        flow.section(list, Category::Layout, "SpanTabs", "equal width");
        {
            let tabs = [
                SpanTab::new("Chat").glyph("›"),
                SpanTab::new("Forum").glyph("◫").count("3"),
                SpanTab::new("Files").glyph("◧").dirty(true),
                SpanTab::new("Terminal").glyph("⌗").disabled(true),
            ];
            let r = flow.cell(
                list,
                "Active · count · dirty · disabled",
                520.0,
                SpanTabs::height(&s),
            );
            SpanTabs::new(&tabs).draw(r, 0, list, &s, &input);
            let r = flow.cell(list, "Focused", 200.0, SpanTabs::height(&s));
            let mut focus = FocusState::new();
            focus.focus(1);
            focus.set_focus_visible(true);
            let mut ctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            SpanTabs::new(&tabs[..2]).draw_focusable(r, 0, 1, &mut ctx);
        }

        flow.section(list, Category::Feedback, "Meter", "not in Forge");
        {
            let r = flow.cell(list, "Inline: neutral", 60.0, 5.0);
            inline_meter(list, &s, r, MeterFill::neutral(0.07, &s));
            let r = flow.cell(list, "Inline: coloured, pace tick", 120.0, 6.0);
            inline_meter(
                list,
                &s,
                r,
                MeterFill::colored(0.44, s.color(StyleKey::Warning)).pace(0.3),
            );
            let r = flow.cell(list, "Stacked, auto-compact marker", 300.0, 6.0);
            let segments = [
                BarSegment {
                    fraction: 0.015,
                    color: [0.45, 0.62, 0.8, 1.0],
                },
                BarSegment {
                    fraction: 0.07,
                    color: [0.6, 0.6, 0.6, 1.0],
                },
                BarSegment {
                    fraction: 0.05,
                    color: [0.37, 0.7, 0.58, 1.0],
                },
                BarSegment {
                    fraction: 0.6,
                    color: [0.55, 0.5, 0.85, 1.0],
                },
            ];
            stacked_bar(
                list,
                &s,
                r,
                &segments,
                Some((0.8, s.color(StyleKey::Warning))),
            );
        }

        flow.section(list, Category::Keys, "WellChip", "not in Forge");
        {
            let meter = [
                WellChipPart::Meter(30.0, MeterFill::neutral(0.07, &s)),
                WellChipPart::Text("7%", None),
                WellChipPart::Text("5h", Some(Ink::Caption)),
            ];
            let context = [
                WellChipPart::Text("opus[1m]", None),
                WellChipPart::Text("79%", Some(Ink::Caption)),
            ];
            let r = flow.cell(list, "Meter and text", 90.0, WELL_CHIP_HEIGHT);
            WellChip::new(&meter).draw(r.x, r.y, list, &s, &input);
            let r = flow.cell(list, "Open (accent edge)", 110.0, WELL_CHIP_HEIGHT);
            WellChip::new(&context)
                .open(true)
                .draw(r.x, r.y, list, &s, &input);
        }

        flow.section(
            list,
            Category::Data,
            "Waffle",
            "share grid, hover fades the rest",
        );
        {
            let categories = [
                WaffleCategory {
                    name: "System prompt",
                    amount: "3k",
                    percent: "1.5%",
                    fill: WaffleFill::Solid([0.45, 0.62, 0.8, 1.0]),
                    aside: false,
                },
                WaffleCategory {
                    name: "Messages",
                    amount: "120k",
                    percent: "60.0%",
                    fill: WaffleFill::Solid([0.55, 0.5, 0.85, 1.0]),
                    aside: false,
                },
                WaffleCategory {
                    name: "Free space",
                    amount: "77k",
                    percent: "38.5%",
                    fill: WaffleFill::Hatched,
                    aside: true,
                },
            ];
            let mut cells = [2u8; 100];
            cells[..2].fill(0);
            cells[2..62].fill(1);
            let waffle = Waffle::new(&categories, &cells, 10);
            let r = flow.cell(list, "10×10 with legend", 340.0, 124.0);
            waffle.draw(r.x, r.y, r.width, list, &s, &input);
            let r = flow.cell(list, "Hover fades the rest", 340.0, 124.0);
            waffle
                .hovered(Some(1))
                .draw(r.x, r.y, r.width, list, &s, &input);
        }

        flow.section(
            list,
            Category::Data,
            "BarChart",
            "stacked, estimated series, cap, current, outlier, overlay",
        );
        {
            let hue = |h: f32| wgpu_gameui::color::oklch(0.68, 0.1, h, 1.0);
            let series = [
                BarSeries {
                    name: "Cache read",
                    color: hue(240.0),
                    estimated: false,
                },
                BarSeries {
                    name: "Input",
                    color: hue(95.0),
                    estimated: false,
                },
                BarSeries {
                    name: "Thinking",
                    color: hue(290.0),
                    estimated: true,
                },
                BarSeries {
                    name: "Output",
                    color: hue(175.0),
                    estimated: false,
                },
            ];
            let days: [[f64; 4]; 10] = [
                [800.0, 90.0, 40.0, 30.0],
                [1_100.0, 120.0, 60.0, 50.0],
                [0.0; 4],
                [600.0, 70.0, 20.0, 25.0],
                [1_400.0, 150.0, 90.0, 70.0],
                [900.0, 100.0, 50.0, 40.0],
                [2.0, 0.0, 0.0, 0.0],
                [1_250.0, 140.0, 80.0, 55.0],
                [700.0, 80.0, 30.0, 35.0],
                [1_000.0, 110.0, 70.0, 45.0],
            ];
            let labels = [
                "09-12", "09-13", "09-14", "09-15", "09-16", "09-17", "09-18", "09-19", "09-20",
                "09-21",
            ];
            let bars: Vec<Bar<'_>> = days
                .iter()
                .zip(labels)
                .enumerate()
                .map(|(i, (segments, label))| Bar {
                    label,
                    long_label: label,
                    segments,
                    reference: (i >= 7).then_some(1_800.0),
                    current: i == 9,
                })
                .collect();
            let format = |v: f64| format!("{:.0}k", v);
            let chart = BarChart::new(&bars, &series, &format);
            let r = flow.cell(list, "Days, cap on the last three", 520.0, 250.0);
            // Bar 4 lit as if hovered, with the tooltip the pointer would
            // bring up beside it.
            chart
                .hovered(Some(4))
                .draw(r.x, r.y, r.width, list, &s, &input);
            let tip = BarTooltip {
                index: 4,
                bar_left: r.x + r.width * 0.45,
                bar_right: r.x + r.width * 0.5,
                right_of_bar: true,
                top: r.y,
            };
            chart.draw_tooltip(&tip, PAGE, list, &s);

            let mut outlier = days;
            outlier[5] = [9_000.0, 600.0, 300.0, 200.0];
            let bars: Vec<Bar<'_>> = outlier
                .iter()
                .zip(labels)
                .map(|(segments, label)| Bar {
                    label,
                    long_label: label,
                    segments,
                    reference: None,
                    current: false,
                })
                .collect();
            let r = flow.cell(list, "A lone outlier is broken", 360.0, 250.0);
            BarChart::new(&bars, &series, &format).draw(r.x, r.y, r.width, list, &s, &input);
            let r = flow.cell(list, "Nothing in range", 300.0, 250.0);
            BarChart::new(&[], &series, &format).draw(r.x, r.y, r.width, list, &s, &input);

            // An overlay on its own right axis: thinking's share of each day
            // (the usage card), hovered.
            let usage = usage_card();
            let think_series = [
                BarSeries {
                    name: "Visible output",
                    color: hue(160.0),
                    estimated: false,
                },
                BarSeries {
                    name: "Thinking",
                    color: hue(300.0),
                    estimated: true,
                },
            ];
            let think_bars: Vec<Bar<'_>> = usage
                .think
                .iter()
                .map(|day| Bar {
                    label: &day.label,
                    long_label: &day.long_label,
                    segments: &day.segments,
                    reference: None,
                    current: day.current,
                })
                .collect();
            let shares: Vec<Option<f64>> = usage.think.iter().map(|day| day.share).collect();
            let share_overlay = |values| BarOverlay {
                label: "Thinking share",
                color: wgpu_gameui::color::oklch(0.86, 0.08, 300.0, 1.0),
                values,
                max: Some(1.0),
                format: &percent,
            };
            let chart = BarChart::new(&think_bars, &think_series, &tokens)
                .overlay(share_overlay(&shares))
                .height(130.0)
                .max_bar_width(18.0);
            let h = chart.measure_height(420.0, list, &s);
            let r = flow.cell(list, "Thinking share, right axis, hovered", 420.0, h);
            let over = InputState {
                mouse_x: r.x + r.width * 0.42,
                mouse_y: r.y + 60.0,
                ..Default::default()
            };
            let out = chart.draw(r.x, r.y, r.width, list, &s, &over);
            if let Some(tip) = out.tooltip {
                chart.draw_tooltip(&tip, PAGE, list, &s);
            }

            // Under an outlier the left axis breaks and the right doesn't;
            // D9 has no share (the states card).
            let states = states_card();
            let names: Vec<String> = (1..=12).map(|i| format!("D{i}")).collect();
            let bars: Vec<Bar<'_>> = states
                .bars
                .iter()
                .zip(&names)
                .map(|(segments, name)| Bar {
                    label: name,
                    long_label: name,
                    segments,
                    reference: None,
                    current: false,
                })
                .collect();
            let chart = BarChart::new(&bars, &think_series, &tokens)
                .overlay(share_overlay(&states.share))
                .height(120.0)
                .max_bar_width(28.0);
            let h = chart.measure_height(740.0, list, &s);
            let r = flow.cell(list, "Overlay over an outlier, a day missing", 740.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);
        }

        flow.section(
            list,
            Category::Data,
            "LineChart",
            "time axis, running point, gaps, 100k points, empty",
        );
        {
            let hue = |h: f32| wgpu_gameui::color::oklch(0.68, 0.1, h, 1.0);
            let whole = |v: f64| format!("{}", v.round());
            let line = |name, color, values| LineSeries {
                name,
                color,
                values,
                dots: false,
                area: false,
                estimated: false,
            };
            let usage = usage_card();
            let series = [
                LineSeries {
                    area: true,
                    ..line("Weekly window", hue(230.0), &usage.weekly)
                },
                LineSeries {
                    dots: true,
                    ..line("5-hour peak", hue(160.0), &usage.five)
                },
                LineSeries {
                    estimated: true,
                    ..line("Weekly · projected", hue(230.0), &usage.projected)
                },
            ];
            let chart = LineChart::new(&series, &percent)
                .x(&usage.x)
                .time(0)
                .current(29)
                .reference(1.0)
                .reference_label("limit")
                .height(170.0);
            let h = chart.measure_height(740.0, list, &s);
            let r = flow.cell(list, "Share of limit per day, hovered", 740.0, h);
            // The pointer over a day brings up its guide and tooltip.
            let over = InputState {
                mouse_x: r.x + r.width * 0.62,
                mouse_y: r.y + 60.0,
                ..Default::default()
            };
            let out = chart.draw(r.x, r.y, r.width, list, &s, &over);
            if let Some(tip) = out.tooltip {
                chart.draw_tooltip(&tip, PAGE, list, &s);
            }

            let names: Vec<String> = (1..=120).map(|i| format!("#{i}")).collect();
            let turns: Vec<String> = (1..=120).map(|i| format!("Turn {i}")).collect();
            let labels: Vec<&str> = names.iter().map(String::as_str).collect();
            let long: Vec<&str> = turns.iter().map(String::as_str).collect();
            let series = [LineSeries {
                area: true,
                ..line("Context", hue(200.0), &usage.context)
            }];
            let chart = LineChart::new(&series, &tokens)
                .labels(&labels)
                .long_labels(&long)
                .current(119)
                .reference(160e3)
                .reference_label("compacts at")
                .height(130.0)
                .legend(false);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "Context per turn, compactions", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let states = states_card();
            let series = [LineSeries {
                dots: true,
                ..line("Requests / h", hue(230.0), &states.irregular)
            }];
            let chart = LineChart::new(&series, &whole)
                .x(&states.irregular_x)
                .time(0)
                .current(states.irregular.len() - 1)
                .height(110.0);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "Irregular samples, 12 h ticks", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let series = [LineSeries {
                area: true,
                ..line("Daily cost", hue(160.0), &states.long)
            }];
            let chart = LineChart::new(&series, &whole)
                .x(&states.long_x)
                .time(0)
                .height(110.0);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "181 days, month ticks", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let some = |v: &[i32]| -> Vec<Option<f64>> {
                v.iter()
                    .map(|&v| (v >= 0).then_some(f64::from(v)))
                    .collect()
            };
            // -1 is a gap.
            let sampled = some(&[
                4, 6, 5, 8, 9, -1, -1, 7, 6, 8, -1, 11, -1, 9, 10, 12, 11, 13, 12, 14,
            ]);
            let sparse = some(&[
                2, 3, 3, 4, 3, -1, -1, -1, 5, 4, 5, 6, 6, 5, -1, 7, 6, 7, 8, 8,
            ]);
            let gap_names: Vec<String> = (1..=20).map(|i| format!("#{i}")).collect();
            let gap_labels: Vec<&str> = gap_names.iter().map(String::as_str).collect();
            let series = [
                LineSeries {
                    area: true,
                    ..line("Sampled", hue(230.0), &sampled)
                },
                LineSeries {
                    dots: true,
                    ..line("Sparse", hue(160.0), &sparse)
                },
            ];
            let chart = LineChart::new(&series, &whole)
                .labels(&gap_labels)
                .height(120.0);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "Gaps break it, a lone point is a dot", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let thousands = |i: f64| format!("{}k", (i / 1_000.0).round());
            let series = [LineSeries {
                area: true,
                ..line("Latency (ms)", hue(160.0), &states.dense)
            }];
            let chart = LineChart::new(&series, &whole)
                .x_format(&thousands)
                .height(120.0);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "100,000 points, min and max a column", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let series = [line("Weekly", hue(230.0), &[])];
            let chart = LineChart::new(&series, &whole).height(90.0).legend(false);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "Nothing in range", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let observations = [
                Some(0.20),
                Some(0.65),
                Some(0.30),
                None,
                Some(0.80),
                Some(0.45),
            ];
            let events = [
                wgpu_gameui::LineMarker {
                    x: 1.0,
                    label: "reset",
                    detail: "Quota window restarted",
                },
                wgpu_gameui::LineMarker {
                    x: 4.0,
                    label: "retry",
                    detail: "Request resumed",
                },
            ];
            let series = [line("Utilization", hue(200.0), &observations)];
            let chart = LineChart::new(&series, &percent)
                .step_after(true)
                .y_gutter(64.0)
                .markers(&events)
                .height(120.0)
                .legend(false);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "Held observations, gaps and time markers", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);

            let zeros = [Some(0.0); 7];
            let week = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"];
            let series = [line("Errors", hue(230.0), &zeros)];
            let chart = LineChart::new(&series, &whole)
                .labels(&week)
                .height(90.0)
                .legend(false);
            let h = chart.measure_height(360.0, list, &s);
            let r = flow.cell(list, "All zero", 360.0, h);
            chart.draw(r.x, r.y, r.width, list, &s, &input);
        }

        flow.section(
            list,
            Category::Data,
            "ScatterPlot",
            "calibration in a well, flagged readings, median",
        );
        {
            let mut rnd = seeded(7);
            let times = [
                "Sep 25 09:12",
                "Sep 26 14:40",
                "Sep 27 11:05",
                "Sep 28 16:22",
                "Sep 29 10:48",
                "Sep 30 13:31",
                "Oct 1 15:02",
                "Oct 2 09:55",
                "Oct 3 17:16",
                "Oct 4 12:09",
                "Oct 5 10:33",
                "Oct 6 14:57",
                "Oct 7 11:44",
                "Oct 8 14:02",
            ];
            let readings: Vec<ScatterPoint<'_>> = times
                .iter()
                .enumerate()
                .map(|(i, tip)| {
                    let flagged = i == 3 || i == 10;
                    let y = if flagged {
                        70.0 + rnd() * 30.0
                    } else {
                        34.0 + rnd() * 14.0
                    };
                    ScatterPoint {
                        x: i as f64 / (times.len() - 1) as f64,
                        y,
                        flagged,
                        tip: Some(tip),
                    }
                })
                .collect();
            let mut fit: Vec<f64> = readings
                .iter()
                .filter(|p| !p.flagged)
                .map(|p| p.y)
                .collect();
            fit.sort_by(f64::total_cmp);
            let median = fit[fit.len() / 2];
            let per_point = |v: f64| format!("{v:.0} tok/pt");
            let ends = ["14 d ago", "now"];
            let plot = ScatterPlot::new(&readings, &per_point)
                .reference(median)
                .x_labels(&ends);
            let r = flow.cell(list, "Median, two flagged", 360.0, plot.measure_height());
            plot.draw(r.x, r.y, r.width, list, &s, &input);

            let r = flow.cell(
                list,
                "A flagged reading hovered",
                360.0,
                plot.measure_height(),
            );
            // The pointer on reading 10, placed the way the plot places it:
            // inside the 1px border, 8px in and a 14px label column each side.
            let highest = readings.iter().map(|p| p.y).fold(median, f64::max);
            let max = nice_max(highest * 1.08) as f32;
            let inner = Rect::new(r.x + 1.0, r.y + 1.0, r.width - 2.0, SCATTER_HEIGHT - 2.0);
            let p = &readings[10];
            let over = InputState {
                mouse_x: inner.x + 22.0 + p.x as f32 * (inner.width - 44.0),
                mouse_y: inner.bottom() - 8.0 - p.y as f32 / max * (inner.height - 16.0),
                ..Default::default()
            };
            let out = plot.draw(r.x, r.y, r.width, list, &s, &over);
            if let Some(tip) = out.tooltip {
                plot.draw_tooltip(&tip, PAGE, list, &s);
            }

            let plot = ScatterPlot::new(&readings[..2], &per_point).x_labels(&ends);
            let r = flow.cell(list, "Too few to fit", 360.0, plot.measure_height());
            plot.draw(r.x, r.y, r.width, list, &s, &input);
        }

        flow.section(list, Category::Data, "MiniMeter", "row-scale, amber at 80%");
        {
            for (label, value) in [("12%", 0.12), ("64%", 0.64), ("86%", 0.86), ("100%", 1.0)] {
                let r = flow.cell(list, label, 80.0, 16.0);
                mini_meter(list, &s, r.x, r.y + r.height * 0.5, value, MINI_METER_WARN);
            }
        }

        flow.section(list, Category::Chrome, "Band", "not in Forge");
        {
            let r = flow.cell(list, "Toolbar band, bottom edge", 300.0, 34.0);
            toolbar_band(list, &s, r, wgpu_gameui::Edge::Bottom);
            let r = flow.cell(list, "Toolbar band, top edge", 300.0, 34.0);
            toolbar_band(list, &s, r, wgpu_gameui::Edge::Top);
        }

        flow.section(list, Category::Forms, "VectorField", "");
        {
            let r_vec = flow.cell(list, "Position · rotation", 280.0, 46.0);
            let mut vctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            let mut scrub: Option<VectorScrub> = None;
            let mut capture = DragCapture::new();
            let rows = [
                ("Position", [8.90f32, 12.90, 9.00]),
                ("Rotation", [0.00, 45.00, 0.00]),
            ];
            let _ = VectorField::new(&rows).draw(r_vec, &mut scrub, &mut capture, 900, &mut vctx);
        }

        flow.section(list, Category::Forms, "TagInput", "");
        {
            // Tags wrapping onto a second line, then one refused.
            let tags: Vec<String> = ["occlusion", "static", "shadow", "baked"]
                .map(String::from)
                .to_vec();
            let styles = StyleResolver::new(&theme);
            for (label, invalid) in [("Tags", false), ("Invalid", true)] {
                let field = TagInput::new(&tags)
                    .placeholder("Add tag\u{2026}")
                    .invalid(invalid);
                let height = field.height(200.0, list, &styles);
                let r_tags = flow.cell(list, label, 200.0, height);
                let mut tctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
                let mut typing = TextInput::new(0.0, 0.0, 1.0, 1.0);
                let _ = field.draw(&mut typing, 9100 + invalid as u64, r_tags, &mut tctx);
            }
        }

        flow.section(list, Category::Forms, "ComboBox", "combo trigger");
        {
            let r_combo = flow.cell(list, "Combo", 170.0, 24.0);
            let mut cctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            let _ = draw_combo_trigger(r_combo, "Standard Lit", false, false, &mut cctx);
        }

        flow.section(list, Category::Layout, "DocumentTabs", "");
        {
            let r_docs = flow.cell(list, "Doc tabs", 300.0, 24.0);
            let docs = [
                DocTab {
                    label: "Level_01",
                    dirty: true,
                },
                DocTab {
                    label: "Arena",
                    dirty: false,
                },
                DocTab {
                    label: "Physics",
                    dirty: true,
                },
            ];
            let _ = draw_doc_tabs(r_docs, &docs, 0, &mut {
                DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
            });
        }

        flow.section(list, Category::Data, "AssetGrid", "");
        {
            let assets = ["Crate_A", "Barrel", "Lamp_Post", "Bridge_A"];
            let r = flow.cell(list, "First selected", 400.0, 96.0);
            let _ = AssetGrid::new(&assets, "▣").draw(r, 0, &mut {
                DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
            });
        }

        flow.section(list, Category::Feedback, "Skeleton", "");
        let r = flow.cell(list, "Shimmer at 0.3", 120.0, 10.0);
        skeleton(list, &s, r, 0.3);

        flow.section(list, Category::Feedback, "Spinner", "");
        let r = flow.cell(list, "Spinner", 24.0, 24.0);
        spinner(list, &s, (r.x + 12.0, r.y + 12.0), 8.0, 0.4, 1.7);

        flow.section(list, Category::Feedback, "BusyDots", "dots");
        let r = flow.cell(list, "Dots", 40.0, 24.0);
        dots(list, &s, (r.x + 12.0, r.y + 12.0), 0.3);

        flow.section(list, Category::Feedback, "EmptyState", "");
        {
            // The design's own example, the agent-ui main area, and an icon
            // glyph.
            let r = flow.cell(
                list,
                "Empty state — hint · action",
                260.0,
                EmptyState::HEIGHT,
            );
            EmptyState::new()
                .title("No entities in selection")
                .hint("Select something in the viewport, or")
                .action("Create Entity")
                .draw(r, &mut ctx(list, &mut focus, &theme, &input));
            let r = flow.cell(list, "Empty state — glyph", 300.0, EmptyState::HEIGHT);
            EmptyState::new()
                .glyph("◫")
                .title("No session selected")
                .hint("Pick a session, or start a new one with +")
                .draw(r, &mut ctx(list, &mut focus, &theme, &input));
            #[cfg(feature = "phosphor-icons")]
            {
                let r = flow.cell(list, "Empty state — icon", 200.0, 120.0);
                EmptyState::new()
                    .icon(PhosphorIcon::MagnifyingGlass)
                    .title("Nothing matches \u{201c}zz\u{201d}")
                    .draw(r, &mut ctx(list, &mut focus, &theme, &input));
            }
        }

        flow.section(list, Category::Editors, "GradientRamp", "");
        {
            // Three stops, the middle one selected.
            let r_ramp = flow.cell(list, "Ramp (handles above)", 240.0, 42.0);
            let mut gctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            let stops = [
                GradientStop::new(0.0, [0.05, 0.1, 0.12, 1.0]),
                GradientStop::new(0.45, [0.24, 0.75, 0.78, 1.0]),
                GradientStop::new(1.0, [0.95, 0.97, 0.98, 1.0]),
            ];
            let mut drag: Option<usize> = None;
            let mut capture = DragCapture::new();
            let _ = draw_gradient_ramp(r_ramp, &stops, 1, &mut drag, &mut capture, 901, &mut gctx);
        }

        flow.section(list, Category::Editors, "CurveEditor", "");
        {
            let r_curve = flow.cell(list, "Curve", 170.0, 110.0);
            let mut dctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            let keys = [[0.0f32, 0.0], [0.35, 0.65], [0.7, 0.8], [1.0, 1.0]];
            let mut cdrag: Option<usize> = None;
            let mut ccapture = DragCapture::new();
            let _ = draw_curve_editor(r_curve, &keys, 1, &mut cdrag, &mut ccapture, 902, &mut dctx);
        }

        flow.section(
            list,
            Category::Layout,
            "Popover",
            "titled sheet above an anchor",
        );
        {
            // Drawn pointing up at an anchor stub. The cell is sized from the
            // measured sheet so the popover never covers the cell label.
            let popover_lines = ["Enter a new name for the selected entity."];
            let popover_width = 212.0;
            let popover_height = wgpu_gameui::measure_sheet_height(
                popover_width,
                "Rename",
                &popover_lines,
                list,
                &s,
            );
            let anchor_h = 20.0;
            let r_pop = flow.cell(
                list,
                "Popover",
                240.0,
                popover_height + 6.0 + anchor_h + 4.0,
            );
            let anchor = Rect::new(
                r_pop.x + 90.0,
                r_pop.bottom() - anchor_h - 4.0,
                60.0,
                anchor_h,
            );
            list.rounded_rect(anchor, 1.0, [0.16, 0.19, 0.22, 1.0]);
            list.text(
                TextBlock::new("Anchor", anchor.x + 8.0, anchor.y + 4.0)
                    .with_size(11.0)
                    .with_color(190, 200, 220),
            );
            let placed = place_popover(
                anchor,
                [popover_width, popover_height],
                // The canvas is as tall as its sections: a fixed height here
                // would pull the sheet up into another one.
                Rect::new(0.0, 0.0, W as f32, r_pop.bottom()),
                PopoverSide::Above,
            );
            Popover.draw(placed.body, placed.side, "Rename", &popover_lines, &mut {
                DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
            });

            // The bare frame: title bar and close key, the content left to
            // the caller (here a meter row), opening below its anchor.
            let r = flow.cell(list, "Frame (custom content, below)", 240.0, 96.0);
            let frame = draw_popover_frame(
                Rect::new(r.x, r.y + 6.0, 240.0, 90.0),
                PopoverSide::Below,
                "rate limit usage",
                true,
                list,
                &s,
            );
            let c = frame.content;
            list.text(s.mono_block("5h", c.x, c.y, TextSize::Dense, Ink::Title));
            inline_meter(
                list,
                &s,
                Rect::new(c.x, c.y + 18.0, c.width, 6.0),
                MeterFill::neutral(0.07, &s).pace(0.4),
            );
        }

        // --- Banners & toasts ----------------------------------------------
        // Severity banners (info/success/warning/error) and a corner toast stack.
        // The toast stack normally anchors to the screen; here it lays out in
        // a reserved cell so it shows inline.
        flow.section(list, Category::Feedback, "Banner", "severities");
        {
            let style = StyleResolver::new(&theme);

            let banners: [(&str, Banner); 5] = [
                ("Info", Banner::info("A new version is available.")),
                (
                    "Success, titled",
                    Banner::success("Your settings were saved.").with_title("Saved"),
                ),
                ("Warning", Banner::warning("Low disk space (1.2 GB left).")),
                (
                    "Warning, code and action",
                    Banner::warning("Couldn't refresh: HTTP 502. Showing the last reading.")
                        .code(18..26)
                        .action("Retry"),
                ),
                (
                    "Error, titled",
                    Banner::error("Connection lost. Retrying…").with_title("Error"),
                ),
            ];
            for (label, banner) in banners {
                // Size the cell to the banner's natural height so titled (two-line)
                // banners aren't clipped.
                let h = banner.measure_height(list, &style, 300.0);
                let r = flow.cell(list, label, 300.0, h);
                let mut focus = FocusState::new();
                let away = InputState {
                    mouse_x: -1e4,
                    mouse_y: -1e4,
                    ..InputState::default()
                };
                let mut ctx = DrawContext::new(list, &mut focus, &theme, &away, 1600.0, 1200.0);
                banner.draw(r, &mut ctx);
            }
        }

        flow.section(list, Category::Feedback, "Toast", "corner stack");
        {
            // Inline toast stack: a faint backdrop stands in for the screen,
            // and the cell is the area the stack lays out in.
            let r = flow.cell(list, "Toast stack (top-right)", 320.0, 250.0);
            list.quad(r.x, r.y, r.width, r.height, [0.09, 0.10, 0.13, 1.0]);
            list.rect_outline(r, 1.0, [0.25, 0.28, 0.34, 1.0]);
            let mut stack = ToastStack::new()
                .with_corner(Corner::TopRight)
                .with_width(232.0)
                .with_margin(10.0);
            stack.push(
                Toast::new(Severity::Success, "12 meshes written to /build")
                    .with_title("Export finished"),
            );
            stack.push(Toast::new(Severity::Info, "New update available (v1.2)"));
            stack.push(
                Toast::error("missing field `message_count` at line 1 column 187")
                    .with_title("Conversations")
                    .until_dismissed(),
            );
            let input = InputState::default();
            stack.draw(r, &mut ctx(list, &mut focus, &theme, &input));
        }

        // --- Toolbar ---------------------------------------------------------
        #[cfg(feature = "phosphor-icons")]
        {
            // One section for the toolbar; this block and the next two add
            // its key states, docked rails, and hover tooltips.
            flow.section(
                list,
                Category::Keys,
                "Toolbar",
                "03-toolbar.html: key states, docked rails, tooltips",
            );
            use wgpu_gameui::render::PhosphorIcon;
            use wgpu_gameui::{DragCapture, Icon, Toolbar, ToolbarEdge, ToolbarItem, ToolbarState};

            let state_item = [ToolbarItem::tool(
                1,
                Icon::new(PhosphorIcon::ArrowClockwise),
                "Move",
                "W",
            )];
            let state_toolbar = Toolbar::new(&state_item);
            let state_width = 72.0;
            let state_height =
                state_toolbar.preferred_cross(theme.toolbar_button_size, theme.toolbar_padding);

            // Render the handoff's interaction states side by side. Each short
            // rail is deliberately wider than its natural content so the
            // trailing overflow control does not displace the key under test.
            for (index, label) in ["Idle", "Hover", "Pressed", "Latched"].iter().enumerate() {
                let r = flow.cell(list, label, state_width, state_height);
                let mut state = ToolbarState::new(ToolbarEdge::Top);
                if index == 3 {
                    state.active_tool = Some(1);
                }
                let mut state_input = InputState::default();
                if index == 1 || index == 2 {
                    state_input.mouse_x = r.x + 25.0;
                    state_input.mouse_y = r.y + state_height * 0.5;
                    state_input.mouse_down = index == 2;
                }
                let mut capture = DragCapture::new();
                let mut tctx =
                    DrawContext::new(list, &mut focus, &theme, &state_input, W as f32, 600.0);
                state_toolbar.draw(
                    r,
                    &mut state,
                    &mut capture,
                    0x7A00 + index as u64,
                    &mut tctx,
                );
            }
        }

        #[cfg(feature = "phosphor-icons")]
        {
            // Still the Toolbar section: docked rails.
            use wgpu_gameui::render::PhosphorIcon;
            use wgpu_gameui::{DragCapture, Icon, Toolbar, ToolbarEdge, ToolbarItem, ToolbarState};

            let items: Vec<ToolbarItem<'_>> = vec![
                ToolbarItem::tool(1, Icon::new(PhosphorIcon::Diamond), "Select", "Q"),
                ToolbarItem::tool(2, Icon::new(PhosphorIcon::ArrowClockwise), "Move", "W"),
                ToolbarItem::separator(),
                ToolbarItem::tool(3, Icon::new(PhosphorIcon::Cube), "Box", "B"),
                ToolbarItem::tool(4, Icon::new(PhosphorIcon::PaintBrush), "Paint", "P"),
                ToolbarItem::toggle(5, Icon::new(PhosphorIcon::Eraser), "Snap", "Shift+G"),
            ];
            let mut state = ToolbarState::new(ToolbarEdge::Left);
            state.active_tool = Some(2);
            state.active_toggles.push(5);
            let mut capture = DragCapture::new();
            let toolbar = Toolbar::new(&items);
            let btn_size = theme.toolbar_button_size;
            let pad = theme.toolbar_padding;
            let cross = toolbar.preferred_cross(btn_size, pad);
            let vertical_extent =
                toolbar.preferred_extent_for_edge(btn_size, pad, ToolbarEdge::Left);
            let horizontal_extent =
                toolbar.preferred_extent_for_edge(btn_size, pad, ToolbarEdge::Top);

            // Vertical toolbar.
            let r = flow.cell(
                list,
                "Docked left — Move latched, Snap held",
                cross,
                vertical_extent,
            );
            let mut tctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            toolbar.draw(r, &mut state, &mut capture, 0x7B01, &mut tctx);

            // Horizontal toolbar.
            let r2 = flow.cell(list, "Docked top — same tools", horizontal_extent, cross);
            state.edge = ToolbarEdge::Top;
            let mut tctx2 = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
            toolbar.draw(r2, &mut state, &mut capture, 0x7B02, &mut tctx2);
        }

        #[cfg(feature = "phosphor-icons")]
        {
            // Still the Toolbar section: a tooltip on hover.
            use wgpu_gameui::{DragCapture, Toolbar};

            let toolbar = Toolbar::new(&tip_toolbar_items);
            let btn = theme.toolbar_button_size;
            let pad = theme.toolbar_padding;
            // The hovered key is the second one (Move, as in the handoff). It
            // starts one key past the first key's preferred prefix.
            let prefix = Toolbar::new(&tip_toolbar_items[..1]);
            let labels = ["Docked left — hovering Move", "Docked top — hovering Snap"];
            for (index, state) in tip_toolbars.iter_mut().enumerate() {
                let edge = state.edge;
                let vertical = edge.is_vertical();
                let cross = toolbar.preferred_cross_for_edge(btn, pad, edge);
                let extent = toolbar.preferred_extent_for_edge(btn, pad, edge);
                // Reserve the tooltip's room on the strip's outward side so it
                // does not paint over the neighbouring cell.
                let (w, h) = if vertical {
                    (cross + 80.0, extent)
                } else {
                    (extent + 40.0, cross + 34.0)
                };
                let cell = flow.cell(list, labels[index], w, h);
                let rail = if vertical {
                    Rect::new(cell.x, cell.y, cross, extent)
                } else {
                    Rect::new(cell.x, cell.y, extent, cross)
                };
                let (hover_id, mouse) = if vertical {
                    let start = prefix.preferred_extent_for_edge(btn, pad, edge) - pad + 2.0;
                    (2, [rail.x + cross * 0.5, rail.y + start + btn * 0.5])
                } else {
                    // Snap is the last key; hover the middle of its face.
                    let end = extent - pad;
                    (5, [rail.x + end - btn * 0.5, rail.y + cross * 0.5])
                };
                let hover = InputState {
                    mouse_x: mouse[0],
                    mouse_y: mouse[1],
                    ..Default::default()
                };
                let mut capture = DragCapture::new();
                // The tooltip clamps into the screen; the gallery is far taller
                // than one window, so give it the whole canvas.
                let mut tctx =
                    DrawContext::new(list, &mut focus, &theme, &hover, W as f32, 100_000.0);
                let out = toolbar.draw(rail, state, &mut capture, 0x7C00 + index as u64, &mut tctx);
                assert_eq!(out.hovered, Some(hover_id), "{}", labels[index]);
            }
        }

        // --- App shell -------------------------------------------------------
        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(list, Category::Chrome, "AppShell", "mini layout");
            use wgpu_gameui::{AppShell, DockPanelState, ToolbarEdge, ToolbarState};

            let left = DockPanelState::new(60.0).with_range(40.0, 120.0);
            let right = DockPanelState::new(70.0).with_range(40.0, 120.0);
            let bottom = DockPanelState::new(40.0).with_range(30.0, 80.0);
            let toolbar = ToolbarState::new(ToolbarEdge::Left);

            let shell = AppShell::new()
                .with_menu_bar()
                .with_doc_tabs()
                .with_status_bar()
                .with_toolbar();

            let r = flow.cell(list, "Full shell layout", 360.0, 240.0);
            let s = StyleResolver::new(&theme);
            let layout = shell.layout(
                r,
                Some(&left),
                Some(&right),
                Some(&bottom),
                Some(&toolbar),
                &s,
            );

            // Draw zone outlines with labels to visualize the layout.
            let dim = [0.3, 0.35, 0.45, 1.0];
            let accent = theme.accent;
            let draw_zone = |list: &mut DrawList, rect: Rect, label: &str, color: [f32; 4]| {
                list.rounded_rect_outline(rect, 1.0, 1.0, color);
                if rect.width > 30.0 && rect.height > 12.0 {
                    list.text(
                        TextBlock::new(label, rect.x + 3.0, rect.y + 2.0)
                            .with_size(8.0)
                            .with_color_f32(color),
                    );
                }
            };

            if let Some(r) = layout.menu_bar {
                draw_zone(list, r, "menu", dim);
            }
            if let Some(r) = layout.doc_tabs {
                draw_zone(list, r, "tabs", dim);
            }
            if let Some(r) = layout.left_dock {
                draw_zone(list, r, "L dock", dim);
            }
            if let Some(r) = layout.left_splitter {
                list.quad(r.x, r.y, r.width, r.height, [0.5, 0.5, 0.5, 0.3]);
            }
            if let Some(r) = layout.right_dock {
                draw_zone(list, r, "R dock", dim);
            }
            if let Some(r) = layout.right_splitter {
                list.quad(r.x, r.y, r.width, r.height, [0.5, 0.5, 0.5, 0.3]);
            }
            if let Some(r) = layout.bottom_dock {
                draw_zone(list, r, "B dock", dim);
            }
            if let Some(r) = layout.bottom_splitter {
                list.quad(r.x, r.y, r.width, r.height, [0.5, 0.5, 0.5, 0.3]);
            }
            if let Some(r) = layout.toolbar {
                draw_zone(list, r, "toolbar", accent);
            }
            draw_zone(list, layout.viewport, "viewport", accent);
            if let Some(r) = layout.status_bar {
                draw_zone(list, r, "status", dim);
            }
        }

        // --- Dock panel -----------------------------------------------------
        flow.section(
            list,
            Category::Chrome,
            "DockPanel",
            "04-dock-panel.html tabs",
        );
        {
            use wgpu_gameui::{DockPanel, DockPanelState, DockSide, DockTab as DPanelTab};

            // These are the handoff's sidebar-tab states, not generic Tabs or
            // editor DocTabs. A synthetic pointer keeps Hover visible in the
            // static gallery alongside Active and Idle.
            let tabs = vec![
                DPanelTab::new("Active"),
                DPanelTab::new("Hover"),
                DPanelTab::new("Idle"),
            ];
            let mut state = DockPanelState::new(240.0);
            state.active_tab = 0;
            let r = flow.cell(list, "Active / Hover / Idle (closable)", 240.0, 130.0);
            let dock_input = InputState {
                // On the second tab in both themes; Forge's are narrower.
                mouse_x: r.x + 80.0,
                mouse_y: r.y + theme.dock_tab_height * 0.5,
                ..InputState::default()
            };
            let mut dctx = DrawContext::new(list, &mut focus, &theme, &dock_input, W as f32, 600.0);
            let out = DockPanel::new(DockSide::Left, &tabs)
                .closable()
                .draw(r, &mut state, &mut dctx);

            // Draw placeholder content in the body rect.
            let body = out.body;
            let bd = dctx.styles().color(StyleKey::TextDim);
            dctx.draw_list.text(
                TextBlock::new("(body area)", body.x + 8.0, body.y + 8.0)
                    .with_size(10.0)
                    .with_color_f32(bd),
            );
        }

        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(
                list,
                Category::Keys,
                "IconKey",
                "sizes 17 / 18 / 24 · tones · states",
            );
            use wgpu_gameui::{IconKey, Tone};

            // Each key gets its own synthetic pointer, so hover and pressed
            // show next to idle, held and disabled in the static gallery.
            let tones = [
                ("default", Tone::Default),
                ("ghost", Tone::Ghost),
                ("accent", Tone::Accent),
                ("sunken", Tone::Sunken),
            ];
            let states = ["idle", "hover", "pressed", "held", "disabled"];
            for size in [
                IconKey::header_size(&s),
                IconKey::status_size(&s),
                IconKey::TOOLBAR,
            ] {
                for (tone_name, tone) in tones {
                    let cell_w = states.len() as f32 * (size + 6.0);
                    let label = format!("{tone_name} {size}");
                    let r = flow.cell(list, &label, cell_w, size + 2.0);
                    for (i, state) in states.iter().enumerate() {
                        let key_rect =
                            Rect::new(r.x + i as f32 * (size + 6.0), r.y, size, size + 2.0);
                        let mut key_input = InputState::default();
                        if matches!(*state, "hover" | "pressed") {
                            key_input.mouse_x = key_rect.x + size * 0.5;
                            key_input.mouse_y = key_rect.y + size * 0.5;
                            key_input.mouse_down = *state == "pressed";
                        }
                        let mut kctx =
                            DrawContext::new(list, &mut focus, &theme, &key_input, W as f32, 600.0);
                        IconKey::new(PhosphorIcon::ArrowsClockwise, size)
                            .tone(tone)
                            .held(*state == "held")
                            .enabled(*state != "disabled")
                            .draw(key_rect, &mut kctx);
                    }
                }
            }

            // Text-glyph keys (Forge `IconKey glyph="■"`): the 15px inline
            // ghost keys of dock cards, travel 1.
            let glyphs = ["■", "›", "⋯", "+"];
            let r = flow.cell(
                list,
                "glyph keys, ghost 15",
                glyphs.len() as f32 * 21.0,
                16.0,
            );
            for (i, glyph) in glyphs.into_iter().enumerate() {
                let key_rect = Rect::new(r.x + i as f32 * 21.0, r.y, 15.0, 16.0);
                let mut kctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
                IconKey::glyph(glyph, 15.0)
                    .tone(Tone::Ghost)
                    .travel(1.0)
                    .draw(key_rect, &mut kctx);
            }
            let r = flow.cell(list, "glyph keys, default 24", 2.0 * 30.0, 26.0);
            for (i, glyph) in ["■", "›"].into_iter().enumerate() {
                let key_rect = Rect::new(r.x + i as f32 * 30.0, r.y, 24.0, 26.0);
                let mut kctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
                IconKey::glyph(glyph, 24.0).draw(key_rect, &mut kctx);
            }
        }

        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(
                list,
                Category::Forms,
                "SearchField",
                "empty · typed · focused · clear key hovered",
            );
            use wgpu_gameui::SearchField;

            const SEARCH_ID: u64 = 0x5EA2;
            let cases = [
                ("empty", "", false, false),
                ("typed", "agent", false, false),
                ("focused", "agent", true, false),
                ("clear key hovered", "agent-ui", false, true),
            ];
            for (label, text, focused, hover_clear) in cases {
                let r = flow.cell(list, label, 220.0, SearchField::HEIGHT);
                let mut field = TextInput::default()
                    .with_placeholder("Filter projects")
                    .with_value(text);
                let mut field_focus = FocusState::new();
                if focused {
                    field_focus.request(SEARCH_ID);
                }
                let mut field_input = InputState::default();
                if hover_clear {
                    // The clear key's centre: 4 px + border from the right edge.
                    field_input.mouse_x = r.x + r.width - 13.0;
                    field_input.mouse_y = r.y + r.height * 0.5;
                }
                let mut sctx = DrawContext::new(
                    list,
                    &mut field_focus,
                    &theme,
                    &field_input,
                    W as f32,
                    600.0,
                );
                SearchField::new().draw(&mut field, SEARCH_ID, r, &mut sctx);
            }
        }

        // ---- DockStack (the design's sidebar sections) ------------------
        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(
                list,
                Category::Sidebar,
                "DockStack",
                "sections with toolbar · collapsed · hovered header · fixed · splitter hovered",
            );
            use wgpu_gameui::{
                DockAction, DockSection, DockStack, DockStackState, ListRow, ListView, SearchField,
            };

            let projects = [
                "LuaJIT",
                "agent-ui",
                "citybuilder",
                "claude-code-ui",
                "codex-adventure",
                "cool-rust-terminal",
                "cross-notifier",
            ];
            let sessions = [
                ("Fix websocket reconnect loop", "01a01043 · 38 msgs", "2h"),
                ("Session list virtualisation", "01a01043 · 12 msgs", "5h"),
                ("Add dark scrollbar to composer", "01a0106b · 21 msgs", "1d"),
                ("Tauri build fails on Fedora", "3b504918 · 64 msgs", "2d"),
            ];
            let rescan = [DockAction::new(PhosphorIcon::ArrowsClockwise, "Rescan")];
            let plus = [DockAction::new(PhosphorIcon::Plus, "New Session").shortcut("Ctrl+N")];
            let sidebar = [
                DockSection::new("Projects")
                    .count(projects.len())
                    .toolbar(SearchField::HEIGHT)
                    .actions(&rescan),
                DockSection::new("Sessions")
                    .count(sessions.len())
                    .weight(1.3)
                    .actions(&plus),
            ];
            let sidebar_collapsed = [sidebar[0], sidebar[1].collapsed(true)];
            let with_details = [
                DockSection::new("Outliner").count(12),
                DockSection::new("Layers").count(3),
                DockSection::new("Details").fixed(36.0),
            ];

            const STACK_ID: u64 = 0xD0C5;
            const SEARCH_ID: u64 = 0x5EA3;
            // (label, sections, pointer)
            type Pointer = fn(Rect) -> (f32, f32);
            let cases: [(&str, &[DockSection], Pointer); 3] = [
                ("Projects + Sessions", &sidebar, |_| (-1.0, -1.0)),
                ("Collapsed · header hovered", &sidebar_collapsed, |r| {
                    (r.x + 60.0, r.y + 11.0)
                }),
                ("Fixed Details · splitter hovered", &with_details, |_| {
                    (-1.0, -1.0)
                }),
            ];
            for (i, (label, sections, pointer)) in cases.into_iter().enumerate() {
                let r = flow.cell(list, label, 244.0, 300.0);
                list.paint_background_opaque(r, theme.chrome.dock.body.background);
                let mut state = DockStackState::new(sections);
                let mut capture = DragCapture::new();
                let mut stack_focus = FocusState::new();
                let mut stack_input = InputState {
                    mouse_x: -1.0,
                    mouse_y: -1.0,
                    ..InputState::default()
                };
                (stack_input.mouse_x, stack_input.mouse_y) = pointer(r);
                if i == 2 {
                    // Point at the grip of the splitter between the first two.
                    let at =
                        DockStack::new(sections).layout(r, &state, &StyleResolver::new(&theme));
                    let bar = at[1].splitter_above.expect("a splitter");
                    stack_input.mouse_x = bar.x + bar.width * 0.5;
                    stack_input.mouse_y = bar.y + bar.height * 0.5;
                }
                let out = {
                    let mut sctx = DrawContext::new(
                        list,
                        &mut stack_focus,
                        &theme,
                        &stack_input,
                        W as f32,
                        600.0,
                    );
                    DockStack::new(sections).draw(STACK_ID, r, &mut state, &mut capture, &mut sctx)
                };

                if i < 2 {
                    if let Some(bar) = out.sections[0].toolbar {
                        let mut field = TextInput::default().with_placeholder("Search projects…");
                        let mut sctx = DrawContext::new(
                            list,
                            &mut stack_focus,
                            &theme,
                            &stack_input,
                            W as f32,
                            600.0,
                        );
                        SearchField::new().draw(&mut field, SEARCH_ID, bar, &mut sctx);
                    }
                    let mut idle = InputState {
                        mouse_x: -1.0,
                        mouse_y: -1.0,
                        ..InputState::default()
                    };
                    let resolver = StyleResolver::new(&theme);
                    if let Some(body) = out.sections[0].body {
                        ListView::new().draw(
                            body,
                            projects.len(),
                            Some(3),
                            &mut ListState::new(),
                            list,
                            &resolver,
                            &mut idle,
                            |k| ListRow::new(projects[k]).glyph(PhosphorIcon::Folder),
                        );
                    }
                    if let Some(body) = out.sections[1].body {
                        ListView::new().two_line(true).focused(true).draw(
                            body,
                            sessions.len(),
                            Some(0),
                            &mut ListState::new(),
                            list,
                            &resolver,
                            &mut idle,
                            |k| {
                                let (title, sub, meta) = sessions[k];
                                ListRow::new(title).subtitle(sub).meta(meta)
                            },
                        );
                    }
                }
            }
        }

        // ---- DockSection: one section on its own, per header state -------
        #[cfg(feature = "phosphor-icons")]
        {
            flow.section(
                list,
                Category::Sidebar,
                "DockSection",
                "22 px raised header · count · ghost keys · toolbar strip",
            );
            use wgpu_gameui::{DockAction, DockSection, DockStack, DockStackState, SearchField};

            let plus = [DockAction::new(PhosphorIcon::Plus, "New Session")];
            let rescan = [
                DockAction::new(PhosphorIcon::ArrowsClockwise, "Rescan"),
                DockAction::new(PhosphorIcon::Plus, "Add Project"),
            ];
            const SECTION_ID: u64 = 0xD5EC;
            const SECTION_SEARCH_ID: u64 = 0xD5EA;
            // (label, section, cell height, pointer on the header)
            let cases = [
                (
                    "Count · one action",
                    DockSection::new("Sessions").count(12).actions(&plus),
                    96.0,
                    false,
                ),
                (
                    "Toolbar strip · two actions",
                    DockSection::new("Projects")
                        .count(24)
                        .toolbar(SearchField::HEIGHT)
                        .actions(&rescan),
                    130.0,
                    false,
                ),
                (
                    "Collapsed",
                    DockSection::new("Layers").count(3).collapsed(true),
                    s.scalar(StyleKey::ListRowHeight),
                    false,
                ),
                (
                    "Header hovered",
                    DockSection::new("Outliner").count(128),
                    96.0,
                    true,
                ),
            ];
            for (label, section, h, hovered) in cases {
                let r = flow.cell(list, label, 244.0, h);
                list.paint_background_opaque(r, theme.chrome.dock.body.background);
                let sections = [section];
                let mut state = DockStackState::new(&sections);
                let mut capture = DragCapture::new();
                let mut section_focus = FocusState::new();
                let section_input = InputState {
                    mouse_x: if hovered { r.x + 80.0 } else { -1.0 },
                    mouse_y: if hovered { r.y + 11.0 } else { -1.0 },
                    ..InputState::default()
                };
                let mut sctx = DrawContext::new(
                    list,
                    &mut section_focus,
                    &theme,
                    &section_input,
                    W as f32,
                    600.0,
                );
                let out = DockStack::new(&sections).draw(
                    SECTION_ID,
                    r,
                    &mut state,
                    &mut capture,
                    &mut sctx,
                );
                if let Some(bar) = out.sections[0].toolbar {
                    let mut field = TextInput::default().with_placeholder("Search projects…");
                    SearchField::new().draw(&mut field, SECTION_SEARCH_ID, bar, &mut sctx);
                }
                if let Some(body) = out.sections[0].body {
                    Placeholder::text(4).draw(body.inset(8.0), sctx.draw_list, &s);
                }
            }
        }

        flow.section(
            list,
            Category::Windows,
            "FloatingWindow",
            "movable, closable, optional resize grip",
        );
        {
            use wgpu_gameui::{DragCapture, Window, WindowState};

            // Each window sits inset in its cell so its elevation shadow reads.
            // A synthetic pointer on the first window's close key shows the
            // key's hover state; the second is fixed-size without a close key.
            let label = |dctx: &mut DrawContext, body: Rect, text: &str| {
                let bd = dctx.styles().color(StyleKey::TextDim);
                dctx.draw_list.text(
                    TextBlock::new(text, body.x + 8.0, body.y + 8.0)
                        .with_size(10.0)
                        .with_color_f32(bd),
                );
            };
            let r = flow.cell(list, "Resizable · close key hovered", 260.0, 170.0);
            let mut state = WindowState::new(Rect::new(r.x + 16.0, r.y + 8.0, 228.0, 140.0));
            let key = Window::close_rect(
                state.rect,
                theme.window_title_height,
                theme.chrome.window.surface.border_widths.top,
            );
            let window_input = InputState {
                mouse_x: key.x + key.width * 0.5,
                mouse_y: key.y + key.height * 0.5,
                ..InputState::default()
            };
            let mut dctx =
                DrawContext::new(list, &mut focus, &theme, &window_input, W as f32, 600.0);
            let out = Window::new(9_100, "Generate recolor mask")
                .resizable(true)
                .draw(&mut state, &mut DragCapture::new(), &mut dctx);
            label(&mut dctx, out.body, "(body area)");

            let r = flow.cell(list, "Fixed size · not closable", 260.0, 170.0);
            let mut state = WindowState::new(Rect::new(r.x + 16.0, r.y + 8.0, 228.0, 140.0));
            let idle = InputState::default();
            let mut dctx = DrawContext::new(list, &mut focus, &theme, &idle, W as f32, 600.0);
            let out = Window::new(9_102, "Project").closable(false).draw(
                &mut state,
                &mut DragCapture::new(),
                &mut dctx,
            );
            label(&mut dctx, out.body, "(body area)");
        }

        flow.section(
            list,
            Category::Windows,
            "TitleStrip",
            "an OS window's own title bar: keys, focus line, traffic-light inset",
        );
        {
            use wgpu_gameui::{
                CaptionKeys, FrameState, TITLE_BAR_HEIGHT, TitleStrip, WindowControl,
            };

            let s = StyleResolver::new(&theme);
            let focused = FrameState {
                maximised: false,
                focused: true,
            };
            let long = "Settings — Notification servers, rules, calendar feeds and everything else";
            let all = CaptionKeys::All;
            let cases: [(&str, TitleStrip, CaptionKeys, Option<WindowControl>); 6] = [
                (
                    "Own frame · focused",
                    TitleStrip::new("Cross Notifier")
                        .own_frame(true)
                        .state(focused),
                    all,
                    None,
                ),
                (
                    "Own frame · not focused",
                    TitleStrip::new("Cross Notifier").own_frame(true),
                    all,
                    None,
                ),
                (
                    "Maximised · restore key hovered",
                    TitleStrip::new("Cross Notifier")
                        .own_frame(true)
                        .state(FrameState {
                            maximised: true,
                            focused: true,
                        }),
                    all,
                    Some(WindowControl::ToggleMaximise),
                ),
                (
                    "Close only · close key hovered",
                    TitleStrip::new("Settings").own_frame(true).state(focused),
                    CaptionKeys::Close,
                    Some(WindowControl::Close),
                ),
                (
                    "macOS · after the traffic lights",
                    TitleStrip::new("Settings").own_frame(false).inset(68.0),
                    all,
                    None,
                ),
                (
                    "A long title",
                    TitleStrip::new(long).own_frame(true).state(focused),
                    all,
                    None,
                ),
            ];
            for (label, strip, keys, hover) in cases {
                let r = flow.cell(list, label, 420.0, TITLE_BAR_HEIGHT + 32.0);
                list.quad(r.x, r.y, r.width, r.height, s.color(StyleKey::Background));
                let bar = Rect::new(r.x, r.y, r.width, TITLE_BAR_HEIGHT);
                let input = match hover.and_then(|control| keys.rect(control, bar, &s)) {
                    Some(key) => InputState {
                        mouse_x: key.x + key.width * 0.5,
                        mouse_y: key.y + key.height * 0.5,
                        ..InputState::default()
                    },
                    None => InputState::default(),
                };
                let mut dctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0);
                strip.keys(keys).draw(bar, &mut dctx);
            }
        }

        settings_tips = settings_sections(&mut flow, list, &theme);

        // --- Backdrop blur (UiBlur) ----------------------------------------
        // Reserve a cell; the blur samples an app-provided "scene" texture into
        // this region (in the encoder below) and a crisp panel is drawn on top.
        flow.section(list, Category::Engine, "BackdropBlur", "UiBlur");
        {
            let r = flow.cell(list, "Frosted-glass menu backdrop", 360.0, 150.0);
            flow.reserve(150.0);
            blur_rect = r;
        }

        // --- Hover animation (easing) --------------------------------------
        // The animation system eases a widget's color from its idle value toward
        // its hover value over `theme.animation_duration`. A static PNG has no
        // time axis, so we sample the *same* ease-out curve at five linear points
        // t ∈ {0, .25, .5, .75, 1} and paint a Button at each step.
        //
        // The endpoints here are exaggerated — idle slate (`button`) → bright
        // `accent` — *on purpose*: the real default hover delta (`button` →
        // `button_hover`) is only ~0.04/channel and reads as flat gray at this
        // size. With a high-contrast pair the ease-out shape is legible: the
        // steps bunch toward the bright end (fast start, slow finish). Drawn via
        // the public `ease`/`lerp_color` through a per-button `StyleOverlay`.
        flow.section(list, Category::Engine, "HoverAnimation", "ease-out curve");
        for &t in &[0.0f32, 0.25, 0.5, 0.75, 1.0] {
            let eased = ease(Easing::EaseOut, t);
            let fill = lerp_color(theme.button, theme.accent, eased);
            let mut ramp = StyleOverlay::new();
            ramp.set_color(StyleKey::Button, fill);
            let label = format!("t={t:.2}");
            let r = flow.cell(list, &label, 90.0, 32.0);
            let mut rctx = DrawContext::new(list, &mut focus, &theme, &input, W as f32, 600.0)
                .with_style(&ramp);
            Button::new(&label).draw(r, &mut rctx);
        }

        // --- Viewport HUD (HudBar / HudKey / HudSep / HudSelect) ----------
        hud_sections(&mut flow, list, &mut focus, &theme, &input, &mut hud);
        view_gizmo_section(&mut flow, list, &mut focus, &theme);
        transform_gizmo_section(&mut flow, list, &mut focus, &theme);
        viewport_overlay_sections(&mut flow, list, &theme);
        #[cfg(feature = "phosphor-icons")]
        timeline_section(&mut flow, list, &mut focus, &theme);
        #[cfg(feature = "phosphor-icons")]
        media_sections(&mut flow, list, &mut focus, &theme, video_picture);

        // Tooltip target last: its popup floats down-and-right into the empty
        // headroom below, overlapping no other widget. The reserve keeps the
        // popup inside the section's image.
        flow.section(
            list,
            Category::Feedback,
            "Tooltip",
            "TooltipLayer · a key's hint",
        );
        let r = flow.cell(list, "Tooltip target", 120.0, 24.0);
        flow.reserve(90.0);
        list.rounded_rect(r, 4.0, [0.25, 0.30, 0.40, 1.0]);
        list.text(
            TextBlock::new("Hover me", r.x + 8.0, r.y + 5.0)
                .with_size(12.0)
                .with_color(200, 210, 230),
        );
        tooltip_rect = r;
        {
            use wgpu_gameui::{IconKey, TooltipHint, TooltipSide};
            let r = flow.cell(list, "Key hint · hovered", 180.0, 26.0);
            let key = Rect::new(r.x, r.y, 24.0, 26.0);
            let over = InputState {
                mouse_x: key.x + 12.0,
                mouse_y: key.y + 12.0,
                ..Default::default()
            };
            let hint = TooltipHint::new("New Session")
                .shortcut("Ctrl+N")
                .side(TooltipSide::Right);
            IconKey::glyph("+", IconKey::TOOLBAR).draw_with_tooltip(
                key,
                hint,
                &mut DrawContext::new(list, &mut focus, &theme, &over, W as f32, 600.0)
                    .with_hints(&mut key_hints),
            );
        }

        // Leave headroom below the last row for the tooltip popup. Finalize the
        // section map before moving it out for per-section image generation.
        content_bottom = flow.bottom() + 70.0;
        flow.finish_sections();
        gallery_sections = flow.sections;
        gallery_cells = flow.cells;
    }

    // The laid-out canvas height, so the tooltip layer knows the real screen
    // height (it flips the popup up/left near the edges). Nothing is rendered
    // at this size: the canvas is drawn in pages (see `page_spans`).
    let h = (content_bottom.ceil() as u32).max(64);

    // Cursor-anchored context menu (modal layer: outside clicks close without
    // reaching the base UI).
    {
        let styles = StyleResolver::new(&theme);
        let viewport = Rect::new(0.0, 0.0, W as f32, h as f32);
        let popup = context_state.push_open_layer(&mut layers, &context_menu, &styles, viewport);
        context_state.draw_open_layer(
            &mut layers,
            popup,
            &context_menu,
            &styles,
            &InputState::default(),
            &mut focus,
            viewport,
        );
    }

    // Floating dropdown list (Popup layer above the base content).
    {
        let popup = dropdowns.push_open_layer(&mut layers);
        dropdowns.draw_open_layer(
            &mut layers,
            popup,
            &StyleResolver::new(&theme),
            &InputState::default(),
        );
    }

    // The HUD select's radio sheet (modal layer, like the context menu).
    {
        let styles = StyleResolver::new(&theme);
        let viewport = Rect::new(0.0, 0.0, W as f32, h as f32);
        let sheet = hud.push_open_layer(&mut layers, &styles, viewport);
        hud.draw_open_layer(
            &mut layers,
            sheet,
            &styles,
            &InputState::default(),
            &mut focus,
            viewport,
        );
    }

    // Menubar chain: the viewport blocker plus the open column's own popup layer,
    // pushed above the base content exactly as a host would.
    {
        let slots = menu_state.push_open_layers(&mut layers);
        let mut interactions = InteractionScene::new();
        let mut menu_env = MenuDrawEnv {
            theme: &theme,
            style: None,
            input: &menu_input,
            focus: &mut focus,
            interactions: &mut interactions,
            animations: None,
            cursor: None,
            screen_width: W as f32,
            screen_height: h as f32,
        };
        menu_state.draw_open_layers(&mut layers, slots, MENUS, &mut menu_env);
        menu_state.end_frame(&mut focus);
    }

    // Hovered toolbars: each paints its key's tooltip on a tooltip layer.
    #[cfg(feature = "phosphor-icons")]
    {
        let styles = StyleResolver::new(&theme);
        for state in &mut tip_toolbars {
            state.draw_open_layer(
                &mut layers,
                None,
                &tip_toolbar_items,
                &styles,
                &InputState::default(),
            );
        }
    }

    // The hovered browse keys' tooltips, each on its own tooltip layer.
    for state in &settings_tips {
        state.draw_tooltip_layer(&mut layers, &StyleResolver::new(&theme));
    }

    // The drag list's ghost, on a tooltip layer over the mid-drag list.
    {
        let (state, held) = &drag_ghost;
        DragList::new(&drag_items).draw_ghost_layer(
            &mut layers,
            state,
            &StyleResolver::new(&theme),
            held,
        );
    }

    // Tooltip layer, hovering the reserved target.
    {
        let mut tooltip = TooltipLayer::new();
        tooltip.register(tooltip_rect, TooltipContent::text("This is a tooltip!"));
        let tip_input = InputState {
            mouse_x: tooltip_rect.x + tooltip_rect.width / 2.0,
            mouse_y: tooltip_rect.y + tooltip_rect.height / 2.0,
            ..Default::default()
        };
        tooltip.tick(999.0, &tip_input);
        tooltip.draw_into_layers(
            &mut layers,
            &tip_input,
            &StyleResolver::new(&theme),
            W as f32,
            h as f32,
        );
    }

    key_hints.draw_into_layers(
        &mut layers,
        &StyleResolver::new(&theme),
        Rect::new(0.0, 0.0, W as f32, h as f32),
    );

    // Dump the layout report alongside the PNG. The gallery is the largest real
    // corpus of this crate's own widgets, so it is also the best check on
    // whether the debug lints are useful or merely noisy — read the .txt when
    // you change them.
    {
        let screen = Rect::new(0.0, 0.0, W as f32, h as f32);
        let report = DebugReport::measured_layers(&mut layers, screen);
        std::fs::create_dir_all(theme_dir).expect("create the theme's gallery directory");
        std::fs::write(format!("{theme_dir}.debug.txt"), report.to_text())
            .expect("write debug report");
        std::fs::write(format!("{theme_dir}.debug.json"), report.to_json())
            .expect("write debug json");
        eprintln!(
            "wrote {theme_dir}.debug.txt — {} nodes, {} problems ({} inferred names)",
            report.nodes.len(),
            report.problems.len(),
            report.inferred_count()
        );
        let mut by_code: std::collections::BTreeMap<&str, usize> = Default::default();
        for p in report.problems() {
            *by_code.entry(p.code()).or_default() += 1;
        }
        for (code, n) in by_code {
            eprintln!("  {code}: {n}");
        }
    }

    // --- Backdrop-blur "scene" -------------------------------------------------
    // Stand in for the app's rendered game: a page-sized texture with vivid
    // colored stripes + text inside the reserved blur cell. `blur_backdrop` then
    // samples this and writes a blurred copy into the cell, with a crisp panel on
    // top — exactly the pause-menu flow (render scene → blur → draw UI).
    let mut scene_list = DrawList::new();
    {
        // Vivid vertical stripes across the blur cell — soft blobs once blurred.
        let stripe_colors = [
            [0.92, 0.26, 0.30, 1.0],
            [0.96, 0.66, 0.18, 1.0],
            [0.30, 0.78, 0.40, 1.0],
            [0.22, 0.58, 0.95, 1.0],
            [0.60, 0.36, 0.90, 1.0],
            [0.95, 0.40, 0.70, 1.0],
        ];
        let n = stripe_colors.len() as f32;
        let sw = blur_rect.width / n;
        for (i, c) in stripe_colors.iter().enumerate() {
            scene_list.quad(
                blur_rect.x + i as f32 * sw,
                blur_rect.y,
                sw,
                blur_rect.height,
                *c,
            );
        }
        // Big bright text to show the blur softening edges.
        scene_list.text(
            TextBlock::new("GAME WORLD", blur_rect.x + 24.0, blur_rect.y + 52.0)
                .with_size(44.0)
                .with_color(255, 255, 255),
        );
    }

    // The crisp "PAUSED" panel drawn over the blurred cell — UI rendered after
    // the blur sits sharp.
    let mut panel_list = DrawList::new();
    {
        let pw = 200.0;
        let ph = 84.0;
        let px = blur_rect.x + (blur_rect.width - pw) / 2.0;
        let py = blur_rect.y + (blur_rect.height - ph) / 2.0;
        let panel = Rect::new(px, py, pw, ph);
        // One combined SDF instance: fill + border share a single radius, so the
        // border can't drift from the fill (and it's one instance, not two).
        panel_list.chrome_rect(
            panel,
            8.0,
            1.0,
            [0.12, 0.13, 0.17, 0.92],
            [0.40, 0.44, 0.52, 1.0],
        );
        panel_list.text(
            TextBlock::new("PAUSED", px + 20.0, py + 16.0)
                .with_size(22.0)
                .with_color(240, 244, 255),
        );
        let btn = Rect::new(px + 20.0, py + 50.0, pw - 40.0, 22.0);
        panel_list.rounded_rect(btn, 4.0, [0.22, 0.50, 0.85, 1.0]);
        panel_list.text(
            TextBlock::new("Resume", btn.x + 12.0, btn.y + 4.0)
                .with_size(13.0)
                .with_color(255, 255, 255),
        );
    }

    // No full-canvas image: the canvas is drawn in pages of at most
    // `PAGE_MAX` rows, split between sections, and every section and cell
    // image is cut from the one page that holds it.
    let scene = GalleryScene {
        device: &device,
        queue: &queue,
        format,
        clear: Srgb::new(theme.background),
        layers: &layers,
        backdrop: &scene_list,
        blur_rect,
        panel: &panel_list,
    };
    // Optional exact-name filter, e.g. GAMEUI_GALLERY_COMPONENT=LineChart.
    // Unset preserves the full catalogue and all existing checks.
    if let Ok(component) = std::env::var("GAMEUI_GALLERY_COMPONENT") {
        filter_gallery(&mut gallery_sections, &mut gallery_cells, &component);
    }
    let pages: Vec<GalleryPage> = page_spans(&gallery_sections)
        .into_iter()
        .map(|(top, bottom)| render_gallery_page(&mut ui, &scene, top, bottom))
        .collect();

    // Sanity: at least some pixels are not the theme clear color.
    let [cr, cg, cb, _] = wgpu_gameui::color::to_rgba8(theme.background);
    let clear = [cr, cg, cb];
    let drew = pages.iter().flat_map(|page| page.img.pixels()).any(|p| {
        let d = (p.0[0] as i32 - clear[0] as i32).abs()
            + (p.0[1] as i32 - clear[1] as i32).abs()
            + (p.0[2] as i32 - clear[2] as i32).abs();
        d > 30
    });
    assert!(
        drew,
        "no widget pixels rendered — pipeline produced an empty frame"
    );
    (pages, gallery_sections, gallery_cells)
}

/// Forge's chart cards' seeded generator (Park–Miller), so the gallery draws
/// the cards' own data.
fn seeded(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = state * 16_807 % 2_147_483_647;
        state as f64 / 2_147_483_647.0
    }
}

const DAY_MS: f64 = 86_400_000.0;

/// A share, as a whole percentage.
fn percent(v: f64) -> String {
    format!("{}%", (v * 100.0).round())
}

/// A count of tokens: `1.2M`, `40k`, `900`.
fn tokens(v: f64) -> String {
    if v >= 1e6 {
        format!("{:.1}M", v / 1e6).replace(".0M", "M")
    } else if v >= 1e3 {
        format!("{}k", (v / 1e3).round())
    } else {
        format!("{}", v.round())
    }
}

/// A day of Forge's thinking-share bars.
struct ThinkDay {
    label: String,
    long_label: String,
    current: bool,
    segments: [f64; 2],
    share: Option<f64>,
}

/// The data of Forge's `linechart.card.html`, drawn from its stream in its
/// order: a month of usage against a limit, a context sawtooth, and three
/// weeks of thinking share. Its days are local midnights; here they are
/// UTC ones.
struct UsageCard {
    x: Vec<f64>,
    weekly: Vec<Option<f64>>,
    five: Vec<Option<f64>>,
    projected: Vec<Option<f64>>,
    context: Vec<Option<f64>>,
    think: Vec<ThinkDay>,
}

fn usage_card() -> UsageCard {
    // 2026-09-08, a Tuesday.
    let day = |i: usize| 1_788_825_600_000.0 + i as f64 * DAY_MS;
    let mut rnd = seeded(11);
    let n = 30;
    let (mut weekly, mut five, mut week) = (Vec::new(), Vec::new(), 0.0);
    for i in 0..n {
        if i % 7 == 0 {
            week = 0.0;
        }
        week += 0.06 + rnd() * 0.1;
        weekly.push(Some(if i < n - 1 {
            f64::min(week, 1.04)
        } else {
            week
        }));
        let peak = if i == 18 { 0.25 } else { 0.0 };
        five.push((i != 12 && i != 13).then(|| 0.2 + rnd() * 0.7 + peak));
    }
    let last = weekly[n - 1].unwrap_or(0.0);
    let projected = (0..n + 5)
        .map(|i| match i {
            i if i < n - 1 => None,
            i if i == n - 1 => Some(last),
            i => Some(last + (i - n + 1) as f64 * 0.11),
        })
        .collect();
    weekly.extend([None; 5]);
    five.extend([None; 5]);
    let x = (0..n + 5)
        .map(|i| day(i) + if i == n - 1 { 0.55 * DAY_MS } else { 0.0 })
        .collect();

    let mut context = Vec::new();
    let mut c = 18e3;
    for _ in 0..120 {
        c += 1_500.0 + rnd() * 3_200.0 + if rnd() < 0.06 { 14e3 } else { 0.0 };
        if c > 160e3 {
            c = 26e3 + rnd() * 8e3;
        }
        context.push(Some(c));
    }

    const WEEKDAYS: [&str; 7] = [
        "Sunday",
        "Monday",
        "Tuesday",
        "Wednesday",
        "Thursday",
        "Friday",
        "Saturday",
    ];
    let think = (0..21)
        .map(|i| {
            // From Thursday 17 September.
            let (month, date) = if i < 14 {
                ("Sep", 17 + i)
            } else {
                ("Oct", i - 13)
            };
            let weekday = (4 + i) % 7;
            let out = 40e3 + rnd() * 90e3;
            let thinking = if i == 6 {
                0.0
            } else {
                out * (0.3 + rnd() * 1.6)
            };
            let k = if weekday % 6 == 0 { 0.25 } else { 1.0 };
            ThinkDay {
                label: format!("{month} {date}"),
                long_label: format!("{}, {month} {date}", WEEKDAYS[weekday]),
                current: i == 20,
                segments: [out * k, thinking * k],
                share: (i != 6).then(|| thinking / (out + thinking)),
            }
        })
        .collect();
    UsageCard {
        x,
        weekly,
        five,
        projected,
        context,
        think,
    }
}

/// The data of Forge's `linechart-states.card.html`, drawn from its stream
/// in its order: 100,000 noisy points, irregular samples over 2.6 days, 181
/// days, and a dozen bars with an outlier and a share over them.
struct StatesCard {
    dense: Vec<Option<f64>>,
    irregular_x: Vec<f64>,
    irregular: Vec<Option<f64>>,
    long_x: Vec<f64>,
    long: Vec<Option<f64>>,
    bars: Vec<[f64; 2]>,
    share: Vec<Option<f64>>,
}

fn states_card() -> StatesCard {
    let mut rnd = seeded(5);
    let mut a = 50.0;
    let dense = (0..100_000)
        .map(|_| {
            a += (rnd() - 0.5) * 3.0 + (50.0 - a) * 0.002;
            let spike = if rnd() < 0.0004 { 40.0 } else { 0.0 };
            Some(f64::max(0.0, a + spike))
        })
        .collect();
    // From 2026-10-05 07:00, every 0.3–1.5 hours, now and then 5.
    let start = 1_791_183_600_000.0;
    let (mut irregular_x, mut irregular) = (Vec::new(), Vec::new());
    let mut t = start;
    while t < start + 2.6 * DAY_MS {
        irregular_x.push(t);
        irregular.push(Some(20.0 + rnd() * 60.0));
        t += if rnd() < 0.15 { 5.0 } else { 0.3 + rnd() * 1.2 } * 3_600_000.0;
    }
    // 181 days from 2026-04-09.
    let long_x = (0..181)
        .map(|i| 1_775_692_800_000.0 + f64::from(i) * DAY_MS)
        .collect();
    let mut a = 30.0;
    let long = (0..181)
        .map(|_| {
            a = f64::max(2.0, a + (rnd() - 0.48) * 6.0);
            Some(a)
        })
        .collect();
    let bars = (0..12)
        .map(|i| {
            let t = if i == 4 { 2.2e4 } else { 2e3 + rnd() * 3e3 };
            [t * 0.6, t * 0.4]
        })
        .collect();
    let share = (0..12)
        .map(|i| (i != 8).then(|| 0.2 + rnd() * 0.6))
        .collect();
    StatesCard {
        dense,
        irregular_x,
        irregular,
        long_x,
        long,
        bars,
        share,
    }
}

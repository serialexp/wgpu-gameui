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
use wgpu_gameui::{Icon, PhosphorIcon, SpriteId};
#[cfg(feature = "phosphor-icons")]
use wgpu_gameui::{Interp, KeyRef, Keyframe, Marker, Timeline, TimelineState, Track};

mod charts;
mod chrome;
mod data;
mod dialogs;
mod engine;
mod flow;
mod forms;
mod gizmos;
mod index;
mod media;
mod overlays;
mod page;
mod settings;
mod stages;
mod surfaces;
mod typography;
mod verbs;
mod windows;

use charts::*;
use chrome::*;
use data::*;
use dialogs::*;
use engine::*;
use flow::*;
use forms::*;
use gizmos::*;
use index::*;
use media::*;
use overlays::*;
use page::*;
use settings::*;
use stages::*;
use surfaces::*;
use typography::*;
use verbs::*;
use windows::*;

/// The sample pictures the sections draw.
struct Sprites {
    duck: SpriteId,
    ball: SpriteId,
    board: SpriteId,
    suitcase: SpriteId,
}

/// Convenience: build a DrawContext for a single draw call in the gallery.
fn ctx<'a>(
    list: &'a mut DrawList,
    focus: &'a mut FocusState,
    theme: &'a Theme,
    input: &'a InputState,
) -> DrawContext<'a> {
    DrawContext::new(list, focus, theme, input, W as f32, 600.0)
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
    let sprites = Sprites {
        duck,
        ball,
        board,
        suitcase,
    };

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

        text_sections(&mut flow, list, &theme);

        verb_sections(&mut flow, list, &mut focus, &theme, &mut input);

        form_sections(&mut flow, list, &mut focus, &theme, &input);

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

        tree_sections(&mut flow, list, &mut focus, &theme, &sprites);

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

        table_sections(&mut flow, list, &mut focus, &theme, &mut input, &sprites);

        list_sections(&mut flow, list, &theme);

        engine_sections(&mut flow, list, &mut focus, &theme, &input);

        surface_sections(&mut flow, list, &mut focus, &theme, &input);

        dialog_sections(&mut flow, list, &theme, &input);

        inspector_sections(&mut flow, list, &mut focus, &theme, &input);

        strip_sections(&mut flow, list, &mut focus, &theme, &input);

        chart_sections(&mut flow, list, &theme, &input);

        message_sections(&mut flow, list, &mut focus, &theme, &input);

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

        dock_sections(&mut flow, list, &mut focus, &theme, &input);

        window_sections(&mut flow, list, &mut focus, &theme);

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

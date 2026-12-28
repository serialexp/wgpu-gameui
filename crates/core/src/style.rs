//! Typed, extensible styling: keyed style values, scoped overrides, and the
//! resolver widgets read through.
//!
//! The flat [`Theme`](crate::Theme) struct stays the source of built-in values;
//! this module adds three things on top of it:
//!
//! - [`StyleKey`] / [`StyleValue`] — a typed address space over every theme
//!   field plus a [`StyleKey::Custom`] namespace for mod-defined keys (so a
//!   custom widget can carry its own style without core changes).
//! - [`StyleOverlay`] — a caller-owned sparse set of overrides.
//! - [`StyleResolver`] — the single read path: overlay first, then theme. A
//!   scoped overlay thus recolors everything drawn under it **without cloning
//!   the theme**.

use std::collections::HashMap;

use crate::Theme;
use crate::text::TextBlock;

/// A single resolved style datum — either a color or a scalar.
///
/// Theme values are one of these two shapes (`[f32; 4]` RGBA colors or `f32`
/// sizes), so the keyed map is uniform without boxing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum StyleValue {
    /// An RGBA color.
    Color([f32; 4]),
    /// A scalar size/length.
    Scalar(f32),
}

impl StyleValue {
    /// The color, if this is a [`StyleValue::Color`].
    pub fn as_color(self) -> Option<[f32; 4]> {
        match self {
            StyleValue::Color(c) => Some(c),
            StyleValue::Scalar(_) => None,
        }
    }

    /// The scalar, if this is a [`StyleValue::Scalar`].
    pub fn as_scalar(self) -> Option<f32> {
        match self {
            StyleValue::Scalar(s) => Some(s),
            StyleValue::Color(_) => None,
        }
    }
}

/// 64-bit FNV-1a hash of `name`. Used to address [`StyleKey::Custom`] keys by
/// name without a global interner: the hash is a pure function, stable across
/// themes and runs, so `StyleKey::custom("x")` always denotes the same key.
pub(crate) const fn fnv1a64(name: &str) -> u64 {
    const OFFSET: u64 = 0xcbf2_9ce4_8422_2325;
    const PRIME: u64 = 0x0000_0100_0000_01b3;
    let bytes = name.as_bytes();
    let mut hash = OFFSET;
    let mut i = 0;
    while i < bytes.len() {
        hash ^= bytes[i] as u64;
        hash = hash.wrapping_mul(PRIME);
        i += 1;
    }
    hash
}

/// Which kind of value a built-in [`StyleKey`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum StyleShape {
    /// An RGBA colour ([`StyleValue::Color`]).
    Color,
    /// A size, duration or factor ([`StyleValue::Scalar`]).
    Scalar,
}

/// Declares [`StyleKey`] from one list that gives every key without a role
/// index its name and shape, so the enum, [`StyleKey::name`],
/// [`StyleKey::shape`] and [`StyleKey::builtin`] cannot drift apart.
macro_rules! style_keys {
    ($(
        $(#[$attr:meta])*
        $variant:ident($name:literal, $shape:ident),
    )*) => {
        /// A typed address for a style value: one variant per built-in
        /// [`Theme`] field, plus [`StyleKey::Custom`] for mod-defined keys.
        ///
        /// Colors and scalars share the enum; [`StyleResolver::color`] /
        /// [`StyleResolver::scalar`] pick the matching shape (a built-in key
        /// always resolves to its declared [`shape`](Self::shape)).
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        pub enum StyleKey {
            $($(#[$attr])* $variant,)*
            /// One step of Forge's ink ladder: the closed set of text and glyph
            /// colours (see [`Ink`]).
            Ink(Ink),
            /// One step of Forge's type scale, in pixels (see [`TextSize`]).
            TextSize(TextSize),
            /// Letter spacing for a text role, in em (see [`Tracking`]).
            Tracking(Tracking),
            /// A mod-defined key, addressed by the FNV-1a hash of its name (see
            /// [`StyleKey::custom`]). Lives in [`Theme`]'s custom map / a
            /// [`StyleOverlay`].
            Custom(u64),
        }

        impl StyleKey {
            /// Every built-in key without a role index, in declaration order.
            const PLAIN: &'static [StyleKey] = &[$(StyleKey::$variant,)*];

            /// Name and shape of a key without a role index; `None` for the
            /// indexed and custom keys.
            const fn plain_info(self) -> Option<(&'static str, StyleShape)> {
                match self {
                    $(StyleKey::$variant => Some(($name, StyleShape::$shape)),)*
                    StyleKey::Ink(_)
                    | StyleKey::TextSize(_)
                    | StyleKey::Tracking(_)
                    | StyleKey::Custom(_) => None,
                }
            }
        }
    };
}

style_keys! {
    // --- Colors ---
    /// Window/screen backdrop fill.
    Background("background", Color),
    /// Fullscreen dim drawn behind a modal, menu screen, or pause overlay —
    /// the translucent darkening layer that pushes the scene back. Read by
    /// [`draw_scrim`](crate::draw_scrim); a good value is black at ~0.5 alpha.
    Scrim("scrim", Color),
    /// Panel/container surface fill.
    Panel("panel", Color),
    /// Border stroke around panels/containers.
    PanelBorder("panel_border", Color),
    /// Button fill in its resting state.
    Button("button", Color),
    /// Button fill while hovered.
    ButtonHover("button_hover", Color),
    /// Button fill while pressed.
    ButtonPressed("button_pressed", Color),
    /// Border stroke around buttons.
    ButtonBorder("button_border", Color),
    /// Text-input field fill.
    InputBackground("input_background", Color),
    /// Border stroke around an unfocused text input.
    InputBorder("input_border", Color),
    /// Border stroke around a focused text input.
    InputFocusBorder("input_focus_border", Color),
    /// Primary body text color.
    Text("text", Color),
    /// Dimmed/secondary text color.
    TextDim("text_dim", Color),
    /// Emphasized/highlighted text color.
    TextHighlight("text_highlight", Color),
    /// Accent color for primary/active elements.
    Accent("accent", Color),
    /// Lighter accent for small marks on dark surfaces (menu ticks, radio
    /// dots).
    AccentTick("accent_tick", Color),
    /// Informational severity accent (see [`Severity`](crate::Severity)). Themeable
    /// palette entry; the severity→key mapping is the only fixed policy.
    Info("info", Color),
    /// Success / confirmation severity accent.
    Success("success", Color),
    /// Warning / caution severity accent.
    Warning("warning", Color),
    /// Failure severity accent (shared with the general error color).
    Error("error", Color),
    /// Outline color of the keyboard-focus ring.
    FocusRing("focus_ring", Color),
    /// Fill of an inactive (unselected) tab.
    TabInactive("tab_inactive", Color),
    /// Fill of the active (selected) tab.
    TabActive("tab_active", Color),
    /// Fill of a hovered tab.
    TabHover("tab_hover", Color),
    /// Border stroke around tabs.
    TabBorder("tab_border", Color),
    /// Progress-bar track (unfilled) color.
    ProgressBackground("progress_background", Color),
    /// Progress-bar fill color for normal/healthy values.
    ProgressFill("progress_fill", Color),
    /// Progress-bar fill color for low/critical values.
    ProgressFillLow("progress_fill_low", Color),
    /// Progress-bar fill color for medium values.
    ProgressFillMedium("progress_fill_medium", Color),
    // --- Scalars ---
    /// Default inner padding, in pixels.
    Padding("padding", Scalar),
    /// Default gap between stacked elements, in pixels.
    Spacing("spacing", Scalar),
    /// Default corner radius, in pixels.
    BorderRadius("border_radius", Scalar),
    /// Corner radius of a panel — a [`Panel`](crate::Panel) or
    /// [`Group`](crate::Group) card — in pixels. Forge's is a 2 px break;
    /// Overlay's panels are 6 px glass.
    PanelRadius("panel_radius", Scalar),
    /// Default border stroke width, in pixels.
    BorderWidth("border_width", Scalar),
    /// Default body text size, in pixels.
    FontSize("font_size", Scalar),
    /// Title/heading text size, in pixels.
    FontSizeTitle("font_size_title", Scalar),
    /// Default button height, in pixels.
    ButtonHeight("button_height", Scalar),
    /// Default text-input height, in pixels.
    InputHeight("input_height", Scalar),
    /// Hover/press transition duration in seconds (see
    /// [`AnimationState`](crate::AnimationState)). `0.0` disables animation
    /// (instant color switches).
    AnimationDuration("animation_duration", Scalar),
    /// Height of the menu bar strip, in pixels (26px in the Forge design).
    MenuBarHeight("menu_bar_height", Scalar),
    /// Height of one menu-item row inside a dropdown sheet, in pixels.
    MenuRowHeight("menu_row_height", Scalar),
    /// Floor for a menu column's width, in pixels.
    MenuItemMinWidth("menu_item_min_width", Scalar),
    /// Gap between a menu item's label and its accelerator hint, in pixels.
    MenuAccelGap("menu_accel_gap", Scalar),
    /// Seconds a pointer must rest on a submenu parent before it opens or replaces
    /// the currently-open child column.
    MenuHoverDelay("menu_hover_delay", Scalar),
    // --- 4a material keys (colors) ---
    /// Plinth fill beneath a raised face (see [`Theme::plinth`]).
    Plinth("plinth", Color),
    /// Raised face gradient top, idle state (see [`Theme::face_top`]).
    FaceTop("face_top", Color),
    /// Raised face gradient top, hovered.
    FaceTopHover("face_top_hover", Color),
    /// Raised face gradient top, pressed.
    FaceTopPressed("face_top_pressed", Color),
    /// Raised face gradient bottom, idle state (see [`Theme::face_bottom`]).
    FaceBottom("face_bottom", Color),
    /// Raised face gradient bottom, hovered.
    FaceBottomHover("face_bottom_hover", Color),
    /// Raised face gradient bottom, pressed.
    FaceBottomPressed("face_bottom_pressed", Color),
    /// Top-edge highlight line on a raised face, idle.
    EdgeHighlight("edge_highlight", Color),
    /// Top-edge highlight line on a raised face, hovered.
    EdgeHighlightHover("edge_highlight_hover", Color),
    /// Top-edge highlight line on a raised face, pressed.
    EdgeHighlightPressed("edge_highlight_pressed", Color),
    /// Top-edge highlight line on an accent face (idle and hovered).
    AccentEdgeHighlight("accent_edge_highlight", Color),
    /// Top-edge highlight line on a danger face (idle and hovered).
    DangerEdgeHighlight("danger_edge_highlight", Color),
    /// Inset shadow color for sunken surfaces (wells, tracks).
    InnerShadow("inner_shadow", Color),
    /// Bottom-edge light line under a sunken surface.
    EdgeShadow("edge_shadow", Color),
    /// Accent-face gradient top, idle (primary controls).
    AccentFaceTop("accent_face_top", Color),
    /// Accent-face gradient top, hovered.
    AccentFaceTopHover("accent_face_top_hover", Color),
    /// Accent-face gradient top, pressed.
    AccentFaceTopPressed("accent_face_top_pressed", Color),
    /// Accent-face gradient bottom, idle.
    AccentFaceBottom("accent_face_bottom", Color),
    /// Accent-face gradient bottom, hovered.
    AccentFaceBottomHover("accent_face_bottom_hover", Color),
    /// Accent-face gradient bottom, pressed.
    AccentFaceBottomPressed("accent_face_bottom_pressed", Color),
    /// Text/icon color on accent faces.
    OnAccent("on_accent", Color),
    /// Fill of a selected or highlighted row: the focused list's selection,
    /// an open menu title, the menu or dropdown row under the cursor.
    Selection("selection", Color),
    /// Text and glyphs on a [`StyleKey::Selection`] row. Secondary text there
    /// is [`Ink::OnSelectionSecond`].
    OnSelection("on_selection", Color),
    /// Top of a knob's face: a slider thumb, a switch's or a scrubber's knob.
    KnobTop("knob_top", Color),
    /// Bottom of a knob's face.
    KnobBottom("knob_bottom", Color),
    /// Face top of an accent control held into its well: a filter chip that
    /// is on, an accent badge.
    AccentHeldTop("accent_held_top", Color),
    /// Face bottom of a held accent control.
    AccentHeldBottom("accent_held_bottom", Color),
    /// Edge of a held accent control.
    AccentHeldEdge("accent_held_edge", Color),
    /// Text and glyphs on a held accent control.
    OnAccentHeld("on_accent_held", Color),
    /// Danger-face gradient top, idle (destructive controls).
    DangerFaceTop("danger_face_top", Color),
    /// Danger-face gradient top, hovered.
    DangerFaceTopHover("danger_face_top_hover", Color),
    /// Danger-face gradient top, pressed.
    DangerFaceTopPressed("danger_face_top_pressed", Color),
    /// Danger-face gradient bottom, idle.
    DangerFaceBottom("danger_face_bottom", Color),
    /// Danger-face gradient bottom, hovered.
    DangerFaceBottomHover("danger_face_bottom_hover", Color),
    /// Danger-face gradient bottom, pressed.
    DangerFaceBottomPressed("danger_face_bottom_pressed", Color),
    /// Text/icon color on danger faces.
    OnDanger("on_danger", Color),
    /// Latched-face gradient top (`--accent-latch-top`).
    LatchFaceTop("latch_face_top", Color),
    /// Latched-face gradient bottom (`--accent-latch-bottom`).
    LatchFaceBottom("latch_face_bottom", Color),
    /// The inset shadow of a latched face (`--accent-latch-shade`).
    LatchShade("latch_shade", Color),
    /// The light line under a latched face's top edge (`--accent-latch-hi`).
    LatchHighlight("latch_highlight", Color),
    /// Text/icon color on a latched face (`--ink-on-latch`).
    OnLatch("on_latch", Color),
    // --- 4a material keys (scalars) ---
    /// Press travel: how far a face drops when pressed, in pixels.
    Travel("travel", Scalar),
    /// Depth of the inset "sunken" shadow fading down from a well's top edge,
    /// in pixels (the design's `inset 0 2px 4px` band).
    InnerShadowDepth("inner_shadow_depth", Scalar),
    // --- Toolbar / dock / shell scalars ---
    /// Side length of one toolbar tool button, in pixels.
    ToolbarButtonSize("toolbar_button_size", Scalar),
    /// Edge padding inside the toolbar strip, in pixels.
    ToolbarPadding("toolbar_padding", Scalar),
    /// Height of a dock panel's tab header row, in pixels.
    DockTabHeight("dock_tab_height", Scalar),
    /// Width (or height, for horizontal) of the resize splitter between a dock
    /// panel and the viewport, in pixels.
    DockSplitterWidth("dock_splitter_width", Scalar),
    /// Height of a movable [`Window`](crate::Window)'s title strip, in pixels.
    WindowTitleHeight("window_title_height", Scalar),
    /// Height of the status bar strip, in pixels (`--h-statusbar`).
    StatusBarHeight("status_bar_height", Scalar),
    /// Height of a document tab, in pixels (`--h-doc-tab`).
    DocTabHeight("doc_tab_height", Scalar),
    /// Width of a [`Toggle`](crate::Toggle) switch, in pixels (`--switch-w`).
    SwitchWidth("switch_width", Scalar),
    /// Height of a [`Toggle`](crate::Toggle) switch, in pixels (`--switch-h`); its knob is 4 px smaller.
    SwitchHeight("switch_height", Scalar),
    /// Height of a [`FilterChip`](crate::FilterChip) pill, in pixels (`--h-chip`).
    ChipHeight("chip_height", Scalar),
    /// Side of a dock-header or inline ghost key, in pixels (`--key-header`).
    KeyHeaderSize("key_header_size", Scalar),
    /// Side of a status-bar toggle key, in pixels (`--key-status`).
    KeyStatusSize("key_status_size", Scalar),
    /// Thickness of a slider or scrubber track, in pixels (`--slider-track`).
    SliderTrack("slider_track", Scalar),
    /// Width of a scrollbar gutter, in pixels (`--scrollbar`).
    ScrollbarWidth("scrollbar_width", Scalar),
    /// Inner padding of a [`Panel`](crate::Panel), in pixels (`--pad-panel`).
    PanelPadding("panel_padding", Scalar),
    /// Gap between the sections of a panel, in pixels (`--gap-section`).
    SectionGap("section_gap", Scalar),
    /// Padding inside a menu or popup sheet, in pixels (`--pad-sheet`).
    SheetPadding("sheet_padding", Scalar),
    /// Width of the inspector column, in pixels (`--inspector-w`).
    InspectorWidth("inspector_width", Scalar),
    /// Width of a property row's label column, in pixels (`--inspector-label`).
    InspectorLabelWidth("inspector_label_width", Scalar),
    /// Space left and right of a tab's label, in pixels (`--tab-pad-x`).
    TabPadX("tab_pad_x", Scalar),
    /// Gap between neighbouring keys, in pixels (`--gap-keys`).
    KeyGap("key_gap", Scalar),
    /// Gap between neighbouring fields, in pixels (`--gap-fields`).
    FieldGap("field_gap", Scalar),
    /// Gap between neighbouring chips, in pixels (`--gap-chips`).
    ChipGap("chip_gap", Scalar),
    /// Gap between the cells of a grid, in pixels (`--gap-grid`).
    GridGap("grid_gap", Scalar),
    /// Horizontal padding inside a well, in pixels (`--pad-well`).
    WellPadX("well_pad_x", Scalar),
    /// Vertical padding inside a well, in pixels (`--pad-well`).
    WellPadY("well_pad_y", Scalar),
    /// Horizontal padding inside a key, in pixels (`--pad-key`).
    KeyPadX("key_pad_x", Scalar),
    /// Vertical padding inside a key, in pixels (`--pad-key`).
    KeyPadY("key_pad_y", Scalar),
    /// Corner radius of a pill (chips, tags, count bubble, switch), in pixels (`--radius-pill`). Drawers clamp it to half the shorter side.
    PillRadius("pill_radius", Scalar),
    // --- Forge roles (colors) ---
    /// Search-match highlight on a dark surface (Forge `--accent-match`).
    AccentMatch("accent_match", Color),
    /// Top of the input-prompt keycap's face (`--kbd-face`): the one light
    /// object, readable on any scene.
    KbdFaceTop("kbd_face_top", Color),
    /// Bottom of the input-prompt keycap's face (`--kbd-face`).
    KbdFaceBottom("kbd_face_bottom", Color),
    /// Ink on the input-prompt keycap (`--kbd-ink`).
    KbdInk("kbd_ink", Color),
    /// Every other row of a list, over its background (`--row-zebra`).
    RowZebra("row_zebra", Color),
    /// A hovered list row (`--row-hover`).
    RowHover("row_hover", Color),
    /// A selected row in a list that doesn't have the keyboard: a neutral
    /// held fill, so the focused list's accent selection stands out.
    RowHeld("row_held", Color),
    /// Deep sunken surface, e.g. an empty-state box (`--well-deep`).
    WellDeep("well_deep", Color),
    /// A side column set a little below its panel, e.g. a settings page
    /// list beside the page it picks, or a list editor's footer.
    SideFill("side_fill", Color),
    /// The thin rule between stacked rows, e.g. settings under a section.
    RowRule("row_rule", Color),
    /// Hard black edge around sunken boxes (`--edge-hard`).
    EdgeHard("edge_hard", Color),
    /// A healthy or running state: a status dot, a connected light (`--ok`).
    StatusOk("status_ok", Color),
    /// A state waiting on the user, as a dot or meta text (`--warn-meta`).
    WarnMeta("warn_meta", Color),
    /// Text that says what waits on the user (`--warn-soft-ink`).
    WarnSoftInk("warn_soft_ink", Color),
    /// Something new and unseen: an unread dot, a dirty tab (`--accent-dirty`).
    AccentDirty("accent_dirty", Color),
    /// A handle being dragged: a scrubbed property label, a splitter grip
    /// (`--accent-grip`).
    AccentGrip("accent_grip", Color),
    /// A linked file's glyph (`--accent-glyph`).
    AccentGlyph("accent_glyph", Color),
    /// Text of a destructive action, such as a danger menu row
    /// (`--danger-text`).
    DangerText("danger_text", Color),
    /// The X axis (`--axis-x`). Axis tints encode direction only.
    AxisX("axis_x", Color),
    /// The Y axis (`--axis-y`).
    AxisY("axis_y", Color),
    /// The Z axis (`--axis-z`).
    AxisZ("axis_z", Color),
    /// A faint accent wash: focus ring, marquee fill (`--accent-ring`).
    AccentRing("accent_ring", Color),
    /// An accent glow: a selected key's halo (`--accent-glow`).
    AccentGlow("accent_glow", Color),
    /// A soft amber wash: a selected marker (`--warn-soft`).
    WarnSoft("warn_soft", Color),
    /// Light ink on an amber wash (`--warn-banner-ink`).
    WarnBannerInk("warn_banner_ink", Color),
    /// A selected amber mark: a selected marker's flag and guide
    /// (`--warn-rule`).
    WarnRule("warn_rule", Color),
    /// The dark rule along the bottom of a section's title strip.
    SectionRule("section_rule", Color),
    /// The light line just under [`SectionRule`](Self::SectionRule), which
    /// with it makes the strip's two-line edge.
    SectionHighlight("section_highlight", Color),
    /// Text that says what is wrong: a field's validation error, a failed
    /// status (`--danger-hint`).
    DangerHint("danger_hint", Color),
    /// The top of the open page's row in a page list: a raised face lit from
    /// above (Forge `Nav`).
    NavActiveTop("nav_active_top", Color),
    /// The bottom of [`NavActiveTop`](Self::NavActiveTop)'s face.
    NavActiveBottom("nav_active_bottom", Color),
    /// The dark edge around the open page's row.
    NavActiveEdge("nav_active_edge", Color),
    /// The lit line just inside the open page's row's top edge
    /// (`--tab-active-inset`).
    NavActiveHighlight("nav_active_highlight", Color),
    /// The faint light line just outside a side column's
    /// [`PanelBorder`](Self::PanelBorder), which with it makes a carved edge.
    PanelHighlight("panel_highlight", Color),
    /// The light band an indeterminate progress bar sweeps along its track
    /// (`--accent-sweep`).
    AccentSweep("accent_sweep", Color),
    /// The amber wash behind a warning banner (`--warn-banner-bg`).
    WarnBannerBg("warn_banner_bg", Color),
    /// The red wash behind an error banner (`--danger-banner-bg`).
    DangerBannerBg("danger_banner_bg", Color),
    /// Light ink on a red wash (`--danger-banner-ink`).
    DangerBannerInk("danger_banner_ink", Color),
    /// A red mark: an error banner's leading rule (`--danger-rule`).
    DangerRule("danger_rule", Color),
    /// A chart's marks where the caller gives no colour of its own (Forge
    /// `ScatterPlot`'s default).
    ChartSeries("chart_series", Color),
    /// The wash over a row's inline action (an eye, a lock) under the pointer.
    ActionHover("action_hover", Color),
    // --- Forge roles (scalars) ---
    /// Height of one list, tree or dock-section header row, in pixels
    /// (`--h-list-row`).
    ListRowHeight("list_row_height", Scalar),
}

impl StyleKey {
    /// The axis tints in X, Y, Z order, for indexing by axis.
    pub const AXES: [StyleKey; 3] = [StyleKey::AxisX, StyleKey::AxisY, StyleKey::AxisZ];

    /// A custom key addressed by `name`. Equal names always produce the same
    /// key; distinct names (barring an astronomically unlikely 64-bit collision)
    /// produce distinct keys. No registration or global interner required.
    pub fn custom(name: &str) -> Self {
        StyleKey::Custom(fnv1a64(name))
    }

    /// The shape of value this key holds. Built-in keys have a fixed shape;
    /// `Custom` keys are shapeless (whatever value was stored), so they give
    /// `None`.
    pub const fn shape(self) -> Option<StyleShape> {
        match self {
            StyleKey::Ink(_) => Some(StyleShape::Color),
            StyleKey::TextSize(_) | StyleKey::Tracking(_) => Some(StyleShape::Scalar),
            StyleKey::Custom(_) => None,
            plain => match plain.plain_info() {
                Some((_, shape)) => Some(shape),
                None => None,
            },
        }
    }

    /// Whether this key denotes a color (vs a scalar). `Custom` keys are
    /// shapeless, so this returns `false` for them.
    pub const fn is_color(self) -> bool {
        matches!(self.shape(), Some(StyleShape::Color))
    }

    /// The key's name in a preset file: the [`Theme`] field name for a plain
    /// key (`"accent_face_top"`), `ink.<role>`, `text_size.<step>` or
    /// `tracking.<role>` for the indexed ones. A `Custom` key only keeps the
    /// hash of its name, so it reports `"custom"`.
    pub const fn name(self) -> &'static str {
        match self {
            StyleKey::Ink(role) => role.name(),
            StyleKey::TextSize(step) => step.name(),
            StyleKey::Tracking(role) => role.name(),
            StyleKey::Custom(_) => "custom",
            plain => match plain.plain_info() {
                Some((name, _)) => name,
                None => "custom",
            },
        }
    }

    /// Every built-in key: the plain keys in declaration order, then each
    /// [`Ink`] role, [`TextSize`] step and [`Tracking`] role.
    pub fn builtin() -> impl Iterator<Item = StyleKey> {
        Self::PLAIN
            .iter()
            .copied()
            .chain(Ink::ALL.into_iter().map(StyleKey::Ink))
            .chain(TextSize::ALL.into_iter().map(StyleKey::TextSize))
            .chain(Tracking::ALL.into_iter().map(StyleKey::Tracking))
    }

    /// The built-in key called `name` (see [`name`](Self::name)), if any.
    pub fn from_name(name: &str) -> Option<StyleKey> {
        Self::builtin().find(|key| key.name() == name)
    }
}

/// Forge's ink ladder: every text and glyph colour in the design is one of
/// these roles, from the brightest (`Max`) down to the empty-state glyph
/// (`Empty`). Ask for the role, never restate its colour at a call site.
/// Resolved through [`StyleKey::Ink`]; the values live in [`Theme::ink`].
///
/// [`Theme::ink`]: crate::Theme::ink
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ink {
    /// `--ink-white`.
    White,
    /// Active tab, pressed label, latched icon (`--ink-max`).
    Max,
    /// Input value, key icon hover (`--ink-value`).
    Value,
    /// Key label, row emphasis (`--ink-emph`).
    Emph,
    /// Menu and sheet items (`--ink-menu`).
    Menu,
    /// Menu titles, list and tree labels (`--ink-title`).
    Title,
    /// Panel row labels (`--ink-row`).
    Row,
    /// Table cells, ghost keys (`--ink-cell`).
    Cell,
    /// Secondary values, pressed key labels (`--ink-2`).
    Second,
    /// Idle key icons (`--ink-icon`).
    Icon,
    /// Neutral chips (`--ink-chip`).
    Chip,
    /// Dim input values, panel glyphs, section titles (`--ink-glyph`).
    Glyph,
    /// Idle tabs (`--ink-tab`).
    Tab,
    /// Tooltip shortcuts (`--ink-tip-hint`).
    TipHint,
    /// Secondary body text, idle header keys, carets (`--ink-body-2`).
    Body2,
    /// Status bar, descriptions, list glyphs (`--ink-muted`).
    Muted,
    /// Menu shortcuts (`--ink-shortcut`).
    Shortcut,
    /// Mono-caps field labels (`--ink-label`).
    Label,
    /// Panel captions and row metadata (`--ink-caption`).
    Caption,
    /// Dim metadata, units, counts (`--ink-dim`).
    Dim,
    /// Disabled labels (`--ink-disabled`).
    Disabled,
    /// Disabled glyphs and metadata (`--ink-disabled-glyph`).
    DisabledGlyph,
    /// Disabled key labels (`--ink-disabled-key`).
    DisabledKey,
    /// Empty-state glyphs (`--ink-empty`).
    Empty,
    /// The wordmark (`--ink-brand`).
    Brand,
    /// Page body text (`--ink-primary`).
    Primary,
    /// Secondary text on a selected row (Forge `--ink-on-accent-2`). The
    /// primary ink there is [`StyleKey::OnSelection`].
    OnSelectionSecond,
}

impl Ink {
    /// Every role, in ladder order (the index into [`Theme::ink`]).
    ///
    /// [`Theme::ink`]: crate::Theme::ink
    pub const ALL: [Ink; 27] = [
        Ink::White,
        Ink::Max,
        Ink::Value,
        Ink::Emph,
        Ink::Menu,
        Ink::Title,
        Ink::Row,
        Ink::Cell,
        Ink::Second,
        Ink::Icon,
        Ink::Chip,
        Ink::Glyph,
        Ink::Tab,
        Ink::TipHint,
        Ink::Body2,
        Ink::Muted,
        Ink::Shortcut,
        Ink::Label,
        Ink::Caption,
        Ink::Dim,
        Ink::Disabled,
        Ink::DisabledGlyph,
        Ink::DisabledKey,
        Ink::Empty,
        Ink::Brand,
        Ink::Primary,
        Ink::OnSelectionSecond,
    ];

    /// The role's key name in a preset file (see [`StyleKey::name`]).
    pub const fn name(self) -> &'static str {
        match self {
            Ink::White => "ink.white",
            Ink::Max => "ink.max",
            Ink::Value => "ink.value",
            Ink::Emph => "ink.emph",
            Ink::Menu => "ink.menu",
            Ink::Title => "ink.title",
            Ink::Row => "ink.row",
            Ink::Cell => "ink.cell",
            Ink::Second => "ink.second",
            Ink::Icon => "ink.icon",
            Ink::Chip => "ink.chip",
            Ink::Glyph => "ink.glyph",
            Ink::Tab => "ink.tab",
            Ink::TipHint => "ink.tip_hint",
            Ink::Body2 => "ink.body2",
            Ink::Muted => "ink.muted",
            Ink::Shortcut => "ink.shortcut",
            Ink::Label => "ink.label",
            Ink::Caption => "ink.caption",
            Ink::Dim => "ink.dim",
            Ink::Disabled => "ink.disabled",
            Ink::DisabledGlyph => "ink.disabled_glyph",
            Ink::DisabledKey => "ink.disabled_key",
            Ink::Empty => "ink.empty",
            Ink::Brand => "ink.brand",
            Ink::Primary => "ink.primary",
            Ink::OnSelectionSecond => "ink.on_selection_second",
        }
    }
}

/// Forge's type scale below body text. Body text itself is
/// [`StyleKey::FontSize`]. Resolved through [`StyleKey::TextSize`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextSize {
    /// Mono capitals: field labels, captions, badges, section titles (9px).
    Caption,
    /// Mono metadata: shortcuts, counts, readouts (10px).
    Meta,
    /// Dense row text (10.5px).
    Dense,
    /// Panel rows, tabs, tooltips, chips, key labels (11px).
    Row,
    /// Menu items, buttons, list labels: the chrome ceiling (11.5px).
    Menu,
}

impl TextSize {
    /// Every step, smallest first (the index into `Theme::text_sizes`).
    pub const ALL: [TextSize; 5] = [
        TextSize::Caption,
        TextSize::Meta,
        TextSize::Dense,
        TextSize::Row,
        TextSize::Menu,
    ];

    /// The step's key name in a preset file (see [`StyleKey::name`]).
    pub const fn name(self) -> &'static str {
        match self {
            TextSize::Caption => "text_size.caption",
            TextSize::Meta => "text_size.meta",
            TextSize::Dense => "text_size.dense",
            TextSize::Row => "text_size.row",
            TextSize::Menu => "text_size.menu",
        }
    }
}

/// Letter spacing per text role, in em (multiply by the font size for
/// pixels). Resolved through [`StyleKey::Tracking`].
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tracking {
    /// Badges (0.08em).
    Badge,
    /// Inspector property labels (0.1em).
    Prop,
    /// Field labels (0.14em).
    Caption,
    /// Panel captions and section headers (0.16em).
    Section,
    /// Wordmark and page headings (0.18em).
    Brand,
}

impl Tracking {
    /// Every role (the index into `Theme::tracking`).
    pub const ALL: [Tracking; 5] = [
        Tracking::Badge,
        Tracking::Prop,
        Tracking::Caption,
        Tracking::Section,
        Tracking::Brand,
    ];

    /// The role's key name in a preset file (see [`StyleKey::name`]).
    pub const fn name(self) -> &'static str {
        match self {
            Tracking::Badge => "tracking.badge",
            Tracking::Prop => "tracking.prop",
            Tracking::Caption => "tracking.caption",
            Tracking::Section => "tracking.section",
            Tracking::Brand => "tracking.brand",
        }
    }
}

/// A caller-owned sparse set of style overrides layered over a [`Theme`].
///
/// Build one, [`set`](Self::set) the keys you want to override, then hand it to
/// a widget via [`DrawContext::with_style`](crate::DrawContext::with_style) (or
/// a [`StyleResolver`]). Anything resolved finds the overlay value first and the
/// theme otherwise — so a single overlay can recolor a subtree without touching
/// or cloning the theme.
///
/// Backed by a `Vec` rather than a `HashMap`: override sets are tiny (a handful
/// of keys), so a linear scan is faster and allocation-lighter than hashing.
#[derive(Clone, Debug, Default)]
pub struct StyleOverlay {
    entries: Vec<(StyleKey, StyleValue)>,
    /// Per-role text styles (see [`StyleOverlay::set_text_style`]).
    pub(crate) typography: Vec<(crate::TextRole, crate::TextStyle)>,
    menu_bar: Option<crate::MenuBarChrome>,
    menu_sheet: Option<crate::MenuSheetChrome>,
    toolbar: Option<crate::ToolbarChrome>,
    dock: Option<crate::DockChrome>,
    dock_section: Option<crate::DockSectionChrome>,
    group_list: Option<crate::GroupListChrome>,
    timeline: Option<crate::TimelineChrome>,
    span_tabs: Option<crate::SpanTabsChrome>,
    asset_grid: Option<crate::AssetGridChrome>,
    count_bubble: Option<crate::CountBubbleChrome>,
    viewport_marks: Option<crate::ViewportMarksChrome>,
    scrollbar: Option<crate::ScrollbarChrome>,
    splitter: Option<crate::SplitterChrome>,
    status_bar: Option<crate::StatusBarChrome>,
    dropdown: Option<crate::FloatingSurfaceChrome>,
    popover: Option<crate::FloatingSurfaceChrome>,
    tooltip: Option<crate::FloatingSurfaceChrome>,
    toast: Option<crate::FloatingSurfaceChrome>,
    curve_key: Option<crate::FloatingSurfaceChrome>,
    hud: Option<crate::FloatingSurfaceChrome>,
    sheet: Option<crate::SheetChrome>,
    inspector: Option<crate::InspectorChrome>,
    window: Option<crate::WindowChrome>,
    title_bar: Option<crate::TitleBarChrome>,
}

impl StyleOverlay {
    /// An empty overlay (resolves to the theme for every key).
    pub fn new() -> Self {
        Self::default()
    }

    /// Override `key` with `value`. Replaces any existing entry for `key`.
    /// Returns `&mut self` for chaining.
    pub fn set(&mut self, key: StyleKey, value: StyleValue) -> &mut Self {
        if let Some(slot) = self.entries.iter_mut().find(|(k, _)| *k == key) {
            slot.1 = value;
        } else {
            self.entries.push((key, value));
        }
        self
    }

    /// Convenience for `set(key, StyleValue::Color(c))`.
    pub fn set_color(&mut self, key: StyleKey, c: [f32; 4]) -> &mut Self {
        self.set(key, StyleValue::Color(c))
    }

    /// Convenience for `set(key, StyleValue::Scalar(s))`.
    pub fn set_scalar(&mut self, key: StyleKey, s: f32) -> &mut Self {
        self.set(key, StyleValue::Scalar(s))
    }

    /// The overridden value for `key`, if any.
    pub fn get(&self, key: StyleKey) -> Option<StyleValue> {
        self.entries
            .iter()
            .find(|(k, _)| *k == key)
            .map(|(_, v)| *v)
    }

    /// Override menu-bar chrome.
    pub fn set_menu_bar(&mut self, value: crate::MenuBarChrome) -> &mut Self {
        self.menu_bar = Some(value);
        self
    }
    /// Return the menu-bar override.
    pub fn menu_bar(&self) -> Option<crate::MenuBarChrome> {
        self.menu_bar
    }
    /// Override menu-sheet chrome.
    pub fn set_menu_sheet(&mut self, value: crate::MenuSheetChrome) -> &mut Self {
        self.menu_sheet = Some(value);
        self
    }
    /// Return the menu-sheet override.
    pub fn menu_sheet(&self) -> Option<crate::MenuSheetChrome> {
        self.menu_sheet
    }
    /// Override toolbar chrome.
    pub fn set_toolbar(&mut self, value: crate::ToolbarChrome) -> &mut Self {
        self.toolbar = Some(value);
        self
    }
    /// Return the toolbar override.
    pub fn toolbar(&self) -> Option<crate::ToolbarChrome> {
        self.toolbar
    }
    /// Override dock-panel chrome.
    pub fn set_dock(&mut self, value: crate::DockChrome) -> &mut Self {
        self.dock = Some(value);
        self
    }
    /// Return the dock-panel override.
    pub fn dock(&self) -> Option<crate::DockChrome> {
        self.dock
    }
    /// Override dock-section chrome.
    pub fn set_dock_section(&mut self, value: crate::DockSectionChrome) -> &mut Self {
        self.dock_section = Some(value);
        self
    }
    /// Return the dock-section override.
    pub fn dock_section(&self) -> Option<crate::DockSectionChrome> {
        self.dock_section
    }
    /// Override grouped-list chrome.
    pub fn set_group_list(&mut self, value: crate::GroupListChrome) -> &mut Self {
        self.group_list = Some(value);
        self
    }
    /// Return the grouped-list override.
    pub fn group_list(&self) -> Option<crate::GroupListChrome> {
        self.group_list
    }
    /// Override timeline chrome.
    pub fn set_timeline(&mut self, value: crate::TimelineChrome) -> &mut Self {
        self.timeline = Some(value);
        self
    }
    /// Return the timeline override.
    pub fn timeline(&self) -> Option<crate::TimelineChrome> {
        self.timeline
    }
    /// Override span-tab strip chrome.
    pub fn set_span_tabs(&mut self, value: crate::SpanTabsChrome) -> &mut Self {
        self.span_tabs = Some(value);
        self
    }
    /// Return the span-tab strip override.
    pub fn span_tabs(&self) -> Option<crate::SpanTabsChrome> {
        self.span_tabs
    }
    /// Override asset-grid plate chrome.
    pub fn set_asset_grid(&mut self, value: crate::AssetGridChrome) -> &mut Self {
        self.asset_grid = Some(value);
        self
    }
    /// Return the asset-grid plate override.
    pub fn asset_grid(&self) -> Option<crate::AssetGridChrome> {
        self.asset_grid
    }
    /// Override notification-count chrome.
    pub fn set_count_bubble(&mut self, value: crate::CountBubbleChrome) -> &mut Self {
        self.count_bubble = Some(value);
        self
    }
    /// Return the notification-count override.
    pub fn count_bubble(&self) -> Option<crate::CountBubbleChrome> {
        self.count_bubble
    }
    /// Override viewport-mark chrome.
    pub fn set_viewport_marks(&mut self, value: crate::ViewportMarksChrome) -> &mut Self {
        self.viewport_marks = Some(value);
        self
    }
    /// Return the viewport-mark override.
    pub fn viewport_marks(&self) -> Option<crate::ViewportMarksChrome> {
        self.viewport_marks
    }
    /// Override scrollbar chrome.
    pub fn set_scrollbar(&mut self, value: crate::ScrollbarChrome) -> &mut Self {
        self.scrollbar = Some(value);
        self
    }
    /// Return the scrollbar override.
    pub fn scrollbar(&self) -> Option<crate::ScrollbarChrome> {
        self.scrollbar
    }
    /// Override splitter chrome.
    pub fn set_splitter(&mut self, value: crate::SplitterChrome) -> &mut Self {
        self.splitter = Some(value);
        self
    }
    /// Return the splitter override.
    pub fn splitter(&self) -> Option<crate::SplitterChrome> {
        self.splitter
    }
    /// Override status-bar chrome.
    pub fn set_status_bar(&mut self, value: crate::StatusBarChrome) -> &mut Self {
        self.status_bar = Some(value);
        self
    }
    /// Return the status-bar override.
    pub fn status_bar(&self) -> Option<crate::StatusBarChrome> {
        self.status_bar
    }
    /// Override dropdown chrome.
    pub fn set_dropdown(&mut self, value: crate::FloatingSurfaceChrome) -> &mut Self {
        self.dropdown = Some(value);
        self
    }
    /// Return the dropdown override.
    pub fn dropdown(&self) -> Option<crate::FloatingSurfaceChrome> {
        self.dropdown
    }
    /// Override popover chrome.
    pub fn set_popover(&mut self, value: crate::FloatingSurfaceChrome) -> &mut Self {
        self.popover = Some(value);
        self
    }
    /// Return the popover override.
    pub fn popover(&self) -> Option<crate::FloatingSurfaceChrome> {
        self.popover
    }
    /// Override tooltip chrome.
    pub fn set_tooltip(&mut self, value: crate::FloatingSurfaceChrome) -> &mut Self {
        self.tooltip = Some(value);
        self
    }
    /// Return the tooltip override.
    pub fn tooltip(&self) -> Option<crate::FloatingSurfaceChrome> {
        self.tooltip
    }
    /// Override toast chrome.
    pub fn set_toast(&mut self, value: crate::FloatingSurfaceChrome) -> &mut Self {
        self.toast = Some(value);
        self
    }
    /// Return the toast override.
    pub fn toast(&self) -> Option<crate::FloatingSurfaceChrome> {
        self.toast
    }
    /// Override curve-editor key chrome.
    pub fn set_curve_key(&mut self, value: crate::FloatingSurfaceChrome) -> &mut Self {
        self.curve_key = Some(value);
        self
    }
    /// Override HUD glass chrome.
    pub fn set_hud(&mut self, value: crate::FloatingSurfaceChrome) -> &mut Self {
        self.hud = Some(value);
        self
    }
    /// Return the HUD glass override.
    pub fn hud(&self) -> Option<crate::FloatingSurfaceChrome> {
        self.hud
    }
    /// Return the curve-editor key override.
    pub fn curve_key(&self) -> Option<crate::FloatingSurfaceChrome> {
        self.curve_key
    }
    /// Override dialog-sheet chrome.
    pub fn set_sheet(&mut self, value: crate::SheetChrome) -> &mut Self {
        self.sheet = Some(value);
        self
    }
    /// Return the dialog-sheet override.
    pub fn sheet(&self) -> Option<crate::SheetChrome> {
        self.sheet
    }
    /// Override property-inspector chrome.
    pub fn set_inspector(&mut self, value: crate::InspectorChrome) -> &mut Self {
        self.inspector = Some(value);
        self
    }
    /// Return the property-inspector override.
    pub fn inspector(&self) -> Option<crate::InspectorChrome> {
        self.inspector
    }
    /// Override movable-window chrome.
    pub fn set_window(&mut self, value: crate::WindowChrome) -> &mut Self {
        self.window = Some(value);
        self
    }
    /// Return the movable-window override.
    pub fn window(&self) -> Option<crate::WindowChrome> {
        self.window
    }
    /// Override OS title-strip chrome.
    pub fn set_title_bar(&mut self, value: crate::TitleBarChrome) -> &mut Self {
        self.title_bar = Some(value);
        self
    }
    /// Return the OS title-strip override.
    pub fn title_bar(&self) -> Option<crate::TitleBarChrome> {
        self.title_bar
    }

    /// Whether the overlay has no scalar, color, or component overrides.
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
            && self.typography.is_empty()
            && self.menu_bar.is_none()
            && self.menu_sheet.is_none()
            && self.toolbar.is_none()
            && self.dock.is_none()
            && self.dock_section.is_none()
            && self.group_list.is_none()
            && self.timeline.is_none()
            && self.span_tabs.is_none()
            && self.asset_grid.is_none()
            && self.count_bubble.is_none()
            && self.viewport_marks.is_none()
            && self.scrollbar.is_none()
            && self.splitter.is_none()
            && self.status_bar.is_none()
            && self.dropdown.is_none()
            && self.popover.is_none()
            && self.tooltip.is_none()
            && self.toast.is_none()
            && self.curve_key.is_none()
            && self.hud.is_none()
            && self.sheet.is_none()
            && self.inspector.is_none()
            && self.window.is_none()
            && self.title_bar.is_none()
    }

    /// Drop all scalar, color, and typed component overrides while retaining
    /// the scalar/color entry allocation for reuse.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.typography.clear();
        self.menu_bar = None;
        self.menu_sheet = None;
        self.toolbar = None;
        self.dock = None;
        self.dock_section = None;
        self.group_list = None;
        self.timeline = None;
        self.span_tabs = None;
        self.asset_grid = None;
        self.count_bubble = None;
        self.viewport_marks = None;
        self.scrollbar = None;
        self.splitter = None;
        self.status_bar = None;
        self.dropdown = None;
        self.popover = None;
        self.tooltip = None;
        self.toast = None;
        self.curve_key = None;
        self.hud = None;
        self.sheet = None;
        self.inspector = None;
        self.window = None;
        self.title_bar = None;
    }
}

/// The single style read path: an optional [`StyleOverlay`] layered over a
/// [`Theme`]. Borrows both; holds no state and is cheap to construct on demand.
///
/// Resolution precedence is **overlay → theme**. Built-in keys always resolve
/// (the theme has a value for each); `Custom` keys resolve only if set on the
/// overlay or registered on the theme, so read those with [`color_or`](Self::color_or)
/// / [`scalar_or`](Self::scalar_or).
#[derive(Clone, Copy)]
pub struct StyleResolver<'a> {
    theme: &'a Theme,
    overlay: Option<&'a StyleOverlay>,
}

impl<'a> StyleResolver<'a> {
    /// A resolver over `theme` with no overrides.
    pub fn new(theme: &'a Theme) -> Self {
        Self {
            theme,
            overlay: None,
        }
    }

    /// A resolver over `theme` with `overlay` taking precedence.
    pub fn with_overlay(theme: &'a Theme, overlay: &'a StyleOverlay) -> Self {
        Self {
            theme,
            overlay: Some(overlay),
        }
    }

    /// A resolver over `theme` with an optional overlay (convenience for call
    /// sites that hold an `Option<&StyleOverlay>`).
    pub fn with_overlay_opt(theme: &'a Theme, overlay: Option<&'a StyleOverlay>) -> Self {
        Self { theme, overlay }
    }

    /// The theme this resolver reads from (for non-style fields like `font`).
    pub fn theme(&self) -> &'a Theme {
        self.theme
    }

    /// The overlay layered over the theme, if any.
    pub(crate) fn overlay(&self) -> Option<&'a StyleOverlay> {
        self.overlay
    }

    /// Resolve `key` to its value: overlay first, then theme. `None` only for a
    /// `Custom` key that's set in neither.
    pub fn get(&self, key: StyleKey) -> Option<StyleValue> {
        if let Some(v) = self.overlay.and_then(|o| o.get(key)) {
            return Some(v);
        }
        self.theme.get(key)
    }

    /// Resolve a color key. Built-in color keys always resolve; a missing/
    /// mismatched value falls back to opaque magenta as a loud "unset" sentinel
    /// (only reachable by misusing a `Custom`/scalar key here — use
    /// [`color_or`](Self::color_or) for those).
    pub fn color(&self, key: StyleKey) -> [f32; 4] {
        self.color_or(key, [1.0, 0.0, 1.0, 1.0])
    }

    /// Resolve a color key, falling back to `default` when unset or non-color.
    pub fn color_or(&self, key: StyleKey, default: [f32; 4]) -> [f32; 4] {
        self.get(key)
            .and_then(StyleValue::as_color)
            .unwrap_or(default)
    }

    /// Resolve a scalar key. Built-in scalar keys always resolve; otherwise `0.0`
    /// (use [`scalar_or`](Self::scalar_or) for `Custom` keys).
    pub fn scalar(&self, key: StyleKey) -> f32 {
        self.scalar_or(key, 0.0)
    }

    /// Resolve a scalar key, falling back to `default` when unset or non-scalar.
    pub fn scalar_or(&self, key: StyleKey, default: f32) -> f32 {
        self.get(key)
            .and_then(StyleValue::as_scalar)
            .unwrap_or(default)
    }

    /// Resolve menu-bar chrome in O(1).
    pub fn menu_bar(&self) -> crate::MenuBarChrome {
        self.overlay
            .and_then(StyleOverlay::menu_bar)
            .unwrap_or(self.theme.chrome.menu_bar)
    }
    /// Resolve menu-sheet chrome in O(1).
    pub fn menu_sheet(&self) -> crate::MenuSheetChrome {
        self.overlay
            .and_then(StyleOverlay::menu_sheet)
            .unwrap_or(self.theme.chrome.menu_sheet)
    }
    /// Resolve toolbar chrome in O(1).
    pub fn toolbar(&self) -> crate::ToolbarChrome {
        self.overlay
            .and_then(StyleOverlay::toolbar)
            .unwrap_or(self.theme.chrome.toolbar)
    }
    /// Resolve dock-panel chrome in O(1).
    pub fn dock(&self) -> crate::DockChrome {
        self.overlay
            .and_then(StyleOverlay::dock)
            .unwrap_or(self.theme.chrome.dock)
    }
    /// Resolve dock-section chrome in O(1).
    pub fn dock_section(&self) -> crate::DockSectionChrome {
        self.overlay
            .and_then(StyleOverlay::dock_section)
            .unwrap_or(self.theme.chrome.dock_section)
    }
    /// Resolve grouped-list chrome in O(1).
    pub fn group_list(&self) -> crate::GroupListChrome {
        self.overlay
            .and_then(StyleOverlay::group_list)
            .unwrap_or(self.theme.chrome.group_list)
    }
    /// Resolve timeline chrome in O(1).
    pub fn timeline(&self) -> crate::TimelineChrome {
        self.overlay
            .and_then(StyleOverlay::timeline)
            .unwrap_or(self.theme.chrome.timeline)
    }
    /// Resolve span-tab strip chrome in O(1).
    pub fn span_tabs(&self) -> crate::SpanTabsChrome {
        self.overlay
            .and_then(StyleOverlay::span_tabs)
            .unwrap_or(self.theme.chrome.span_tabs)
    }
    /// Resolve asset-grid plate chrome in O(1).
    pub fn asset_grid(&self) -> crate::AssetGridChrome {
        self.overlay
            .and_then(StyleOverlay::asset_grid)
            .unwrap_or(self.theme.chrome.asset_grid)
    }
    /// Resolve notification-count chrome in O(1).
    pub fn count_bubble(&self) -> crate::CountBubbleChrome {
        self.overlay
            .and_then(StyleOverlay::count_bubble)
            .unwrap_or(self.theme.chrome.count_bubble)
    }
    /// Resolve viewport-mark chrome in O(1).
    pub fn viewport_marks(&self) -> crate::ViewportMarksChrome {
        self.overlay
            .and_then(StyleOverlay::viewport_marks)
            .unwrap_or(self.theme.chrome.viewport_marks)
    }
    /// Resolve scrollbar chrome in O(1).
    pub fn scrollbar(&self) -> crate::ScrollbarChrome {
        self.overlay
            .and_then(StyleOverlay::scrollbar)
            .unwrap_or(self.theme.chrome.scrollbar)
    }
    /// Resolve splitter chrome in O(1).
    pub fn splitter(&self) -> crate::SplitterChrome {
        self.overlay
            .and_then(StyleOverlay::splitter)
            .unwrap_or(self.theme.chrome.splitter)
    }
    /// Resolve status-bar chrome in O(1).
    pub fn status_bar(&self) -> crate::StatusBarChrome {
        self.overlay
            .and_then(StyleOverlay::status_bar)
            .unwrap_or(self.theme.chrome.status_bar)
    }
    /// Resolve dropdown chrome in O(1).
    pub fn dropdown(&self) -> crate::FloatingSurfaceChrome {
        self.overlay
            .and_then(StyleOverlay::dropdown)
            .unwrap_or(self.theme.chrome.dropdown)
    }
    /// Resolve popover chrome in O(1).
    pub fn popover(&self) -> crate::FloatingSurfaceChrome {
        self.overlay
            .and_then(StyleOverlay::popover)
            .unwrap_or(self.theme.chrome.popover)
    }
    /// Resolve tooltip chrome in O(1).
    pub fn tooltip(&self) -> crate::FloatingSurfaceChrome {
        self.overlay
            .and_then(StyleOverlay::tooltip)
            .unwrap_or(self.theme.chrome.tooltip)
    }
    /// Resolve toast chrome in O(1).
    pub fn toast(&self) -> crate::FloatingSurfaceChrome {
        self.overlay
            .and_then(StyleOverlay::toast)
            .unwrap_or(self.theme.chrome.toast)
    }
    /// Resolve curve-editor key chrome in O(1).
    pub fn curve_key(&self) -> crate::FloatingSurfaceChrome {
        self.overlay
            .and_then(StyleOverlay::curve_key)
            .unwrap_or(self.theme.chrome.curve_key)
    }
    /// Resolve HUD glass chrome in O(1).
    pub fn hud(&self) -> crate::FloatingSurfaceChrome {
        self.overlay
            .and_then(StyleOverlay::hud)
            .unwrap_or(self.theme.chrome.hud)
    }
    /// Resolve dialog-sheet chrome in O(1).
    pub fn sheet(&self) -> crate::SheetChrome {
        self.overlay
            .and_then(StyleOverlay::sheet)
            .unwrap_or(self.theme.chrome.sheet)
    }
    /// Resolve property-inspector chrome in O(1).
    pub fn inspector(&self) -> crate::InspectorChrome {
        self.overlay
            .and_then(StyleOverlay::inspector)
            .unwrap_or(self.theme.chrome.inspector)
    }
    /// Resolve movable-window chrome in O(1).
    pub fn window(&self) -> crate::WindowChrome {
        self.overlay
            .and_then(StyleOverlay::window)
            .unwrap_or(self.theme.chrome.window)
    }
    /// Resolve OS title-strip chrome in O(1).
    pub fn title_bar(&self) -> crate::TitleBarChrome {
        self.overlay
            .and_then(StyleOverlay::title_bar)
            .unwrap_or(self.theme.chrome.title_bar)
    }

    /// A body [`TextBlock`] styled through the resolver: [`FontSize`](StyleKey::FontSize)
    /// size, [`Text`](StyleKey::Text) color, and the theme font. The overlay-aware
    /// counterpart of [`Theme::text`](crate::Theme::text).
    pub fn text_block(&self, content: impl Into<crate::TextContent>, x: f32, y: f32) -> TextBlock {
        let c = self.color(StyleKey::Text);
        TextBlock::new(content, x, y)
            .with_size(self.scalar(StyleKey::FontSize))
            .with_color_f32(c)
            .with_font_opt(self.theme.font.clone())
    }

    /// The colour of an ink-ladder role.
    pub fn ink(&self, role: Ink) -> [f32; 4] {
        self.color(StyleKey::Ink(role))
    }

    /// A step of the type scale, in pixels.
    pub fn text_size(&self, step: TextSize) -> f32 {
        self.scalar(StyleKey::TextSize(step))
    }

    /// A sans [`TextBlock`] at a type-scale `step` in an ink `role`, in the
    /// theme font.
    pub fn sans_block(
        &self,
        content: impl Into<crate::TextContent>,
        x: f32,
        y: f32,
        step: TextSize,
        role: Ink,
    ) -> TextBlock {
        TextBlock::new(content, x, y)
            .with_size(self.text_size(step))
            .with_color_f32(self.ink(role))
            .with_font_opt(self.theme.font.clone())
    }

    /// A mono [`TextBlock`] at a type-scale `step` in an ink `role`, in the
    /// theme's [`mono_font`](crate::Theme::mono_font): counts, metadata,
    /// readouts.
    pub fn mono_block(
        &self,
        content: impl Into<crate::TextContent>,
        x: f32,
        y: f32,
        step: TextSize,
        role: Ink,
    ) -> TextBlock {
        TextBlock::new(content, x, y)
            .with_size(self.text_size(step))
            .with_color_f32(self.ink(role))
            .with_font_opt(self.theme.mono_font.clone())
    }

    /// The single-line width of `text` as [`mono_block`](Self::mono_block)
    /// draws it at `step`. No allocation.
    pub fn mono_width(&self, list: &mut crate::DrawList, text: &str, step: TextSize) -> f32 {
        list.measure_text_with_font(
            text,
            self.text_size(step),
            None,
            self.theme.mono_font.as_ref(),
        )
        .0
    }

    /// The single-line width of `text` as [`sans_block`](Self::sans_block)
    /// draws it at `step`. No allocation.
    pub fn sans_width(&self, list: &mut crate::DrawList, text: &str, step: TextSize) -> f32 {
        list.measure_text_with_font(text, self.text_size(step), None, self.theme.font.as_ref())
            .0
    }

    /// A mono-capitals caption: `content` upper-cased, at the caption size,
    /// letter-spaced by `tracking`, in an ink `role`. Section titles, field
    /// labels, badges.
    pub fn caption_block(
        &self,
        content: &str,
        x: f32,
        y: f32,
        tracking: Tracking,
        role: Ink,
    ) -> TextBlock {
        let size = self.text_size(TextSize::Caption);
        self.mono_block(content.to_uppercase(), x, y, TextSize::Caption, role)
            .with_letter_spacing(size * self.scalar(StyleKey::Tracking(tracking)))
    }

    /// A title [`TextBlock`] styled through the resolver: [`FontSizeTitle`](StyleKey::FontSizeTitle)
    /// size, [`Text`](StyleKey::Text) color, and the theme font. The overlay-aware
    /// counterpart of [`Theme::title`](crate::Theme::title).
    pub fn title_block(&self, content: impl Into<crate::TextContent>, x: f32, y: f32) -> TextBlock {
        let c = self.color(StyleKey::Text);
        TextBlock::new(content, x, y)
            .with_size(self.scalar(StyleKey::FontSizeTitle))
            .with_color_f32(c)
            .with_font_opt(self.theme.font.clone())
    }
}

/// Internal helper for [`Theme`]'s custom map type (kept here so the key/value
/// types live together).
pub(crate) type CustomStyles = HashMap<u64, StyleValue>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn style_value_accessors() {
        assert_eq!(
            StyleValue::Color([1.0, 2.0, 3.0, 4.0]).as_color(),
            Some([1.0, 2.0, 3.0, 4.0])
        );
        assert_eq!(StyleValue::Color([1.0, 2.0, 3.0, 4.0]).as_scalar(), None);
        assert_eq!(StyleValue::Scalar(7.0).as_scalar(), Some(7.0));
        assert_eq!(StyleValue::Scalar(7.0).as_color(), None);
    }

    #[test]
    fn custom_key_is_stable_and_name_sensitive() {
        assert_eq!(StyleKey::custom("widget.bg"), StyleKey::custom("widget.bg"));
        assert_ne!(StyleKey::custom("widget.bg"), StyleKey::custom("widget.fg"));
        // Built-in keys are not colored-coded as custom.
        assert!(StyleKey::Accent.is_color());
        assert!(!StyleKey::Padding.is_color());
    }

    #[test]
    fn builtin_key_names_are_unique_and_resolve_back() {
        let mut seen = std::collections::HashSet::new();
        for key in StyleKey::builtin() {
            assert!(seen.insert(key.name()), "duplicate name {}", key.name());
            assert_eq!(StyleKey::from_name(key.name()), Some(key));
        }
        assert_eq!(seen.len(), StyleKey::PLAIN.len() + 27 + 5 + 5);
        assert_eq!(StyleKey::from_name("custom"), None);
        assert_eq!(StyleKey::from_name("no_such_key"), None);
    }

    #[test]
    fn plain_key_names_are_the_snake_case_variant_names() {
        // The names are the `Theme` field names, which follow the variants.
        for &key in StyleKey::PLAIN {
            let mut snake = String::new();
            for (i, c) in format!("{key:?}").chars().enumerate() {
                if c.is_ascii_uppercase() && i > 0 {
                    snake.push('_');
                }
                snake.push(c.to_ascii_lowercase());
            }
            assert_eq!(key.name(), snake);
        }
    }

    #[test]
    fn overlay_set_get_and_replace() {
        let mut o = StyleOverlay::new();
        assert!(o.is_empty());
        o.set_color(StyleKey::Button, [0.1, 0.2, 0.3, 1.0]);
        assert_eq!(
            o.get(StyleKey::Button),
            Some(StyleValue::Color([0.1, 0.2, 0.3, 1.0]))
        );
        // Replace, not duplicate.
        o.set_color(StyleKey::Button, [0.9, 0.9, 0.9, 1.0]);
        assert_eq!(o.entries.len(), 1);
        assert_eq!(
            o.get(StyleKey::Button),
            Some(StyleValue::Color([0.9, 0.9, 0.9, 1.0]))
        );
        o.clear();
        assert!(o.is_empty());
    }

    #[test]
    fn resolver_precedence_overlay_then_theme() {
        let theme = Theme::default();
        // No overlay: built-in resolves to the theme field.
        let r = StyleResolver::new(&theme);
        assert_eq!(r.color(StyleKey::Accent), theme.accent);
        assert_eq!(r.scalar(StyleKey::Padding), theme.padding);

        // With overlay: the override wins, other keys still come from the theme.
        let mut o = StyleOverlay::new();
        o.set_color(StyleKey::Accent, [0.0, 0.0, 0.0, 1.0]);
        let r = StyleResolver::with_overlay(&theme, &o);
        assert_eq!(r.color(StyleKey::Accent), [0.0, 0.0, 0.0, 1.0]);
        assert_eq!(r.color(StyleKey::Button), theme.button);
    }

    #[test]
    fn resolver_custom_key_uses_default_when_unset() {
        let theme = Theme::default();
        let r = StyleResolver::new(&theme);
        let key = StyleKey::custom("missing");
        assert_eq!(r.color_or(key, [0.5, 0.5, 0.5, 1.0]), [0.5, 0.5, 0.5, 1.0]);
        assert_eq!(r.scalar_or(key, 3.0), 3.0);
    }

    #[test]
    fn typed_component_override_resolves_and_clear_covers_it() {
        let theme = Theme::default();
        let mut override_value = theme.chrome.splitter;
        override_value.grip_idle = [0.1, 0.2, 0.3, 0.4];
        let mut overlay = StyleOverlay::new();
        overlay.set_splitter(override_value);

        assert!(!overlay.is_empty());
        assert_eq!(
            StyleResolver::with_overlay(&theme, &overlay)
                .splitter()
                .grip_idle,
            [0.1, 0.2, 0.3, 0.4]
        );
        assert_eq!(StyleResolver::new(&theme).splitter(), theme.chrome.splitter);

        overlay.clear();
        assert!(overlay.is_empty());
        assert_eq!(overlay.splitter(), None);

        let mut window = theme.chrome.window;
        window.grip_colors[0] = [0.4, 0.3, 0.2, 1.0];
        overlay.set_window(window);
        assert!(!overlay.is_empty());
        assert_eq!(
            StyleResolver::with_overlay(&theme, &overlay).window(),
            window
        );
        assert_eq!(StyleResolver::new(&theme).window(), theme.chrome.window);
        overlay.clear();
        assert_eq!(overlay.window(), None);

        let mut title_bar = theme.chrome.title_bar;
        title_bar.focus_line_off = [0.4, 0.3, 0.2, 1.0];
        overlay.set_title_bar(title_bar);
        assert!(!overlay.is_empty());
        assert_eq!(
            StyleResolver::with_overlay(&theme, &overlay).title_bar(),
            title_bar
        );
        assert_eq!(
            StyleResolver::new(&theme).title_bar(),
            theme.chrome.title_bar
        );
        overlay.clear();
        assert_eq!(overlay.title_bar(), None);

        let mut section = theme.chrome.dock_section;
        section.top_rule.color = [0.4, 0.3, 0.2, 1.0];
        overlay.set_dock_section(section);
        assert!(!overlay.is_empty());
        assert_eq!(
            StyleResolver::with_overlay(&theme, &overlay).dock_section(),
            section
        );
        assert_eq!(
            StyleResolver::new(&theme).dock_section(),
            theme.chrome.dock_section
        );
        overlay.clear();
        assert_eq!(overlay.dock_section(), None);

        let mut scrollbar = theme.chrome.scrollbar;
        scrollbar.thumb[1].border_color = [0.4, 0.3, 0.2, 1.0];
        overlay.set_scrollbar(scrollbar);
        assert!(!overlay.is_empty());
        assert_eq!(
            StyleResolver::with_overlay(&theme, &overlay).scrollbar(),
            scrollbar
        );
        assert_eq!(
            StyleResolver::new(&theme).scrollbar(),
            theme.chrome.scrollbar
        );
        overlay.clear();
        assert_eq!(overlay.scrollbar(), None);
    }

    #[test]
    fn overlay_component_reaches_surface_painter() {
        use crate::{CornerRadii, DrawList, SurfacePainter, layout::Rect};

        let theme = Theme::default();
        let mut menu = theme.chrome.menu_bar;
        menu.surface.background = crate::Background::Solid([0.7, 0.6, 0.5, 1.0]);
        let mut overlay = StyleOverlay::new();
        overlay.set_menu_bar(menu);
        let resolved = StyleResolver::with_overlay(&theme, &overlay).menu_bar();
        let mut list = DrawList::new();
        let rect = Rect::new(0.0, 0.0, 40.0, 20.0);
        let mut painter = SurfacePainter::new(
            &mut list,
            rect,
            rect.inset(1.0),
            CornerRadii::default(),
            resolved.surface,
            &resolved.shadows,
            &resolved.lines,
        );
        painter.paint_pre_content();
        painter.paint_post_content();

        assert_eq!(list.chrome_instance(0).unwrap().bg, [0.7, 0.6, 0.5, 1.0]);
    }
}

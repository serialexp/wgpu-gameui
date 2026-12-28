//! Fixed-size values for composable surface backgrounds, borders, and edge lines.

use crate::DrawList;
use crate::color::{HUE_ACCENT, HUE_DANGER};
use crate::layout::Rect;
use crate::shadow::{BoxShadow, CornerRadii};

/// Direction of a two-stop linear background gradient.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GradientAxis {
    /// Gradient runs from the left edge to the right edge.
    Horizontal,
    /// Gradient runs from the top edge to the bottom edge.
    Vertical,
    /// Gradient runs along an angle in degrees, as CSS's
    /// `linear-gradient(<angle>, …)` takes it: `0` runs bottom to top and the
    /// angle turns clockwise, so `90` is [`Horizontal`](Self::Horizontal) and
    /// `180` [`Vertical`](Self::Vertical). As in CSS, the gradient spans the
    /// quad's extent along that direction, so the start and end colours land
    /// exactly on the corners it runs between.
    Angle(f32),
}

impl GradientAxis {
    /// The unit direction the gradient runs in, in the quad's local space
    /// (`+y` down). Exact for [`Horizontal`](Self::Horizontal) and
    /// [`Vertical`](Self::Vertical).
    pub fn direction(self) -> [f32; 2] {
        match self {
            Self::Horizontal => [1.0, 0.0],
            Self::Vertical => [0.0, 1.0],
            Self::Angle(degrees) => {
                let (sin, cos) = degrees.to_radians().sin_cos();
                [sin, -cos]
            }
        }
    }

    /// Where along the gradient `point` falls in a `size` quad whose origin is
    /// its top-left corner: `0` at the start colour, `1` at the end, clamped.
    /// What the chrome shader computes per pixel.
    pub fn position(self, point: [f32; 2], size: [f32; 2]) -> f32 {
        let [dx, dy] = self.direction();
        let span = (size[0] * dx).abs() + (size[1] * dy).abs();
        if span <= f32::EPSILON {
            return 0.0;
        }
        let along = (point[0] - size[0] * 0.5) * dx + (point[1] - size[1] * 0.5) * dy;
        (along / span + 0.5).clamp(0.0, 1.0)
    }
}

/// A fixed-size quad background.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Background {
    /// One straight sRGB-encoded RGBA color (see [`crate::color`]).
    Solid([f32; 4]),
    /// A two-stop linear gradient spanning the quad along `axis`.
    LinearGradient {
        /// Color at the left or top edge.
        start: [f32; 4],
        /// Color at the right or bottom edge.
        end: [f32; 4],
        /// Direction in which the two colors are interpolated.
        axis: GradientAxis,
    },
}

impl Default for Background {
    fn default() -> Self {
        Self::Solid([0.0; 4])
    }
}

impl Background {
    /// Whether painting it shows anything: some colour has alpha.
    pub fn is_visible(&self) -> bool {
        match self {
            Self::Solid(color) => color[3] != 0.0,
            Self::LinearGradient { start, end, .. } => start[3] != 0.0 || end[3] != 0.0,
        }
    }
}

/// Border widths in clockwise edge order.
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, bytemuck::Pod, bytemuck::Zeroable)]
pub struct EdgeWidths {
    /// Top width, growing inward.
    pub top: f32,
    /// Right width, growing inward.
    pub right: f32,
    /// Bottom width, growing inward.
    pub bottom: f32,
    /// Left width, growing inward.
    pub left: f32,
}

impl EdgeWidths {
    /// Construct four independent inward-growing edge widths.
    pub const fn new(top: f32, right: f32, bottom: f32, left: f32) -> Self {
        Self {
            top,
            right,
            bottom,
            left,
        }
    }

    /// Use one width for every edge.
    pub const fn uniform(width: f32) -> Self {
        Self::new(width, width, width, width)
    }

    /// Return widths in top, right, bottom, left order.
    pub const fn as_array(self) -> [f32; 4] {
        [self.top, self.right, self.bottom, self.left]
    }
}

impl From<f32> for EdgeWidths {
    fn from(value: f32) -> Self {
        Self::uniform(value)
    }
}

/// One explicit structural edge line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EdgeStyle {
    /// Line thickness in local logical pixels.
    pub thickness: f32,
    /// Straight sRGB-encoded RGBA color.
    pub color: [f32; 4],
}

/// A rectangle edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// Top edge.
    Top,
    /// Right edge.
    Right,
    /// Bottom edge.
    Bottom,
    /// Left edge.
    Left,
}

/// Fixed-size style for one composable quad.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct QuadStyle {
    /// Surface background.
    pub background: Background,
    /// Border widths, each growing inward from its edge.
    pub border_widths: EdgeWidths,
    /// Straight sRGB-encoded RGBA border color shared by all edges.
    pub border_color: [f32; 4],
    /// Outer corner radii, clockwise from the top-left.
    pub corner_radii: CornerRadii,
}

/// One structural line painted after a surface border.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StructuralLine {
    /// Edge from which the line's inward offset is measured.
    pub edge: Edge,
    /// Distance inward from `edge`, in local logical pixels.
    pub offset: f32,
    /// Thickness and color of the line.
    pub style: EdgeStyle,
}

/// Finite menu-bar chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuBarChrome {
    /// Bar surface and border.
    pub surface: QuadStyle,
    /// Authored outer elevation.
    pub shadows: [BoxShadow; 1],
    /// Top highlight and bottom edge.
    pub lines: [StructuralLine; 2],
}

/// Finite menu-sheet and context-menu chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuSheetChrome {
    /// Sheet surface and border.
    pub surface: QuadStyle,
    /// Broad and contact shadows in CSS declaration order.
    pub shadows: [BoxShadow; 2],
    /// Top highlight and bottom shade.
    pub lines: [StructuralLine; 2],
    /// Dark/light separator pair.
    pub separator: [EdgeStyle; 2],
    /// Inset edges drawn over the accent fill of the highlighted row (Forge
    /// `--row-hover-inset`: a light line along the top, a dark one along the
    /// bottom).
    pub row_highlight_insets: [BoxShadow; 2],
}

impl MenuSheetChrome {
    /// Paint a highlighted (hovered or keyboard-selected) row: a `fill` plate
    /// with the sheet's corner radii, then [`Self::row_highlight_insets`].
    /// Menus pass the theme accent as `fill`.
    pub fn paint_highlighted_row(&self, list: &mut DrawList, rect: Rect, fill: [f32; 4]) {
        let radii = self.surface.corner_radii;
        list.paint_quad_background(rect, Background::Solid(fill), radii);
        list.box_shadows_inset(rect, radii, &self.row_highlight_insets);
    }
}

/// Finite toolbar rail, tool-face, separator, and popup chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ToolbarChrome {
    /// Rail gradient colors; widgets select the axis from their dock edge.
    pub rail_colors: [[f32; 4]; 2],
    /// Dock-edge rule.
    pub dock_edge: EdgeStyle,
    /// Inner highlight next to the dock edge.
    pub dock_highlight: EdgeStyle,
    /// Rail elevation away from the dock edge.
    pub rail_shadow: BoxShadow,
    /// Resting tool face.
    pub tool_idle: QuadStyle,
    /// Hovered tool face.
    pub tool_hover: QuadStyle,
    /// Pressed tool face.
    pub tool_pressed: QuadStyle,
    /// Latched tool face.
    pub tool_latched: QuadStyle,
    /// Per-state authored inset shadows: idle, hover, pressed, latched.
    pub tool_insets: [[BoxShadow; 2]; 4],
    /// Resting, hovered, and dragging grip colors.
    pub grip_colors: [[f32; 4]; 3],
    /// Grip counter-edge.
    pub grip_counter_edge: EdgeStyle,
    /// Toolbar popup surface, shadows, and inset edge lines. The authored dock
    /// chooser uses the same CSS sheet recipe as menus.
    pub popup: MenuSheetChrome,
    /// Dark/light separator pair.
    pub separator: [EdgeStyle; 2],
}

/// Finite dock-panel body, header, and tab chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockChrome {
    /// Panel body.
    pub body: QuadStyle,
    /// Header surface.
    pub header: QuadStyle,
    /// Header and tab structural rules.
    pub lines: [StructuralLine; 3],
    /// Active tab face.
    pub active_tab: QuadStyle,
    /// Hover wash for an inactive tab or header key.
    pub tab_hover: QuadStyle,
    /// Authored inset on the active tab face.
    pub active_tab_inset: BoxShadow,
}

/// Chrome of a [`GroupList`](crate::GroupList): its opaque group headers
/// (rows scroll under them), the rule between rows, and the recessed toolbar
/// strip a sidebar puts above the list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GroupListChrome {
    /// Group header fill (Forge `--surface-dock-header-opaque`).
    pub header: Background,
    /// Highlight just inside a header's top edge (`--hi-card`).
    pub header_highlight: EdgeStyle,
    /// Rule under a header (`--edge-dark`).
    pub header_rule: EdgeStyle,
    /// Rule under every item and "more" row.
    pub row_rule: EdgeStyle,
    /// Rule under a line ([`GroupLine`](crate::GroupLine)), lighter than
    /// [`row_rule`](Self::row_rule).
    pub line_rule: EdgeStyle,
    /// Toolbar strip wash.
    pub toolbar: Background,
    /// Rule under the toolbar strip.
    pub toolbar_rule: EdgeStyle,
    /// Light line just below the toolbar rule (`--rule-hi`).
    pub toolbar_highlight: EdgeStyle,
    /// Selected item fill: the held accent chip (`--accent-chip-top` to
    /// `--accent-chip-bottom`), dark enough that status dots read on it.
    pub selected: Background,
    /// Light line just inside a selected item's top edge.
    pub selected_highlight: EdgeStyle,
    /// Dark line just inside a selected item's bottom edge, above its rule.
    pub selected_shade: EdgeStyle,
    /// Title ink on a selected item (`--accent-chip-ink`).
    pub selected_ink: [f32; 4],
    /// Sub-line and meta ink on a selected item.
    pub selected_sub_ink: [f32; 4],
    /// A selected line's glyph and status word, which drop their own ink.
    pub selected_status_ink: [f32; 4],
    /// The tree rail a nested item hangs on ([`GroupItem::rail`](crate::GroupItem::rail)).
    pub rail: EdgeStyle,
}

impl GroupListChrome {
    /// Paint a selected row over `rect`: [`Self::selected`], then its light
    /// top line and its dark bottom line, which sits just above the row's
    /// bottom `rule` px (where its rule goes; `0` for a row without one).
    pub fn paint_selected(&self, list: &mut DrawList, rect: Rect, rule: f32) {
        list.paint_quad_background(rect, self.selected, CornerRadii::uniform(0.0));
        let (hi, shade) = (self.selected_highlight, self.selected_shade);
        list.quad(rect.x, rect.y, rect.width, hi.thickness, hi.color);
        let bottom = rect.bottom() - rule - shade.thickness;
        list.quad(rect.x, bottom, rect.width, shade.thickness, shade.color);
    }
}

/// Chrome of a [`Timeline`](crate::Timeline): its opaque ruler and label
/// column (lanes scroll under both), the rules between rows, the grid and the
/// lines drawn between keys.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TimelineChrome {
    /// Ruler fill, the corner above the labels included
    /// (`--surface-dock-header-opaque`).
    pub ruler: Background,
    /// Rule under the ruler.
    pub ruler_rule: EdgeStyle,
    /// Rule under the transport strip.
    pub transport_rule: EdgeStyle,
    /// Light line just below the transport rule (`--rule-hi`).
    pub transport_highlight: EdgeStyle,
    /// Label column fill: a track's, a group's.
    pub label: [Background; 2],
    /// Rule right of the label column.
    pub label_rule: EdgeStyle,
    /// Rule under every row.
    pub row_rule: EdgeStyle,
    /// Wash over a group row's lane.
    pub group_lane: [f32; 4],
    /// Shade over the frames outside the play range.
    pub out_of_range: [f32; 4],
    /// Grid lines on frame edges: at labelled frames, at every step.
    pub grid: [[f32; 4]; 2],
    /// Ruler ticks: labelled, unlabelled.
    pub ticks: [[f32; 4]; 2],
    /// Line from a row's first key to its last: a track's, a summary's, a
    /// muted or locked track's.
    pub key_span: [[f32; 4]; 3],
    /// Bar from a held key to the next: a track's, a muted or locked
    /// track's.
    pub hold_bar: [[f32; 4]; 2],
    /// Outline of an unselected key.
    pub key_edge: [f32; 4],
    /// Highlight along the top of an unselected key.
    pub key_highlight: [f32; 4],
}

/// Chrome of the collapsible sections stacked inside a dock (see
/// [`DockStack`](crate::DockStack)): a raised header bar per section and an
/// optional recessed toolbar strip under it. The washes are translucent, laid
/// over the dock body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DockSectionChrome {
    /// Header wash, idle and hovered.
    pub header: [Background; 2],
    /// Dark rule on top of every header but the first — with
    /// [`header_highlight`](Self::header_highlight) under it, the two-line
    /// edge that reads each section as its own pane.
    pub top_rule: EdgeStyle,
    /// Highlight just inside a header's top edge.
    pub header_highlight: EdgeStyle,
    /// Rule under an expanded header.
    pub header_rule: EdgeStyle,
    /// Toolbar strip wash.
    pub toolbar: Background,
    /// Rule under the toolbar strip.
    pub toolbar_rule: EdgeStyle,
    /// Highlight just above the toolbar rule.
    pub toolbar_highlight: EdgeStyle,
}

/// Chrome of a [`SpanTabs`](crate::SpanTabs) strip: a faint lit band, the
/// open tab lit and the others sunk into it. Corners follow
/// [`StyleKey::BorderRadius`](crate::StyleKey::BorderRadius).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpanTabsChrome {
    /// The strip, top to bottom.
    pub strip: [[f32; 4]; 2],
    /// Light line along the strip's top edge.
    pub highlight: EdgeStyle,
    /// Rule along the strip's bottom edge.
    pub rule: EdgeStyle,
    /// The open tab's face, top to bottom.
    pub active: [[f32; 4]; 2],
    /// Border of the open tab.
    pub active_edge: [f32; 4],
    /// Light line just inside the open tab's top edge.
    pub active_highlight: EdgeStyle,
    /// Fill of the other tabs.
    pub idle: [f32; 4],
    /// Fill of another tab under the pointer.
    pub hover: [f32; 4],
    /// Border of the other tabs.
    pub idle_edge: [f32; 4],
    /// The inset shadow that sinks the other tabs.
    pub idle_recess: BoxShadow,
}

/// Chrome of an [`AssetGrid`](crate::AssetGrid)'s thumbnail plates.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AssetGridChrome {
    /// The plate, top to bottom.
    pub plate: [[f32; 4]; 2],
    /// Border of a plate.
    pub edge: [f32; 4],
    /// Light line just inside a plate's top edge.
    pub highlight: EdgeStyle,
}

/// Chrome of a [`CountBubble`](crate::CountBubble).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CountBubbleChrome {
    /// The bubble's face, top to bottom.
    pub face: [[f32; 4]; 2],
    /// Its border.
    pub edge: [f32; 4],
    /// The light inside its top edge.
    pub highlight: BoxShadow,
    /// The drop under it.
    pub shadow: BoxShadow,
    /// The number (`--danger-bubble-ink`).
    pub ink: [f32; 4],
}

/// Colours of the marks drawn straight over a 3D viewport: the
/// [`ViewGizmo`](crate::ViewGizmo)'s disc and knobs, the axis chips of a
/// [`TransformReadout`](crate::TransformReadout) and the ends of a
/// [`MeasureLine`](crate::MeasureLine). The axis tints themselves are
/// [`StyleKey::AXES`](crate::StyleKey::AXES).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ViewportMarksChrome {
    /// A letter on an axis tint.
    pub ink: [f32; 4],
    /// Fill of a knob on a negative axis, inside its tinted ring.
    pub hollow: [f32; 4],
    /// Glow around a knob under the pointer.
    pub hover_glow: [f32; 4],
    /// The view gizmo's disc while the pointer is on it.
    pub disc: [f32; 4],
    /// The disc's rim.
    pub disc_rim: [f32; 4],
    /// Fill of a measure line's end that snapped to nothing.
    pub measure_end: [f32; 4],
}

/// Scrollbar chrome (Forge `ScrollArea`): a translucent raised thumb in three
/// states, shared by the docked bar and the overlay bar, and the gutter a
/// docked bar runs in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ScrollbarChrome {
    /// Fill of a docked bar's gutter, step keys included.
    pub gutter: [f32; 4],
    /// Lines just inside the gutter: the dark one beside the content, the
    /// light one on the far side.
    pub gutter_edges: [EdgeStyle; 2],
    /// Inset shadow of the channel between the step keys.
    pub channel_shadow: BoxShadow,
    /// Face and border: idle, hovered, dragged.
    pub thumb: [QuadStyle; 3],
    /// Inset highlight and shade inside the border, per state.
    pub thumb_insets: [[BoxShadow; 2]; 3],
}

/// Finite splitter track, grip, and dragging glow chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SplitterChrome {
    /// Track gradient colors; widgets select the axis from orientation.
    pub track_colors: [[f32; 4]; 2],
    /// Dark outside edges.
    pub outer_edges: EdgeStyle,
    /// Inner highlight.
    pub inner_highlight: EdgeStyle,
    /// Idle grip color.
    pub grip_idle: [f32; 4],
    /// Hovered grip color.
    pub grip_hover: [f32; 4],
    /// Dragging grip color.
    pub grip_dragging: [f32; 4],
    /// Grip counter-edge.
    pub grip_counter_edge: EdgeStyle,
    /// Symmetric authored dragging glow.
    pub dragging_glow: BoxShadow,
}

/// Finite status-bar surface and divider chrome.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct StatusBarChrome {
    /// Status-bar surface.
    pub surface: QuadStyle,
    /// Top dark edge and highlight.
    pub lines: [StructuralLine; 2],
    /// Dark/light cell divider pair.
    pub divider: [EdgeStyle; 2],
    /// Authored inset for a latched status toggle.
    pub latched_inset: BoxShadow,
    /// Fill of a status toggle or drop-up key under the pointer.
    pub hover: [f32; 4],
}

/// One floating surface with exactly one authored elevation shadow.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FloatingSurfaceChrome {
    /// Floating surface and border.
    pub surface: QuadStyle,
    /// Authored elevation.
    pub shadow: BoxShadow,
    /// Further layers of the elevation, painted after `shadow` (a softer
    /// second drop, the glass's inner rim). Unused slots are
    /// [`BoxShadow::NONE`] and are not painted.
    pub rim: [BoxShadow; 2],
    /// Structural edge lines (e.g. a top inset highlight). Up to two;
    /// unused slots have zero-alpha color and are effectively no-ops.
    pub lines: [StructuralLine; 2],
}

/// The shadows a [`FloatingSurfaceChrome`] paints, in order, without the
/// unused slots. Built on the stack.
#[derive(Clone, Copy, Debug)]
pub struct ShadowStack {
    items: [BoxShadow; 3],
    len: usize,
}

impl ShadowStack {
    /// The shadows to paint.
    pub fn as_slice(&self) -> &[BoxShadow] {
        &self.items[..self.len]
    }
}

impl FloatingSurfaceChrome {
    /// `shadow` then each used `rim` layer.
    pub fn shadows(&self) -> ShadowStack {
        let mut items = [BoxShadow::NONE; 3];
        items[0] = self.shadow;
        let mut len = 1;
        for layer in self.rim {
            if layer.color[3] > 0.0 {
                items[len] = layer;
                len += 1;
            }
        }
        ShadowStack { items, len }
    }
}

/// Dialog-sheet chrome: the raised surface of a [`Sheet`](crate::Sheet) and
/// the dimmed backdrop a [`Modal`](crate::Modal) lays under it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SheetChrome {
    /// Sheet surface and border (`--surface-dialog`, `--edge-sheet`).
    pub surface: QuadStyle,
    /// `--shadow-sheet` in CSS order: two drops, then the lit top and dark
    /// bottom insets.
    pub shadows: [BoxShadow; 4],
    /// The footer strip behind the keys (`--surface-status-opaque`).
    pub footer: Background,
    /// The rule along the footer's top (`--rule`).
    pub footer_rule: EdgeStyle,
    /// The wash over everything under a modal sheet.
    pub backdrop: [f32; 4],
}

/// Property-inspector chrome: the opaque dock surface of an
/// [`Inspector`](crate::Inspector), its header strip and its commit footer.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct InspectorChrome {
    /// Panel surface and border (`--surface-dock-opaque`, `--rule`,
    /// `--radius-panel`).
    pub surface: QuadStyle,
    /// `--shadow-inspector` in CSS order: the drop, then the lit top inset.
    pub shadows: [BoxShadow; 2],
    /// The header strip behind the tab and its keys
    /// (`--surface-dock-header-opaque`).
    pub header: Background,
    /// The highlight just inside the header's top edge.
    pub header_highlight: EdgeStyle,
    /// The rule under the header.
    pub header_rule: EdgeStyle,
    /// The footer strip behind the commit keys (`--surface-status-opaque`).
    pub footer: Background,
    /// The rule along the footer's top (`--rule`).
    pub footer_rule: EdgeStyle,
}

/// Movable in-app window chrome: a floating surface with a title strip, a
/// close key, and an optional bottom-right resize grip. See
/// [`Window`](crate::Window).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WindowChrome {
    /// Window surface and border (the whole outer rect).
    pub surface: QuadStyle,
    /// Authored elevation.
    pub shadow: BoxShadow,
    /// Structural lines on the outer surface (e.g. a top inset highlight).
    pub lines: [StructuralLine; 2],
    /// Title-strip surface, painted inside the outer border.
    pub header: QuadStyle,
    /// Title-strip structural rules (highlight and the divider under it).
    pub header_lines: [StructuralLine; 3],
    /// Hover wash behind the close key.
    pub close_hover: QuadStyle,
    /// Resting and hovered/dragging colors of the resize grip marks.
    pub grip_colors: [[f32; 4]; 2],
}

/// The title strip across the top of an OS window that draws its own title
/// bar (see [`TitleStrip`](crate::TitleStrip)): the strip, the light line
/// along its top, the rule under it, and the focus line of a window that is
/// not focused. A focused window's focus line is the theme's accent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleBarChrome {
    /// The strip's surface.
    pub background: Background,
    /// The light line just inside the strip's top edge (under the focus
    /// line, where the window draws one).
    pub highlight: EdgeStyle,
    /// The rule along the strip's foot.
    pub rule: EdgeStyle,
    /// The focus line while the window is not focused.
    pub focus_line_off: [f32; 4],
}

/// All finite component chrome families in the default design language.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ChromeTheme {
    /// Menu-bar chrome.
    pub menu_bar: MenuBarChrome,
    /// Menu-sheet and context-menu chrome.
    pub menu_sheet: MenuSheetChrome,
    /// Toolbar chrome.
    pub toolbar: ToolbarChrome,
    /// Dock-panel chrome.
    pub dock: DockChrome,
    /// Chrome of the sections stacked inside a dock.
    pub dock_section: DockSectionChrome,
    /// Chrome of a grouped list (headers, row rules, toolbar strip).
    pub group_list: GroupListChrome,
    /// Timeline chrome (ruler, label column, grid, key lines).
    pub timeline: TimelineChrome,
    /// Span-tab strip chrome.
    pub span_tabs: SpanTabsChrome,
    /// Thumbnail plates of an asset grid.
    pub asset_grid: AssetGridChrome,
    /// Notification count chrome.
    pub count_bubble: CountBubbleChrome,
    /// Marks drawn over a 3D viewport.
    pub viewport_marks: ViewportMarksChrome,
    /// Scrollbar gutter and thumb chrome.
    pub scrollbar: ScrollbarChrome,
    /// Splitter chrome.
    pub splitter: SplitterChrome,
    /// Status-bar chrome.
    pub status_bar: StatusBarChrome,
    /// Dropdown popup chrome.
    pub dropdown: FloatingSurfaceChrome,
    /// Popover chrome.
    pub popover: FloatingSurfaceChrome,
    /// Tooltip chrome.
    pub tooltip: FloatingSurfaceChrome,
    /// Toast chrome.
    pub toast: FloatingSurfaceChrome,
    /// Curve-editor key chrome.
    pub curve_key: FloatingSurfaceChrome,
    /// HUD glass: the surface of everything floating over a 3D viewport
    /// ([`HudBar`](crate::HudBar), the transform readout, viewport stats).
    /// Dark and hard-edged, because the pixels behind are unknown.
    pub hud: FloatingSurfaceChrome,
    /// Dialog sheet and modal backdrop chrome.
    pub sheet: SheetChrome,
    /// Property inspector chrome.
    pub inspector: InspectorChrome,
    /// Movable window chrome.
    pub window: WindowChrome,
    /// The title strip of an OS window that draws its own title bar.
    pub title_bar: TitleBarChrome,
}

/// Allocation-free staged painter for one explicitly boxed component surface.
///
/// [`Self::paint_pre_content`] records reverse-stacked outset shadows, the
/// background, then reverse-stacked inset shadows and returns the padding box.
/// After content is recorded, [`Self::paint_post_content`] records the border
/// and structural lines.
///
/// What a theme leaves out is skipped, not drawn unseen: a background or a
/// border with no alpha, a border with no width, a line with no thickness.
pub struct SurfacePainter<'a> {
    list: &'a mut DrawList,
    border_box: Rect,
    padding_box: Rect,
    padding_radii: CornerRadii,
    style: QuadStyle,
    shadows: &'a [BoxShadow],
    lines: &'a [StructuralLine],
}

impl<'a> SurfacePainter<'a> {
    /// Create a painter with explicit border-box and padding-box geometry.
    pub fn new(
        list: &'a mut DrawList,
        border_box: Rect,
        padding_box: Rect,
        padding_radii: CornerRadii,
        style: QuadStyle,
        shadows: &'a [BoxShadow],
        lines: &'a [StructuralLine],
    ) -> Self {
        Self {
            list,
            border_box,
            padding_box,
            padding_radii,
            style,
            shadows,
            lines,
        }
    }

    /// Paint pre-content layers and return the explicit padding/content box.
    pub fn paint_pre_content(&mut self) -> Rect {
        self.list
            .box_shadows_outset(self.border_box, self.style.corner_radii, self.shadows);
        if self.style.background.is_visible() {
            self.list.paint_quad_background(
                self.border_box,
                self.style.background,
                self.style.corner_radii,
            );
        }
        self.list
            .box_shadows_inset(self.padding_box, self.padding_radii, self.shadows);
        self.padding_box
    }

    /// Like [`paint_pre_content`](Self::paint_pre_content) but renders the
    /// background as opaque triangle soup instead of the SDF rounded-rect
    /// pipeline.  Use for shell chrome surfaces (menu bar, toolbar rail,
    /// dock panels) that tile edge-to-edge and must not have semi-transparent
    /// boundary pixels.
    ///
    /// Outset and inset shadows still use the analytic SDF path — they paint
    /// on top of the opaque background, so their antialiased falloff blends
    /// against the solid surface, not the canvas.
    pub fn paint_pre_content_opaque(&mut self) -> Rect {
        self.list
            .box_shadows_outset(self.border_box, self.style.corner_radii, self.shadows);
        if self.style.background.is_visible() {
            self.list
                .paint_background_opaque(self.border_box, self.style.background);
        }
        self.list
            .box_shadows_inset(self.padding_box, self.padding_radii, self.shadows);
        self.padding_box
    }

    /// Borrow the target draw list to record content between the two stages.
    pub fn draw_list(&mut self) -> &mut DrawList {
        self.list
    }

    /// Paint the border followed by structural lines.
    pub fn paint_post_content(self) {
        let widths = self.style.border_widths.as_array();
        if self.style.border_color[3] != 0.0 && widths.iter().any(|&width| width != 0.0) {
            self.list.paint_quad_border(
                self.border_box,
                self.style.border_widths,
                self.style.border_color,
                self.style.corner_radii,
            );
        }
        for line in self.lines {
            if line.style.thickness == 0.0 || line.style.color[3] == 0.0 {
                continue;
            }
            let rect = inset_edge(self.border_box, line.edge, line.offset);
            self.list
                .edge_line(rect, line.edge, line.style.thickness, line.style.color);
        }
    }
}

fn inset_edge(rect: Rect, edge: Edge, amount: f32) -> Rect {
    let amount = amount.max(0.0);
    match edge {
        Edge::Top => Rect::new(
            rect.x,
            rect.y + amount,
            rect.width,
            (rect.height - amount).max(0.0),
        ),
        Edge::Right => Rect::new(rect.x, rect.y, (rect.width - amount).max(0.0), rect.height),
        Edge::Bottom => Rect::new(rect.x, rect.y, rect.width, (rect.height - amount).max(0.0)),
        Edge::Left => Rect::new(
            rect.x + amount,
            rect.y,
            (rect.width - amount).max(0.0),
            rect.height,
        ),
    }
}

impl Default for ChromeTheme {
    /// [`ChromeTheme::forge`].
    fn default() -> Self {
        Self::forge()
    }
}

impl ChromeTheme {
    /// Forge's component chrome: the values [`Theme::forge`](crate::Theme::forge)
    /// carries.
    pub fn forge() -> Self {
        use crate::color::{oklch, rgb8, rgba8};

        let gradient = |top, bottom| Background::LinearGradient {
            start: rgb8(top),
            end: rgb8(bottom),
            axis: GradientAxis::Vertical,
        };
        let quad = |background| QuadStyle {
            background,
            border_widths: EdgeWidths::default(),
            border_color: [0.0; 4],
            corner_radii: CornerRadii::uniform(1.0),
        };
        let bordered = |background, border| QuadStyle {
            background,
            border_widths: EdgeWidths::uniform(1.0),
            border_color: border,
            corner_radii: CornerRadii::uniform(1.0),
        };
        let line = |edge, offset, color| StructuralLine {
            edge,
            offset,
            style: EdgeStyle {
                thickness: 1.0,
                color,
            },
        };
        let shadow = |y, blur, color, inset| BoxShadow {
            offset: [0.0, y],
            blur,
            spread: 0.0,
            color,
            inset,
        };
        let no_lines: [StructuralLine; 2] = [
            StructuralLine {
                edge: Edge::Top,
                offset: 0.0,
                style: EdgeStyle {
                    thickness: 0.0,
                    color: [0.0; 4],
                },
            },
            StructuralLine {
                edge: Edge::Bottom,
                offset: 0.0,
                style: EdgeStyle {
                    thickness: 0.0,
                    color: [0.0; 4],
                },
            },
        ];
        let floating = |surface, y, blur, alpha| FloatingSurfaceChrome {
            surface,
            shadow: shadow(y, blur, [0.0, 0.0, 0.0, alpha], false),
            rim: [BoxShadow::NONE; 2],
            lines: no_lines,
        };
        let panel = bordered(
            Background::Solid(crate::color::rgba8([0x16, 0x19, 0x1d], 0.95)),
            [0.0, 0.0, 0.0, 0.7],
        );
        let menu_sheet = MenuSheetChrome {
            surface: bordered(
                gradient([0x1d, 0x22, 0x27], [0x14, 0x18, 0x1c]),
                rgb8([0x03, 0x04, 0x05]),
            ),
            shadows: [
                shadow(16.0, 40.0, [0.0, 0.0, 0.0, 0.7], false),
                shadow(2.0, 6.0, [0.0, 0.0, 0.0, 0.5], false),
            ],
            lines: [
                line(Edge::Top, 1.0, rgb8([0x38, 0x3d, 0x41])),
                line(Edge::Bottom, 1.0, rgb8([0x0a, 0x0c, 0x0e])),
            ],
            separator: [
                EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x0a, 0x0c, 0x0d]),
                },
                EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x26, 0x2b, 0x2f]),
                },
            ],
            row_highlight_insets: [
                shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.3], true),
                shadow(-1.0, 0.0, [0.0, 0.0, 0.0, 0.25], true),
            ],
        };
        // Forge accent-family tokens (`colors.css`), spelled as the design
        // writes them.
        let accent_grip = oklch(0.82, 0.1, 200.0, 1.0);
        let latch_shade = oklch(0.32, 0.07, 200.0, 1.0);
        let latch_hi = oklch(0.55, 0.09, 200.0, 1.0);
        Self {
            menu_bar: MenuBarChrome {
                surface: quad(gradient([0x25, 0x2b, 0x31], [0x17, 0x1b, 0x1f])),
                shadows: [shadow(2.0, 8.0, [0.0, 0.0, 0.0, 0.4], false)],
                lines: [
                    line(Edge::Top, 0.0, rgb8([0x3d, 0x42, 0x47])),
                    line(Edge::Bottom, 0.0, rgb8([0x03, 0x05, 0x06])),
                ],
            },
            menu_sheet,
            toolbar: ToolbarChrome {
                rail_colors: [rgb8([0x23, 0x28, 0x2e]), rgb8([0x16, 0x1a, 0x1e])],
                dock_edge: EdgeStyle {
                    thickness: 1.0,
                    color: [0.0, 0.0, 0.0, 0.7],
                },
                dock_highlight: EdgeStyle {
                    thickness: 1.0,
                    color: [1.0, 1.0, 1.0, 0.05],
                },
                // Direction is supplied by the widget from the dock edge; this
                // token preserves the authored 2px elevation and 8px blur.
                rail_shadow: shadow(2.0, 8.0, [0.0, 0.0, 0.0, 0.35], false),
                tool_idle: bordered(
                    gradient([0x41, 0x44, 0x48], [0x2a, 0x2e, 0x33]),
                    rgb8([0x10, 0x12, 0x15]),
                ),
                tool_hover: bordered(
                    gradient([0x53, 0x56, 0x5a], [0x35, 0x39, 0x3e]),
                    rgb8([0x10, 0x12, 0x15]),
                ),
                tool_pressed: bordered(
                    gradient([0x31, 0x35, 0x39], [0x24, 0x29, 0x2d]),
                    rgb8([0x0b, 0x0d, 0x0f]),
                ),
                tool_latched: bordered(
                    Background::LinearGradient {
                        start: oklch(0.62, 0.1, 200.0, 1.0),
                        end: oklch(0.7, 0.11, 200.0, 1.0),
                        axis: GradientAxis::Vertical,
                    },
                    rgb8([0x0b, 0x0d, 0x0f]),
                ),
                tool_insets: [
                    [
                        shadow(1.0, 0.0, rgb8([0x63, 0x66, 0x69]), true),
                        BoxShadow::default(),
                    ],
                    [
                        shadow(1.0, 0.0, rgb8([0x83, 0x85, 0x88]), true),
                        BoxShadow::default(),
                    ],
                    [
                        shadow(1.0, 0.0, rgb8([0x3d, 0x41, 0x45]), true),
                        shadow(2.0, 3.0, [0.0, 0.0, 0.0, 0.4], true),
                    ],
                    [
                        shadow(2.0, 4.0, latch_shade, true),
                        shadow(1.0, 0.0, latch_hi, true),
                    ],
                ],
                grip_colors: [[1.0, 1.0, 1.0, 0.28], [1.0, 1.0, 1.0, 0.55], accent_grip],
                grip_counter_edge: EdgeStyle {
                    thickness: 1.0,
                    color: [0.0, 0.0, 0.0, 0.5],
                },
                popup: menu_sheet,
                separator: [
                    EdgeStyle {
                        thickness: 1.0,
                        color: rgb8([0x0b, 0x0d, 0x0f]),
                    },
                    EdgeStyle {
                        thickness: 1.0,
                        color: rgb8([0x3d, 0x41, 0x45]),
                    },
                ],
            },
            dock: DockChrome {
                body: quad(gradient([0x15, 0x19, 0x1d], [0x0f, 0x12, 0x15])),
                header: quad(gradient([0x23, 0x27, 0x2b], [0x18, 0x1c, 0x20])),
                lines: [
                    line(Edge::Top, 0.0, rgb8([0x37, 0x3b, 0x3e])),
                    line(Edge::Bottom, 0.0, rgb8([0x0a, 0x0b, 0x0d])),
                    line(Edge::Bottom, 1.0, rgb8([0x21, 0x25, 0x29])),
                ],
                active_tab: bordered(
                    gradient([0x40, 0x43, 0x46], [0x2a, 0x2e, 0x31]),
                    rgb8([0x0f, 0x11, 0x13]),
                ),
                tab_hover: QuadStyle {
                    background: Background::Solid(rgb8([0x2e, 0x31, 0x35])),
                    border_widths: EdgeWidths::default(),
                    border_color: [0.0; 4],
                    corner_radii: CornerRadii::uniform(1.0),
                },
                active_tab_inset: shadow(1.0, 0.0, rgb8([0x6a, 0x6c, 0x6f]), true),
            },
            dock_section: {
                let wash = |top: f32, bottom: f32| Background::LinearGradient {
                    start: [1.0, 1.0, 1.0, top],
                    end: [1.0, 1.0, 1.0, bottom],
                    axis: GradientAxis::Vertical,
                };
                let edge = |color| EdgeStyle {
                    thickness: 1.0,
                    color,
                };
                DockSectionChrome {
                    header: [wash(0.055, 0.015), wash(0.08, 0.025)],
                    top_rule: edge(rgb8([0x0a, 0x0b, 0x0d])),
                    header_highlight: edge([1.0, 1.0, 1.0, 0.07]),
                    header_rule: edge([0.0, 0.0, 0.0, 0.6]),
                    toolbar: Background::Solid([0.0, 0.0, 0.0, 0.14]),
                    toolbar_rule: edge([0.0, 0.0, 0.0, 0.5]),
                    toolbar_highlight: edge([1.0, 1.0, 1.0, 0.035]),
                }
            },
            group_list: {
                let edge = |color| EdgeStyle {
                    thickness: 1.0,
                    color,
                };
                GroupListChrome {
                    header: gradient([0x23, 0x27, 0x2b], [0x18, 0x1c, 0x20]),
                    header_highlight: edge([1.0, 1.0, 1.0, 0.055]),
                    header_rule: edge([0.0, 0.0, 0.0, 0.6]),
                    row_rule: edge([0.0, 0.0, 0.0, 0.25]),
                    line_rule: edge([0.0, 0.0, 0.0, 0.18]),
                    toolbar: Background::Solid([0.0, 0.0, 0.0, 0.25]),
                    toolbar_rule: edge([0.0, 0.0, 0.0, 0.6]),
                    toolbar_highlight: edge([1.0, 1.0, 1.0, 0.06]),
                    selected: Background::LinearGradient {
                        start: oklch(0.42, 0.07, HUE_ACCENT, 1.0),
                        end: oklch(0.52, 0.09, HUE_ACCENT, 1.0),
                        axis: GradientAxis::Vertical,
                    },
                    selected_highlight: edge(oklch(0.62, 0.09, HUE_ACCENT, 0.6)),
                    selected_shade: edge(oklch(0.3, 0.06, HUE_ACCENT, 1.0)),
                    selected_ink: oklch(0.93, 0.08, HUE_ACCENT, 1.0),
                    selected_sub_ink: oklch(0.84, 0.05, HUE_ACCENT, 1.0),
                    selected_status_ink: oklch(0.92, 0.05, HUE_ACCENT, 1.0),
                    rail: edge(oklch(0.42, 0.025, 230.0, 1.0)),
                }
            },
            timeline: {
                let edge = |color| EdgeStyle {
                    thickness: 1.0,
                    color,
                };
                let white = |a: f32| [1.0, 1.0, 1.0, a];
                TimelineChrome {
                    ruler: gradient([0x23, 0x27, 0x2b], [0x18, 0x1c, 0x20]),
                    ruler_rule: edge([0.0, 0.0, 0.0, 0.6]),
                    transport_rule: edge([0.0, 0.0, 0.0, 0.5]),
                    transport_highlight: edge(white(0.06)),
                    label: [
                        Background::Solid(rgb8([0x13, 0x17, 0x1a])),
                        Background::Solid(rgb8([0x17, 0x1b, 0x1f])),
                    ],
                    label_rule: edge([0.0, 0.0, 0.0, 0.6]),
                    row_rule: edge([0.0, 0.0, 0.0, 0.32]),
                    group_lane: white(0.025),
                    out_of_range: [0.0, 0.0, 0.0, 0.32],
                    grid: [white(0.085), white(0.035)],
                    ticks: [white(0.24), white(0.11)],
                    key_span: [white(0.28), white(0.16), white(0.08)],
                    hold_bar: [white(0.36), white(0.12)],
                    key_edge: [0.0, 0.0, 0.0, 0.8],
                    key_highlight: white(0.35),
                }
            },
            span_tabs: {
                let edge = |color| EdgeStyle {
                    thickness: 1.0,
                    color,
                };
                let white = |a: f32| [1.0, 1.0, 1.0, a];
                SpanTabsChrome {
                    strip: [white(0.055), white(0.012)],
                    highlight: edge(white(0.1)),
                    rule: edge([0.0, 0.0, 0.0, 0.6]),
                    active: [white(0.13), white(0.045)],
                    active_edge: [0.0, 0.0, 0.0, 0.55],
                    active_highlight: edge(white(0.24)),
                    idle: [0.0, 0.0, 0.0, 0.22],
                    hover: white(0.07),
                    idle_edge: [0.0, 0.0, 0.0, 0.35],
                    idle_recess: shadow(2.0, 3.0, [0.0, 0.0, 0.0, 0.3], true),
                }
            },
            asset_grid: AssetGridChrome {
                plate: [rgb8([0x2a, 0x31, 0x38]), rgb8([0x17, 0x1b, 0x20])],
                edge: [0.0, 0.0, 0.0, 0.6],
                highlight: EdgeStyle {
                    thickness: 1.0,
                    color: [1.0, 1.0, 1.0, 0.12],
                },
            },
            count_bubble: CountBubbleChrome {
                face: [
                    oklch(0.7, 0.19, HUE_DANGER, 1.0),
                    oklch(0.54, 0.18, HUE_DANGER, 1.0),
                ],
                edge: [0.0, 0.0, 0.0, 0.6],
                highlight: shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.45], true),
                shadow: shadow(1.0, 2.0, [0.0, 0.0, 0.0, 0.5], false),
                ink: rgb8([0xff, 0xf5, 0xf3]),
            },
            viewport_marks: ViewportMarksChrome {
                ink: rgb8([0x0a, 0x0d, 0x0f]),
                hollow: rgba8([0x0a, 0x0d, 0x0f], 0.75),
                hover_glow: [1.0, 1.0, 1.0, 0.4],
                disc: rgba8([16, 20, 24], 0.5),
                disc_rim: [1.0, 1.0, 1.0, 0.06],
                measure_end: rgba8([0x0a, 0x0d, 0x0f], 0.6),
            },
            scrollbar: {
                let face = |top: f32, bottom: f32| QuadStyle {
                    background: Background::LinearGradient {
                        start: [1.0, 1.0, 1.0, top],
                        end: [1.0, 1.0, 1.0, bottom],
                        axis: GradientAxis::Vertical,
                    },
                    border_widths: EdgeWidths::uniform(1.0),
                    border_color: [0.0, 0.0, 0.0, 0.55],
                    corner_radii: CornerRadii::uniform(1.0),
                };
                let shade = shadow(-1.0, 0.0, [0.0, 0.0, 0.0, 0.3], true);
                let edge = |color| EdgeStyle {
                    thickness: 1.0,
                    color,
                };
                ScrollbarChrome {
                    gutter: [0.0, 0.0, 0.0, 0.46],
                    gutter_edges: [edge([0.0, 0.0, 0.0, 0.6]), edge([1.0, 1.0, 1.0, 0.05])],
                    channel_shadow: shadow(1.0, 3.0, [0.0, 0.0, 0.0, 0.5], true),
                    thumb: [face(0.19, 0.07), face(0.25, 0.11), face(0.1, 0.04)],
                    thumb_insets: [
                        [shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.22], true), shade],
                        [shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.3], true), shade],
                        [
                            shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.07], true),
                            shadow(2.0, 4.0, [0.0, 0.0, 0.0, 0.45], true),
                        ],
                    ],
                }
            },
            splitter: SplitterChrome {
                track_colors: [rgb8([0x16, 0x19, 0x1b]), rgb8([0x0e, 0x11, 0x13])],
                outer_edges: EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x08, 0x09, 0x0a]),
                },
                inner_highlight: EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x1e, 0x21, 0x22]),
                },
                grip_idle: rgb8([0x50, 0x52, 0x53]),
                grip_hover: rgb8([0x94, 0x96, 0x97]),
                grip_dragging: accent_grip,
                grip_counter_edge: EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x08, 0x09, 0x0a]),
                },
                dragging_glow: {
                    BoxShadow {
                        offset: [0.0, 0.0],
                        blur: 7.0,
                        spread: 0.0,
                        color: oklch(0.74, 0.11, 200.0, 0.65),
                        inset: false,
                    }
                },
            },
            status_bar: StatusBarChrome {
                surface: quad(gradient([0x1e, 0x23, 0x28], [0x13, 0x17, 0x1b])),
                lines: [
                    line(Edge::Top, 0.0, rgb8([0x04, 0x06, 0x08])),
                    line(Edge::Top, 1.0, rgb8([0x2f, 0x34, 0x38])),
                ],
                divider: [
                    EdgeStyle {
                        thickness: 1.0,
                        color: rgb8([0x0a, 0x0c, 0x0d]),
                    },
                    EdgeStyle {
                        thickness: 1.0,
                        color: rgb8([0x26, 0x2a, 0x2f]),
                    },
                ],
                latched_inset: shadow(2.0, 4.0, latch_shade, true),
                hover: rgb8([0x2f, 0x33, 0x38]),
            },
            dropdown: floating(panel, 10.0, 26.0, 0.6),
            popover: floating(
                QuadStyle {
                    border_color: [0.0, 0.0, 0.0, 0.75],
                    ..panel
                },
                14.0,
                44.0,
                0.6,
            ),
            tooltip: FloatingSurfaceChrome {
                surface: bordered(
                    Background::Solid(rgb8([0x1b, 0x20, 0x25])),
                    [0.0, 0.0, 0.0, 0.7],
                ),
                shadow: shadow(6.0, 18.0, [0.0, 0.0, 0.0, 0.6], false),
                rim: [BoxShadow::NONE; 2],
                lines: [line(Edge::Top, 1.0, [1.0, 1.0, 1.0, 0.11]), no_lines[1]],
            },
            toast: floating(
                QuadStyle {
                    corner_radii: CornerRadii::uniform(3.0),
                    ..panel
                },
                12.0,
                30.0,
                0.6,
            ),
            curve_key: floating(panel, 1.0, 3.0, 0.6),
            // Forge `hudGlass` without its backdrop blur (the draw list has
            // no backdrop primitive yet).
            hud: FloatingSurfaceChrome {
                surface: QuadStyle {
                    corner_radii: CornerRadii::uniform(2.0),
                    ..bordered(
                        Background::Solid(crate::color::rgba8([16, 20, 24], 0.74)),
                        [0.0, 0.0, 0.0, 0.65],
                    )
                },
                shadow: shadow(4.0, 14.0, [0.0, 0.0, 0.0, 0.45], false),
                rim: [BoxShadow::NONE; 2],
                lines: [line(Edge::Top, 1.0, [1.0, 1.0, 1.0, 0.09]), no_lines[1]],
            },
            sheet: SheetChrome {
                surface: QuadStyle {
                    background: Background::LinearGradient {
                        start: crate::color::rgba8([27, 31, 36], 0.93),
                        end: crate::color::rgba8([16, 19, 22], 0.95),
                        axis: GradientAxis::Vertical,
                    },
                    border_widths: EdgeWidths::uniform(1.0),
                    border_color: [0.0, 0.0, 0.0, 0.75],
                    corner_radii: CornerRadii::uniform(2.0),
                },
                shadows: [
                    shadow(16.0, 40.0, [0.0, 0.0, 0.0, 0.7], false),
                    shadow(2.0, 6.0, [0.0, 0.0, 0.0, 0.5], false),
                    shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.12], true),
                    shadow(-1.0, 0.0, [0.0, 0.0, 0.0, 0.5], true),
                ],
                footer: gradient([0x1e, 0x23, 0x28], [0x13, 0x17, 0x1b]),
                footer_rule: EdgeStyle {
                    thickness: 1.0,
                    color: [0.0, 0.0, 0.0, 0.6],
                },
                backdrop: crate::color::rgba8([4, 6, 8], 0.45),
            },
            inspector: InspectorChrome {
                surface: QuadStyle {
                    background: gradient([0x15, 0x19, 0x1d], [0x0f, 0x12, 0x15]),
                    border_widths: EdgeWidths::uniform(1.0),
                    border_color: [0.0, 0.0, 0.0, 0.6],
                    corner_radii: CornerRadii::uniform(2.0),
                },
                shadows: [
                    shadow(10.0, 26.0, [0.0, 0.0, 0.0, 0.5], false),
                    shadow(1.0, 0.0, [1.0, 1.0, 1.0, 0.05], true),
                ],
                header: gradient([0x23, 0x27, 0x2b], [0x18, 0x1c, 0x20]),
                header_highlight: EdgeStyle {
                    thickness: 1.0,
                    color: [1.0, 1.0, 1.0, 0.09],
                },
                header_rule: EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x0a, 0x0b, 0x0d]),
                },
                footer: gradient([0x1e, 0x23, 0x28], [0x13, 0x17, 0x1b]),
                footer_rule: EdgeStyle {
                    thickness: 1.0,
                    color: [0.0, 0.0, 0.0, 0.6],
                },
            },
            // Stand-in until the window design handoff lands: the popover's
            // floating surface and elevation with the dock header's strip,
            // rules, and key hover.
            window: WindowChrome {
                surface: QuadStyle {
                    border_color: [0.0, 0.0, 0.0, 0.75],
                    ..panel
                },
                shadow: shadow(14.0, 44.0, [0.0, 0.0, 0.0, 0.6], false),
                lines: no_lines,
                header: quad(gradient([0x23, 0x27, 0x2b], [0x18, 0x1c, 0x20])),
                header_lines: [
                    line(Edge::Top, 0.0, rgb8([0x37, 0x3b, 0x3e])),
                    line(Edge::Bottom, 0.0, rgb8([0x0a, 0x0b, 0x0d])),
                    line(Edge::Bottom, 1.0, rgb8([0x21, 0x25, 0x29])),
                ],
                close_hover: quad(Background::Solid(rgb8([0x2e, 0x31, 0x35]))),
                grip_colors: [rgb8([0x50, 0x52, 0x53]), rgb8([0x94, 0x96, 0x97])],
            },
            // The Settings window's strip in the cross-notifier design, and
            // agent-ui's `--os-focus-line-off`.
            title_bar: TitleBarChrome {
                background: gradient([0x27, 0x2d, 0x33], [0x18, 0x1c, 0x20]),
                highlight: EdgeStyle {
                    thickness: 1.0,
                    color: [1.0, 1.0, 1.0, 0.11],
                },
                rule: EdgeStyle {
                    thickness: 1.0,
                    color: rgb8([0x0a, 0x0b, 0x0d]),
                },
                focus_line_off: rgb8([0x24, 0x29, 0x2e]),
            },
        }
    }
}

impl ChromeTheme {
    /// Hand every colour in the chrome — surfaces, gradient stops, borders,
    /// lines and shadows — to `f`, which may change it in place. Theme
    /// presets re-colour the chrome through this.
    pub fn map_colors(&mut self, mut f: impl FnMut(&mut [f32; 4])) {
        self.visit(&mut ChromeVisitor {
            color: &mut f,
            radii: &mut |_| {},
        });
    }

    /// Hand every corner radius in the chrome to `f`, which may change it in
    /// place.
    pub fn map_corner_radii(&mut self, mut f: impl FnMut(&mut CornerRadii)) {
        self.visit(&mut ChromeVisitor {
            color: &mut |_| {},
            radii: &mut f,
        });
    }
}

/// What [`Visit`] hands each colour and corner radius to.
struct ChromeVisitor<'a> {
    color: &'a mut dyn FnMut(&mut [f32; 4]),
    radii: &'a mut dyn FnMut(&mut CornerRadii),
}

/// Walks every colour and corner radius inside a chrome value. The impls
/// destructure each struct without `..`, so a new field fails to compile
/// until it is visited (or deliberately ignored).
trait Visit {
    fn visit(&mut self, v: &mut ChromeVisitor);
}

impl Visit for [f32; 4] {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        (v.color)(self);
    }
}

impl Visit for CornerRadii {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        (v.radii)(self);
    }
}

impl<T: Visit, const N: usize> Visit for [T; N] {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        for item in self {
            item.visit(v);
        }
    }
}

impl Visit for Background {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        match self {
            Background::Solid(color) => color.visit(v),
            Background::LinearGradient {
                start,
                end,
                axis: _,
            } => {
                start.visit(v);
                end.visit(v);
            }
        }
    }
}

impl Visit for QuadStyle {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let QuadStyle {
            background,
            border_widths: _,
            border_color,
            corner_radii,
        } = self;
        background.visit(v);
        border_color.visit(v);
        corner_radii.visit(v);
    }
}

impl Visit for EdgeStyle {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let EdgeStyle {
            thickness: _,
            color,
        } = self;
        color.visit(v);
    }
}

impl Visit for StructuralLine {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let StructuralLine {
            edge: _,
            offset: _,
            style,
        } = self;
        style.visit(v);
    }
}

impl Visit for BoxShadow {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let BoxShadow {
            offset: _,
            blur: _,
            spread: _,
            color,
            inset: _,
        } = self;
        color.visit(v);
    }
}

impl Visit for MenuBarChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let MenuBarChrome {
            surface,
            shadows,
            lines,
        } = self;
        surface.visit(v);
        shadows.visit(v);
        lines.visit(v);
    }
}

impl Visit for MenuSheetChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let MenuSheetChrome {
            surface,
            shadows,
            lines,
            separator,
            row_highlight_insets,
        } = self;
        surface.visit(v);
        shadows.visit(v);
        lines.visit(v);
        separator.visit(v);
        row_highlight_insets.visit(v);
    }
}

impl Visit for ToolbarChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let ToolbarChrome {
            rail_colors,
            dock_edge,
            dock_highlight,
            rail_shadow,
            tool_idle,
            tool_hover,
            tool_pressed,
            tool_latched,
            tool_insets,
            grip_colors,
            grip_counter_edge,
            popup,
            separator,
        } = self;
        rail_colors.visit(v);
        dock_edge.visit(v);
        dock_highlight.visit(v);
        rail_shadow.visit(v);
        tool_idle.visit(v);
        tool_hover.visit(v);
        tool_pressed.visit(v);
        tool_latched.visit(v);
        tool_insets.visit(v);
        grip_colors.visit(v);
        grip_counter_edge.visit(v);
        popup.visit(v);
        separator.visit(v);
    }
}

impl Visit for DockChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let DockChrome {
            body,
            header,
            lines,
            active_tab,
            tab_hover,
            active_tab_inset,
        } = self;
        body.visit(v);
        header.visit(v);
        lines.visit(v);
        active_tab.visit(v);
        tab_hover.visit(v);
        active_tab_inset.visit(v);
    }
}

impl Visit for GroupListChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let GroupListChrome {
            header,
            header_highlight,
            header_rule,
            row_rule,
            line_rule,
            toolbar,
            toolbar_rule,
            toolbar_highlight,
            selected,
            selected_highlight,
            selected_shade,
            selected_ink,
            selected_sub_ink,
            selected_status_ink,
            rail,
        } = self;
        header.visit(v);
        header_highlight.visit(v);
        header_rule.visit(v);
        row_rule.visit(v);
        line_rule.visit(v);
        toolbar.visit(v);
        toolbar_rule.visit(v);
        toolbar_highlight.visit(v);
        selected.visit(v);
        selected_highlight.visit(v);
        selected_shade.visit(v);
        selected_ink.visit(v);
        selected_sub_ink.visit(v);
        selected_status_ink.visit(v);
        rail.visit(v);
    }
}

impl Visit for TimelineChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let TimelineChrome {
            ruler,
            ruler_rule,
            transport_rule,
            transport_highlight,
            label,
            label_rule,
            row_rule,
            group_lane,
            out_of_range,
            grid,
            ticks,
            key_span,
            hold_bar,
            key_edge,
            key_highlight,
        } = self;
        ruler.visit(v);
        ruler_rule.visit(v);
        transport_rule.visit(v);
        transport_highlight.visit(v);
        label.visit(v);
        label_rule.visit(v);
        row_rule.visit(v);
        group_lane.visit(v);
        out_of_range.visit(v);
        grid.visit(v);
        ticks.visit(v);
        key_span.visit(v);
        hold_bar.visit(v);
        key_edge.visit(v);
        key_highlight.visit(v);
    }
}

impl Visit for DockSectionChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let DockSectionChrome {
            header,
            top_rule,
            header_highlight,
            header_rule,
            toolbar,
            toolbar_rule,
            toolbar_highlight,
        } = self;
        header.visit(v);
        top_rule.visit(v);
        header_highlight.visit(v);
        header_rule.visit(v);
        toolbar.visit(v);
        toolbar_rule.visit(v);
        toolbar_highlight.visit(v);
    }
}

impl Visit for SpanTabsChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let SpanTabsChrome {
            strip,
            highlight,
            rule,
            active,
            active_edge,
            active_highlight,
            idle,
            hover,
            idle_edge,
            idle_recess,
        } = self;
        strip.visit(v);
        highlight.visit(v);
        rule.visit(v);
        active.visit(v);
        active_edge.visit(v);
        active_highlight.visit(v);
        idle.visit(v);
        hover.visit(v);
        idle_edge.visit(v);
        idle_recess.visit(v);
    }
}

impl Visit for AssetGridChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let AssetGridChrome {
            plate,
            edge,
            highlight,
        } = self;
        plate.visit(v);
        edge.visit(v);
        highlight.visit(v);
    }
}

impl Visit for CountBubbleChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let CountBubbleChrome {
            face,
            edge,
            highlight,
            shadow,
            ink,
        } = self;
        face.visit(v);
        edge.visit(v);
        highlight.visit(v);
        shadow.visit(v);
        ink.visit(v);
    }
}

impl Visit for ViewportMarksChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let ViewportMarksChrome {
            ink,
            hollow,
            hover_glow,
            disc,
            disc_rim,
            measure_end,
        } = self;
        ink.visit(v);
        hollow.visit(v);
        hover_glow.visit(v);
        disc.visit(v);
        disc_rim.visit(v);
        measure_end.visit(v);
    }
}

impl Visit for ScrollbarChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let ScrollbarChrome {
            gutter,
            gutter_edges,
            channel_shadow,
            thumb,
            thumb_insets,
        } = self;
        gutter.visit(v);
        gutter_edges.visit(v);
        channel_shadow.visit(v);
        thumb.visit(v);
        thumb_insets.visit(v);
    }
}

impl Visit for SplitterChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let SplitterChrome {
            track_colors,
            outer_edges,
            inner_highlight,
            grip_idle,
            grip_hover,
            grip_dragging,
            grip_counter_edge,
            dragging_glow,
        } = self;
        track_colors.visit(v);
        outer_edges.visit(v);
        inner_highlight.visit(v);
        grip_idle.visit(v);
        grip_hover.visit(v);
        grip_dragging.visit(v);
        grip_counter_edge.visit(v);
        dragging_glow.visit(v);
    }
}

impl Visit for StatusBarChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let StatusBarChrome {
            surface,
            lines,
            divider,
            latched_inset,
            hover,
        } = self;
        surface.visit(v);
        lines.visit(v);
        divider.visit(v);
        latched_inset.visit(v);
        hover.visit(v);
    }
}

impl Visit for FloatingSurfaceChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let FloatingSurfaceChrome {
            surface,
            shadow,
            rim,
            lines,
        } = self;
        surface.visit(v);
        shadow.visit(v);
        rim.visit(v);
        lines.visit(v);
    }
}

impl Visit for SheetChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let SheetChrome {
            surface,
            shadows,
            footer,
            footer_rule,
            backdrop,
        } = self;
        surface.visit(v);
        shadows.visit(v);
        footer.visit(v);
        footer_rule.visit(v);
        backdrop.visit(v);
    }
}

impl Visit for InspectorChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let InspectorChrome {
            surface,
            shadows,
            header,
            header_highlight,
            header_rule,
            footer,
            footer_rule,
        } = self;
        surface.visit(v);
        shadows.visit(v);
        header.visit(v);
        header_highlight.visit(v);
        header_rule.visit(v);
        footer.visit(v);
        footer_rule.visit(v);
    }
}

impl Visit for WindowChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let WindowChrome {
            surface,
            shadow,
            lines,
            header,
            header_lines,
            close_hover,
            grip_colors,
        } = self;
        surface.visit(v);
        shadow.visit(v);
        lines.visit(v);
        header.visit(v);
        header_lines.visit(v);
        close_hover.visit(v);
        grip_colors.visit(v);
    }
}

impl Visit for TitleBarChrome {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let TitleBarChrome {
            background,
            highlight,
            rule,
            focus_line_off,
        } = self;
        background.visit(v);
        highlight.visit(v);
        rule.visit(v);
        focus_line_off.visit(v);
    }
}

impl Visit for ChromeTheme {
    fn visit(&mut self, v: &mut ChromeVisitor) {
        let ChromeTheme {
            menu_bar,
            menu_sheet,
            toolbar,
            dock,
            dock_section,
            group_list,
            timeline,
            span_tabs,
            asset_grid,
            count_bubble,
            viewport_marks,
            scrollbar,
            splitter,
            status_bar,
            dropdown,
            popover,
            tooltip,
            toast,
            curve_key,
            hud,
            sheet,
            inspector,
            window,
            title_bar,
        } = self;
        menu_bar.visit(v);
        menu_sheet.visit(v);
        toolbar.visit(v);
        dock.visit(v);
        dock_section.visit(v);
        group_list.visit(v);
        timeline.visit(v);
        span_tabs.visit(v);
        asset_grid.visit(v);
        count_bubble.visit(v);
        viewport_marks.visit(v);
        scrollbar.visit(v);
        splitter.visit(v);
        status_bar.visit(v);
        dropdown.visit(v);
        popover.visit(v);
        tooltip.visit(v);
        toast.visit(v);
        curve_key.visit(v);
        hud.visit(v);
        sheet.visit(v);
        inspector.visit(v);
        window.visit(v);
        title_bar.visit(v);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_colors_reaches_every_colour() {
        const MARK: [f32; 4] = [0.25, 0.5, 0.75, 1.0];
        let mut chrome = ChromeTheme::default();
        let mut visited = 0;
        chrome.map_colors(|c| {
            visited += 1;
            *c = MARK;
        });
        assert!(visited > 100, "only {visited} colours visited");
        // Spot checks across the nesting: a quad border, a gradient stop, a
        // shadow, a structural line, a bare colour, an array of colours.
        assert_eq!(chrome.menu_bar.surface.border_color, MARK);
        let Background::LinearGradient { start, end, .. } = chrome.menu_bar.surface.background
        else {
            panic!("the menu bar is a gradient");
        };
        assert_eq!((start, end), (MARK, MARK));
        assert_eq!(chrome.splitter.dragging_glow.color, MARK);
        assert_eq!(chrome.status_bar.lines[1].style.color, MARK);
        assert_eq!(chrome.sheet.backdrop, MARK);
        assert_eq!(chrome.window.grip_colors, [MARK; 2]);
        assert_eq!(chrome.toolbar.tool_insets[3][1].color, MARK);
        // A second pass sees nothing but the mark.
        chrome.map_colors(|c| assert_eq!(*c, MARK));
    }

    #[test]
    fn map_corner_radii_reaches_every_quad() {
        let mut chrome = ChromeTheme::default();
        let mut visited = 0;
        chrome.map_corner_radii(|r| {
            visited += 1;
            *r = CornerRadii::uniform(9.0);
        });
        assert!(visited > 20, "only {visited} radii visited");
        assert_eq!(
            chrome.dock.active_tab.corner_radii,
            CornerRadii::uniform(9.0)
        );
        assert_eq!(
            chrome.scrollbar.thumb[2].corner_radii,
            CornerRadii::uniform(9.0)
        );
    }
    use crate::widgets::PaintCmd;

    fn close(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-5
    }

    #[test]
    fn a_gradient_angle_turns_clockwise_from_bottom_to_top_as_in_css() {
        let at = |degrees: f32| GradientAxis::Angle(degrees).direction();
        let expect = |got: [f32; 2], want: [f32; 2]| {
            assert!(
                close(got[0], want[0]) && close(got[1], want[1]),
                "{got:?} != {want:?}"
            );
        };
        expect(at(0.0), [0.0, -1.0]);
        expect(at(90.0), GradientAxis::Horizontal.direction());
        expect(at(180.0), GradientAxis::Vertical.direction());
        expect(at(270.0), [-1.0, 0.0]);
        let diagonal = std::f32::consts::FRAC_1_SQRT_2;
        expect(at(45.0), [diagonal, -diagonal]);
    }

    #[test]
    fn an_angled_gradient_runs_corner_to_corner() {
        let size = [200.0, 50.0];
        let corners = [[0.0, 0.0], [200.0, 0.0], [200.0, 50.0], [0.0, 50.0]];
        let along = |axis: GradientAxis| corners.map(|corner| axis.position(corner, size));
        // 45°: to the top right, from the bottom left.
        let [tl, tr, br, bl] = along(GradientAxis::Angle(45.0));
        assert!(close(bl, 0.0) && close(tr, 1.0), "{bl} {tr}");
        assert!(close(tl + br, 1.0) && tl > 0.0 && tl < 1.0, "{tl} {br}");
        // The cardinal axes, and their angles, span the quad edge to edge.
        for axis in [GradientAxis::Horizontal, GradientAxis::Angle(90.0)] {
            let [tl, tr, br, bl] = along(axis);
            assert!(close(tl, 0.0) && close(bl, 0.0) && close(tr, 1.0) && close(br, 1.0));
        }
        for axis in [GradientAxis::Vertical, GradientAxis::Angle(180.0)] {
            let [tl, tr, br, bl] = along(axis);
            assert!(close(tl, 0.0) && close(tr, 0.0) && close(bl, 1.0) && close(br, 1.0));
        }
        // Halfway along its direction is halfway through the colours.
        assert!(close(
            GradientAxis::Angle(30.0).position([100.0, 25.0], size),
            0.5
        ));
    }

    #[test]
    fn defaults_keep_authored_shadow_recipes_distinct() {
        let chrome = ChromeTheme::default();
        assert_eq!(chrome.menu_sheet.shadows[0].blur, 40.0);
        assert_eq!(chrome.menu_sheet.shadows[1].blur, 6.0);
        assert_eq!(chrome.toolbar.rail_shadow.offset, [0.0, 2.0]);
        assert_eq!(chrome.toolbar.rail_shadow.blur, 8.0);
        assert_eq!(chrome.toolbar.popup.shadows, chrome.menu_sheet.shadows);
        assert_eq!(chrome.dropdown.shadow.blur, 26.0);
        assert_eq!(chrome.popover.shadow.blur, 44.0);
        assert_eq!(chrome.tooltip.shadow.blur, 18.0);
        assert_eq!(chrome.toast.shadow.blur, 30.0);
        assert_eq!(chrome.curve_key.shadow.blur, 3.0);
        assert_eq!(chrome.window.shadow.blur, 44.0);
        assert_eq!(chrome.splitter.dragging_glow.offset, [0.0, 0.0]);
        assert_eq!(chrome.splitter.dragging_glow.blur, 7.0);
        assert_eq!(chrome.splitter.dragging_glow.spread, 0.0);
    }

    #[test]
    fn surface_painter_skips_what_the_theme_leaves_out() {
        let nothing = StructuralLine {
            edge: Edge::Top,
            offset: 0.0,
            style: EdgeStyle {
                thickness: 0.0,
                color: [0.0; 4],
            },
        };
        let unseen = StructuralLine {
            style: EdgeStyle {
                thickness: 1.0,
                color: [1.0, 1.0, 1.0, 0.0],
            },
            ..nothing
        };
        let lines = [nothing, unseen];
        let rect = Rect::new(0.0, 0.0, 30.0, 20.0);
        let paint = |style: QuadStyle, opaque: bool| {
            let mut list = DrawList::new();
            let mut painter = SurfacePainter::new(
                &mut list,
                rect,
                rect,
                CornerRadii::default(),
                style,
                &[],
                &lines,
            );
            if opaque {
                painter.paint_pre_content_opaque();
            } else {
                painter.paint_pre_content();
            }
            painter.paint_post_content();
            assert_eq!(list.dropped_degenerate(), 0);
            (list.chrome_instance_count(), list.vertices.len())
        };
        // A width without a colour is no border, nor a colour without one.
        let empty = QuadStyle {
            border_widths: EdgeWidths::uniform(1.0),
            ..Default::default()
        };
        assert_eq!(paint(empty, false), (0, 0));
        assert_eq!(paint(empty, true), (0, 0));
        let bare = QuadStyle {
            border_color: [1.0; 4],
            ..Default::default()
        };
        assert_eq!(paint(bare, false), (0, 0));
        // A gradient from nothing to a colour is still painted.
        let fade = QuadStyle {
            background: Background::LinearGradient {
                start: [0.0; 4],
                end: [1.0; 4],
                axis: GradientAxis::Vertical,
            },
            ..Default::default()
        };
        assert_eq!(paint(fade, false), (1, 0));
        assert_eq!(paint(fade, true), (0, 4));
    }

    #[test]
    fn surface_painter_stages_css_groups_content_border_and_lines() {
        let mut list = DrawList::new();
        let style = QuadStyle {
            background: Background::Solid([0.2, 0.3, 0.4, 1.0]),
            border_widths: EdgeWidths::uniform(1.0),
            border_color: [0.8; 4],
            corner_radii: CornerRadii::uniform(3.0),
        };
        let shadows = [
            BoxShadow {
                color: [1.0, 0.0, 0.0, 1.0],
                ..Default::default()
            },
            BoxShadow {
                color: [0.0, 1.0, 0.0, 1.0],
                ..Default::default()
            },
            BoxShadow {
                color: [0.0, 0.0, 1.0, 1.0],
                inset: true,
                ..Default::default()
            },
            BoxShadow {
                color: [1.0, 1.0, 0.0, 1.0],
                inset: true,
                ..Default::default()
            },
        ];
        let lines = [StructuralLine {
            edge: Edge::Top,
            offset: 2.0,
            style: EdgeStyle {
                thickness: 1.0,
                color: [1.0; 4],
            },
        }];
        let border_box = Rect::new(0.0, 0.0, 30.0, 20.0);
        let padding_box = Rect::new(2.0, 3.0, 26.0, 14.0);
        let mut painter = SurfacePainter::new(
            &mut list,
            border_box,
            padding_box,
            CornerRadii::uniform(1.0),
            style,
            &shadows,
            &lines,
        );
        assert_eq!(painter.paint_pre_content(), padding_box);
        painter.draw_list().quad(5.0, 6.0, 2.0, 2.0, [0.5; 4]);
        painter.paint_post_content();

        assert_eq!(list.shadow_instance(0).unwrap().color, shadows[1].color);
        assert_eq!(list.shadow_instance(1).unwrap().color, shadows[0].color);
        assert_eq!(
            list.shadow_instance(2).unwrap().element_rect,
            [2.0, 3.0, 26.0, 14.0]
        );
        assert_eq!(list.shadow_instance(2).unwrap().color, shadows[3].color);
        assert_eq!(list.shadow_instance(3).unwrap().color, shadows[2].color);
        assert_eq!(list.paint_commands().len(), 1);
        assert!(matches!(
            list.paint_commands()[0],
            PaintCmd::Analytic { ref instances } if instances == &(0..8)
        ));
        assert_eq!(list.chrome_instance(1).unwrap().rect, [5.0, 6.0, 2.0, 2.0]);
        assert_eq!(list.chrome_instance(2).unwrap().widths, [1.0; 4]);
        assert_eq!(
            list.chrome_instances().last().unwrap().rect,
            [0.0, 2.0, 30.0, 1.0]
        );
    }
}

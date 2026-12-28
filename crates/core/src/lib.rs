//! wgpu-gameui - Custom wgpu-based game UI library.
//!
//! Provides polished UI widgets for wgpu applications.
//! Designed to replace egui for game UIs where aesthetics matter.
//!
//! # Layout System
//!
//! Use anchors and stacks for positioning:
//!
//! ```ignore
//! use wgpu_gameui::layout::*;
//!
//! let floor_ui = Positioned::new(
//!     Anchor::TopRight { offset: (-10.0, 10.0) },
//!     Size::fixed(80.0, 120.0),
//!     VStack::new(8.0)
//!         .child(30.0, 60.0)  // up button
//!         .child(24.0, 60.0)  // floor label
//!         .child(30.0, 60.0), // down button
//! );
//!
//! let result = floor_ui.layout_screen(1280.0, 720.0);
//! // result.get(0) = container rect
//! // result.get(1) = up button rect
//! // result.get(2) = floor label rect
//! // result.get(3) = down button rect
//! ```
//!
//! # Debugging a layout
//!
//! Positioning bugs produce no error, just a wrong picture. The [`debug`]
//! module describes a *finished* frame — a named tree of world-space boxes
//! plus what looks wrong with them (off-screen, overflowing its container,
//! clipped away by a boundary, misaligned) — as text or JSON, with
//! [`DebugReport::assert_clean`](debug::DebugReport::assert_clean) to guard a
//! layout in a test:
//!
//! ```ignore
//! let report = wgpu_gameui::debug::DebugReport::measured_layers(&mut layers, screen);
//! println!("{}", report.to_text());
//! report.assert_clean();
//! ```
//!
//! For pixels rather than boxes, [`HeadlessGpu`] renders a frame offscreen and
//! [`write_png`] saves it.

// Public API is the contract for integrating apps; every exported type, field,
// and method must carry rustdoc. `warn` (not `deny`) so a work-in-progress
// build still compiles, but the project's warning-clean bar surfaces any gap.
#![warn(missing_docs)]
// Tests intentionally build input snapshots incrementally to make event intent
// obvious, and use explicit `drop(ctx)` to end mutable borrows before assertions.
#![cfg_attr(
    test,
    allow(
        clippy::drop_non_drop,
        clippy::field_reassign_with_default,
        clippy::items_after_test_module
    )
)]

#[cfg(feature = "markdown")]
mod markdown;
mod shaping;
#[cfg(feature = "syntax-highlighting")]
mod syntax;
mod syntax_theme;
mod text;
mod text_carets;
mod text_centring;
mod text_select;
mod text_units;

#[cfg(feature = "markdown")]
pub use markdown::{
    HandleResolver, HandleView, Markdown, MarkdownLayout, MarkdownMetrics, MarkdownStyle,
    ScrollTable,
};
pub use shaping::{LayoutStats, PreparedLayout, PreparedText, SharedFontSystem};
#[cfg(feature = "syntax-lua")]
pub use syntax::SyntaxConfigurationError;
#[cfg(feature = "syntax-highlighting")]
pub use syntax::{HighlightConfiguration, SyntaxHighlighting};
pub use syntax_theme::SyntaxTheme;
pub use text::{
    CaretPos, FaceRange, Figures, FontHandle, FontSystemHandle, FontVMetrics, GlyphSnap, SelRect,
    TextAlign, TextBlock, TextContent, TextDirection, TextGlow, TextMeasurer, TextOutline,
    TextRenderer, TextShadow, TextSpan, TextStyleRange, Underline, VisualCaret, VisualGlyph,
    WrapMode, bundled_mono_font, byte_at_point, byte_on_adjacent_line, byte_under_point,
    caret_for_byte, load_font_bytes, load_font_file, register_bundled_fonts, resolve_range_color,
    resolve_span_color, selection_rects, shaping_passes, shared_font_system, vcentered_line_y,
    visual_caret_neighbor, visual_caret_pos,
};
pub use text_select::{TextHighlight, TextKey, TextPoint, TextSelection};
pub use text_units::TextUnit;

/// Font weight and style selectors (re-exported from `glyphon`/`cosmic-text`)
/// for `TextBlock::with_weight`/`with_style` and the `UiContext` font stack.
pub use cosmic_text::{Style, Weight};

pub mod affine;
mod animation;
#[cfg(feature = "automation")]
pub mod automation;
mod chrome;
mod click_tracker;
pub mod color;
mod cursor;
pub mod debug;
mod drag_tracker;
mod frame;
mod frame_result;
mod fullscreen;
mod host_event;
#[cfg(feature = "winit")]
mod host_event_winit;
mod interaction;
mod keys;
pub mod layer;
pub mod layout;
mod measure;
mod nav;
mod preset;
pub mod projection;
pub mod render;
mod sense;
mod shadow;
mod style;
#[cfg(test)]
mod test_fonts;
mod theme;
#[cfg(feature = "winit")]
mod title_bar_winit;
mod typography;
mod ui_context;
mod widgets;

/// Counts allocations, for the tests that check a path allocates nothing.
#[cfg(test)]
#[path = "../tests/support/counting_alloc.rs"]
mod counting_alloc;

pub use affine::Affine2;
pub use animation::{AnimId, AnimSlot, AnimationState, Easing, ease, lerp, lerp_color};
pub use chrome::{
    AssetGridChrome, Background, ChromeTheme, CountBubbleChrome, DockChrome, DockSectionChrome,
    Edge, EdgeStyle, EdgeWidths, FloatingSurfaceChrome, GradientAxis, GroupListChrome,
    InspectorChrome, MenuBarChrome, MenuSheetChrome, QuadStyle, ScrollbarChrome, SheetChrome,
    SpanTabsChrome, SplitterChrome, StatusBarChrome, StructuralLine, SurfacePainter,
    TimelineChrome, TitleBarChrome, ToolbarChrome, ViewportMarksChrome, WindowChrome,
};
pub use click_tracker::{
    CLICK_SLOP, ClickTracker, DEFAULT_DOUBLE_CLICK_THRESHOLD, DEFAULT_HOLD_THRESHOLD,
};
pub use color::{Clear, ColorSpace, Hsva, Linear, Srgb};
#[cfg(feature = "forge-cursors")]
pub use cursor::CursorImage;
pub use cursor::{CURSOR_SIZE, CursorIcon, CursorState};
/// The entry point to layout inspection — see [`mod@debug`] for the full API.
pub use debug::DebugReport;
pub use drag_tracker::{DEFAULT_DRAG_THRESHOLD, DragTracker};
pub use frame::Frame;
pub use frame_result::{MAX_DT, NOMINAL_FRAME_DT, UiFrameResult};
pub use fullscreen::FullscreenState;
pub use host_event::{HeldModifiers, HostEvent, POINTER_AWAY, PointerButton};
#[cfg(feature = "winit")]
pub use host_event_winit::{PIXELS_PER_LINE, key_from_winit};
pub use interaction::{
    HitRegion, HitShape, InteractionScene, OrderKey, PointerPolicy, Response, WidgetId,
};
pub use keys::KeyState;
pub use layer::{Layer, LayerKind, LayerStack};
pub use measure::{
    ArrangeError, MeasureBuffer, MeasureConstraints, MeasureContext, MeasuredChild, MeasuredText,
    Measurement, TextMetrics,
};
pub use nav::{
    ArrowFocusNav, GamepadNav, KeyboardNav, ManualNav, NavInput, NavMap, map_gamepad, map_keyboard,
};
pub use preset::{ColorFamily, ColorSeed, NEUTRAL_CHROMA, ThemePreset, ThemeSeeds};
#[cfg(feature = "preset")]
pub use preset::{PRESET_FORMAT, PresetError};
pub use projection::{world_to_screen, world_to_screen_na};
#[cfg(feature = "headless")]
pub use render::HeadlessGpu;
pub use render::{
    AtlasId, Backdrop, BlurParams, CAPTURE_FORMAT, CAPTURE_SPACE, ColorEncoding, Compaction,
    NineSliceMeta, Placement, RenderStats, SpriteAtlas, SpriteError, SpriteId, TextContrast,
    UiRenderer, YuvColour, YuvMatrix, YuvPlane, YuvPlanes, YuvRange, capture_draw_list,
    capture_layers, capture_with, write_png,
};
#[cfg(feature = "phosphor-icons")]
pub use render::{
    IconFontId, IconGlyph, PhosphorIcon, icon_font_id, icon_glyph, register_icon_font,
};
pub use sense::Sensor;
pub use shadow::{BoxShadow, CornerRadii, ShadowInstance};
pub use style::{
    Ink, StyleKey, StyleOverlay, StyleResolver, StyleShape, StyleValue, TextSize, Tracking,
};
pub use theme::Theme;
pub use typography::{FontFamily, TextRole, TextStyle, Typography};
pub use ui_context::{AlignH, AlignV, FontSpec, TextInputOptions, UiContext, UiState};
pub use widgets::*;

/// Input state passed to UI for interaction.
#[derive(Clone)]
pub struct InputState {
    /// Pointer X position in logical pixels.
    pub mouse_x: f32,
    /// Pointer Y position in logical pixels.
    pub mouse_y: f32,
    /// Primary button is currently held.
    pub mouse_down: bool,
    /// Primary button went down this frame (press edge).
    pub mouse_clicked: bool,
    /// Primary button went up this frame (release edge).
    pub mouse_released: bool,
    /// On the frame of a primary-button press, how many presses its run of
    /// clicks has had: `1` for a lone click, `2` for a double, `3` for a
    /// triple. `0` on frames without a press. Computed by
    /// [`ClickTracker::update`]; a per-frame edge event like
    /// [`mouse_double_clicked`](Self::mouse_double_clicked). Text reads it to
    /// select a word on `2` and a paragraph on `3`.
    pub mouse_click_count: u32,
    /// True on the frame of a double-click (two presses of the primary button
    /// within the double-click threshold). Computed by [`ClickTracker::update`];
    /// a per-frame edge event (cleared by `end_frame`, zeroed by `consumed()`).
    /// `mouse_clicked` is also true on that same frame (the double-click press
    /// is still a click), so widgets that don't care about double-click don't
    /// need to change.
    pub mouse_double_clicked: bool,
    /// True while the primary button has been held past the hold threshold.
    /// Computed by [`ClickTracker::update`]. Latches `true` until release; the
    /// tracker re-asserts it each frame via `update`, so `end_frame` may safely
    /// clear it.
    pub mouse_held: bool,
    // ---- Right mouse button (context menus, alternate actions) ----
    /// Right button is currently held.
    pub mouse_right_down: bool,
    /// Right button went down this frame (press edge).
    pub mouse_right_clicked: bool,
    /// Right button went up this frame (release edge).
    pub mouse_right_released: bool,
    // ---- Middle mouse button (e.g. pan, close tab) ----
    /// Middle button is currently held.
    pub mouse_middle_down: bool,
    /// Middle button went down this frame (press edge).
    pub mouse_middle_clicked: bool,
    /// Middle button went up this frame (release edge).
    pub mouse_middle_released: bool,
    /// True while the pointer is dragging: the button has been held since a
    /// press and moved past the drag threshold. Computed each frame by
    /// [`DragTracker::update`]; defaults to `false`. Latches until release, so
    /// a drag that momentarily stops moving stays `true`. Widgets read this to
    /// distinguish a drag gesture from a click.
    pub is_dragging: bool,
    /// Per-frame pointer movement `[dx, dy]` (logical px) while [`is_dragging`].
    /// `[0, 0]` when not dragging (including sub-threshold jitter on a click).
    /// Computed by [`DragTracker::update`].
    ///
    /// [`is_dragging`]: InputState::is_dragging
    pub drag_delta: [f32; 2],
    /// Scroll wheel delta (positive = scroll up, negative = scroll down)
    pub scroll_delta: f32,
    /// Sideways scroll wheel delta, from a tilting wheel or a touchpad, in
    /// the same units as [`scroll_delta`](Self::scroll_delta) (positive =
    /// scroll left, negative = scroll right).
    pub scroll_delta_x: f32,
    /// Seconds since the previous drawn frame — the host's frame delta, read by
    /// time-based widgets (currently [`ScrollView`]'s
    /// easing). Set it once per frame alongside the pointer position, the way
    /// [`mouse_x`](Self::mouse_x) is set; interactive frames built through
    /// [`UiState::begin_frame`](crate::UiState::begin_frame) are stamped for you
    /// from the `dt` they were given.
    ///
    /// Defaults to one nominal 60 Hz frame
    /// ([`NOMINAL_FRAME_DT`]) rather than `0.0`, so a
    /// host that never runs a clock still animates smoothly instead of freezing.
    /// `0.0` therefore means *no time passed* — a paused or one-shot static
    /// frame — and time-based widgets apply their target immediately rather
    /// than easing toward it.
    ///
    /// Held state: like the modifier flags, it is **not** cleared by
    /// [`end_frame`](Self::end_frame), and [`consumed`](Self::consumed)
    /// preserves it so a lower layer still animates.
    pub frame_dt: f32,
    // Text input
    /// Committed text to insert at the caret this frame (UTF-8). Empty when
    /// no characters were typed; cleared by [`InputState::end_frame`].
    pub text_input: String,
    /// Backspace was pressed this frame (delete the char before the caret).
    pub backspace_pressed: bool,
    /// Enter/Return was pressed this frame (submit or newline).
    pub enter_pressed: bool,
    /// The in-progress IME composition ("preedit") string, shown inline and
    /// underlined inside the focused text field but NOT yet part of its value.
    /// `""` when not composing. Set by the windowing layer on `Ime::Preedit`;
    /// cleared (to `""`) on `Ime::Commit`/`Ime::Disabled`. This is held state
    /// (like the modifier flags), so [`InputState::end_frame`] does NOT clear
    /// it — the windowing layer owns its lifetime. Commit reuses the normal
    /// [`InputState::text_input`] insertion path.
    pub preedit: String,
    /// Byte range `[start, end]` within [`InputState::preedit`] that the IME
    /// marks as its cursor/selection (winit's `Ime::Preedit` second field). The
    /// inline caret is drawn at `start`. `None` → caret at the end of the
    /// preedit.
    pub preedit_cursor: Option<[usize; 2]>,
    /// True when the layer dispatcher has decided this input is already
    /// consumed by a higher layer (modal, popup, etc.). Widgets must treat
    /// this as if the mouse is not over them and not clicking. Widgets that
    /// use [`InputState::is_hovered`] get this for free; widgets that test
    /// `rect.contains(mouse_x, mouse_y)` directly should AND that with
    /// `!input.mouse_consumed`.
    pub mouse_consumed: bool,
    /// True when the wheel delta has been claimed by an inner scrollable
    /// (e.g. a `ScrollView` that actually changed offset, or one at a clamp
    /// boundary that absorbed the input). Outer scrollables should skip
    /// applying `scroll_delta` when this is set so wheel events don't
    /// "bubble out" of an inner viewport when the cursor is over it.
    pub scroll_consumed: bool,
    // ---- Keyboard events (for text editing) ----
    /// Arrow Left was pressed this frame.
    pub key_left: bool,
    /// Arrow Right was pressed this frame.
    pub key_right: bool,
    /// Home key was pressed this frame.
    pub key_home: bool,
    /// End key was pressed this frame.
    pub key_end: bool,
    /// Delete key was pressed this frame.
    pub key_delete: bool,
    /// Platform select-all shortcut (Ctrl+A, or Cmd+A on macOS) was pressed.
    pub key_select_all: bool,
    /// Platform cut shortcut (Ctrl+X, or Cmd+X on macOS) was pressed.
    pub key_cut: bool,
    /// Platform copy shortcut (Ctrl+C, or Cmd+C on macOS) was pressed.
    pub key_copy: bool,
    /// Platform paste shortcut (Ctrl+V, or Cmd+V on macOS) was pressed.
    pub key_paste: bool,
    /// Platform undo shortcut (Ctrl+Z, or Cmd+Z on macOS) was pressed.
    pub key_undo: bool,
    /// Platform redo shortcut (Ctrl+Shift+Z or Ctrl+Y, or Cmd+Shift+Z on
    /// macOS) was pressed.
    pub key_redo: bool,
    /// The host's clear-field shortcut was pressed: a focused text input
    /// empties entirely. No platform has a standard key for this; a host might
    /// bind Ctrl+U, which erases the line in a terminal.
    pub key_clear: bool,
    /// Tab key was pressed this frame. Drives focus navigation
    /// (Shift+Tab reverses via [`shift_pressed`](Self::shift_pressed)).
    pub key_tab: bool,
    /// Escape key was pressed this frame. Blurs the focused widget.
    pub key_escape: bool,
    /// Space key was pressed this frame.
    pub key_space: bool,
    /// Arrow Up was pressed this frame.
    pub key_up: bool,
    /// Arrow Down was pressed this frame.
    pub key_down: bool,
    /// Every key the host maps, held and with this frame's edges — for
    /// shortcuts on keys that have no named flag above (letters, punctuation,
    /// function keys). The host fills it through [`KeyState::key_event`]
    /// alongside the named flags; see [`KeyState`] for the mapping. Its edges
    /// are cleared by [`end_frame`](Self::end_frame), and a layer under a
    /// modal or popup sees no edges.
    pub keys: KeyState,
    /// Shift key is currently held.
    pub shift_pressed: bool,
    /// Ctrl (or Cmd on macOS) key is currently held.
    pub ctrl_pressed: bool,
    /// The Control key itself is held, on macOS too, where
    /// [`ctrl_pressed`](Self::ctrl_pressed) is Command: for the shortcuts
    /// that stay on Control there (Ctrl-Space to complete a word).
    pub control_down: bool,
    /// Alt (or Option on macOS) is currently held. Held state, like
    /// [`shift_pressed`](Self::shift_pressed)/[`ctrl_pressed`](Self::ctrl_pressed);
    /// cleared by the windowing layer on key-up, not by [`end_frame`](Self::end_frame).
    pub alt_down: bool,
    /// Alt went down this frame (press edge).
    ///
    /// Alt is the one modifier with an *edge* pair as well as a held flag,
    /// because a bare Alt tap is a gesture in its own right (arming a menu bar):
    /// a press and release that both land between two rendered frames would be
    /// invisible to held-only state. Mirroring the mouse's
    /// `mouse_down`/`mouse_clicked`/`mouse_released` triple is deliberate.
    /// Per-frame; cleared by [`end_frame`](Self::end_frame).
    pub alt_pressed: bool,
    /// Every Alt key came up this frame (release edge). See
    /// [`alt_pressed`](Self::alt_pressed). Per-frame; cleared by
    /// [`end_frame`](Self::end_frame).
    pub alt_released: bool,
    /// Device-agnostic navigation intents for this frame (directional, confirm,
    /// cancel, focus next/prev). Filled by a [`NavMap`] — passed to
    /// [`UiState::begin_frame`](crate::UiState::begin_frame) / [`Frame::new`] —
    /// from the raw fields above and/or a [`GamepadNav`] snapshot. The focus
    /// system and widgets read *these* rather than raw key names, so keyboard and
    /// gamepad share one vocabulary. Per-frame edges, cleared by [`end_frame`].
    ///
    /// [`end_frame`]: InputState::end_frame
    pub nav: NavInput,
}

impl Default for InputState {
    /// Every event field cleared, the held modifier flags `false`, and
    /// [`frame_dt`](Self::frame_dt) set to one nominal 60 Hz frame.
    ///
    /// Hand-written (rather than derived) **only** because of that clock
    /// default: a derived `Default` would leave the delta at `0.0`, which the
    /// time-based widgets read as "no time passed" and a host that never stamps
    /// a real delta would then see its scroll snap instead of glide. Adding a
    /// field to `InputState` therefore fails to compile here until it is listed
    /// — the compiler keeps this honest.
    fn default() -> Self {
        Self {
            mouse_x: 0.0,
            mouse_y: 0.0,
            mouse_down: false,
            mouse_clicked: false,
            mouse_released: false,
            mouse_click_count: 0,
            mouse_double_clicked: false,
            mouse_held: false,
            mouse_right_down: false,
            mouse_right_clicked: false,
            mouse_right_released: false,
            mouse_middle_down: false,
            mouse_middle_clicked: false,
            mouse_middle_released: false,
            is_dragging: false,
            drag_delta: [0.0, 0.0],
            scroll_delta: 0.0,
            scroll_delta_x: 0.0,
            frame_dt: crate::NOMINAL_FRAME_DT,
            text_input: String::new(),
            backspace_pressed: false,
            enter_pressed: false,
            preedit: String::new(),
            preedit_cursor: None,
            mouse_consumed: false,
            scroll_consumed: false,
            key_left: false,
            key_right: false,
            key_home: false,
            key_end: false,
            key_delete: false,
            key_select_all: false,
            key_cut: false,
            key_copy: false,
            key_paste: false,
            key_undo: false,
            key_redo: false,
            key_clear: false,
            key_tab: false,
            key_escape: false,
            key_space: false,
            key_up: false,
            key_down: false,
            keys: KeyState::default(),
            shift_pressed: false,
            ctrl_pressed: false,
            control_down: false,
            alt_down: false,
            alt_pressed: false,
            alt_released: false,
            nav: NavInput::default(),
        }
    }
}

impl InputState {
    /// Create an `InputState` with all fields cleared (same as `default()`).
    pub fn new() -> Self {
        Self::default()
    }

    /// Clear per-frame state (clicked, released, text input, scroll, keyboard events)
    pub fn end_frame(&mut self) {
        self.mouse_clicked = false;
        self.mouse_released = false;
        // Click-tracker outputs; the tracker re-asserts them each update call.
        self.mouse_click_count = 0;
        self.mouse_double_clicked = false;
        self.mouse_held = false;
        self.mouse_right_clicked = false;
        self.mouse_right_released = false;
        self.mouse_middle_clicked = false;
        self.mouse_middle_released = false;
        // Drag outputs are recomputed each frame by `DragTracker::update`; clear
        // them so a consumer that stops calling it (or never does) doesn't leave
        // a stale drag latched on.
        self.is_dragging = false;
        self.drag_delta = [0.0, 0.0];
        self.scroll_delta = 0.0;
        self.scroll_delta_x = 0.0;
        self.text_input.clear();
        self.backspace_pressed = false;
        self.enter_pressed = false;
        // `preedit`/`preedit_cursor` are deliberately NOT cleared here: the IME
        // composition is held state owned by the windowing layer (set on
        // `Ime::Preedit`, cleared on commit/disable), just like the modifiers.
        // `mouse_consumed` is a per-layer dispatch flag, not a per-frame
        // input event — it's set by the layer system every frame, so we
        // clear it here too for cleanliness.
        self.mouse_consumed = false;
        self.scroll_consumed = false;
        self.key_left = false;
        self.key_right = false;
        self.key_home = false;
        self.key_end = false;
        self.key_delete = false;
        self.key_select_all = false;
        self.key_cut = false;
        self.key_copy = false;
        self.key_paste = false;
        self.key_undo = false;
        self.key_redo = false;
        self.key_clear = false;
        self.key_tab = false;
        self.key_escape = false;
        self.key_space = false;
        self.key_up = false;
        self.key_down = false;
        self.keys.end_frame();
        // Alt's edges are per-frame events; `alt_down` is held state owned by the
        // windowing layer, so it is deliberately not cleared here.
        self.alt_pressed = false;
        self.alt_released = false;
        // Navigation intents are per-frame edges (like the key events they're
        // mapped from), so clear them too. The next frame's `NavMap` repopulates.
        self.nav = NavInput::default();
        // shift_pressed and ctrl_pressed are held-state, cleared by the
        // windowing layer on key-up; they persist across frames.
    }

    /// Check if a rectangle is hovered. Returns false when `mouse_consumed`
    /// is set (a higher-z layer captured the cursor).
    pub fn is_hovered(&self, x: f32, y: f32, width: f32, height: f32) -> bool {
        if self.mouse_consumed {
            return false;
        }
        self.mouse_x >= x
            && self.mouse_x < x + width
            && self.mouse_y >= y
            && self.mouse_y < y + height
    }

    /// A clone with only the pointer taken (`mouse_consumed`), for a widget
    /// that something on the same layer covers: unlike under a modal, the
    /// keyboard is still its own.
    pub(crate) fn without_pointer(&self) -> Self {
        Self {
            mouse_consumed: true,
            ..self.clone()
        }
    }

    /// Return a clone of this input that lower layers should see when a
    /// higher layer has captured input. Sets `mouse_consumed = true` and
    /// also zeroes scroll/click state so widgets that don't check the
    /// flag still won't fire.
    pub fn consumed(&self) -> Self {
        Self {
            mouse_consumed: true,
            scroll_consumed: true,
            mouse_clicked: false,
            mouse_released: false,
            mouse_click_count: 0,
            mouse_double_clicked: false,
            mouse_held: false,
            mouse_right_clicked: false,
            mouse_right_released: false,
            mouse_middle_clicked: false,
            mouse_middle_released: false,
            // A layer under a modal/popup must not see an in-progress drag.
            is_dragging: false,
            drag_delta: [0.0, 0.0],
            scroll_delta: 0.0,
            scroll_delta_x: 0.0,
            text_input: String::new(),
            backspace_pressed: false,
            enter_pressed: false,
            // A layer under a modal/popup must not see the composition either.
            preedit: String::new(),
            preedit_cursor: None,
            key_left: false,
            key_right: false,
            key_home: false,
            key_end: false,
            key_delete: false,
            key_tab: false,
            key_escape: false,
            key_space: false,
            key_up: false,
            key_down: false,
            keys: self.keys.without_edges(),
            // A layer under a modal/popup must not navigate either.
            nav: NavInput::default(),
            // Alt's edges are events, not modifier state; `alt_down` is
            // preserved by the `..self.clone()` below.
            alt_pressed: false,
            alt_released: false,
            // shift/ctrl/alt are modifier state, not events — preserve them
            // so modals that have text inputs still see modifier keys.
            ..self.clone()
        }
    }
}

#[cfg(test)]
mod input_state_tests {
    use super::InputState;

    fn right_pressed() -> InputState {
        InputState {
            mouse_right_down: true,
            mouse_right_clicked: true,
            ..InputState::default()
        }
    }

    fn middle_pressed() -> InputState {
        InputState {
            mouse_middle_down: true,
            mouse_middle_clicked: true,
            ..InputState::default()
        }
    }

    #[test]
    fn right_click_edge_cleared_by_end_frame() {
        let mut i = right_pressed();
        i.end_frame();
        assert!(!i.mouse_right_clicked);
        assert!(!i.mouse_right_released);
        // down-state not cleared by end_frame (it's held state)
        assert!(i.mouse_right_down);
    }

    #[test]
    fn middle_click_edge_cleared_by_end_frame() {
        let mut i = middle_pressed();
        i.end_frame();
        assert!(!i.mouse_middle_clicked);
        assert!(!i.mouse_middle_released);
        assert!(i.mouse_middle_down);
    }

    #[test]
    fn consumed_zeros_right_click_edges() {
        let i = right_pressed();
        let c = i.consumed();
        assert!(c.mouse_consumed);
        assert!(
            !c.mouse_right_clicked,
            "consumed must zero right click edge"
        );
        assert!(!c.mouse_right_released);
        // held-state passes through so other logic can see the button is down
        assert!(c.mouse_right_down, "consumed preserves down-state");
    }

    #[test]
    fn consumed_zeros_middle_click_edges() {
        let i = middle_pressed();
        let c = i.consumed();
        assert!(!c.mouse_middle_clicked);
        assert!(!c.mouse_middle_released);
        assert!(c.mouse_middle_down);
    }

    #[test]
    fn right_release_edge_cleared_by_end_frame() {
        let mut i = InputState {
            mouse_right_released: true,
            ..InputState::default()
        };
        i.end_frame();
        assert!(!i.mouse_right_released);
    }

    // ---- IME preedit ----

    #[test]
    fn preedit_survives_end_frame() {
        // The composition is held state owned by the windowing layer, like the
        // modifiers — end_frame must NOT drop it mid-composition.
        let mut i = InputState {
            preedit: "ㄓㄨ".into(),
            preedit_cursor: Some([3, 3]),
            ..InputState::default()
        };
        i.end_frame();
        assert_eq!(i.preedit, "ㄓㄨ", "preedit must persist across end_frame");
        assert_eq!(i.preedit_cursor, Some([3, 3]));
    }

    #[test]
    fn consumed_clears_preedit() {
        // A layer beneath a modal must not see the composition.
        let i = InputState {
            preedit: "ㄓㄨ".into(),
            preedit_cursor: Some([3, 3]),
            ..InputState::default()
        };
        let c = i.consumed();
        assert!(c.preedit.is_empty(), "consumed must clear preedit");
        assert_eq!(c.preedit_cursor, None);
    }

    // ---- Alt: held state plus edges ----

    #[test]
    fn alt_edges_cleared_by_end_frame_but_held_state_persists() {
        let mut i = InputState {
            alt_down: true,
            alt_pressed: true,
            alt_released: false,
            ..InputState::default()
        };
        i.end_frame();
        assert!(!i.alt_pressed, "press edge is a per-frame event");
        assert!(!i.alt_released);
        assert!(i.alt_down, "alt_down is held state, not a per-frame event");
    }

    #[test]
    fn alt_release_edge_cleared_by_end_frame() {
        let mut i = InputState {
            alt_released: true,
            ..InputState::default()
        };
        i.end_frame();
        assert!(!i.alt_released);
    }

    #[test]
    fn consumed_zeros_alt_edges_but_preserves_alt_down() {
        // A layer under a modal must not see Alt as a gesture, but a text field
        // there still needs to know the modifier is held.
        let i = InputState {
            alt_down: true,
            alt_pressed: true,
            alt_released: true,
            ..InputState::default()
        };
        let c = i.consumed();
        assert!(!c.alt_pressed, "consumed must zero the Alt press edge");
        assert!(!c.alt_released, "consumed must zero the Alt release edge");
        assert!(c.alt_down, "consumed preserves held modifier state");
    }

    #[test]
    fn a_bare_alt_tap_is_observable_for_exactly_one_frame() {
        // The reason Alt carries edges as well as held state: a press and release
        // that both arrive between two rendered frames would otherwise be
        // invisible. The tap is observable for exactly the frame it lands in.
        let mut i = InputState {
            alt_down: false, // already up again by the time the frame renders
            alt_pressed: true,
            alt_released: true,
            ..InputState::default()
        };
        assert!(
            i.alt_pressed && i.alt_released,
            "the tap is visible on the frame it lands in"
        );
        i.end_frame();
        assert!(
            !i.alt_pressed && !i.alt_released,
            "and gone the next, so one tap cannot arm the bar twice"
        );
    }

    // ---- frame clock (`frame_dt`) ----

    #[test]
    fn default_input_carries_a_nominal_frame_clock() {
        // Not `0.0`: a host that never stamps a real delta must still animate
        // (a `0.0` delta means "no time passed", i.e. snap the target). See the
        // hand-written `Default` impl for why this is not derived.
        assert_eq!(InputState::default().frame_dt, crate::NOMINAL_FRAME_DT);
        assert_eq!(InputState::new().frame_dt, crate::NOMINAL_FRAME_DT);
        const { assert!(crate::NOMINAL_FRAME_DT > 0.0) };
    }

    #[test]
    fn frame_clock_is_held_state_that_survives_the_frame_and_layers() {
        let mut i = InputState {
            frame_dt: 0.004,
            ..InputState::default()
        };
        i.end_frame();
        assert_eq!(i.frame_dt, 0.004, "held state, like the modifiers");
        // A layer beneath a modal still animates, so the clock must survive the
        // `consumed()` clone as well.
        assert_eq!(i.consumed().frame_dt, 0.004);
    }

    #[test]
    fn a_sideways_wheel_is_a_frame_event_a_layer_beneath_does_not_see() {
        let mut i = InputState {
            scroll_delta_x: -2.0,
            ..InputState::default()
        };
        assert_eq!(i.consumed().scroll_delta_x, 0.0);
        i.end_frame();
        assert_eq!(i.scroll_delta_x, 0.0);
    }
}

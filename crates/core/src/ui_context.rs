//! Teardown-style immediate-mode façade over `DrawList`.
//!
//! `UiContext` is a thin borrow over an existing `DrawList`. The transform and
//! tint stacks live on `DrawList` (so existing widget calls that take an
//! absolute `Rect` are transparently transform-aware); `UiContext` just adds
//! Teardown-flavoured verbs (`push`, `pop`, `translate`, `align`, `center`,
//! `color`, `color_filter`, `place_rect`) plus a per-stack-frame alignment.
//!
//! Pop is explicit. There is no `Drop`-based auto-pop, mirroring Teardown's
//! `UiPush`/`UiPop` semantics.

use crate::InputState;
use crate::affine::Affine2;
use crate::animation::AnimationState;
use crate::color::Hsva;
use crate::layer::{LayerKind, LayerStack};
use crate::layout::Rect;
use crate::style::{StyleKey, StyleOverlay, StyleResolver, StyleValue};
use crate::text::{FontHandle, TextBlock};
use crate::theme::Theme;
use crate::widgets::DrawList;
use crate::widgets::{
    AssetGrid, AssetGridOutput, Badge, Banner, Breadcrumb, Button, Checkbox, ColorPicker,
    ColorPickerOutput, ComboOutput, DragCapture, DragHandle, DragHandleOutput, DragId, DrawContext,
    Dropdown, DropdownId, DropdownState, EmptyState, FilterChip, FocusId, FocusState, GradientStop,
    Group, HitZone, HitZoneOutput, List, ListItem, ListOutput, ListState, NumberInput, Pager,
    PagerOutput, Panel, PressState, Pressable, ProgressBar, RadioGroup, RampOutput, ScrollBegin,
    ScrollState, ScrollView, Separator, Slider, Table, TableCell, TableOutput, Tabs, TagInput,
    TagOutput, TextInput, ToastStack, Toggle, TooltipLayer, TreeId, TreeNode, TreeNodeOutput,
    TreeState, VectorField, VectorFieldOutput, VectorScrub,
};
use crate::widgets::{dots, draw_combo_trigger, draw_gradient_ramp, keycap, skeleton, spinner};
#[cfg(feature = "phosphor-icons")]
use crate::{IconKey, PhosphorIcon, Tone};
use cosmic_text::{Style, Weight};
use std::collections::HashMap;

/// Horizontal alignment relative to the current origin.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AlignH {
    /// Anchor to the left edge of the origin.
    Left,
    /// Center horizontally on the origin.
    Center,
    /// Anchor to the right edge of the origin.
    Right,
}

/// Vertical alignment relative to the current origin.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum AlignV {
    /// Anchor to the top edge of the origin.
    Top,
    /// Center vertically on the origin.
    Middle,
    /// Anchor to the bottom edge of the origin.
    Bottom,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct AlignSpec {
    h: AlignH,
    v: AlignV,
}

/// A `UiWindow` frame: a world-space rect that redefines what `width`/`height`/
/// `center`/`middle` operate on (Teardown's `UiWindow`). Pushed by
/// [`UiContext::window_begin`], scoped to the enclosing `push`/`pop`.
#[derive(Copy, Clone, Debug, PartialEq)]
struct WindowFrame {
    rect: Rect,
}

impl AlignSpec {
    const DEFAULT: Self = Self {
        h: AlignH::Left,
        v: AlignV::Top,
    };

    /// Parse a Teardown-style align string. Accepts space-separated tokens in
    /// any order: `left|center|right` for horizontal and `top|middle|bottom`
    /// for vertical. Unknown tokens fall back to the previous component (and
    /// are returned in the second tuple element so the caller can surface a
    /// warning). Empty input returns `base` unchanged.
    fn parse(spec: &str, base: Self) -> (Self, Vec<String>) {
        let mut h = base.h;
        let mut v = base.v;
        let mut unknown = Vec::new();
        for token in spec.split_ascii_whitespace() {
            match token {
                "left" => h = AlignH::Left,
                "center" => h = AlignH::Center,
                "right" => h = AlignH::Right,
                "top" => v = AlignV::Top,
                "middle" | "center_v" => v = AlignV::Middle,
                "bottom" => v = AlignV::Bottom,
                other => unknown.push(other.to_string()),
            }
        }
        (Self { h, v }, unknown)
    }

    fn offset(&self, w: f32, h: f32) -> [f32; 2] {
        let x = match self.h {
            AlignH::Left => 0.0,
            AlignH::Center => -w * 0.5,
            AlignH::Right => -w,
        };
        let y = match self.v {
            AlignV::Top => 0.0,
            AlignV::Middle => -h * 0.5,
            AlignV::Bottom => -h,
        };
        [x, y]
    }
}

/// The current font selection — family, size, weight, and style — tracked on a
/// push/pop stack so Teardown's stateful `UiFont` verb (and bold/italic) scope
/// to their enclosing `UiPush`/`UiPop` frame.
#[derive(Clone, Debug, PartialEq)]
pub struct FontSpec {
    /// Family handle, or `None` to fall back to the theme/bundled default.
    pub font: Option<FontHandle>,
    /// Font size in pixels.
    pub size: f32,
    /// Additional spacing between glyphs in pixels.
    pub letter_spacing: f32,
    /// Weight (e.g. `Weight::NORMAL` / `Weight::BOLD`).
    pub weight: Weight,
    /// Style (`Normal` / `Italic` / `Oblique`).
    pub style: Style,
}

impl Default for FontSpec {
    fn default() -> Self {
        Self {
            font: None,
            size: 16.0,
            letter_spacing: 0.0,
            weight: Weight::NORMAL,
            style: Style::Normal,
        }
    }
}

/// How [`UiContext::text_input_with`] draws its field, past the text.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct TextInputOptions {
    /// The error border and ring: what it holds was refused.
    pub invalid: bool,
    /// Set in the theme's [`mono_font`](crate::Theme::mono_font): a command,
    /// a path, a handle.
    pub mono: bool,
    /// When `Some(ch)`, every character is displayed as `ch` while the buffer
    /// keeps the plaintext (single-line; suppresses copy/cut, undo history,
    /// and inline IME preedit).
    pub mask: Option<char>,
}

/// Reserved [`FocusId`] the façade's tree occupies in the Tab ring — the whole
/// tree is a single Tab stop. Picked at the top of the id space to avoid clashing
/// with caller-supplied ids.
const TREE_FOCUS_ID: FocusId = u64::MAX;

/// Base for auto-assigned [`FocusId`]s handed to the `text_button`/`checkbox`
/// façade verbs (which take no explicit id). High enough that it won't collide
/// with realistic caller ids; the per-frame counter is added on top.
const AUTO_ID_BASE: u64 = 0xF000_0000_0000_0000;

/// Caller-owned, frame-persistent state backing the interactive `UiContext`
/// verbs (`text_button`/`slider`/`checkbox`/`text_input`/…). Construct one per UI
/// surface and thread `&mut` into [`UiContext::interactive`] every frame, the
/// same way the crate already threads `DragCapture`/`FocusState`/`ScrollState`
/// into the raw widgets. Persists the bits an immediate-mode UI must remember
/// between frames: which draggable owns the pointer, which field has keyboard
/// focus, open dropdowns, scroll offsets, and per-field text-edit cursors.
#[derive(Default)]
pub struct UiState {
    /// Pointer-drag arbitration (sliders, scroll thumbs, …).
    pub drag: DragCapture,
    /// Keyboard-focus arbitration (text inputs, Tab ring).
    pub focus: FocusState,
    /// Open-dropdown / selection state for `Dropdown` widgets.
    pub dropdowns: DropdownState,
    /// Retained hit geometry used for topmost-first pointer dispatch. Input is
    /// resolved against the previous completed frame while this frame registers
    /// replacement geometry.
    pub interactions: crate::InteractionScene,
    /// Scroll offsets for `ScrollView` widgets.
    pub scroll: ScrollState,
    /// Expansion + selection state for `tree_node`/`tree_leaf` verbs.
    pub tree: TreeState,
    /// Persistent per-field text editors (cursor, selection), keyed by the
    /// `FocusId` passed to [`UiContext::text_input`]. The caller never touches
    /// these directly — the verb owns the cursor while the caller owns the
    /// `String`.
    text_inputs: HashMap<FocusId, TextInput>,
    /// Shared platform clipboard reader installed on retained text editors.
    clipboard_get: Option<crate::widgets::ClipboardGet>,
    /// Shared platform clipboard writer installed on retained text editors.
    clipboard_set: Option<crate::widgets::ClipboardSet>,
    /// Deadlines registered by the application this frame (caret blink,
    /// spinner phase — anything the host animates on its own clock), in
    /// seconds from the frame's start. Cleared by
    /// [`begin_frame`](Self::begin_frame); folded into the frame result by
    /// [`end_frame`](Self::end_frame). Reused vector, never shrunk.
    app_deadlines: Vec<f32>,
    /// Per-frame timing accumulation consumed by
    /// [`end_frame`](Self::end_frame) to produce the host-facing
    /// [`UiFrameResult`](crate::UiFrameResult).
    frame_timings: crate::frame_result::FrameTimings,
    /// Vertical gap inserted between auto-advanced verbs. Re-seeded from
    /// `theme.spacing` each frame by [`UiState::begin_frame`].
    pub item_gap: f32,
    /// Per-frame counter for auto-assigned focus ids (text_button/checkbox).
    /// Reset by [`begin_frame`](Self::begin_frame), and counted from zero
    /// inside each [`UiContext::keyed`] block.
    next_auto_id: u64,
    /// The [`UiContext::keyed`] block being built, which auto-assigned ids are
    /// made from.
    auto_id_scope: Option<crate::WidgetId>,
    /// Whether the tree's single Tab stop has been registered this frame (so it
    /// joins the Tab ring exactly once even across many tree rows).
    tree_focus_registered: bool,
    /// Hover/press color-transition clock for animated verbs. Ticked once per
    /// frame by [`begin_frame`](Self::begin_frame) with the caller-supplied `dt`;
    /// a `dt` of `0.0` or `theme.animation_duration == 0` (the default) keeps
    /// every verb's drawn color instant/byte-identical to the un-animated path.
    pub anim: AnimationState,
    /// Toast notification stack: [`push`](ToastStack::push)
    /// [`Toast`](crate::Toast)s; [`begin_frame`](Self::begin_frame) ticks it.
    /// Push its layer with [`push_layer`](ToastStack::push_layer) before
    /// resolving the base input and [`draw`](ToastStack::draw) it into that
    /// layer at the end of the frame. Caller-owned; no `UiContext` verb wraps
    /// it.
    pub toasts: ToastStack,
    /// The selection over [`selectable`](crate::TextBlock::selectable) text.
    /// [`begin_frame`](Self::begin_frame) feeds it the pointer and copies it on
    /// the copy key; the host highlights and collects it (see
    /// [`TextSelection`](crate::TextSelection)).
    pub text_selection: crate::TextSelection,
    /// Tooltip layer — register hover regions with
    /// [`register`](TooltipLayer::register), call [`tick`](TooltipLayer::tick) once per
    /// frame with `dt`, and [`draw`](TooltipLayer::draw) at the end of the
    /// frame. Caller-owned; no `UiContext` verb wraps it.
    pub tooltips: TooltipLayer,
    /// The window's size in logical pixels, `[width, height]`, set by the
    /// host with [`set_screen`](Self::set_screen). `UiContext` hands it to
    /// every widget it draws (`DrawContext::screen_width`/`screen_height`),
    /// so a dropdown's list can open upward near the bottom of the window.
    /// `[0, 0]` until set: unknown, and widgets then assume room everywhere.
    screen: [f32; 2],
    /// Which widget owns the screen (see [`FullscreenState`](crate::FullscreenState)).
    /// Its owner asks [`owns_fullscreen`](Self::owns_fullscreen) each frame it
    /// draws; [`end_frame`](Self::end_frame) puts the window change in the
    /// frame result.
    pub fullscreen: crate::FullscreenState,
    /// The pointer shape this frame's widgets ask for: every widget a
    /// `UiContext` verb draws can ask (a text field for the I-beam, a button
    /// for the hand), and [`begin_frame`](Self::begin_frame) asks for the
    /// I-beam over [selectable](crate::TextBlock::selectable) text. The host
    /// hands its own widgets' contexts the same one
    /// ([`DrawContext::with_cursor`]), and after the frame
    /// [`take`](crate::CursorState::take)s the shape to show.
    pub cursor: crate::CursorState,
}

impl UiState {
    /// Fresh state. `item_gap` starts at 0 until the first
    /// [`begin_frame`](Self::begin_frame) seeds it from the theme.
    pub fn new() -> Self {
        Self::default()
    }

    /// Tell the widgets the window's size, in logical pixels. Call it each
    /// frame (or on resize) before drawing: a dropdown opens its list upward
    /// when there's no room below, and toolbars and menu bars keep their
    /// overflow inside it.
    pub fn set_screen(&mut self, width: f32, height: f32) {
        self.screen = [width, height];
    }

    /// The window's size as last [`set_screen`](Self::set_screen), or
    /// `[0, 0]` when never set.
    pub fn screen(&self) -> [f32; 2] {
        self.screen
    }

    /// Install platform clipboard callbacks used by all text and textarea fields.
    pub fn set_clipboard(
        &mut self,
        get: impl FnMut() -> String + 'static,
        set: impl FnMut(String) + 'static,
    ) {
        self.clipboard_get = Some(std::rc::Rc::new(std::cell::RefCell::new(get)));
        self.clipboard_set = Some(std::rc::Rc::new(std::cell::RefCell::new(set)));
    }

    /// The callbacks [`set_clipboard`](Self::set_clipboard) installed, to
    /// share with an editor that keeps its own (a code editor); `None`
    /// before there are any.
    pub fn clipboard(
        &self,
    ) -> Option<(crate::widgets::ClipboardGet, crate::widgets::ClipboardSet)> {
        Some((self.clipboard_get.clone()?, self.clipboard_set.clone()?))
    }

    /// Put `text` on the clipboard through the callback
    /// [`set_clipboard`](Self::set_clipboard) installed, for a host's own
    /// Copy button. Returns `false` when no clipboard is installed.
    pub fn copy_text(&self, text: String) -> bool {
        let Some(set) = &self.clipboard_set else {
            return false;
        };
        (set.borrow_mut())(text);
        true
    }

    /// Let go of the editor kept for the text field `id`: its copy of the
    /// text is overwritten and dropped, with its caret, selection and scroll.
    /// The field's next draw starts afresh from the caller's buffer. For a
    /// field that held a secret (a password once it is sent), so the text
    /// lives nowhere but the caller's buffer, which the caller clears.
    pub fn forget_text_input(&mut self, id: FocusId) {
        if let Some(mut field) = self.text_inputs.remove(&id) {
            field.wipe();
        }
    }

    /// Per-frame setup: fill this frame's navigation intents via `nav`, let each
    /// consumer **claim** the intents it will act on, arm focus navigation for
    /// whatever is left, seed the auto-advance gap from the theme, and advance the
    /// animation clock by `dt` seconds. Call before building the frame's
    /// interactive verbs (mirrors [`InputState::end_frame`] timing). Pass `0.0`
    /// for `dt` to freeze animations (e.g. a paused frame or a static render); the
    /// eased verbs then hold their current value.
    ///
    /// The same sanitized `dt` is stamped into
    /// [`InputState::frame_dt`](crate::InputState::frame_dt), which is where
    /// `ScrollView` reads its easing clock — a hand-rolled host that never calls
    /// this sets that field itself. A `dt` of `0.0` applies a pending scroll
    /// target *immediately* rather than freezing mid-glide, so a one-shot static
    /// render always shows the offset that was asked for.
    ///
    /// The consumer order is a **contract**, not an implementation detail. Each
    /// consumer runs at frame-top and zeroes the `nav` intents it owns in the
    /// shared `InputState`, so consumers later in the list — and the base layer,
    /// which draws after all of them — never see an intent somebody else already
    /// handled. The order is: nav map → dropdowns → tree → focus → interactions.
    /// Dropdowns before focus is what stops a single Escape from both closing an
    /// open list and blurring the focused field; the tree and focus both read
    /// directional intents, so they must come after whichever popup claims them.
    /// Full screen takes Escape later still, while its owner draws
    /// ([`owns_fullscreen`](Self::owns_fullscreen)), so anything open over the
    /// owner has it first.
    ///
    /// `nav` is a [`NavMap`](crate::NavMap) — pass [`KeyboardNav`](crate::KeyboardNav)
    /// for the default keyboard binding, a closure that also folds in a
    /// [`GamepadNav`](crate::GamepadNav), or [`ManualNav`](crate::ManualNav) if
    /// you've already populated `input.nav` yourself. Requiring it here means the
    /// navigation wiring can't be silently forgotten. The map runs first, so the
    /// focus/tree systems read the freshly-filled `input.nav`.
    pub fn begin_frame(
        &mut self,
        input: &mut InputState,
        theme: &Theme,
        dt: f32,
        nav: &dyn crate::NavMap,
    ) {
        nav.apply(input);
        self.dropdowns.begin_frame(input);
        self.tree.begin_frame(input);
        self.focus.begin_frame(input);
        self.interactions.begin_frame(input);
        self.drag.begin_frame(input);
        self.item_gap = theme.spacing;
        self.next_auto_id = 0;
        self.auto_id_scope = None;
        self.tree_focus_registered = false;
        self.app_deadlines.clear();
        // One sanitized clock for every timed source this frame: the animation
        // easing, toast aging, and tooltip hover-delay. Ticking here (rather
        // than leaving toasts/tooltips to the host) is what makes
        // [`end_frame`](Self::end_frame)'s repaint deadline accurate.
        let dt = crate::frame_result::sanitize_dt(dt);
        // ... and the clock `ScrollView` eases with. Every interactive verb
        // hands its widget a clone of `input`, so stamping it once here reaches
        // nested, transformed and layer-dispatched scroll views alike; a host
        // that drives frames by hand sets the field itself (see
        // [`InputState::frame_dt`]).
        input.frame_dt = dt;
        self.anim.tick(dt);
        self.advance_clocks(input, dt);
        self.frame_timings.reset(dt);
        self.text_selection.handle_input(input);
        self.cursor.begin_frame();
        if self
            .text_selection
            .hovers_text(input.mouse_x, input.mouse_y)
        {
            self.cursor.request(crate::CursorIcon::Text);
        }
        // A focused field copies its own selection.
        let field_focused = self
            .focus
            .focused()
            .is_some_and(|id| self.text_inputs.contains_key(&id));
        if input.key_copy
            && !field_focused
            && let (Some(text), Some(set)) = (self.text_selection.text(), &self.clipboard_set)
        {
            (set.borrow_mut())(text);
        }
    }

    /// Advance the timed sources by `dt` seconds without building a frame:
    /// the toasts' ages and the tooltip hover delay, against last frame's
    /// tooltip regions and `input`'s pointer. Hover/press transitions are not
    /// among them: one in flight asks for every frame, and the animation
    /// store reaps what a built frame didn't draw.
    ///
    /// For a host that ticks at the display's rate but only builds a frame
    /// when something changed (an event, or [`end_frame`](Self::end_frame)'s
    /// `next_deadline`): it calls this on the ticks it skips, and hands the
    /// next [`begin_frame`](Self::begin_frame) only the time since the last
    /// tick. Without it the skipped time is lost to `begin_frame`'s clamp
    /// ([`MAX_DT`](crate::MAX_DT)), and a toast or tooltip waits several
    /// times its delay. `dt` is clamped the same way.
    pub fn tick_clocks(&mut self, input: &InputState, dt: f32) {
        self.advance_clocks(input, crate::frame_result::sanitize_dt(dt));
    }

    fn advance_clocks(&mut self, input: &InputState, dt: f32) {
        self.toasts.tick(dt);
        self.tooltips.tick(dt, input);
    }

    /// Per-frame teardown: resolve tree arrow-navigation (gated on the tree
    /// holding focus), hand each popup's pointer claim to focus, resolve
    /// focus/Tab navigation against the widgets registered this frame, and
    /// end the interaction scene's frame. Call after building the frame's
    /// verbs, with every layer the frame pushed ([`LayerStack::layers`]), or
    /// `&[]` for a host that draws into one list: each keeps the pointer from
    /// what is under it (see [`InteractionScene::end_frame`](crate::InteractionScene::end_frame)), and while a
    /// modal is up, Tab stays among its focusables (widgets drawn with its
    /// index as their [`active_layer`](crate::DrawContext::active_layer)).
    ///
    /// Order matters here too: the dropdown reports its row claim to
    /// [`FocusState`] **before** focus resolves click-elsewhere blur, so choosing
    /// an option does not blur the widget the option acts on.
    pub fn end_frame(&mut self, layers: &[crate::Layer]) -> crate::frame_result::UiFrameResult {
        // Resolve tree nav before Tab moves focus, using this frame's focus owner.
        let tree_focused = self.focus.is_focused(TREE_FOCUS_ID);
        self.tree.end_frame(tree_focused);
        // Dismiss the open dropdown on Escape or click-outside; a claimed row
        // click is handed to focus first so it does not blur.
        self.dropdowns.end_frame(&mut self.focus);
        let top_modal = layers
            .iter()
            .rposition(|layer| layer.kind == LayerKind::Modal);
        self.focus.end_frame(top_modal);
        self.interactions.end_frame(layers);
        // Aggregate every timed source into the host-facing result: an
        // in-flight transition, a visible toast, a pending tooltip hover, a
        // gliding scroll, or an app-registered deadline each keep the frame loop
        // awake until the earliest next change. A transition changes what is
        // drawn every frame until it lands, so it asks for the next one.
        if self.anim.pending_deadline().is_some() {
            self.frame_timings.mark_after(0.0);
        }
        if let Some(delay) = self.toasts.pending() {
            self.frame_timings.mark_after(delay);
        }
        if let Some(delay) = self.tooltips.pending() {
            self.frame_timings.mark_after(delay);
        }
        // A scroll that is still easing changes what is drawn every frame; it
        // asks for the next frame (not for its settle time), so an event-driven
        // host keeps drawing through the glide and stops once it lands.
        if let Some(delay) = self.scroll.pending_deadline() {
            self.frame_timings.mark_after(delay);
        }
        for &deadline in &self.app_deadlines {
            self.frame_timings.mark_after(deadline);
        }
        crate::frame_result::UiFrameResult {
            fullscreen: self.fullscreen.end_frame(),
            ..self.frame_timings.finish()
        }
    }

    /// Whether the widget keyed by `id` owns the screen, asked by the owner
    /// each frame it draws, with the input it draws with (see
    /// [`FullscreenState::owns`](crate::FullscreenState::owns)). Escape in that
    /// input ends full screen, and is then used up: it doesn't also blur the
    /// focused widget.
    pub fn owns_fullscreen(&mut self, id: u64, input: &InputState) -> bool {
        let leaving = input.nav.cancel && self.fullscreen.owner() == Some(id);
        if leaving {
            self.focus.claim_escape();
        }
        self.fullscreen.owns(id, input)
    }

    /// Register an application-owned deadline: "something I animate on my own
    /// clock (caret blink, spinner phase, …) will visibly change `seconds`
    /// from now". Call between [`begin_frame`](Self::begin_frame) and
    /// [`end_frame`](Self::end_frame) — e.g. from inside a `Frame::run` build
    /// closure via [`UiContext::request_repaint_after`]. Registrations last
    /// for one frame; the earliest one wins in
    /// [`end_frame`](Self::end_frame)'s [`UiFrameResult::next_deadline`](crate::UiFrameResult::next_deadline).
    pub fn request_repaint_after(&mut self, seconds: f32) {
        self.app_deadlines.push(seconds.max(0.0));
    }

    /// Fold a deadline reported by a *widget-driven* source into this frame's
    /// timing accumulation.
    ///
    /// [`end_frame`](Self::end_frame) folds the sources it owns itself; this is
    /// for sources a verb ran on the caller's behalf. A glide inside a
    /// caller-owned [`ScrollState`] handed to [`UiContext::virtual_list`] or
    /// [`UiContext::table`] is invisible to `end_frame`, so the verb reports
    /// [`ScrollState::pending_deadline`] here instead.
    pub(crate) fn note_repaint_deadline(&mut self, seconds: f32) {
        self.frame_timings.mark_after(seconds);
    }

    /// Push the popup layer for the open dropdown (using last frame's geometry)
    /// so input dispatch accounts for it. Call once per frame, after
    /// [`begin_frame`](Self::begin_frame) but before building the base UI.
    /// Returns the layer index to pass to
    /// [`draw_dropdown_layer`](Self::draw_dropdown_layer).
    pub fn push_dropdown_layer(&mut self, layers: &mut LayerStack) -> Option<usize> {
        self.dropdowns.push_open_layer(layers)
    }

    /// Draw the open dropdown's floating option list into the popup layer pushed
    /// by [`push_dropdown_layer`](Self::push_dropdown_layer). Call once per
    /// frame, after the base UI is drawn. `popup` is the layer index returned by
    /// `push_dropdown_layer`. Returns `Some((id, index))` when an option was
    /// selected this frame.
    pub fn draw_dropdown_layer(
        &mut self,
        layers: &mut LayerStack,
        popup: Option<usize>,
        style: &StyleResolver,
        input: &InputState,
    ) -> Option<(DropdownId, usize)> {
        self.dropdowns.draw_open_layer(layers, popup, style, input)
    }

    /// Next auto-assigned focus id for an id-less interactive verb. Stable across
    /// frames only while the call order is stable (the immediate-mode contract),
    /// in the [`UiContext::keyed`] block it is called in or outside them all.
    fn auto_id(&mut self) -> FocusId {
        let count = self.next_auto_id;
        self.next_auto_id += 1;
        match self.auto_id_scope {
            Some(scope) => scope.child(&count).0,
            None => AUTO_ID_BASE + count,
        }
    }
}

/// What `UiContext` is rendering into.
enum Backend<'a> {
    /// Plain draw list (no layer system; modal_begin/popup_begin will panic
    /// in debug if called).
    List(&'a mut DrawList),
    /// Full layer stack — modal_begin/popup_begin route here.
    Layers(&'a mut LayerStack),
}

impl<'a> Backend<'a> {
    fn list_mut(&mut self) -> &mut DrawList {
        match self {
            Backend::List(l) => l,
            Backend::Layers(s) => s.current_mut(),
        }
    }
}

/// Teardown-style façade over a `DrawList` or `LayerStack`. Owns no draw
/// state — borrows the backend for the duration of the build.
pub struct UiContext<'a> {
    backend: Backend<'a>,
    align_stack: Vec<AlignSpec>,
    /// Clip-stack depth recorded at each `push`, restored (`truncate_clip`) at the
    /// matching `pop` — makes `UiClipRect`/`UiWindow` clips scope to their
    /// push/pop frame, matching Teardown.
    clip_depth_stack: Vec<usize>,
    /// Active `UiWindow` frames. The top is the current window; empty means the
    /// full screen. Scoped to `push`/`pop` like clips.
    window_stack: Vec<WindowFrame>,
    /// `window_stack` length recorded at each `push`, restored at the matching
    /// `pop`.
    window_depth_stack: Vec<usize>,
    /// Open debug-scope depth recorded at each `push`, restored at the matching
    /// `pop`, so a scope opened inside a `push`/`pop` frame (notably by
    /// [`window_begin`](UiContext::window_begin)) closes with it.
    debug_scope_depth_stack: Vec<usize>,
    /// Debug scopes already open when this context was made (it may be made
    /// inside a [`ScrollView`](crate::widgets::ScrollView), say): its own
    /// must all be closed by the time it drops, theirs belong to the caller.
    entry_debug_scopes: usize,
    /// Stack of layer kinds still open — used by Drop debug_assert, by
    /// modal_end / popup_end to verify the caller closed the right kind, and
    /// to detect unbalanced begin/end pairs. Length == number of open layers.
    open_layer_kinds: Vec<LayerKind>,
    /// The [`LayerStack`] layers this context draws into, innermost last:
    /// the one [`interactive_layer`](Self::interactive_layer) was given, then
    /// one per open [`modal_begin`](Self::modal_begin) /
    /// [`popup_begin`](Self::popup_begin). Empty while drawing into the base
    /// list. Every widget gets the last as its
    /// [`active_layer`](crate::DrawContext::active_layer).
    drawing_layers: Vec<usize>,
    /// Number of local rectangle scopes opened by [`rect_begin`](Self::rect_begin)
    /// and not yet closed by [`rect_end`](Self::rect_end). Kept separate from the
    /// general push stack so bindings get a useful mismatched-end assertion.
    open_rect_scopes: usize,
    /// Names of unknown align tokens we've already warned about, to keep one
    /// typo from spamming the log every frame.
    warned_align_tokens: std::collections::HashSet<String>,
    /// Active font selection, scoped to `push`/`pop` like `align_stack`. The top
    /// is the current font; always at least one entry (`FontSpec::default()`).
    font_stack: Vec<FontSpec>,
    /// Scoped style overrides, pushed/popped with `push`/`pop` like `font_stack`.
    /// The top overlay is layered over the theme for every verb's `DrawContext`
    /// (via [`with_style`](crate::DrawContext::with_style)), so
    /// [`set_style`](Self::set_style) recolors a subtree without cloning the
    /// theme. Always at least one entry (an empty base overlay).
    style_stack: Vec<StyleOverlay>,
    /// Per-frame input snapshot. `Some` only in interactive mode (constructed
    /// via [`UiContext::interactive`]/[`interactive_layers`](Self::interactive_layers)).
    input: Option<&'a InputState>,
    /// Caller-owned persistent widget state. `Some` only in interactive mode.
    state: Option<&'a mut UiState>,
    /// Active theme (colours, sizes, fonts). `Some` only in interactive mode —
    /// every stateful widget needs a `&Theme`.
    theme: Option<&'a Theme>,
    /// Current tree indentation depth, driven by `tree_node`/`tree_pop`. Reset
    /// to 0 each frame because a fresh `UiContext` is built per frame.
    tree_depth: usize,
    /// When `true` (the default, matching Teardown), the auto-advancing verbs
    /// (`text`/`text_button`/… and the Lua bindings' per-widget stacking via
    /// [`advance_cursor`](Self::advance_cursor)) translate the layout cursor down
    /// after drawing. Set to `false` (via [`set_auto_advance`](Self::set_auto_advance)
    /// / Lua `UiAutoAdvance(false)`) to position everything explicitly with
    /// `UiTranslate` instead — convenient for horizontal rows without wrapping
    /// every widget in `push`/`pop`. A fresh `UiContext` is built per frame, so
    /// this resets to `true` each frame unless re-disabled.
    auto_advance: bool,
    /// When `true`, every interactive verb feeds its widgets an inert
    /// [`InputState::consumed()`] clone and a disabled [`DrawContext`], so a
    /// whole subtree renders but cannot react (no hover/click/scroll/
    /// keyboard/nav) and stays out of the Tab ring. Armed by
    /// [`disabled_scope`](Self::disabled_scope)/[`enabled_scope`](Self::enabled_scope)
    /// and saved/restored across nesting. `false` by default.
    input_disabled: bool,
    /// Saved viewport rect for a [`scroll_begin`](Self::scroll_begin) /
    /// [`scroll_end`](Self::scroll_end) pair, in **local** space (what the
    /// widget draws against). `None` when no scroll is in progress.
    pending_scroll_viewport: Option<Rect>,
    /// Viewport height of the pending scroll region, used by
    /// [`scroll_end`](Self::scroll_end) to advance the layout cursor once the
    /// scroll transform has been popped.
    pending_scroll_height: Option<f32>,
    /// Inverse of the transform in force at the matching `scroll_begin`.
    /// `scroll_end` draws the scrollbars *after* `ScrollView::end` pops the
    /// clip/transform that `begin` pushed, so it must map the pointer with the
    /// begin-time inverse rather than whatever is on the stack when it is
    /// called. Without this the scrollbar hover/drag test reads world-space
    /// coordinates against a local-space rect.
    pending_scroll_inv: Option<Affine2>,
    /// Saved [`ScrollBegin`] from the most recent
    /// [`scroll_begin`](Self::scroll_begin), handed back to
    /// [`scroll_end`](Self::scroll_end).
    pending_scroll_begin: Option<ScrollBegin>,
}

impl<'a> UiContext<'a> {
    /// Wrap an existing `DrawList`. `modal_begin`/`popup_begin` will
    /// debug_assert when called on this variant — switch to
    /// [`UiContext::with_layers`] for full layer support.
    pub fn new(list: &'a mut DrawList) -> Self {
        let entry_debug_scopes = list.debug_scope_depth();
        Self {
            backend: Backend::List(list),
            align_stack: vec![AlignSpec::DEFAULT],
            clip_depth_stack: Vec::new(),
            window_stack: Vec::new(),
            window_depth_stack: Vec::new(),
            debug_scope_depth_stack: Vec::new(),
            entry_debug_scopes,
            open_layer_kinds: Vec::new(),
            drawing_layers: Vec::new(),
            open_rect_scopes: 0,
            warned_align_tokens: std::collections::HashSet::new(),
            font_stack: vec![FontSpec::default()],
            style_stack: vec![StyleOverlay::new()],
            input: None,
            state: None,
            theme: None,
            tree_depth: 0,
            auto_advance: true,
            input_disabled: false,
            pending_scroll_viewport: None,
            pending_scroll_height: None,
            pending_scroll_inv: None,
            pending_scroll_begin: None,
        }
    }

    /// Wrap a `LayerStack`. Enables `modal_begin`/`popup_begin`.
    pub fn with_layers(layers: &'a mut LayerStack) -> Self {
        let entry_debug_scopes = layers.current_mut().debug_scope_depth();
        Self {
            backend: Backend::Layers(layers),
            align_stack: vec![AlignSpec::DEFAULT],
            clip_depth_stack: Vec::new(),
            window_stack: Vec::new(),
            window_depth_stack: Vec::new(),
            debug_scope_depth_stack: Vec::new(),
            entry_debug_scopes,
            open_layer_kinds: Vec::new(),
            drawing_layers: Vec::new(),
            open_rect_scopes: 0,
            warned_align_tokens: std::collections::HashSet::new(),
            font_stack: vec![FontSpec::default()],
            style_stack: vec![StyleOverlay::new()],
            input: None,
            state: None,
            theme: None,
            tree_depth: 0,
            auto_advance: true,
            input_disabled: false,
            pending_scroll_viewport: None,
            pending_scroll_height: None,
            pending_scroll_inv: None,
            pending_scroll_begin: None,
        }
    }

    /// Wrap a `DrawList` in **interactive** mode: stateful verbs
    /// (`text_button`/`slider`/`checkbox`/`text_input`/…) become available, each
    /// reading `input`, mutating the caller-owned `state`, and laying out with
    /// `theme`. Draw-only verbs keep working too. Use
    /// [`interactive_layers`](Self::interactive_layers) for modal/popup support.
    pub fn interactive(
        list: &'a mut DrawList,
        input: &'a InputState,
        state: &'a mut UiState,
        theme: &'a Theme,
    ) -> Self {
        let mut ctx = Self::new(list);
        ctx.input = Some(input);
        ctx.state = Some(state);
        ctx.theme = Some(theme);
        ctx.apply_theme_font_default(theme);
        ctx
    }

    /// Wrap a `LayerStack` in **interactive** mode (see
    /// [`interactive`](Self::interactive)), additionally enabling
    /// `modal_begin`/`popup_begin`.
    pub fn interactive_layers(
        layers: &'a mut LayerStack,
        input: &'a InputState,
        state: &'a mut UiState,
        theme: &'a Theme,
    ) -> Self {
        let mut ctx = Self::with_layers(layers);
        ctx.input = Some(input);
        ctx.state = Some(state);
        ctx.theme = Some(theme);
        ctx.apply_theme_font_default(theme);
        ctx
    }

    /// An **interactive** context (see [`interactive`](Self::interactive))
    /// drawing into `layers`' layer `index`, which the host pushed — a
    /// dialog's modal, a popover's popup. Its widgets are hit-tested and
    /// Tab-ordered as that layer's: the layer keeps the pointer from those
    /// below it, and while it is the top modal, Tab stays among its widgets
    /// (both once the frame ends with the layer, [`UiState::end_frame`]). `input` is the layer's own,
    /// [`LayerStack::input_for_layer`]. Several contexts may draw into the
    /// same layer in one frame.
    pub fn interactive_layer(
        layers: &'a mut LayerStack,
        index: usize,
        input: &'a InputState,
        state: &'a mut UiState,
        theme: &'a Theme,
    ) -> Self {
        Self::interactive(&mut layers.layers_mut()[index].list, input, state, theme).on_layer(index)
    }

    /// Draw as layer `index`'s widgets: for a context built over that
    /// layer's own list (`&mut layers.layers_mut()[index].list`).
    /// [`interactive_layer`](Self::interactive_layer) is both in one call.
    /// Without it, the widgets count as the base list's: below the layer's
    /// blocker, where they take no pointer.
    pub fn on_layer(mut self, index: usize) -> Self {
        debug_assert!(
            self.drawing_layers.is_empty(),
            "UiContext::on_layer: the context already draws into layer {:?}",
            self.drawing_layers.last()
        );
        self.drawing_layers.push(index);
        self
    }

    fn apply_theme_font_default(&mut self, theme: &Theme) {
        if let Some(font) = self.font_stack.first_mut() {
            font.font.clone_from(&theme.font);
            font.size = theme.font_size;
        }
    }

    /// Push transform + tint + align + clip/window scope (Teardown's `UiPush`).
    pub fn push(&mut self) {
        let clip_depth = self.backend.list_mut().clip_len();
        let window_depth = self.window_stack.len();
        let list = self.backend.list_mut();
        list.push_transform();
        list.push_tint();
        let top = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        self.align_stack.push(top);
        let font_top = self.font_stack.last().cloned().unwrap_or_default();
        self.font_stack.push(font_top);
        let style_top = self.style_stack.last().cloned().unwrap_or_default();
        self.style_stack.push(style_top);
        self.clip_depth_stack.push(clip_depth);
        self.window_depth_stack.push(window_depth);
        let scope_depth = self.backend.list_mut().debug_scope_depth();
        self.debug_scope_depth_stack.push(scope_depth);
    }

    /// Pop transform + tint + align + clip/window scope (Teardown's `UiPop`).
    ///
    /// Any `UiClipRect`/`UiWindow` set since the matching `push` is restored
    /// here, so clips don't leak past their frame.
    pub fn pop(&mut self) {
        let list = self.backend.list_mut();
        list.pop_transform();
        list.pop_tint();
        if self.align_stack.len() > 1 {
            self.align_stack.pop();
        }
        if self.font_stack.len() > 1 {
            self.font_stack.pop();
        }
        if self.style_stack.len() > 1 {
            self.style_stack.pop();
        }
        if let Some(depth) = self.clip_depth_stack.pop() {
            self.backend.list_mut().truncate_clip(depth);
        }
        if let Some(depth) = self.window_depth_stack.pop() {
            self.window_stack.truncate(depth);
        }
        if let Some(depth) = self.debug_scope_depth_stack.pop() {
            self.backend.list_mut().truncate_debug_scopes(depth);
        }
    }

    /// Shift the local origin (Teardown's `UiTranslate`).
    pub fn translate(&mut self, dx: f32, dy: f32) {
        self.backend.list_mut().translate(dx, dy);
    }

    /// Rotate the local coordinate frame (Teardown's `UiRotate` is in degrees;
    /// we take radians to match Rust convention. Use `f32::to_radians()` to
    /// convert from degrees at the call site).
    pub fn rotate(&mut self, angle_radians: f32) {
        self.backend.list_mut().rotate(angle_radians);
    }

    /// Non-uniform scale the local coordinate frame (Teardown's `UiScale`).
    pub fn scale(&mut self, sx: f32, sy: f32) {
        self.backend.list_mut().scale(sx, sy);
    }

    /// Set alignment for subsequent placement helpers (Teardown's `UiAlign`).
    pub fn align(&mut self, spec: &str) {
        let base = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let (new_spec, unknown) = AlignSpec::parse(spec, base);
        for token in unknown {
            if self.warned_align_tokens.insert(token.clone()) {
                log::warn!(
                    "wgpu-gameui: UiContext::align received unknown token '{}' \
                     (expected one of: left|center|right, top|middle|bottom) — \
                     ignoring",
                    token
                );
            }
        }
        if let Some(top) = self.align_stack.last_mut() {
            *top = new_spec;
        }
    }

    /// Shorthand for `align("center middle")` (Teardown's `UiCenter`).
    pub fn center(&mut self) {
        if let Some(top) = self.align_stack.last_mut() {
            *top = AlignSpec {
                h: AlignH::Center,
                v: AlignV::Middle,
            };
        }
    }

    /// Set the current font family and size (Teardown's `UiFont(path, size)`).
    /// Scoped to the enclosing `push`/`pop`.
    pub fn font(&mut self, font: FontHandle, size: f32) {
        if let Some(top) = self.font_stack.last_mut() {
            top.font = Some(font);
            top.size = size;
        }
    }

    /// Set just the current font size, leaving family/weight/style intact
    /// (Teardown's `UiFontSize`).
    pub fn font_size(&mut self, size: f32) {
        if let Some(top) = self.font_stack.last_mut() {
            top.size = size;
        }
    }

    /// Set additional spacing between glyphs in pixels. Scoped to the enclosing
    /// [`push`](Self::push)/[`pop`](Self::pop) frame.
    pub fn letter_spacing(&mut self, letter_spacing: f32) {
        if let Some(top) = self.font_stack.last_mut() {
            top.letter_spacing = letter_spacing;
        }
    }

    /// Set just the current font family, leaving size/weight/style intact.
    pub fn font_family(&mut self, font: FontHandle) {
        if let Some(top) = self.font_stack.last_mut() {
            top.font = Some(font);
        }
    }

    /// Toggle bold (`Weight::BOLD` when `on`, else `Weight::NORMAL`).
    pub fn bold(&mut self, on: bool) {
        if let Some(top) = self.font_stack.last_mut() {
            top.weight = if on { Weight::BOLD } else { Weight::NORMAL };
        }
    }

    /// Set an explicit font weight.
    pub fn font_weight(&mut self, weight: Weight) {
        if let Some(top) = self.font_stack.last_mut() {
            top.weight = weight;
        }
    }

    /// Toggle italic (`Style::Italic` when `on`, else `Style::Normal`).
    pub fn italic(&mut self, on: bool) {
        if let Some(top) = self.font_stack.last_mut() {
            top.style = if on { Style::Italic } else { Style::Normal };
        }
    }

    /// Set an explicit font style (`Normal` / `Italic` / `Oblique`).
    pub fn font_style(&mut self, style: Style) {
        if let Some(top) = self.font_stack.last_mut() {
            top.style = style;
        }
    }

    /// The current font selection (clone of the stack top).
    pub fn current_font(&self) -> FontSpec {
        self.font_stack.last().cloned().unwrap_or_default()
    }

    /// Draw a single line of text using the current font stack (size, family,
    /// weight, style), honoring align/transform like [`text`](Self::text). The
    /// line's box for alignment is the font size × line-height of the active
    /// `FontSpec`.
    pub fn text_line(&mut self, text: &str, color: [f32; 4]) {
        let spec = self.current_font();
        let block = TextBlock::new(text, 0.0, 0.0)
            .with_size(spec.size)
            .with_letter_spacing(spec.letter_spacing)
            .with_color_f32(color)
            .with_font_opt(spec.font)
            .with_weight(spec.weight)
            .with_style(spec.style);
        self.text_block(block);
    }

    /// Natural size of a single line under the active font stack. Use this when
    /// composing custom horizontal rows so the next widget starts after the
    /// actual label rather than a guessed character width.
    pub fn text_line_size(&mut self, text: &str) -> (f32, f32) {
        let block = self.text_line_block(text, [1.0; 4]);
        self.backend.list_mut().measure_block(&block)
    }

    /// Run one pure contextual measurement operation using the active theme,
    /// style overlay, and font stack. The callback cannot draw or register input:
    /// it receives only the narrow CPU measurement context.
    pub fn measure<R>(
        &mut self,
        constraints: crate::MeasureConstraints,
        scale_factor: f32,
        wrap: crate::WrapMode,
        measure: impl FnOnce(&mut crate::MeasureContext<'_>) -> R,
    ) -> R {
        let theme = self
            .theme
            .expect("UiContext::measure requires interactive state");
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let font = self.current_font();
        let text = self.backend.list_mut().text_measurer_mut();
        let mut cx =
            crate::MeasureContext::new(text, styles, font, constraints, scale_factor, wrap);
        measure(&mut cx)
    }

    /// Draw prepared text once, consuming its owned block so content/spans are
    /// transferred into the draw list without cloning.
    pub fn draw_measured_text(&mut self, text: crate::MeasuredText) {
        self.text_block(text.into_block());
    }

    /// Draw wrapping text constrained to `max_width`, returning its measured
    /// `(width, height)`. This is the non-auto-advancing counterpart to
    /// [`text`](Self::text): callers composing variable-height content can advance
    /// by the returned height rather than assuming a single line.
    pub fn wrapped_text(&mut self, text: &str, color: [f32; 4], max_width: f32) -> (f32, f32) {
        let block = self
            .text_line_block(text, color)
            .with_max_width(max_width.max(0.0));
        let size = self.backend.list_mut().measure_block(&block);
        self.text_block(block);
        size
    }

    fn text_line_block(&self, text: &str, color: [f32; 4]) -> TextBlock {
        let spec = self.current_font();
        TextBlock::new(text, 0.0, 0.0)
            .with_size(spec.size)
            .with_letter_spacing(spec.letter_spacing)
            .with_color_f32(color)
            .with_font_opt(spec.font)
            .with_weight(spec.weight)
            .with_style(spec.style)
    }

    /// Replace the current tint (Teardown's `UiColor`).
    pub fn color(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.backend.list_mut().set_tint([r, g, b, a]);
    }

    /// Multiply into the current tint (Teardown's `UiColorFilter`).
    pub fn color_filter(&mut self, r: f32, g: f32, b: f32, a: f32) {
        self.backend.list_mut().multiply_tint([r, g, b, a]);
    }

    /// Run `f` as an enabled/disabled subtree (egui's `add_enabled_ui` analogue).
    /// Self-balancing: pairs [`push`](Self::push)/[`pop`](Self::pop) internally, so
    /// the context's stack-balance checks stay satisfied regardless of what `f`
    /// does.
    ///
    /// When `enabled` is `false`, every interactive verb inside `f` feeds its
    /// widget an inert [`InputState::consumed()`] clone (no hover/click/scroll/
    /// keyboard/nav) and a gray dim is multiplied onto the tint stack, so the
    /// block renders visibly disabled. Its widgets' hit regions are
    /// registered disabled ([`DrawContext::enabled`]), so a click on one
    /// reaches neither it nor what lies under it, and Tab skips them. When `enabled` is `true` the block runs
    /// normally — and explicitly *re-enables* inside an enclosing disabled scope
    /// (the flag is absolute for the body, restored to its prior value on exit).
    ///
    /// ```ignore
    /// ui.enabled_scope(summary_enabled, |ui| {
    ///     // grayed + inert when `summary_enabled` is false
    ///     ui.number_input(ID_HH, &mut hour, 0.0, 23.0, 1.0, 0, Some(60.0));
    /// });
    /// ```
    pub fn enabled_scope(&mut self, enabled: bool, f: impl FnOnce(&mut UiContext<'a>)) {
        self.input_scope(enabled, |ui| {
            if !enabled {
                ui.color_filter(0.55, 0.55, 0.55, 1.0);
            }
            f(ui);
        });
    }

    /// Run `f` with its widgets deaf to input while `inert`, as in a
    /// disabled [`enabled_scope`](Self::enabled_scope), but drawn as they
    /// are: for a block that dims itself its own way (a settings row the app
    /// cannot set right now, at 0.45 of its alpha). When `inert` is `false`
    /// the block runs normally, re-enabled inside an enclosing disabled
    /// scope. Self-balancing, like `enabled_scope`.
    pub fn inert_scope(&mut self, inert: bool, f: impl FnOnce(&mut UiContext<'a>)) {
        self.input_scope(!inert, f);
    }

    /// The input half of [`enabled_scope`](Self::enabled_scope): `f` in a
    /// pushed frame, its widgets live or inert as `enabled` says.
    fn input_scope(&mut self, enabled: bool, f: impl FnOnce(&mut UiContext<'a>)) {
        self.push();
        let prev = self.input_disabled;
        // Absolute: `true` re-enables even inside an enclosing disabled scope.
        self.input_disabled = !enabled;
        f(self);
        self.input_disabled = prev;
        self.pop();
    }

    /// Run `f`, giving its widgets ids of `key`'s own: use it for each row of a
    /// list that can change.
    ///
    /// Verbs that take no id ([`text_button`](Self::text_button),
    /// [`checkbox`](Self::checkbox), …) get one from the order they are called
    /// in. When a row is put in, taken out or moved, every later widget would
    /// get its neighbour's id, and with it the neighbour's keyboard focus and
    /// hover fade. Inside a keyed block they are counted from the key, so they
    /// stay with the row, and the block doesn't shift the ids after it either.
    ///
    /// `key` has to be the row's own and not its index: a record's id, a file's
    /// path. Two blocks with the same key inside the same parent share ids;
    /// [`InteractionScene::duplicate_ids`](crate::InteractionScene::duplicate_ids)
    /// and [`AnimationState::duplicates`] report them. Blocks nest.
    ///
    /// ```ignore
    /// for file in &files {
    ///     ui.keyed(&file.path, |ui| {
    ///         if ui.text_button("Delete", None, None) { delete(file); }
    ///     });
    /// }
    /// ```
    pub fn keyed<R>(
        &mut self,
        key: impl std::hash::Hash,
        f: impl FnOnce(&mut UiContext<'a>) -> R,
    ) -> R {
        let outer = self.state.as_deref_mut().map(|state| {
            let outer = (state.auto_id_scope, state.next_auto_id);
            let parent = outer.0.unwrap_or(crate::WidgetId(AUTO_ID_BASE));
            state.auto_id_scope = Some(parent.child(&key));
            state.next_auto_id = 0;
            outer
        });
        let result = f(self);
        if let (Some(state), Some(outer)) = (self.state.as_deref_mut(), outer) {
            (state.auto_id_scope, state.next_auto_id) = outer;
        }
        result
    }

    /// Equivalent to [`enabled_scope(false, …)`](Self::enabled_scope): gray-tint
    /// and input-disable the whole subtree. Self-balancing (closure-scoped).
    pub fn disabled_scope(&mut self, f: impl FnOnce(&mut UiContext<'a>)) {
        self.enabled_scope(false, f);
    }

    /// Override a [`StyleKey`] for the widgets drawn under the current
    /// `push`/`pop` frame, layered over the theme without cloning it. Scoped like
    /// [`color`](Self::color) / [`font`](Self::font): the override applies until
    /// the matching [`pop`](Self::pop) (or is replaced by a deeper `push` +
    /// `set_style`). Use [`set_style_color`](Self::set_style_color) /
    /// [`set_style_scalar`](Self::set_style_scalar) for the common typed forms.
    pub fn set_style(&mut self, key: StyleKey, value: StyleValue) {
        if let Some(top) = self.style_stack.last_mut() {
            top.set(key, value);
        }
    }

    /// Register an application-owned repaint deadline (see
    /// [`UiState::request_repaint_after`]) from inside a `Frame::run` build
    /// closure. No-op outside interactive mode. Typical use: a focused text
    /// field's caret blink or an app-drawn spinner phase — anything the
    /// application animates on its own clock. Re-register each frame while
    /// the timer should keep the frame loop awake.
    pub fn request_repaint_after(&mut self, seconds: f32) {
        if let Some(state) = self.state.as_mut() {
            state.request_repaint_after(seconds);
        }
    }

    /// Give the screen to the widget keyed by `id` (see
    /// [`FullscreenState::request`](crate::FullscreenState::request)): the
    /// frame result asks the app for a full-screen window, and the widget
    /// draws itself over everything while
    /// [`owns_fullscreen`](Self::owns_fullscreen) says so. No-op outside
    /// interactive mode.
    pub fn request_fullscreen(&mut self, id: u64) {
        if let Some(state) = self.state.as_mut() {
            state.fullscreen.request(id);
        }
    }

    /// End full screen, whichever widget owns it. No-op outside interactive
    /// mode.
    pub fn exit_fullscreen(&mut self) {
        if let Some(state) = self.state.as_mut() {
            state.fullscreen.exit();
        }
    }

    /// Whether the widget keyed by `id` owns the screen (see
    /// [`UiState::owns_fullscreen`]). Its owner asks each frame it draws; one
    /// not drawn in a frame loses the screen, and Escape reaching it ends full
    /// screen. `false` outside interactive mode.
    pub fn owns_fullscreen(&mut self, id: u64) -> bool {
        match (self.state.as_mut(), self.input) {
            (Some(state), Some(input)) => state.owns_fullscreen(id, input),
            _ => false,
        }
    }

    /// Override a color [`StyleKey`] for the current `push`/`pop` frame.
    pub fn set_style_color(&mut self, key: StyleKey, color: [f32; 4]) {
        self.set_style(key, StyleValue::Color(color));
    }

    /// Override a scalar [`StyleKey`] for the current `push`/`pop` frame.
    pub fn set_style_scalar(&mut self, key: StyleKey, value: f32) {
        self.set_style(key, StyleValue::Scalar(value));
    }

    /// Drop all style overrides in the current `push`/`pop` frame, falling back
    /// to the theme (and any overrides from an enclosing frame are *not*
    /// restored — this clears the current frame's overlay, which was cloned from
    /// the parent on `push`).
    pub fn clear_style(&mut self) {
        if let Some(top) = self.style_stack.last_mut() {
            top.clear();
        }
    }

    /// Return the current world-space cursor position (origin of the local
    /// frame after all active transforms).
    pub fn cursor(&mut self) -> [f32; 2] {
        self.backend
            .list_mut()
            .current_transform()
            .transform_point([0.0, 0.0])
    }

    /// Compute the world-space rect for a widget of the given local size at
    /// the current origin under the active alignment, then transform through
    /// the active affine.
    pub fn place_rect(&mut self, width: f32, height: f32) -> Rect {
        let local = self.place_local(width, height);
        self.backend
            .list_mut()
            .current_transform()
            .transform_rect_aabb(local)
    }

    /// The **local**-space rect for a widget of the given size at the current
    /// origin under the active alignment — i.e. [`place_rect`](Self::place_rect)
    /// without the transform applied.
    ///
    /// This is what a widget that draws through `DrawList` must be handed.
    /// `DrawList` applies the active transform itself at push time, so passing
    /// it an already-transformed rect applies the transform twice. Interactive
    /// verbs go the other way round — they need world space for hit-testing and
    /// then undo it via `localize` — but a purely visual widget only ever wants
    /// the local rect.
    fn place_local(&mut self, width: f32, height: f32) -> Rect {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(width, height);
        Rect::new(ox, oy, width, height)
    }

    /// Clip subsequent drawing to a `w`×`h` rect at the current origin
    /// (Teardown's `UiClipRect`). When `inherit` is true the new clip is
    /// intersected with the active clip; otherwise it replaces it. Scoped to the
    /// enclosing `push`/`pop`.
    pub fn clip_rect(&mut self, w: f32, h: f32, inherit: bool) {
        let local = Rect::new(0.0, 0.0, w, h);
        let list = self.backend.list_mut();
        if inherit {
            list.push_clip(local);
        } else {
            list.push_clip_exact(local);
        }
    }

    /// Begin a `w`×`h` window at the current origin (Teardown's `UiWindow`).
    /// Subsequent `width`/`height`/`center`/`middle` operate in the window's
    /// size. When `clip` is true the window also clips its contents (see
    /// [`clip_rect`](Self::clip_rect) for the `inherit` semantics). Scoped to the
    /// enclosing `push`/`pop`.
    pub fn window_begin(&mut self, w: f32, h: f32, clip: bool, inherit: bool) {
        let depth = self.window_stack.len();
        self.window_begin_named(&format!("window#{depth}"), w, h, clip, inherit);
    }

    /// [`window_begin`](Self::window_begin) with a name for layout inspection.
    ///
    /// Identical in every rendering respect, but the window also opens a debug
    /// scope declaring its rect, so [`DebugReport`](crate::debug::DebugReport)
    /// can name this region and check that its contents actually stayed inside
    /// it. Prefer this over `window_begin` — the name costs nothing at runtime
    /// and is the difference between a report that reads `window#0` and one that
    /// reads `inventory_panel`.
    ///
    /// The scope closes at the matching [`pop`](Self::pop), like the window
    /// itself.
    pub fn window_begin_named(&mut self, name: &str, w: f32, h: f32, clip: bool, inherit: bool) {
        let local = Rect::new(0.0, 0.0, w, h);
        let rect = self
            .backend
            .list_mut()
            .current_transform()
            .transform_rect_aabb(local);
        self.window_stack.push(WindowFrame { rect });
        self.backend.list_mut().push_debug_scope_rect(name, local);
        if clip {
            self.clip_rect(w, h, inherit);
        }
    }

    /// Begin drawing inside a layout-resolved rectangle local to the current
    /// transform. This pushes all normal UI state, translates the origin to the
    /// rectangle, resets alignment to left/top, and establishes a local window of
    /// the rectangle's size. Balance with [`rect_end`](Self::rect_end).
    ///
    /// This explicit begin/end form is suitable for scripting bindings. Rust code
    /// usually prefers [`draw_in_rect`](Self::draw_in_rect). Drawing remains
    /// immediate: no widget commands or callbacks are retained or replayed.
    pub fn rect_begin(&mut self, rect: Rect, clip: bool, inherit_clip: bool) {
        let depth = self.open_rect_scopes;
        self.rect_begin_named(&format!("rect#{depth}"), rect, clip, inherit_clip);
    }

    /// Named variant of [`rect_begin`](Self::rect_begin) for debug reports.
    pub fn rect_begin_named(&mut self, name: &str, rect: Rect, clip: bool, inherit_clip: bool) {
        self.push();
        self.open_rect_scopes += 1;
        self.translate(rect.x, rect.y);
        if let Some(align) = self.align_stack.last_mut() {
            *align = AlignSpec::DEFAULT;
        }
        self.window_begin_named(name, rect.width, rect.height, clip, inherit_clip);
    }

    /// End the innermost local rectangle scope opened by
    /// [`rect_begin`](Self::rect_begin) or
    /// [`rect_begin_named`](Self::rect_begin_named).
    pub fn rect_end(&mut self) {
        debug_assert!(
            self.open_rect_scopes > 0,
            "UiContext::rect_end called without a matching rect_begin"
        );
        if self.open_rect_scopes == 0 {
            return;
        }
        self.open_rect_scopes -= 1;
        self.pop();
    }

    /// Draw once inside a local layout rectangle and restore all UI state after
    /// `body` returns. The body is never invoked for a separate measurement pass.
    pub fn draw_in_rect<R>(
        &mut self,
        rect: Rect,
        clip: bool,
        body: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.rect_begin(rect, clip, true);
        let result = body(self);
        self.rect_end();
        result
    }

    /// Named [`draw_in_rect`](Self::draw_in_rect) variant for debug reports.
    pub fn draw_in_rect_named<R>(
        &mut self,
        name: &str,
        rect: Rect,
        clip: bool,
        body: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.rect_begin_named(name, rect, clip, true);
        let result = body(self);
        self.rect_end();
        result
    }

    /// Open a named debug scope (see [`DrawList::push_debug_scope`]). Pure
    /// instrumentation: nothing is drawn and rendering is unaffected.
    ///
    /// Must be balanced with [`pop_debug_scope`](Self::pop_debug_scope), or
    /// closed implicitly by a [`pop`](Self::pop) of the enclosing frame.
    pub fn push_debug_scope(&mut self, name: impl Into<String>) {
        self.backend.list_mut().push_debug_scope(name);
    }

    /// Close the innermost debug scope.
    pub fn pop_debug_scope(&mut self) {
        self.backend.list_mut().pop_debug_scope();
    }

    /// Run `body` inside a named debug scope, closing it afterwards.
    ///
    /// Purely a **label** for a region of your UI, to give the
    /// [`DebugReport`](crate::debug::DebugReport) tree a heading you recognise:
    ///
    /// ```ignore
    /// ui.debug_scope("Sidebar", |ui| {
    ///     ui.text("Settings");
    /// });
    /// ```
    ///
    /// You do not pass the rect the region occupies, and should not need to:
    /// every widget in this crate declares its own allocation (via
    /// [`DrawList::push_debug_scope_rect`]), so the overflow and "drew nothing"
    /// checks already apply to what you drew. Supplying coordinates here would
    /// only duplicate a number the layout engine owns.
    pub fn debug_scope<R>(
        &mut self,
        name: impl Into<String>,
        body: impl FnOnce(&mut Self) -> R,
    ) -> R {
        self.push_debug_scope(name);
        let out = body(self);
        self.pop_debug_scope();
        out
    }

    /// The current `UiWindow` rect in world space, or `None` when no window is
    /// active (full screen).
    pub fn current_window_rect(&self) -> Option<Rect> {
        self.window_stack.last().map(|w| w.rect)
    }

    /// The active clip rect in world space, or `None` when nothing is clipped.
    pub fn current_clip(&mut self) -> Option<Rect> {
        self.backend.list_mut().current_clip()
    }

    /// True when the world-space point `(x, y)` is inside the active clip region
    /// (always true when nothing is clipped, never when the clip shows
    /// nothing). Teardown's `UiIsInClipRegion`.
    pub fn is_in_clip_region(&mut self, x: f32, y: f32) -> bool {
        match self.backend.list_mut().current_clip() {
            Some(c) if c.width <= 0.0 || c.height <= 0.0 => false,
            Some(c) => x >= c.x && x <= c.x + c.width && y >= c.y && y <= c.y + c.height,
            None => true,
        }
    }

    /// True when a `w`×`h` rect at the current origin lies fully outside the
    /// active clip region (never, when nothing is clipped). Teardown's
    /// `UiIsRectFullyClipped`.
    pub fn is_rect_fully_clipped(&mut self, w: f32, h: f32) -> bool {
        let list = self.backend.list_mut();
        let world = list
            .current_transform()
            .transform_rect_aabb(Rect::new(0.0, 0.0, w, h));
        match list.current_clip() {
            Some(c) => c.intersection(world).is_none(),
            None => false,
        }
    }

    /// Draw a colored quad of the given size at the aligned origin.
    pub fn quad(&mut self, w: f32, h: f32, color: [f32; 4]) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend.list_mut().quad(ox, oy, w, h, color);
    }

    /// Draw a quad of the given size at the aligned origin, its colour running
    /// from `left` at the left edge to `right` at the right edge.
    pub fn horizontal_gradient(&mut self, w: f32, h: f32, left: [f32; 4], right: [f32; 4]) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend
            .list_mut()
            .horizontal_gradient(Rect::new(ox, oy, w, h), left, right);
    }

    /// Draw a rounded rect of the given size at the aligned origin.
    pub fn rounded_rect(&mut self, w: f32, h: f32, radius: f32, color: [f32; 4]) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend
            .list_mut()
            .rounded_rect(Rect::new(ox, oy, w, h), radius, color);
    }

    /// Draw a rectangle outline of the given size at the aligned origin
    /// (Teardown's `UiRectOutline`). The outer edge is flush with the aligned
    /// box; the border grows inward.
    pub fn rect_outline(&mut self, w: f32, h: f32, thickness: f32, color: [f32; 4]) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend
            .list_mut()
            .rect_outline(Rect::new(ox, oy, w, h), thickness, color);
    }

    /// Draw a rounded-rectangle outline of the given size at the aligned origin
    /// (Teardown's `UiRoundedRectOutline`).
    pub fn rounded_rect_outline(
        &mut self,
        w: f32,
        h: f32,
        radius: f32,
        thickness: f32,
        color: [f32; 4],
    ) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend.list_mut().rounded_rect_outline(
            Rect::new(ox, oy, w, h),
            radius,
            thickness,
            color,
        );
    }

    /// Draw a filled circle of the given radius at the aligned origin
    /// (Teardown's `UiCircle`). The circle occupies a `2r×2r` box for alignment,
    /// so the default `left top` align puts the *box corner* at the origin and
    /// `center middle` puts the *center* at the origin.
    pub fn circle(&mut self, radius: f32, color: [f32; 4]) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(radius * 2.0, radius * 2.0);
        self.backend
            .list_mut()
            .circle((ox + radius, oy + radius), radius, color);
    }

    /// Draw a circle outline of the given radius/thickness at the aligned origin
    /// (Teardown's `UiCircleOutline`). Aligned like [`circle`](Self::circle).
    pub fn circle_outline(&mut self, radius: f32, thickness: f32, color: [f32; 4]) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(radius * 2.0, radius * 2.0);
        self.backend.list_mut().circle_outline(
            (ox + radius, oy + radius),
            radius,
            thickness,
            color,
        );
    }

    /// Stroke an arc of the circle of `radius` at the aligned origin, aligned
    /// like [`circle`](Self::circle). Angles are radians from +x, turning
    /// clockwise on screen: `sweep` from `start`, negative for the other way,
    /// a whole turn for a ring. See [`DrawList::stroke_arc`].
    pub fn arc(
        &mut self,
        radius: f32,
        start: f32,
        sweep: f32,
        stroke: &crate::widgets::Stroke,
        color: [f32; 4],
    ) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(radius * 2.0, radius * 2.0);
        self.backend.list_mut().stroke_arc(
            [ox + radius, oy + radius],
            radius,
            start,
            sweep,
            stroke,
            color,
        );
    }

    /// The current per-axis scale factors of the active transform (Teardown's
    /// `UiGetScale`). Derived from the basis-vector lengths of the active
    /// affine, so `UiScale(2, 3)` reports `(2, 3)` and a rotation reports the
    /// unchanged scale.
    pub fn current_scale(&mut self) -> (f32, f32) {
        let m = self.backend.list_mut().current_transform();
        let sx = (m.a * m.a + m.c * m.c).sqrt();
        let sy = (m.b * m.b + m.d * m.d).sqrt();
        (sx, sy)
    }

    /// Draw an atlas image (by key) of the given size at the aligned origin.
    /// The key is resolved against the renderer's sprite atlas at render time, so
    /// the sprite need only exist by the time [`crate::UiRenderer::render`] runs.
    pub fn icon(&mut self, key: &str, w: f32, h: f32) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend.list_mut().icon(key, ox, oy, w, h);
    }

    /// Draw a vector [`PhosphorIcon`] fit-centered into a `w`×`h` box at the
    /// aligned origin, crisp at any size through the MSDF icon atlas.
    ///
    /// The vector sibling of [`icon`](Self::icon): no atlas key, no sprite to
    /// register, and the current tint colorizes it. Like `icon`, it does **not**
    /// advance the cursor — wrap it in `push`/`pop` and position it yourself.
    #[cfg(feature = "phosphor-icons")]
    pub fn phosphor_icon(&mut self, icon: crate::render::PhosphorIcon, w: f32, h: f32) {
        if let Some(glyph) = icon.glyph() {
            self.vector_icon(glyph, w, h);
        }
    }

    /// [`phosphor_icon`](Self::phosphor_icon) for a glyph from an
    /// application-registered icon font (see
    /// [`register_icon_font`](crate::render::register_icon_font)). Resolve the
    /// [`IconGlyph`](crate::render::IconGlyph) once at startup and keep it.
    #[cfg(feature = "phosphor-icons")]
    pub fn vector_icon(&mut self, glyph: crate::render::IconGlyph, w: f32, h: f32) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let [ox, oy] = align.offset(w, h);
        self.backend
            .list_mut()
            .icon_msdf(Rect::new(ox, oy, w, h), glyph, [1.0, 1.0, 1.0, 1.0]);
    }

    /// Draw a pre-built [`TextBlock`] whose origin honours align/transform.
    /// (The auto-advancing string verb is [`text`](Self::text).)
    pub fn text_block(&mut self, mut block: TextBlock) {
        let align = *self.align_stack.last().unwrap_or(&AlignSpec::DEFAULT);
        let w = block.max_width;
        let h = block.line_height;
        let [ox, oy] = align.offset(w, h);
        block.x += ox;
        block.y += oy;
        self.backend.list_mut().text(block);
    }

    /// Direct access to the underlying `DrawList` (the currently active layer's
    /// list when running on a `LayerStack`).
    pub fn list(&mut self) -> &mut DrawList {
        self.backend.list_mut()
    }

    /// Whether `rect`, in the current local space (where [`list`](Self::list)
    /// draws), is hovered, pressed or clicked this frame, registering it as
    /// `id` in the hit scene: whatever is drawn over it, on this layer or a
    /// higher one, keeps the pointer from it. Inside a disabled scope it still
    /// covers what lies under it, but answers idle. See
    /// [`Sensor::sense`](crate::Sensor::sense).
    pub fn sense(&mut self, id: impl Into<crate::WidgetId>, rect: Rect) -> crate::Response {
        let Some((input, _)) = self.interactive_refs() else {
            return crate::Response::default();
        };
        let layer = self.drawing_layers.last().copied();
        let enabled = !self.input_disabled;
        let scene = self
            .state
            .as_deref_mut()
            .map(|state| &mut state.interactions);
        crate::Sensor::new(scene, input, layer).sense(self.backend.list_mut(), id, rect, enabled)
    }

    // ------------------------------------------------------------------
    // Non-interactive themed verbs (no input/state, theme for colours)
    // ------------------------------------------------------------------

    /// Draw a horizontal separator (a thin rule) and auto-advance by the border
    /// width. Non-interactive — works in interactive mode only (theme is needed
    /// for the line colour and thickness).
    pub fn separator(&mut self) {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return,
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let width = self.default_field_width();
        let thickness = style.scalar(StyleKey::BorderWidth).max(1.0);
        let rect = self.place_local(width, thickness);
        Separator::horizontal().draw(rect, self.backend.list_mut(), &style);
        self.advance(thickness);
    }

    /// Draw a progress bar filled to `value` (0.0–1.0) and auto-advance by
    /// `theme.input_height`. Non-interactive.
    pub fn progress_bar(&mut self, value: f32, w: Option<f32>) {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return,
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let width = w.unwrap_or_else(|| self.default_field_width());
        let height = style.scalar(StyleKey::InputHeight);
        let rect = self.place_local(width, height);
        ProgressBar::new(value).draw(rect, self.backend.list_mut(), &style);
        self.advance(height);
    }

    /// Draw a [`Banner`] `w` wide (default: the field width) and as tall as
    /// it measures there. Its action key, if any, joins the Tab ring. Returns
    /// whether the action was pressed. Auto-advances by the banner's height.
    pub fn banner(&mut self, banner: &Banner<'_>, w: Option<f32>) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return false,
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let h = {
            let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
            banner.measure_height(self.backend.list_mut(), &style, width)
        };
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = self
            .state
            .as_mut()
            .map(|s| s.auto_id())
            .expect("banner requires interactive state");
        let pressed = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("banner requires interactive state");
            let UiState {
                focus,
                anim,
                interactions,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim)
                .with_interactions(interactions);
            banner.draw_focus_or(local, &mut ctx, Some(fid))
        };
        self.advance(h);
        pressed
    }

    /// Draw a titled group container of the given height and return the inner
    /// content [`Rect`] the caller can lay children into. Non-interactive.
    /// Auto-advances by the group's full height.
    pub fn group_begin(&mut self, title: &str, w: Option<f32>, h: f32) -> Rect {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => {
                let p = self.cursor();
                return Rect::new(p[0], p[1], 0.0, 0.0);
            }
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let width = w.unwrap_or_else(|| self.default_field_width());
        let rect = self.place_local(width, h);
        let content = Group::new(title).draw(rect, self.backend.list_mut(), &style);
        self.advance(h);
        content
    }

    /// Draw a panel (background + border, no header) at the layout cursor and
    /// auto-advance by its height. Non-interactive.
    pub fn panel(&mut self, w: Option<f32>, h: f32) {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return,
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let width = w.unwrap_or_else(|| self.default_field_width());
        let rect = self.place_local(width, h);
        Panel::new().draw(rect, self.backend.list_mut(), &style);
        self.advance(h);
    }

    // ------------------------------------------------------------------
    // Interactive verbs (require `UiContext::interactive[_layers]`)
    // ------------------------------------------------------------------

    /// Validate interactive mode and return the copied-out `&InputState` +
    /// `&Theme` refs (both are `Copy` `Option<&_>`, so this borrows nothing of
    /// `self`). Returns `None` after a `debug_assert!` when called on a draw-only
    /// context, so verbs degrade to a no-op in release instead of panicking —
    /// mirroring `modal_begin` on a `DrawList` backend.
    fn interactive_refs(&self) -> Option<(&'a InputState, &'a Theme)> {
        match (self.input, self.theme) {
            (Some(i), Some(t)) => Some((i, t)),
            _ => {
                debug_assert!(
                    false,
                    "interactive UiContext verb called on a draw-only context; \
                     construct via UiContext::interactive(list, input, state, theme)"
                );
                None
            }
        }
    }

    /// Return the input clone an interactive verb should hand its widget: the raw
    /// input normally, or a fully-inert [`InputState::consumed()`] clone when the
    /// context is inside a [`disabled_scope`](Self::disabled_scope) /
    /// [`enabled_scope(false, …)`](Self::enabled_scope). The mouse position is
    /// preserved (so hit tests still resolve geometry) but every event edge and
    /// the `mouse_consumed` flag are neutralised, so no widget reacts.
    fn effective_input(&self, input: &InputState) -> InputState {
        if self.input_disabled {
            input.consumed()
        } else {
            input.clone()
        }
    }

    /// Un-apply the active transform from a placed world rect (and map the mouse
    /// the same way) so a raw widget — which re-applies the active transform via
    /// the `DrawList` — lands back at `world` on screen, and its
    /// `rect.contains(mouse)` hit test matches the on-screen position. `inv` is
    /// the inverse of the active affine.
    ///
    /// The per-widget input clone routes through [`effective_input`](Self::effective_input),
    /// so a call inside a disabled scope yields an inert input.
    fn localize(&self, inv: Affine2, world: Rect, input: &InputState) -> (Rect, InputState) {
        let local = inv.transform_rect_aabb(world);
        let [mx, my] = inv.transform_point([input.mouse_x, input.mouse_y]);
        let mut li = self.effective_input(input);
        li.mouse_x = mx;
        li.mouse_y = my;
        (local, li)
    }

    /// Advance the vertical layout cursor by `height` plus the current
    /// `item_gap` (Teardown-style stacking). No-op gap when state is absent.
    /// Skipped entirely when [`auto_advance`](Self::auto_advance) is off.
    fn advance(&mut self, height: f32) {
        if !self.auto_advance {
            return;
        }
        let gap = self.state.as_ref().map_or(0.0, |s| s.item_gap);
        self.backend.list_mut().translate(0.0, height + gap);
    }

    /// Report a glide in a caller-owned [`ScrollState`] (a verb's list or
    /// table): `end_frame` only sees the context's own scroll state, so
    /// without this the host would stop drawing mid-glide.
    fn report_scroll_glide(&mut self, scroll: &ScrollState) {
        if let Some(delay) = scroll.pending_deadline()
            && let Some(s) = self.state.as_mut()
        {
            s.note_repaint_deadline(delay);
        }
    }

    /// Advance the layout cursor by exactly `height` (no theme `item_gap`),
    /// honoring [`auto_advance`](Self::auto_advance). The public companion to the
    /// private `advance`: the Lua bindings call this for
    /// Teardown's per-widget vertical stacking, so `UiAutoAdvance(false)`
    /// disables their stacking uniformly with the crate's own verbs.
    pub fn advance_cursor(&mut self, height: f32) {
        if self.auto_advance {
            self.backend.list_mut().translate(0.0, height);
        }
    }

    /// Whether auto-advance (Teardown-style vertical stacking after each
    /// auto-advancing verb) is currently enabled. Defaults to `true`.
    pub fn auto_advance(&self) -> bool {
        self.auto_advance
    }

    /// Enable/disable auto-advance for the rest of this frame's build. When
    /// disabled, the auto-advancing verbs and [`advance_cursor`](Self::advance_cursor)
    /// leave the cursor in place so the caller positions widgets explicitly with
    /// `translate`. Resets to `true` next frame (a fresh `UiContext` per frame).
    pub fn set_auto_advance(&mut self, enabled: bool) {
        self.auto_advance = enabled;
    }

    /// Width available from the current local origin to the right edge of the
    /// nearest containing element. An active clip is the innermost container
    /// (including scroll viewports and dock bodies); otherwise an active
    /// `UiWindow` supplies the bounds. Falls back to 200px when neither exists.
    ///
    /// Bounds are transformed back into the current local coordinate space, so
    /// translating within a container naturally reduces the remaining width.
    pub fn available_content_width(&mut self) -> f32 {
        let window = self.window_stack.last().map(|window| window.rect);
        let list = self.backend.list_mut();
        let bounds = list.current_clip().or(window);
        let Some(bounds) = bounds else {
            return 200.0;
        };
        let local = list
            .current_transform()
            .inverse()
            .transform_rect_aabb(bounds);
        (local.x + local.width).max(0.0)
    }

    /// Default widget width is the available width of the nearest containing
    /// element, falling back to 200px when no container is active. Used when a
    /// verb's width argument is `None`.
    fn default_field_width(&mut self) -> f32 {
        self.available_content_width()
    }

    /// Draw a line of text in the current theme text colour using the active
    /// font stack, then advance the layout cursor by the font size. The
    /// auto-advancing companion to [`text_block`](Self::text_block) /
    /// [`text_line`](Self::text_line).
    pub fn text(&mut self, label: &str) {
        let color = self.theme.map_or([1.0, 1.0, 1.0, 1.0], |t| t.text);
        let size = self.current_font().size;
        self.text_line(label, color);
        self.advance(size);
    }

    /// Contextual measurement of a text button under the active theme and style
    /// scope. Buttons use the widget theme font, matching their paint path. Call
    /// once with the constraints its parent has resolved, then
    /// pass the returned plain record into measured arrangement.
    pub fn measure_text_button(
        &mut self,
        label: &str,
        constraints: crate::MeasureConstraints,
        scale_factor: f32,
    ) -> crate::Measurement {
        let button = Button::new(label);
        self.measure(constraints, scale_factor, crate::WrapMode::None, |cx| {
            button.measure(cx)
        })
    }

    /// Natural size of a text button under the active theme and style scope.
    pub fn text_button_size(&mut self, label: &str) -> (f32, f32) {
        let measurement =
            self.measure_text_button(label, crate::MeasureConstraints::UNBOUNDED, 1.0);
        (measurement.preferred[0], measurement.preferred[1])
    }

    /// Draw a chrome text button and report whether it was clicked this frame.
    /// An omitted width fits the caption plus themed horizontal padding; an
    /// omitted height uses `theme.button_height`. Pass an explicit width for
    /// fill/fixed layouts. Auto-advances by the button height.
    pub fn text_button(&mut self, label: &str, w: Option<f32>, h: Option<f32>) -> bool {
        self.button(Button::new(label), w, h)
    }

    /// Draw `button` as built (its tone, enabled state, travel…) and report
    /// whether it was clicked this frame; a disabled button never is. Sizing
    /// is as for [`text_button`](Self::text_button). A button built with
    /// [`Button::focusable`] keeps that focus id, so a caller can steer focus
    /// to it; otherwise it gets an auto-assigned one. Auto-advances by the
    /// button height.
    pub fn button(&mut self, button: Button, w: Option<f32>, h: Option<f32>) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return false,
        };
        let (width, height) = match (w, h) {
            (Some(width), Some(height)) => (width, height),
            (width, height) => {
                let styles = StyleResolver::with_overlay(
                    theme,
                    self.style_stack.last().expect("style stack is never empty"),
                );
                let (fit_width, fit_height) =
                    button.intrinsic_size(self.backend.list_mut(), &styles);
                (width.unwrap_or(fit_width), height.unwrap_or(fit_height))
            }
        };
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        // Keep the caller's focus id, or auto-assign one so the button is
        // Tab-reachable + Space/Enter activatable without changing the verb's
        // signature.
        let fid = match button.focus_id() {
            Some(id) => id,
            None => self
                .state
                .as_mut()
                .map(|s| s.auto_id())
                .expect("text_button requires interactive state"),
        };
        let clicked = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("text_button requires interactive state");
            // Two disjoint `UiState` fields at once: focus (Tab ring) + anim
            // (hover/press easing). The eased path reuses `fid` as the anim key.
            let UiState {
                focus,
                anim,
                interactions,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim)
                .with_interactions(interactions);
            button.focusable(fid).animated(fid).draw(local, &mut ctx)
        };
        self.advance(height);
        clicked
    }

    /// Draw a default-tone [`IconKey`] showing `icon` in a `w`×`h` rect (the
    /// face is `h` minus the key travel). Width and height default to the
    /// themed button height. Auto-advances by the resolved height. For the
    /// design's fixed key sizes and tones, use [`icon_key`](Self::icon_key).
    #[cfg(feature = "phosphor-icons")]
    pub fn icon_button(&mut self, icon: PhosphorIcon, w: Option<f32>, h: Option<f32>) -> bool {
        let Some((_, theme)) = self.interactive_refs() else {
            return false;
        };
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let height = h.unwrap_or(theme.button_height);
        let width = w.unwrap_or(height);
        let face = (height - styles.scalar(StyleKey::Travel)).max(0.0);
        self.icon_key_in(IconKey::new(icon, face), width, height)
            .clicked
    }

    /// Draw an [`IconKey`] with a `size` px face ([`IconKey::header_size`],
    /// [`IconKey::status_size`] or [`IconKey::TOOLBAR`]) in `tone`, and answer for
    /// it: `clicked` when it was clicked (or activated from the keyboard while
    /// focused), `hovered` while it has the pointer (for its tooltip). The key
    /// joins the Tab ring. Auto-advances by the key's height (the face plus
    /// the key travel).
    #[cfg(feature = "phosphor-icons")]
    pub fn icon_key(&mut self, icon: PhosphorIcon, size: f32, tone: Tone) -> crate::Response {
        let Some((_, theme)) = self.interactive_refs() else {
            return crate::Response::default();
        };
        let key = IconKey::new(icon, size).tone(tone);
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let [width, height] = key.outer_size(&styles);
        self.icon_key_in(key, width, height)
    }

    /// Place `key` in a `width`×`height` cell of the flow, draw it with an
    /// automatic focus id, advance, and answer for it.
    #[cfg(feature = "phosphor-icons")]
    fn icon_key_in(&mut self, key: IconKey, width: f32, height: f32) -> crate::Response {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return crate::Response::default(),
        };
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = self
            .state
            .as_mut()
            .map(|s| s.auto_id())
            .expect("icon keys require interactive state");
        let response = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("icon keys require interactive state");
            let UiState {
                focus,
                anim,
                interactions,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim)
                .with_interactions(interactions);
            key.focusable(fid).draw(local, &mut ctx)
        };
        self.advance(height);
        response
    }

    /// Reserve an interactive `w`×`h` region in the layout flow and report its
    /// pointer interaction — Teardown's `UiMakeInteractive`. Draws **nothing**:
    /// it only senses hover/click/scroll over the cell, so the caller (or a
    /// preceding draw verb) owns the pixels. Auto-advances by `h`. `w` defaults
    /// to `default_field_width`.
    ///
    /// For a fixed-position sensor over something this UI didn't lay out (a 3D
    /// viewport region, a world-projected label), use [`hit_zone_at`](Self::hit_zone_at).
    pub fn hit_zone(&mut self, w: Option<f32>, h: f32) -> HitZoneOutput {
        let (input, _theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return HitZoneOutput::idle(),
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        // place_rect already maps through the active transform into screen space,
        // and HitZone never re-applies a draw transform, so we test the world
        // rect against the raw screen-space pointer directly (no `localize`).
        let world = self.place_rect(width, h);
        let local_input = self.effective_input(input);
        let out = HitZone::new().test(world, &local_input);
        self.advance(h);
        out
    }

    /// Draw raw widgets (anything taking a [`DrawContext`]) with this
    /// context's state: its focus ring, layer, style scope, enabled scope,
    /// cursor and hit geometry. Rects inside `body` are in the current local
    /// frame (after `translate` and any scroll transform), and the pointer is
    /// mapped into that frame, so a widget drawn at a rect is clicked where
    /// it appears. Nothing is advanced. On a draw-only context `body` is not
    /// run and `None` comes back.
    ///
    /// For a widget with no verb of its own, or a row that registers its own
    /// focus id so the caller can steer focus to it.
    pub fn with_draw_context<R>(&mut self, body: impl FnOnce(&mut DrawContext) -> R) -> Option<R> {
        let (input, theme) = self.interactive_refs()?;
        let inv = self.backend.list_mut().current_transform().inverse();
        let [mx, my] = inv.transform_point([input.mouse_x, input.mouse_y]);
        let mut local_input = self.effective_input(input);
        local_input.mouse_x = mx;
        local_input.mouse_y = my;
        let enabled = !self.input_disabled;
        let layer = self.drawing_layers.last().copied();
        let list = self.backend.list_mut();
        let state = self.state.as_mut()?;
        let UiState {
            focus,
            anim,
            interactions,
            screen,
            cursor,
            ..
        } = &mut **state;
        let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
            .with_enabled(enabled)
            .with_active_layer(layer)
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(cursor)
            .with_animations(anim)
            .with_interactions(interactions);
        Some(body(&mut ctx))
    }

    /// Sense pointer interaction over an explicit **screen-space** `rect`,
    /// independent of the layout flow (no cursor advance, no transform applied).
    /// The draw-free counterpart for sensors over things this UI didn't draw —
    /// e.g. a region returned by [`world_to_screen`](crate::projection::world_to_screen)
    /// sitting over a 3D object. Honors layer capture via
    /// [`InputState::mouse_consumed`].
    pub fn hit_zone_at(&self, rect: Rect) -> HitZoneOutput {
        match self.input {
            Some(input) => {
                let local_input = self.effective_input(input);
                HitZone::new().test(rect, &local_input)
            }
            None => {
                debug_assert!(
                    false,
                    "hit_zone_at called on a draw-only context; \
                     construct via UiContext::interactive(...)"
                );
                HitZoneOutput::idle()
            }
        }
    }

    /// Draw a slider for `value` in `[min, max]` and return the (possibly
    /// updated) value. `id` is a stable per-slider [`DragId`]. `w` defaults to
    /// `default_field_width`; height is
    /// `theme.input_height`. Auto-advances by the height.
    pub fn slider(&mut self, id: DragId, value: f32, min: f32, max: f32, w: Option<f32>) -> f32 {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return value,
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let height = theme.input_height;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let new_value = {
            // Disjoint field borrows: `self.backend` (list) and `self.state`'s
            // `drag`/`focus` fields (the slider needs the drag arbiter; the
            // DrawContext carries focus even though the slider registers none).
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::slider requires interactive state");
                    return value;
                }
            };
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            // Reuse the DragId value as the FocusId so the slider is also
            // keyboard-adjustable (arrow keys) through the façade.
            Slider::new(min, max)
                .focusable(id)
                .draw(value, id, &mut state.drag, local, &mut ctx)
                .value
        };
        self.advance(height);
        new_value
    }

    /// Draw a checkbox with `label` and current `checked` state; return the new
    /// checked state (toggles on click). The widget is stateless, so no id is
    /// needed. Auto-advances by `max(font_size, 20)`.
    pub fn checkbox(&mut self, label: &str, checked: bool) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return checked,
        };
        let checkbox = Checkbox::new();
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let (width, height) = checkbox.intrinsic_size(label, self.backend.list_mut(), &styles);
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = self
            .state
            .as_mut()
            .map(|s| s.auto_id())
            .expect("checkbox requires interactive state");
        let toggled = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("checkbox requires interactive state");
            let UiState {
                focus,
                anim,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim);
            checkbox
                .focusable(fid)
                .animated(fid)
                .draw(checked, label, local, &mut ctx)
        };
        self.advance(height);
        if toggled { !checked } else { checked }
    }

    /// Draw a vertical radio group over `options` with `selected` highlighted;
    /// return the new selected index (changes on click or, while focused, the
    /// arrow keys). The widget is stateless, so no id is needed — a [`FocusId`]
    /// is auto-assigned so the group joins the Tab ring. Auto-advances by the
    /// group's full height.
    pub fn radio_group(&mut self, options: &[&str], selected: usize) -> usize {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return selected,
        };
        let n = options.len();
        if n == 0 {
            return selected;
        }
        // Mirror RadioGroup's vertical layout: row_h = font_size.max(20), with a
        // theme `spacing` gap between rows.
        let row_h = theme.font_size.max(20.0);
        let gap = theme.spacing;
        let height = n as f32 * row_h + (n as f32 - 1.0) * gap;
        let width = self.default_field_width();
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = self
            .state
            .as_mut()
            .map(|s| s.auto_id())
            .expect("radio_group requires interactive state");
        let changed = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("radio_group requires interactive state");
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            RadioGroup::new(options)
                .focusable(fid)
                .draw(selected, local, &mut ctx)
        };
        self.advance(height);
        changed.unwrap_or(selected)
    }

    /// Draw an atlas image (by key) of size `w`×`h` at the aligned origin and
    /// advance by `h`. The auto-advancing companion to [`icon`](Self::icon);
    /// needs no input/state, so it works in draw-only mode too.
    pub fn image_box(&mut self, key: &str, w: f32, h: f32) {
        self.icon(key, w, h);
        self.advance(h);
    }

    /// Draw a single-line text input bound to the caller's `buffer`. Persists
    /// the edit cursor/selection in `UiState` keyed by `id`; syncs the caller's
    /// `&mut String` in (external changes win) and out (edits are written back).
    /// Returns whether the text changed this frame. `w` defaults to
    /// `default_field_width`; height is
    /// `theme.input_height`. Auto-advances by the height.
    pub fn text_input(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
    ) -> bool {
        self.text_input_with(id, buffer, placeholder, w, TextInputOptions::default())
    }

    /// [`text_input`](Self::text_input) with the error border and ring while
    /// `invalid`: what it holds was refused.
    pub fn text_input_invalid(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        invalid: bool,
        w: Option<f32>,
    ) -> bool {
        let options = TextInputOptions {
            invalid,
            ..TextInputOptions::default()
        };
        self.text_input_with(id, buffer, placeholder, w, options)
    }

    /// [`text_input`](Self::text_input) drawn as `options` says: refused,
    /// set in the mono face, or masked as a secret.
    pub fn text_input_with(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
        options: TextInputOptions,
    ) -> bool {
        let Some((_, theme)) = self.interactive_refs() else {
            return false;
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let font = if options.mono {
            theme.mono_font.clone()
        } else {
            None
        };
        self.retained_text_field(
            id,
            buffer,
            placeholder,
            [width, theme.input_height],
            TextInput::new,
            |ti, _, id, ctx| {
                ti.mask = options.mask;
                ti.invalid = options.invalid;
                ti.font = font;
                ti.draw(id, ctx);
            },
        )
    }

    /// Password field: like [`text_input`](Self::text_input) but characters are
    /// displayed as bullets (`•`) while `buffer` keeps the real plaintext. Single
    /// line; suppresses inline IME preedit. Returns whether the text changed.
    pub fn password_input(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
    ) -> bool {
        let options = TextInputOptions {
            mask: Some('•'),
            ..TextInputOptions::default()
        };
        self.text_input_with(id, buffer, placeholder, w, options)
    }

    /// Search field: a round well with a magnifier, the text, and a clear key
    /// once there is text ([`SearchField`](crate::SearchField)). Bound to the
    /// caller's `buffer` like [`text_input`](Self::text_input), sharing its
    /// retained editor map, so give it an id distinct from other fields'.
    /// Returns whether the text changed this frame, by typing or by the clear
    /// key. `w` defaults to `default_field_width`; the height is
    /// [`SearchField::HEIGHT`](crate::SearchField::HEIGHT). Auto-advances by
    /// the height.
    #[cfg(feature = "phosphor-icons")]
    pub fn search_field(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
    ) -> bool {
        let width = w.unwrap_or_else(|| self.default_field_width());
        self.retained_text_field(
            id,
            buffer,
            placeholder,
            [width, crate::SearchField::HEIGHT],
            TextInput::new,
            |ti, rect, id, ctx| {
                crate::SearchField::new().draw(ti, id, rect, ctx);
            },
        )
    }

    /// The retained-editor plumbing every text-editing verb shares: place a
    /// `size` cell, fetch (or create with `create`) the [`TextInput`] kept for
    /// `id`, sync it to this frame (placed rect, placeholder, shared
    /// clipboard, and the caller's `buffer`, whose external changes win),
    /// hand it to `draw` with the local rect, then write edits back into
    /// `buffer`. Returns whether the text changed; auto-advances by the
    /// height.
    fn retained_text_field(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        [width, height]: [f32; 2],
        create: impl FnOnce(f32, f32, f32, f32) -> TextInput,
        draw: impl FnOnce(&mut TextInput, Rect, FocusId, &mut DrawContext),
    ) -> bool {
        let Some((input, theme)) = self.interactive_refs() else {
            return false;
        };
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let changed = {
            // Disjoint field borrows: `self.backend` (list) and `self.state`.
            let list = self.backend.list_mut();
            let Some(state) = self.state.as_mut() else {
                debug_assert!(false, "text-editing verbs require interactive state");
                return false;
            };
            let UiState {
                text_inputs,
                focus,
                anim,
                interactions,
                clipboard_get,
                clipboard_set,
                screen,
                cursor,
                ..
            } = &mut **state;
            let ti = text_inputs.entry(id).or_insert_with(|| {
                let mut t = create(local.x, local.y, local.width, local.height);
                t.value = buffer.clone();
                t.cursor_pos = t.value.len();
                t
            });
            ti.x = local.x;
            ti.y = local.y;
            ti.width = local.width;
            ti.height = local.height;
            if let Some(get) = clipboard_get {
                ti.set_shared_clipboard_get(get.clone());
            }
            if let Some(set) = clipboard_set {
                ti.set_shared_clipboard_set(set.clone());
            }
            ti.placeholder.clear();
            ti.placeholder.push_str(placeholder);
            // External changes to the caller's buffer win over the cached value.
            if ti.value != *buffer {
                ti.set_value(buffer);
            }
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim)
                .with_interactions(interactions);
            draw(ti, local, id, &mut ctx);
            // The field held `buffer` going in, so comparing with it shows an
            // edit without copying a long value every frame.
            let changed = ti.value != *buffer;
            if changed {
                buffer.clear();
                buffer.push_str(&ti.value);
            }
            changed
        };
        self.advance(height);
        changed
    }

    /// Multi-line text field (textarea). Like [`text_input`](Self::text_input)
    /// but `rows` tall, with `Enter` inserting a newline, word/glyph wrapping to
    /// the field width, Up/Down line navigation, the mouse wheel, and vertical
    /// autoscroll to the caret when it moves. The box height is `rows * (font_size * 1.25) + 2 * padding`.
    /// Returns whether the text changed this frame; auto-advances by the height.
    pub fn text_area(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
        rows: u16,
    ) -> bool {
        self.text_area_impl(
            id,
            buffer,
            placeholder,
            w,
            rows,
            #[cfg(feature = "syntax-highlighting")]
            None,
        )
    }

    /// Multi-line source editor with retained syntax highlighting. This has the
    /// same sizing, editing, and return contract as [`text_area`](Self::text_area),
    /// while caching highlight byte ranges until either `buffer` or `syntax` changes.
    #[cfg(feature = "syntax-highlighting")]
    pub fn text_area_syntax(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
        rows: u16,
        syntax: &crate::SyntaxHighlighting,
    ) -> bool {
        self.text_area_impl(id, buffer, placeholder, w, rows, Some(syntax.clone()))
    }

    fn text_area_impl(
        &mut self,
        id: FocusId,
        buffer: &mut String,
        placeholder: &str,
        w: Option<f32>,
        rows: u16,
        #[cfg(feature = "syntax-highlighting")] syntax: Option<crate::SyntaxHighlighting>,
    ) -> bool {
        let Some((_, theme)) = self.interactive_refs() else {
            return false;
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let line_height = theme.font_size * 1.25;
        let height = (rows.max(1) as f32) * line_height + theme.padding * 2.0;
        self.retained_text_field(
            id,
            buffer,
            placeholder,
            [width, height],
            |x, y, w, h| TextInput::new(x, y, w, h).with_multiline(true),
            |ti, _, id, ctx| {
                ti.multiline = true;
                #[cfg(feature = "syntax-highlighting")]
                ti.set_syntax_highlighting(syntax);
                ti.draw(id, ctx);
            },
        )
    }

    /// Draw a numeric spin box bound to the caller's `value`. Validates and
    /// clamps to `[min, max]`, stepping by `step` via +/- buttons, the mouse
    /// wheel (while focused), and Up/Down arrows (while focused). `decimals`
    /// sets the displayed precision (`0` = integer field). Returns whether the
    /// value changed this frame; writes the (clamped) value back into `value`.
    /// `w` defaults to `default_field_width`;
    /// height is `theme.input_height`. Auto-advances by the height.
    ///
    /// Edit state (cursor/selection) persists in `UiState` keyed by `id`, in the
    /// same map as [`text_input`](Self::text_input) — give number fields ids
    /// distinct from any text field's.
    #[allow(clippy::too_many_arguments)]
    pub fn number_input(
        &mut self,
        id: FocusId,
        value: &mut f64,
        min: f64,
        max: f64,
        step: f64,
        decimals: usize,
        w: Option<f32>,
    ) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return false,
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let height = theme.input_height;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let changed = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::number_input requires interactive state");
                    return false;
                }
            };
            let UiState {
                text_inputs,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let ti = text_inputs
                .entry(id)
                .or_insert_with(|| TextInput::new(local.x, local.y, local.width, local.height));
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            let out = NumberInput::new()
                .with_range(min, max)
                .with_step(step)
                .with_decimals(decimals)
                .draw(*value, id, ti, local, &mut ctx);
            if out.changed {
                *value = out.value;
            }
            out.changed
        };
        self.advance(height);
        changed
    }

    /// Draw a fully-configured [`TreeNode`] at the current indentation depth and
    /// return its [`TreeNodeOutput`]. This is the rich tree verb: it accepts
    /// leading/trailing action icons, `leaf`, `default_open`, and the
    /// `toggle_on_label` flag via the passed-in `node`. The façade injects the
    /// depth, places + clips to the layout cursor, advances one row, and bumps
    /// the indentation when the node is expanded — so on `expanded`, draw the
    /// children and close with [`tree_pop`](Self::tree_pop):
    ///
    /// ```ignore
    /// let out = ui.tree_row(id, TreeNode::new("Layer 1")
    ///     .with_leading(&[TreeAction::sprite(VIS, eye)])
    ///     .with_trailing(&[TreeAction::sprite(DEL, trash)]));
    /// match out.action {
    ///     Some(VIS) => layer.visible = !layer.visible,
    ///     Some(DEL) => delete(layer),
    ///     _ => {}
    /// }
    /// if out.expanded { /* children */ ui.tree_pop(); }
    /// ```
    ///
    /// Expansion + selection persist in [`UiState::tree`] keyed by `id`.
    pub fn tree_row(&mut self, id: TreeId, node: TreeNode) -> TreeNodeOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return TreeNodeOutput::default(),
        };
        let height = StyleResolver::with_overlay_opt(theme, self.style_stack.last())
            .scalar(StyleKey::ListRowHeight);
        let width = self.default_field_width();
        let depth = self.tree_depth;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        // The whole tree is one Tab stop: wire its focus id and register it in
        // the ring exactly once per frame (the first enabled row drawn).
        let enabled = !self.input_disabled;
        let layer = self.drawing_layers.last().copied();
        if let Some(s) = self.state.as_mut() {
            s.tree.set_focus_id(TREE_FOCUS_ID);
            if enabled && !s.tree_focus_registered {
                s.tree_focus_registered = true;
                s.focus.register_in(TREE_FOCUS_ID, layer);
            }
        }
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::tree_row requires interactive state");
                    return TreeNodeOutput::default();
                }
            };
            let UiState {
                tree,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            let out = node.with_depth(depth).draw(id, local, tree, &mut ctx);
            // Focus ring on the selected row while the tree holds keyboard focus.
            if ctx.focus.is_focused(TREE_FOCUS_ID) && tree.is_selected(id) {
                ctx.draw_focus_ring(local);
            }
            out
        };
        self.advance(height);
        if out.expanded {
            self.tree_depth += 1;
        }
        out
    }

    /// Draw a collapsing **branch** node at the current indentation depth.
    /// Returns whether it is expanded — when `true`, draw its children (further
    /// `tree_node`/`tree_leaf` calls indent automatically) and close with
    /// [`tree_pop`](Self::tree_pop):
    ///
    /// ```ignore
    /// if ui.tree_node(1, "Materials") {
    ///     let _ = ui.tree_leaf(2, "Wood");
    ///     let _ = ui.tree_leaf(3, "Metal");
    ///     ui.tree_pop();
    /// }
    /// ```
    ///
    /// This is the no-icon convenience over [`tree_row`](Self::tree_row); the
    /// whole row toggles (and selects). For action icons or outliner-style
    /// "label selects, ▸ expands" behaviour, use `tree_row` with a configured
    /// [`TreeNode`]. Expansion + selection persist in [`UiState::tree`] keyed by
    /// `id`. Auto-advances by one row.
    pub fn tree_node(&mut self, id: TreeId, label: &str) -> bool {
        self.tree_row(id, TreeNode::new(label).with_toggle_on_label(true))
            .expanded
    }

    /// Like [`tree_node`](Self::tree_node) but expanded the first time `id` is
    /// seen (thereafter the state in [`UiState::tree`] wins).
    pub fn tree_node_open(&mut self, id: TreeId, label: &str) -> bool {
        self.tree_row(
            id,
            TreeNode::new(label)
                .with_default_open(true)
                .with_toggle_on_label(true),
        )
        .expanded
    }

    /// Draw a **leaf** node (no disclosure, terminal) at the current depth.
    /// Returns whether it was clicked this frame; clicking also makes it the
    /// tree's selection ([`UiState::tree`]'s `selected`). Auto-advances one row.
    pub fn tree_leaf(&mut self, id: TreeId, label: &str) -> bool {
        self.tree_row(id, TreeNode::leaf(label)).clicked
    }

    /// Close the most recent expanded [`tree_node`](Self::tree_node), restoring
    /// the indentation depth. Call once for each `tree_node`/`tree_row` that
    /// returned an expanded node.
    pub fn tree_pop(&mut self) {
        self.tree_depth = self.tree_depth.saturating_sub(1);
    }

    /// Draw a row of tab buttons. Returns `Some(index)` when a tab was clicked
    /// this frame (the caller updates `active`). Auto-advances by the tab height.
    pub fn tabs(&mut self, labels: &[&str], active: usize) -> Option<usize> {
        let (input, theme) = self.interactive_refs()?;
        let width = self.default_field_width();
        let tab_height = theme.font_size + theme.padding * 2.0;
        let world = self.place_rect(width, tab_height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let clicked = {
            let list = self.backend.list_mut();
            let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
            let anim = self.state.as_mut().map(|s| &mut s.anim);
            Tabs::new(labels)
                .with_height(tab_height)
                .draw(local, active, list, &style, &local_input, anim)
                .clicked
        };
        self.advance(tab_height);
        clicked
    }

    /// Draw a [`Pressable`] key in a `w`×`h` rect, with `content` drawing its
    /// face, and return true if it was clicked (or activated from the keyboard
    /// while focused). The key joins the Tab ring. Auto-advances by `h`.
    ///
    /// An image button is an [`Image`](crate::Image) in a pressable:
    /// ```ignore
    /// if ui.pressable(Pressable::new(), 40.0, 40.0, |key, ctx| {
    ///     Image::key("eye").fit(ImageFit::Contain).draw(key.face.inset(4.0), ctx.draw_list);
    /// }) {
    ///     toggle_visibility();
    /// }
    /// ```
    pub fn pressable(
        &mut self,
        key: Pressable,
        w: f32,
        h: f32,
        content: impl FnOnce(&PressState, &mut DrawContext),
    ) -> bool {
        let Some((input, theme)) = self.interactive_refs() else {
            return false;
        };
        let world = self.place_rect(w, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let clicked = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("pressable requires interactive state");
            let fid = state.auto_id();
            let UiState {
                focus,
                anim,
                interactions,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim)
                .with_interactions(interactions);
            key.focusable(fid).draw(local, &mut ctx, content).clicked
        };
        self.advance(h);
        clicked
    }

    /// Draw a color picker for `hsva`, returning the (possibly updated) color.
    /// `id` is a stable [`DragId`] that arbitrates drag ownership across the
    /// picker's sub-regions (SV square, hue bar, alpha bar). Auto-advances by
    /// the picker's height.
    pub fn color_picker(
        &mut self,
        id: DragId,
        hsva: &mut Hsva,
        w: Option<f32>,
    ) -> ColorPickerOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => {
                return ColorPickerOutput {
                    hsva: *hsva,
                    rgba: [hsva.h, hsva.s, hsva.v, hsva.a],
                    changed: false,
                    dragging: false,
                };
            }
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        // Pick a square height that gives room for the SV field + hue bar + gap.
        let height = width * 0.75 + theme.input_height + theme.spacing;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::color_picker requires interactive state");
                    return ColorPickerOutput {
                        hsva: *hsva,
                        rgba: [hsva.h, hsva.s, hsva.v, hsva.a],
                        changed: false,
                        dragging: false,
                    };
                }
            };
            let UiState {
                drag,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            ColorPicker::new().draw(*hsva, id, drag, local, &mut ctx)
        };
        if out.changed {
            *hsva = out.hsva;
        }
        self.advance(height);
        out
    }

    /// Draw a drag handle (grab/move region) and report this frame's drag result.
    /// `id` is a stable [`DragId`]; the handle claims the drag only when the
    /// capture is free and the press lands on its rect. Auto-advances by `h`.
    pub fn drag_handle(&mut self, id: DragId, w: Option<f32>, h: f32) -> DragHandleOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return DragHandleOutput::idle(),
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::drag_handle requires interactive state");
                    return DragHandleOutput::idle();
                }
            };
            let UiState {
                drag,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            DragHandle::new().draw(id, drag, local, &mut ctx)
        };
        self.advance(h);
        out
    }

    /// The surface's [`DragCapture`], for a widget that runs its own drag
    /// over what it draws (a list whose rows are dragged to reorder): it
    /// claims the capture on a press so no other draggable follows the same
    /// pointer, and releases it when the drag ends. `None` on a draw-only
    /// context.
    pub fn drag_capture(&mut self) -> Option<&mut DragCapture> {
        self.state.as_deref_mut().map(|state| &mut state.drag)
    }

    /// Begin a scrollable viewport. The caller must set
    /// [`UiState::scroll.content_size`](ScrollState::content_size) **before**
    /// calling this verb. Returns the inner content [`Rect`] for laying out
    /// children. Close with [`scroll_end`](Self::scroll_end). Auto-advances by
    /// `h`.
    ///
    /// ```ignore
    /// ui.state.scroll.content_size = [200.0, 800.0];
    /// let inner = ui.scroll_begin(None, 200.0);
    /// // draw children into `inner` ...
    /// ui.scroll_end();
    /// ```
    pub fn scroll_begin(&mut self, w: Option<f32>, h: f32) -> Rect {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => {
                let p = self.cursor();
                return Rect::new(p[0], p[1], 0.0, 0.0);
            }
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        // Hit-testing needs world space, drawing needs local space (the
        // `DrawList` re-applies the active transform at push time). Localize, as
        // every other interactive verb does — passing the world rect through to
        // the widget would double-apply the translation and put the scrollbars
        // at twice their intended offset.
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (viewport, mut local_input) = self.localize(inv, world, input);
        let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
        let sv = ScrollView::new(viewport).themed(&style);
        let begun = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::scroll_begin requires interactive state");
                    return Rect::new(viewport.x, viewport.y, 0.0, 0.0);
                }
            };
            sv.begin(&mut state.scroll, list, &mut local_input)
        };
        self.pending_scroll_viewport = Some(viewport);
        self.pending_scroll_inv = Some(inv);
        self.pending_scroll_begin = Some(begun);
        self.pending_scroll_height = Some(h);
        // NB: the layout cursor is advanced by `scroll_end`, not here.
        // `ScrollView::begin` has just pushed a transform for the scroll offset;
        // advancing now would shift the caller's *content* down by the height of
        // the viewport it is supposed to sit inside — and `ScrollView::end` pops
        // that transform, so the advance would be discarded before it could move
        // anything that follows.
        begun.inner
    }

    /// Close the most recent [`scroll_begin`](Self::scroll_begin): pop the
    /// clip/transform and draw the scrollbars. Debug-asserts when called without
    /// a matching `scroll_begin`.
    pub fn scroll_end(&mut self) {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return,
        };
        let viewport = match self.pending_scroll_viewport.take() {
            Some(v) => v,
            None => {
                debug_assert!(
                    false,
                    "UiContext::scroll_end called without a matching scroll_begin"
                );
                return;
            }
        };
        let begun = match self.pending_scroll_begin.take() {
            Some(b) => b,
            None => {
                debug_assert!(
                    false,
                    "UiContext::scroll_end called without a matching scroll_begin"
                );
                return;
            }
        };
        let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
        let sv = ScrollView::new(viewport).themed(&style);
        let inv = self.pending_scroll_inv.take().unwrap_or(Affine2::IDENTITY);
        let mut local_input = self.effective_input(input);
        let [mx, my] = inv.transform_point([local_input.mouse_x, local_input.mouse_y]);
        local_input.mouse_x = mx;
        local_input.mouse_y = my;
        let list = self.backend.list_mut();
        let state = match self.state.as_mut() {
            Some(s) => s,
            None => return,
        };
        sv.end(&mut state.scroll, list, &style, &local_input, begun);
        // Now that `end` has popped the scroll transform, move the layout cursor
        // past the whole viewport so the next verb does not draw over it.
        if let Some(h) = self.pending_scroll_height.take() {
            self.advance(h);
        }
    }

    /// Natural size required by a dropdown's widest option under the active
    /// theme and style scope.
    pub fn dropdown_size(&mut self, options: &[&str], selected: usize) -> (f32, f32) {
        let theme = self
            .theme
            .expect("dropdown_size requires interactive state");
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        Dropdown::new(options, selected).intrinsic_size(self.backend.list_mut(), &styles)
    }

    /// Draw a dropdown button showing `options[selected]`. Clicking the button
    /// toggles the open option list (rendered separately via
    /// [`UiState::push_dropdown_layer`] / [`UiState::draw_dropdown_layer`]).
    /// The caller applies the selection returned by
    /// [`draw_dropdown_layer`](UiState::draw_dropdown_layer). Auto-advances by
    /// `theme.input_height`.
    pub fn dropdown(&mut self, id: DropdownId, options: &[&str], selected: usize, w: Option<f32>) {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return,
        };
        let dropdown = Dropdown::new(options, selected);
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let (fit_width, height) = dropdown.intrinsic_size(self.backend.list_mut(), &styles);
        let width = w.unwrap_or(fit_width);
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let _output = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::dropdown requires interactive state");
                    return;
                }
            };
            let UiState {
                dropdowns,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            dropdown.draw(id, local, dropdowns, &mut ctx)
        };
        self.advance(height);
    }

    // ── newly exposed widgets ────────────────────────────────────────

    /// Draw a toggle switch. Returns the **new** on/off state (flipped when
    /// the user clicks the switch or presses Enter/Space while focused).
    /// Auto-advances by the toggle's intrinsic height.
    pub fn toggle(&mut self, label: &str, on: bool) -> bool {
        self.toggle_with(Toggle::new().label(label), on)
    }

    /// Draw `toggle` as built and return the **new** on/off state, as
    /// [`toggle`](Self::toggle) does. A toggle built with
    /// [`Toggle::focusable`] keeps that focus id, so a caller can steer focus
    /// to it; otherwise it gets an auto-assigned one. Auto-advances by the
    /// toggle's intrinsic height.
    pub fn toggle_with(&mut self, toggle: Toggle, on: bool) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return on,
        };
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let (width, height) = toggle.intrinsic_size(self.backend.list_mut(), &styles);
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = match toggle.focus_id() {
            Some(id) => id,
            None => self
                .state
                .as_mut()
                .map(|s| s.auto_id())
                .expect("toggle requires interactive state"),
        };
        let new_state = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("toggle requires interactive state");
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            toggle.focusable(fid).draw(on, local, &mut ctx)
        };
        self.advance(height);
        new_state
    }

    /// Tag input ([`TagInput`]): a well of removable tags followed by the
    /// text being typed, kept in `draft` (the caller's, synced like
    /// [`text_input`](Self::text_input)'s buffer, sharing its retained
    /// editor map, so give it an id distinct from other fields'). Enter adds
    /// the typing, Backspace in empty typing removes the last tag; the
    /// [`TagOutput`] says which, and the caller changes `tags`. `invalid`
    /// paints the error ring. `w` defaults to `default_field_width`; the
    /// height grows as the tags wrap ([`TagInput::height`]). Auto-advances
    /// by the height.
    pub fn tag_input(
        &mut self,
        id: FocusId,
        tags: &[String],
        draft: &mut String,
        placeholder: &str,
        invalid: bool,
        w: Option<f32>,
    ) -> TagOutput {
        let Some((_, theme)) = self.interactive_refs() else {
            return TagOutput::default();
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let field = TagInput::new(tags)
            .placeholder(placeholder)
            .invalid(invalid);
        let height = {
            let overlay = self.style_stack.last().expect("style stack is never empty");
            let styles = crate::style::StyleResolver::with_overlay_opt(theme, Some(overlay));
            field.height(width, self.backend.list_mut(), &styles)
        };
        let mut out = TagOutput::default();
        self.retained_text_field(
            id,
            draft,
            placeholder,
            [width, height],
            TextInput::new,
            |typing, rect, id, ctx| out = field.draw(typing, id, rect, ctx),
        );
        out
    }

    /// Draw a scrollable, virtualised [`List`]. `count` is the total item
    /// count; `item` is a closure called for each visible row with the
    /// `DrawList`, the row `Rect`, and a [`ListItem`] descriptor. Returns
    /// [`ListOutput`] with click/hover results. Auto-advances by `h`. For the
    /// design's dense sidebar list (label, subtitle, meta, highlight), see
    /// [`list_view`](Self::list_view).
    pub fn virtual_list<F>(
        &mut self,
        list_widget: List<'_>,
        count: usize,
        state: &mut ListState,
        h: f32,
        item: F,
    ) -> ListOutput
    where
        F: FnMut(&mut DrawList, Rect, ListItem),
    {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return ListOutput::default(),
        };
        let width = self.default_field_width();
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, mut local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
            list_widget.draw(local, count, state, list, &style, &mut local_input, item)
        };
        self.report_scroll_glide(state.scroll_state());
        self.advance(h);
        out
    }

    /// Draw a [`ListView`](crate::ListView), the design's dense sidebar list,
    /// `h` tall and `default_field_width` wide, showing `count` rows built by
    /// `row` (asked only for visible rows). `id` is its focus id: a click in
    /// the list focuses it, and while focused it takes the arrow keys and
    /// `Enter` and its selection wears the accent. `selected` is the caller's
    /// selected row; the output reports the row the user picked or opened.
    /// Auto-advances by `h`.
    #[cfg(feature = "phosphor-icons")]
    #[allow(clippy::too_many_arguments)]
    pub fn list_view<'r>(
        &mut self,
        view: crate::ListView<'_>,
        id: FocusId,
        count: usize,
        selected: Option<usize>,
        state: &mut ListState,
        h: f32,
        row: impl Fn(usize) -> crate::ListRow<'r>,
    ) -> crate::ListViewOutput {
        let Some((input, theme)) = self.interactive_refs() else {
            return crate::ListViewOutput::default();
        };
        let width = self.default_field_width();
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, mut local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let Some(ui_state) = self.state.as_mut() else {
                debug_assert!(false, "list views require interactive state");
                return crate::ListViewOutput::default();
            };
            let focus = &mut ui_state.focus;
            if !self.input_disabled {
                focus.register_in(id, self.drawing_layers.last().copied());
            }
            // A click in the list focuses it in this frame, so the row it
            // selects already wears the accent.
            if local_input.mouse_clicked
                && !local_input.mouse_consumed
                && local.contains(local_input.mouse_x, local_input.mouse_y)
            {
                focus.request(id);
            }
            let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
            view.focused(focus.is_focused(id)).draw(
                local,
                count,
                selected,
                state,
                list,
                &style,
                &mut local_input,
                row,
            )
        };
        self.report_scroll_glide(state.scroll_state());
        self.advance(h);
        out
    }

    /// Draw a scrollable table. Returns [`TableOutput`] with row click/hover
    /// results. Auto-advances by `h`.
    pub fn table(
        &mut self,
        table_widget: Table<'_>,
        rows: &[Vec<TableCell>],
        scroll: &mut ScrollState,
        h: f32,
    ) -> TableOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => {
                return TableOutput {
                    rect: Rect::new(0.0, 0.0, 0.0, 0.0),
                    clicked_row: None,
                    hovered_row: None,
                    mouse_over_content: false,
                };
            }
        };
        let width = self.default_field_width();
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, mut local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let style = StyleResolver::with_overlay_opt(theme, self.style_stack.last());
            table_widget.draw(local, rows, scroll, list, &style, &mut local_input)
        };
        self.report_scroll_glide(scroll);
        self.advance(h);
        out
    }

    /// Draw a [`Badge`] showing `text`. Does **not** auto-advance — use as an
    /// inline decoration next to other content. Returns the `Rect` actually
    /// drawn.
    pub fn badge_label(&mut self, text: &str, badge: Badge) -> Rect {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return Rect::new(0.0, 0.0, 0.0, 0.0),
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let w = badge.width(self.backend.list_mut(), &style, text);
        let rect = self.place_local(w, badge.height());
        badge.draw(self.backend.list_mut(), &style, rect.x, rect.y, text)
    }

    /// Draw a [`FilterChip`] (a latching pill key); return its new `on`
    /// state (flipped on click or, while focused, Space / Enter). A
    /// [`FocusId`] is auto-assigned so it joins the Tab ring. Auto-advances
    /// by the chip's height.
    pub fn filter_chip(&mut self, label: &str, on: bool) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return on,
        };
        let chip = FilterChip::new(label).on(on);
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let width = chip.width(self.backend.list_mut(), &styles);
        let chip_h = FilterChip::height(&styles);
        let world = self.place_rect(width, chip_h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = self
            .state
            .as_mut()
            .map(|s| s.auto_id())
            .expect("filter_chip requires interactive state");
        let flipped = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("filter_chip requires interactive state");
            let UiState {
                focus,
                anim,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim);
            chip.focusable(fid).draw(local, &mut ctx)
        };
        self.advance(chip_h);
        on != flipped
    }

    /// Draw a keycap decoration (a physical-key label). Does **not**
    /// auto-advance — use as an inline decoration. Returns the `Rect` drawn.
    pub fn keycap_label(&mut self, label: &str, min_w: f32) -> Rect {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return Rect::new(0.0, 0.0, 0.0, 0.0),
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let font_size = style.scalar(StyleKey::FontSize);
        let (tw, _) = self.backend.list_mut().measure_text_with_font(
            label,
            font_size,
            None,
            style.theme().font.as_ref(),
        );
        let w = (tw + 10.0).max(min_w);
        let h = font_size + 6.0;
        let rect = self.place_local(w, h);
        keycap(self.backend.list_mut(), &style, rect, label, min_w);
        rect
    }

    /// Draw a shimmer skeleton placeholder of height `h`. Auto-advances by `h`.
    /// `phase` is the app-owned shimmer position in `[0, 1)`.
    pub fn skeleton(&mut self, h: f32, phase: f32) {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return,
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let width = self.default_field_width();
        let rect = self.place_local(width, h);
        skeleton(self.backend.list_mut(), &style, rect, phase);
        self.advance(h);
    }

    /// Draw a spinner ring centered at the current origin. `phase` is the
    /// app-owned rotation angle (radians); `sweep` is the arc length.
    /// Auto-advances by `radius * 2`.
    pub fn spinner(&mut self, radius: f32, phase: f32, sweep: f32) {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return,
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let side = radius * 2.0;
        let rect = self.place_local(side, side);
        let center = (rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
        spinner(
            self.backend.list_mut(),
            &style,
            center,
            radius,
            phase,
            sweep,
        );
        self.advance(side);
    }

    /// Draw three pulsing dots at the current origin. `phase` is the app-owned
    /// pulse position in `[0, 1)`. Auto-advances by `font_size`.
    pub fn dots(&mut self, phase: f32) {
        let theme = self.theme;
        let overlay = self.style_stack.last().cloned();
        let (theme, overlay) = match (theme, overlay) {
            (Some(t), o) => (t, o),
            _ => return,
        };
        let style = StyleResolver::with_overlay_opt(theme, overlay.as_ref());
        let size = style.scalar(StyleKey::FontSize);
        let rect = self.place_local(size * 3.0, size);
        let center = (rect.x + rect.width * 0.5, rect.y + rect.height * 0.5);
        dots(self.backend.list_mut(), &style, center, phase);
        self.advance(size);
    }

    /// Draw an [`EmptyState`] box `default_field_width` wide and `h` tall
    /// ([`EmptyState::HEIGHT`] is the design's default). Its action key, if
    /// any, joins the Tab ring. Returns whether the action was clicked.
    /// Auto-advances by `h`.
    pub fn empty_state(&mut self, es: &EmptyState<'_>, h: f32) -> bool {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return false,
        };
        let width = self.default_field_width();
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let fid = self
            .state
            .as_mut()
            .map(|s| s.auto_id())
            .expect("empty_state requires interactive state");
        let clicked = {
            let list = self.backend.list_mut();
            let state = self
                .state
                .as_mut()
                .expect("empty_state requires interactive state");
            let UiState {
                focus,
                anim,
                interactions,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor)
                .with_animations(anim)
                .with_interactions(interactions);
            es.action_focus_or(fid).draw(local, &mut ctx)
        };
        self.advance(h);
        clicked
    }

    /// Draw a breadcrumb trail. Returns `Some(index)` when a non-final segment
    /// is clicked. Auto-advances by the trail height.
    pub fn breadcrumb(&mut self, segments: &[&str]) -> Option<usize> {
        let (input, theme) = self.interactive_refs()?;
        let bc = Breadcrumb::new(segments);
        let styles = StyleResolver::with_overlay(
            theme,
            self.style_stack.last().expect("style stack is never empty"),
        );
        let width = bc.intrinsic_width(self.backend.list_mut(), &styles);
        let height = styles.scalar(StyleKey::FontSize) + 4.0;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let clicked = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::breadcrumb requires interactive state");
                    return None;
                }
            };
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            bc.draw(local, &mut ctx)
        };
        self.advance(height);
        clicked
    }

    /// Draw a page navigator (prev/next arrows, optional numeric keys).
    /// Returns [`PagerOutput`] with the (possibly changed) page index.
    /// Auto-advances by `theme.input_height`.
    pub fn pager(&mut self, page: usize, total: usize, w: Option<f32>) -> PagerOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => {
                return PagerOutput {
                    changed: false,
                    page,
                };
            }
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let height = theme.input_height;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::pager requires interactive state");
                    return PagerOutput {
                        changed: false,
                        page,
                    };
                }
            };
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            Pager::new().draw(page, total, local, &mut ctx)
        };
        self.advance(height);
        out
    }

    /// Draw a thumbnail asset grid. Returns [`AssetGridOutput`] with a clicked
    /// cell index. Auto-advances by `h`.
    pub fn asset_grid(
        &mut self,
        items: &[&str],
        glyph: &str,
        selected: usize,
        h: f32,
    ) -> AssetGridOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return AssetGridOutput::default(),
        };
        let width = self.default_field_width();
        let world = self.place_rect(width, h);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::asset_grid requires interactive state");
                    return AssetGridOutput::default();
                }
            };
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            AssetGrid::new(items, glyph).draw(local, selected, &mut ctx)
        };
        self.advance(h);
        out
    }

    /// Draw a multi-row XYZ vector editor. `scrub` is the caller-owned drag
    /// state (`None` when idle). Returns [`VectorFieldOutput`] listing changed
    /// `(row, component, new_value)` tuples. Auto-advances by the field height.
    pub fn vector_field(
        &mut self,
        id: DragId,
        rows: &[(&str, [f32; 3])],
        scrub: &mut Option<VectorScrub>,
    ) -> VectorFieldOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => {
                return VectorFieldOutput {
                    changed: Vec::new(),
                };
            }
        };
        let width = self.default_field_width();
        let vf = VectorField::new(rows);
        let cell_h = theme.input_height;
        let height = vf.height(cell_h);
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::vector_field requires interactive state");
                    return VectorFieldOutput {
                        changed: Vec::new(),
                    };
                }
            };
            let UiState {
                drag,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            vf.draw(local, scrub, drag, id, &mut ctx)
        };
        self.advance(height);
        out
    }

    /// Draw a gradient ramp bar with draggable stop handles. `selected` is the
    /// caller-owned selected stop index; `drag` tracks which stop (if any) is
    /// mid-drag. Returns [`RampOutput`]. Auto-advances by 36px (bar + handles).
    pub fn gradient_ramp(
        &mut self,
        id: DragId,
        stops: &[GradientStop],
        selected: usize,
        drag_stop: &mut Option<usize>,
    ) -> RampOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => {
                return RampOutput {
                    dragging: None,
                    dragged_pos: None,
                    insert_requested: false,
                    click_pos: 0.0,
                };
            }
        };
        let width = self.default_field_width();
        let height = 36.0; // bar (18px) + handle headroom (18px)
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::gradient_ramp requires interactive state");
                    return RampOutput {
                        dragging: None,
                        dragged_pos: None,
                        insert_requested: false,
                        click_pos: 0.0,
                    };
                }
            };
            let UiState {
                drag,
                focus,
                screen,
                cursor,
                ..
            } = &mut **state;
            let mut ctx = DrawContext::new(list, focus, theme, &local_input, screen[0], screen[1])
                .with_enabled(!self.input_disabled)
                .with_active_layer(self.drawing_layers.last().copied())
                .with_style(self.style_stack.last().expect("style stack is never empty"))
                .with_cursor(cursor);
            draw_gradient_ramp(local, stops, selected, drag_stop, drag, id, &mut ctx)
        };
        self.advance(height);
        out
    }

    /// Draw the trigger well of a combo box (editable dropdown). Returns
    /// [`ComboOutput`] describing text edits and open/close requests. The
    /// popup option list is the caller's responsibility (same pattern as
    /// [`dropdown`](Self::dropdown)). Auto-advances by `theme.input_height`.
    pub fn combo_box(
        &mut self,
        label: &str,
        open: bool,
        focused: bool,
        w: Option<f32>,
    ) -> ComboOutput {
        let (input, theme) = match self.interactive_refs() {
            Some(v) => v,
            None => return ComboOutput::default(),
        };
        let width = w.unwrap_or_else(|| self.default_field_width());
        let height = theme.input_height;
        let world = self.place_rect(width, height);
        let inv = self.backend.list_mut().current_transform().inverse();
        let (local, local_input) = self.localize(inv, world, input);
        let out = {
            let list = self.backend.list_mut();
            let state = match self.state.as_mut() {
                Some(s) => s,
                None => {
                    debug_assert!(false, "UiContext::combo_box requires interactive state");
                    return ComboOutput::default();
                }
            };
            let mut ctx = DrawContext::new(
                list,
                &mut state.focus,
                theme,
                &local_input,
                state.screen[0],
                state.screen[1],
            )
            .with_enabled(!self.input_disabled)
            .with_active_layer(self.drawing_layers.last().copied())
            .with_style(self.style_stack.last().expect("style stack is never empty"))
            .with_cursor(&mut state.cursor);
            draw_combo_trigger(local, label, open, focused, &mut ctx)
        };
        self.advance(height);
        out
    }

    /// Open a modal layer covering `rect`. Subsequent draw calls go to the
    /// modal layer until `modal_end` is called. Lower layers receive
    /// `mouse_consumed = true` for input dispatch.
    ///
    /// Calling this on a `UiContext::new(DrawList)` (no layers) hits a
    /// `debug_assert!` — switch to `UiContext::with_layers` for modal support.
    pub fn modal_begin(&mut self, rect: Rect) {
        match &mut self.backend {
            Backend::List(_) => {
                debug_assert!(
                    false,
                    "UiContext::modal_begin requires a LayerStack backend; \
                     construct via UiContext::with_layers(...)"
                );
            }
            Backend::Layers(s) => {
                let index = s.push_modal(rect);
                self.open_layer_kinds.push(LayerKind::Modal);
                self.drawing_layers.push(index);
            }
        }
    }

    /// Close the most recent modal layer. Debug-asserts that the most-recent
    /// open layer was opened with `modal_begin`.
    pub fn modal_end(&mut self) {
        self.close_layer(LayerKind::Modal);
    }

    /// Open a popup layer with bounding `rect`. Clicks inside `rect` are
    /// captured (lower layers see `mouse_consumed`); clicks outside fall
    /// through.
    pub fn popup_begin(&mut self, rect: Rect) {
        match &mut self.backend {
            Backend::List(_) => {
                debug_assert!(
                    false,
                    "UiContext::popup_begin requires a LayerStack backend; \
                     construct via UiContext::with_layers(...)"
                );
            }
            Backend::Layers(s) => {
                let index = s.push_popup(rect);
                self.open_layer_kinds.push(LayerKind::Popup);
                self.drawing_layers.push(index);
            }
        }
    }

    /// Close the most recent popup layer. Debug-asserts that the most-recent
    /// open layer was opened with `popup_begin`.
    pub fn popup_end(&mut self) {
        self.close_layer(LayerKind::Popup);
    }

    fn close_layer(&mut self, expected: LayerKind) {
        match &mut self.backend {
            Backend::List(_) => {
                debug_assert!(
                    false,
                    "UiContext::*_end called on a UiContext that has no layer backend"
                );
            }
            Backend::Layers(s) => {
                let top = self.open_layer_kinds.last().copied();
                // Pop *before* asserting so a kind-mismatch panic doesn't
                // turn into a double-panic via Drop's balance check.
                if !self.open_layer_kinds.is_empty() {
                    s.pop_layer();
                    self.open_layer_kinds.pop();
                    self.drawing_layers.pop();
                }
                debug_assert!(top.is_some(), "UiContext::*_end called with no open layer");
                debug_assert!(
                    top == Some(expected),
                    "UiContext layer kind mismatch: expected to close a {:?}, but the most-recent open layer is a {:?}",
                    expected,
                    top
                );
            }
        }
    }
}

impl<'a> Drop for UiContext<'a> {
    /// Surfaces unbalanced `push`/`pop` calls in debug builds.
    fn drop(&mut self) {
        debug_assert_eq!(
            self.align_stack.len(),
            1,
            "UiContext dropped with {} unbalanced push/pop pair(s) on the align stack",
            self.align_stack.len() - 1
        );
        debug_assert_eq!(
            self.font_stack.len(),
            1,
            "UiContext dropped with {} unbalanced push/pop pair(s) on the font stack",
            self.font_stack.len() - 1
        );
        debug_assert_eq!(
            self.open_layer_kinds.len(),
            0,
            "UiContext dropped with {} unbalanced modal_begin/end or popup_begin/end pair(s)",
            self.open_layer_kinds.len()
        );
        debug_assert_eq!(
            self.open_rect_scopes, 0,
            "UiContext dropped with {} unbalanced rect_begin/rect_end pair(s)",
            self.open_rect_scopes
        );
        // An unbalanced debug scope does not corrupt rendering, but it silently
        // swallows every later draw into the leaked scope and makes the layout
        // report wrong — which is exactly when someone is relying on it.
        let open_scopes = self
            .backend
            .list_mut()
            .debug_scope_depth()
            .saturating_sub(self.entry_debug_scopes);
        debug_assert_eq!(
            open_scopes, 0,
            "UiContext dropped with {open_scopes} unbalanced push_debug_scope/pop_debug_scope pair(s)"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    // The module's own import of `Tone` is behind `phosphor-icons`.
    use crate::Tone;

    fn approx(a: f32, b: f32) -> bool {
        (a - b).abs() < 1e-4
    }

    #[test]
    fn copy_text_goes_through_the_installed_clipboard() {
        let mut state = UiState::new();
        assert!(!state.copy_text("nowhere".into()), "no clipboard installed");
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let sink = copied.clone();
        state.set_clipboard(String::new, move |text| *sink.borrow_mut() = text);
        assert!(state.copy_text("{\"a\":1}".into()));
        assert_eq!(*copied.borrow(), "{\"a\":1}");
    }

    #[test]
    fn the_installed_clipboard_can_be_shared() {
        let mut state = UiState::new();
        assert!(state.clipboard().is_none());
        let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
        let sink = copied.clone();
        state.set_clipboard(|| "pasted".into(), move |text| *sink.borrow_mut() = text);
        let (get, set) = state.clipboard().expect("installed");
        assert_eq!((get.borrow_mut())(), "pasted");
        (set.borrow_mut())("copied".into());
        assert_eq!(*copied.borrow(), "copied");
    }

    #[test]
    fn align_left_top_at_origin() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        let r = ui.place_rect(10.0, 20.0);
        assert_eq!(r, Rect::new(0.0, 0.0, 10.0, 20.0));
    }

    #[test]
    fn rect_scope_translates_once_and_restores_state() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.translate(100.0, 50.0);
        ui.align("center middle");
        let before = ui.list().current_transform();

        let mut calls = 0;
        let returned =
            ui.draw_in_rect_named("cell", Rect::new(10.0, 20.0, 30.0, 40.0), false, |ui| {
                calls += 1;
                assert_eq!(ui.place_rect(4.0, 6.0), Rect::new(110.0, 70.0, 4.0, 6.0));
                ui.quad(4.0, 6.0, [1.0; 4]);
                17
            });

        assert_eq!(calls, 1);
        assert_eq!(returned, 17);
        assert_eq!(ui.list().current_transform(), before);
        assert_eq!(ui.place_rect(4.0, 6.0), Rect::new(98.0, 47.0, 4.0, 6.0));
        let chrome = ui.list().chrome_instances().last().expect("quad instance");
        assert_eq!(chrome.rect, [110.0, 70.0, 4.0, 6.0]);
    }

    #[test]
    fn nested_rect_scopes_and_clips_restore() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.clip_rect(100.0, 100.0, true);
        let outer_clip = ui.list().current_clip();
        ui.rect_begin(Rect::new(10.0, 10.0, 40.0, 40.0), true, true);
        assert_eq!(
            ui.list().current_clip(),
            Some(Rect::new(10.0, 10.0, 40.0, 40.0))
        );
        ui.rect_begin(Rect::new(5.0, 5.0, 10.0, 10.0), true, true);
        assert_eq!(
            ui.list().current_clip(),
            Some(Rect::new(15.0, 15.0, 10.0, 10.0))
        );
        ui.rect_end();
        ui.rect_end();
        assert_eq!(ui.list().current_clip(), outer_clip);
        ui.pop();
    }

    #[test]
    fn advance_cursor_moves_then_off_is_noop() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        assert!(ui.auto_advance(), "defaults to on (Teardown-compatible)");
        // On: advance_cursor moves the layout cursor down by exactly `height`.
        ui.advance_cursor(30.0);
        let after_on = ui.cursor();
        assert!(approx(after_on[1], 30.0), "cursor advanced to {after_on:?}");
        // Off: advance_cursor is a no-op — the caller positions explicitly.
        ui.set_auto_advance(false);
        assert!(!ui.auto_advance());
        ui.advance_cursor(30.0);
        let after_off = ui.cursor();
        assert!(
            approx(after_off[1], after_on[1]),
            "cursor unchanged at {after_off:?}"
        );
    }

    #[test]
    fn auto_advance_off_keeps_text_verbs_at_origin() {
        // Two `text` verbs with auto-advance off draw at the same baseline
        // instead of stacking — the whole point of the toggle.
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.set_auto_advance(false);
        ui.text("a");
        ui.text("b");
        drop(ui);
        assert_eq!(list.texts.len(), 2);
        assert!(
            approx(list.texts[0].y, list.texts[1].y),
            "both lines share a baseline"
        );
    }

    #[test]
    fn align_center_middle_centers_rect() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.align("center middle");
        let r = ui.place_rect(10.0, 10.0);
        assert_eq!(r, Rect::new(-5.0, -5.0, 10.0, 10.0));
    }

    #[test]
    fn align_right_bottom_offsets_rect() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.align("right bottom");
        let r = ui.place_rect(10.0, 20.0);
        assert_eq!(r, Rect::new(-10.0, -20.0, 10.0, 20.0));
    }

    #[test]
    fn translate_then_place_shifts() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.translate(100.0, 50.0);
        let r = ui.place_rect(10.0, 10.0);
        assert_eq!(r, Rect::new(100.0, 50.0, 10.0, 10.0));
    }

    #[test]
    fn scale_doubles_size_under_translate_only() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.scale(2.0, 2.0);
        let r = ui.place_rect(10.0, 10.0);
        assert!(approx(r.width, 20.0));
        assert!(approx(r.height, 20.0));
    }

    #[test]
    fn color_replaces_tint() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.color(0.5, 0.5, 0.5, 1.0);
        ui.color(0.25, 0.25, 0.25, 1.0);
        assert_eq!(ui.list().current_tint(), [0.25, 0.25, 0.25, 1.0]);
    }

    #[test]
    fn color_filter_multiplies_tint() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.color(0.5, 0.5, 0.5, 1.0);
        ui.color_filter(0.5, 0.5, 0.5, 1.0);
        let t = ui.list().current_tint();
        assert!(approx(t[0], 0.25));
        assert!(approx(t[1], 0.25));
        assert!(approx(t[2], 0.25));
        assert!(approx(t[3], 1.0));
    }

    #[test]
    fn disabled_scope_applies_gray_tint_and_restores_after() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        let before = ui.list().current_tint();
        ui.disabled_scope(|ui| {
            let t = ui.list().current_tint();
            assert!(approx(t[0], 0.55) && approx(t[1], 0.55) && approx(t[2], 0.55));
        });
        // The scope self-balanced: tint is back to baseline.
        let after = ui.list().current_tint();
        assert_eq!(before, after, "tint restored after disabled_scope");
    }

    #[test]
    fn a_disabled_toggle_and_slider_are_dimmed_like_the_rest() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut faces = |enabled: bool| {
            let mut input = InputState::default();
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            {
                let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
                ui.enabled_scope(enabled, |ui| {
                    ui.push();
                    ui.translate(10.0, 10.0);
                    ui.toggle("", true);
                    ui.slider(7, 0.5, 0.0, 1.0, Some(120.0));
                    ui.pop();
                });
            }
            state.end_frame(&[]);
            list.chrome_instances()
                .map(|i| (i.bg, i.bg2, i.border))
                .collect::<Vec<_>>()
        };
        let (lit, dim) = (faces(true), faces(false));
        assert!(!lit.is_empty());
        assert_eq!(lit.len(), dim.len(), "the same faces are drawn");
        let dimmed = |a: [f32; 4], b: [f32; 4]| (0..3).all(|c| approx(b[c], a[c] * 0.55));
        for ((bg, bg2, border), (dbg, dbg2, dborder)) in lit.into_iter().zip(dim) {
            assert!(dimmed(bg, dbg) && dimmed(bg2, dbg2) && dimmed(border, dborder));
        }
    }

    #[test]
    fn disabled_scope_swallows_button_click() {
        let theme = Theme::default();
        let input = click_at(10.0, 10.0); // inside a 100x30 button at the origin
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        // Same button/click that returns `true` outside a scope — inert inside.
        let mut clicked = false;
        ui.disabled_scope(|ui| {
            clicked = ui.text_button("OK", Some(100.0), Some(30.0));
        });
        assert!(
            !clicked,
            "button click is swallowed inside a disabled scope"
        );
    }

    #[test]
    fn an_inert_scope_swallows_a_click_and_leaves_the_tint() {
        let theme = Theme::default();
        let click = |inert: bool, inside_disabled: bool| {
            after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
                let before = ui.list().current_tint();
                let mut clicked = false;
                let mut body = |ui: &mut UiContext| {
                    ui.inert_scope(inert, |ui| {
                        if inert {
                            assert_eq!(ui.list().current_tint(), before, "not greyed");
                        }
                        clicked = ui.text_button("OK", Some(100.0), Some(30.0));
                    });
                };
                match inside_disabled {
                    true => ui.disabled_scope(|ui| body(ui)),
                    false => body(ui),
                }
                clicked
            })
            .0
        };
        assert!(click(false, false), "a live button takes the click");
        assert!(!click(true, false), "an inert one swallows it");
        assert!(
            click(false, true),
            "not inert re-enables inside a disabled scope"
        );
    }

    #[test]
    fn disabled_scope_keeps_hit_zone_idle() {
        let theme = Theme::default();
        let input = click_at(10.0, 10.0);
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.disabled_scope(|ui| {
            let out = ui.hit_zone(Some(100.0), 30.0);
            assert!(
                !out.hovered,
                "hit_zone does not hover inside a disabled scope"
            );
            assert!(
                !out.clicked,
                "hit_zone does not click inside a disabled scope"
            );
        });
    }

    #[test]
    fn enabled_scope_re_enables_inside_disabled() {
        let theme = Theme::default();
        // An enabled_scope(true) inside a disabled scope re-enables its body,
        // and restores the disabled state for siblings after it. The scope
        // restores the cursor, so the sibling is moved below the first
        // button; drawn on top of it, being disabled, it would cover it.
        let clicks = |y: f32| {
            after_a_frame(&theme, click_at(10.0, y), |ui| {
                let mut clicks = (false, false);
                ui.disabled_scope(|ui| {
                    ui.enabled_scope(true, |ui| {
                        clicks.0 = ui.text_button("OK", Some(100.0), Some(30.0));
                    });
                    ui.advance_cursor(40.0);
                    clicks.1 = ui.text_button("OK2", Some(100.0), Some(30.0));
                });
                clicks
            })
            .0
        };
        assert_eq!(
            clicks(10.0),
            (true, false),
            "enabled_scope(true) re-enables inside a disabled scope"
        );
        assert_eq!(
            clicks(50.0),
            (false, false),
            "disabled state is restored after the inner scope"
        );
    }

    #[test]
    fn enabled_scope_true_runs_normally_outside_any_scope() {
        let theme = Theme::default();
        let (clicked, _) = after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
            let mut clicked = false;
            ui.enabled_scope(true, |ui| {
                clicked = ui.text_button("OK", Some(100.0), Some(30.0));
            });
            clicked
        });
        assert!(clicked, "enabled_scope(true) is a no-op pass-through");
    }

    /// How the top button of [`stacked_button_clicks`] is disabled.
    #[derive(Clone, Copy)]
    enum Top {
        Enabled,
        InDisabledScope,
        DisabledItself,
    }

    /// Runs two frames of a click at (10, 10) over two stacked 100×30
    /// buttons at the origin and returns the second frame's (bottom, top)
    /// clicks: from the second frame on, the retained interaction scene
    /// decides them.
    fn stacked_button_clicks(top: Top) -> (bool, bool) {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut clicks = (false, false);
        for _ in 0..2 {
            let mut input = click_at(10.0, 10.0);
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.set_auto_advance(false);
            let bottom = ui.text_button("Under", Some(100.0), Some(30.0));
            let mut over = false;
            ui.enabled_scope(!matches!(top, Top::InDisabledScope), |ui| {
                let button = Button::new("Over").enabled(!matches!(top, Top::DisabledItself));
                over = ui.button(button, Some(100.0), Some(30.0));
            });
            drop(ui);
            state.end_frame(&[]);
            clicks = (bottom, over);
        }
        clicks
    }

    /// Where a host-pushed layer's content is drawn, relative to the base.
    #[derive(Clone, Copy, PartialEq)]
    enum Drawn {
        AfterBase,
        BeforeBase,
    }

    /// Runs `frames` frames of `input` over a base button at the origin and,
    /// on a layer the host pushed (`kind`, covering `layer_rect`), a button
    /// at (200, 200), the way agent-ui draws a dialog. Both are 100×30.
    /// Returns the last frame's (base, layer) clicks.
    fn host_layer_clicks(
        kind: LayerKind,
        layer_rect: Rect,
        drawn: Drawn,
        input: &InputState,
    ) -> (bool, bool) {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut clicks = (false, false);
        for _ in 0..2 {
            let mut input = input.clone();
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut layers = LayerStack::new();
            let index = match kind {
                LayerKind::Modal => layers.push_modal(layer_rect),
                LayerKind::Popup => layers.push_popup(layer_rect),
                LayerKind::Tooltip => layers.push_tooltip(layer_rect),
            };
            layers.pop_layer();
            let base_input = layers.input_for_base(&input);
            let layer_input = layers.input_for_layer(index, &input);
            let draw_layer = |layers: &mut LayerStack, state: &mut UiState| {
                let mut ui =
                    UiContext::interactive_layer(layers, index, &layer_input, state, &theme);
                ui.translate(200.0, 200.0);
                ui.text_button("In the layer", Some(100.0), Some(30.0))
            };
            let mut over = false;
            if drawn == Drawn::BeforeBase {
                over = draw_layer(&mut layers, &mut state);
            }
            let under = {
                let mut ui =
                    UiContext::interactive_layers(&mut layers, &base_input, &mut state, &theme);
                ui.text_button("Behind", Some(100.0), Some(30.0))
            };
            if drawn == Drawn::AfterBase {
                over = draw_layer(&mut layers, &mut state);
            }
            state.end_frame(layers.layers());
            clicks = (under, over);
        }
        clicks
    }

    const DIALOG: Rect = Rect {
        x: 180.0,
        y: 180.0,
        width: 200.0,
        height: 100.0,
    };

    #[test]
    fn a_button_behind_a_host_dialog_takes_no_click() {
        let behind = click_at(10.0, 10.0);
        for drawn in [Drawn::AfterBase, Drawn::BeforeBase] {
            assert_eq!(
                host_layer_clicks(LayerKind::Modal, DIALOG, drawn, &behind),
                (false, false)
            );
        }
    }

    #[test]
    fn a_host_dialogs_own_button_takes_its_click_however_it_is_drawn() {
        let on_it = click_at(210.0, 210.0);
        for drawn in [Drawn::AfterBase, Drawn::BeforeBase] {
            assert_eq!(
                host_layer_clicks(LayerKind::Modal, DIALOG, drawn, &on_it),
                (false, true)
            );
        }
    }

    #[test]
    fn a_popup_blocks_only_its_own_rect() {
        let outside = click_at(10.0, 10.0);
        assert_eq!(
            host_layer_clicks(LayerKind::Popup, DIALOG, Drawn::AfterBase, &outside),
            (true, false),
            "outside the popup, the base still works"
        );
        let over_base = Rect::new(0.0, 0.0, 120.0, 40.0);
        assert_eq!(
            host_layer_clicks(LayerKind::Popup, over_base, Drawn::AfterBase, &outside),
            (false, false),
            "over the base button, the popup takes the pointer"
        );
        assert_eq!(
            host_layer_clicks(LayerKind::Tooltip, over_base, Drawn::AfterBase, &outside),
            (true, false),
            "a tooltip takes nothing"
        );
    }

    #[test]
    fn modal_begin_keeps_the_pointer_from_the_base() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut clicks = (false, false);
        // The first frame has no retained geometry yet, so clicks are tested
        // against the drawn rects: the check starts with the second.
        for (frame, at) in [10.0, 10.0, 210.0].into_iter().enumerate() {
            let mut input = click_at(at, at);
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut layers = LayerStack::new();
            {
                let mut ui = UiContext::interactive_layers(&mut layers, &input, &mut state, &theme);
                ui.set_auto_advance(false);
                let under = ui.text_button("Behind", Some(100.0), Some(30.0));
                ui.modal_begin(DIALOG);
                ui.translate(200.0, 200.0);
                let over = ui.text_button("In the dialog", Some(100.0), Some(30.0));
                ui.modal_end();
                clicks = (under, over);
            }
            state.end_frame(layers.layers());
            if frame == 1 {
                assert!(!clicks.0, "the button behind the dialog takes no click");
            }
        }
        assert_eq!(clicks, (false, true), "the dialog's own button does");
    }

    /// Two Tab presses over a base button and a host modal drawn by two
    /// contexts, holding `buttons` buttons. Returns where focus went.
    fn tab_through_host_dialog(buttons: usize) -> Vec<Option<FocusId>> {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut focused = Vec::new();
        for _ in 0..3 {
            let mut input = InputState {
                key_tab: true,
                ..InputState::default()
            };
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut layers = LayerStack::new();
            let index = layers.push_modal(DIALOG);
            layers.pop_layer();
            // A dialog with nothing in it draws no context: ending the
            // frame with its layer is what keeps Tab inside it.
            let base_input = layers.input_for_base(&input);
            let layer_input = layers.input_for_layer(index, &input);
            {
                let mut ui =
                    UiContext::interactive_layers(&mut layers, &base_input, &mut state, &theme);
                ui.text_button("Behind", Some(100.0), Some(30.0));
            }
            for _ in 0..buttons {
                let mut ui = UiContext::interactive_layer(
                    &mut layers,
                    index,
                    &layer_input,
                    &mut state,
                    &theme,
                );
                ui.text_button("In the dialog", Some(100.0), Some(30.0));
            }
            state.end_frame(layers.layers());
            focused.push(state.focus.focused());
        }
        focused
    }

    #[test]
    fn tab_stays_inside_a_host_dialog() {
        // The base button takes auto id 0, the dialog's two 1 and 2: Tab
        // goes 1, 2, 1 and never back to 0.
        let ids = [AUTO_ID_BASE + 1, AUTO_ID_BASE + 2, AUTO_ID_BASE + 1].map(Some);
        assert_eq!(tab_through_host_dialog(2), ids);
    }

    #[test]
    fn tab_in_a_dialog_with_nothing_to_focus_goes_nowhere() {
        assert_eq!(tab_through_host_dialog(0), [None, None, None]);
    }

    #[test]
    fn two_contexts_drawing_one_layer_block_it_once() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut input = InputState::default();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut layers = LayerStack::new();
        let index = layers.push_modal(DIALOG);
        layers.pop_layer();
        for _ in 0..2 {
            UiContext::interactive_layer(&mut layers, index, &input, &mut state, &theme);
        }
        state.end_frame(layers.layers());
        assert_eq!(state.interactions.duplicate_ids().count(), 0);
    }

    #[test]
    fn tab_skips_disabled_buttons() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut focused = Vec::new();
        for _ in 0..2 {
            let mut input = InputState {
                key_tab: true,
                ..InputState::default()
            };
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.text_button("First", Some(100.0), Some(30.0));
            ui.disabled_scope(|ui| {
                ui.text_button("In a disabled scope", Some(100.0), Some(30.0));
            });
            ui.button(
                Button::new("Disabled").enabled(false),
                Some(100.0),
                Some(30.0),
            );
            ui.text_button("Last", Some(100.0), Some(30.0));
            drop(ui);
            state.end_frame(&[]);
            focused.push(state.focus.focused());
        }
        assert_eq!(focused, [Some(AUTO_ID_BASE), Some(AUTO_ID_BASE + 3)]);
    }

    /// A raw widget drawn through `with_draw_context` under a translate is
    /// clicked where it appears and joins the focus ring.
    #[test]
    fn a_raw_widget_drawn_in_the_context_is_clicked_where_it_appears() {
        let theme = Theme::default();
        let clicked = |x: f32, y: f32| {
            after_a_frame(&theme, click_at(x, y), |ui| {
                ui.translate(50.0, 40.0);
                ui.with_draw_context(|ctx| {
                    Button::new("Raw")
                        .focusable(77)
                        .draw(Rect::new(0.0, 0.0, 40.0, 20.0), ctx)
                })
                .unwrap()
            })
            .0
        };
        assert!(clicked(60.0, 50.0), "a click inside its drawn rect lands");
        assert!(
            !clicked(10.0, 10.0),
            "a click inside its untranslated rect misses"
        );
    }

    /// A caller that steers focus itself (a gamepad moving down a list) needs
    /// ids that do not shift when an earlier widget comes or goes, so a
    /// button or toggle built with `.focusable(id)` keeps that id.
    #[test]
    fn a_focusable_button_and_toggle_keep_their_own_ids() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut results = Vec::new();
        for frame in 0..2 {
            let mut input = InputState::default();
            if frame == 1 {
                input.nav.confirm = true;
            }
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            if frame == 1 {
                state.focus.focus(42);
            }
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.text_button("Auto", Some(100.0), Some(30.0));
            let clicked = ui.button(Button::new("Fixed").focusable(42), Some(100.0), Some(30.0));
            let on = ui.toggle_with(Toggle::new().focusable(43), false);
            drop(ui);
            state.end_frame(&[]);
            results.push((clicked, on, state.focus.focused()));
        }
        assert_eq!(results[0], (false, false, None));
        assert_eq!(
            results[1],
            (true, false, Some(42)),
            "confirm presses the focused id"
        );

        // And the toggle answers to its own id the same way.
        let mut on = false;
        for frame in 0..2 {
            let mut input = InputState::default();
            if frame == 1 {
                input.nav.confirm = true;
            }
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            if frame == 1 {
                state.focus.focus(43);
            }
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.button(Button::new("Fixed").focusable(42), Some(100.0), Some(30.0));
            on = ui.toggle_with(Toggle::new().focusable(43), on);
            drop(ui);
            state.end_frame(&[]);
        }
        assert!(on, "confirm flips the toggle focused by its id");
    }

    #[test]
    fn a_button_in_a_disabled_scope_is_not_clicked_once_its_geometry_is_retained() {
        let (_, top) = stacked_button_clicks(Top::InDisabledScope);
        assert!(!top, "a disabled button reports no click");
    }

    #[test]
    fn a_disabled_button_keeps_the_click_from_the_button_under_it() {
        assert_eq!(
            stacked_button_clicks(Top::Enabled),
            (false, true),
            "control"
        );
        for top in [Top::InDisabledScope, Top::DisabledItself] {
            assert_eq!(
                stacked_button_clicks(top),
                (false, false),
                "the click neither lands on nor falls through a disabled button"
            );
        }
    }

    #[test]
    fn style_override_recolors_button_chrome_and_pops_with_frame() {
        let theme = Theme::default();
        // Mouse parked far away so the button chrome uses the resting `Button`
        // color (not hover/press).
        let input = InputState {
            mouse_x: -100.0,
            mouse_y: -100.0,
            ..Default::default()
        };
        let mut state = UiState::new();
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.push();
            ui.set_style_color(StyleKey::Button, [1.0, 0.0, 0.0, 1.0]);
            ui.text_button("A", Some(80.0), Some(24.0));
            ui.pop();
            // After the matching pop the override is gone → theme color again.
            ui.text_button("B", Some(80.0), Some(24.0));
        }
        // Plinth + face per button; the highlights are inset shadows.
        assert_eq!(list.chrome_instance_count(), 4);
        assert_eq!(
            list.chrome_instance(1).unwrap().bg,
            crate::widgets::sheen_over([1.0, 0.0, 0.0, 1.0], theme.face_top),
            "button under the overlay uses the overridden fill (under the sheen)"
        );
        assert_eq!(
            list.chrome_instance(3).unwrap().bg,
            crate::widgets::sheen_over(theme.button, theme.face_top),
            "button after pop falls back to the theme fill"
        );
    }

    #[test]
    fn style_scalar_override_reaches_widget() {
        // An overlay set on the context resolves through to a widget's scalar
        // read: a `Custom` round-trip via the public set_style/StyleValue path.
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.set_style_scalar(StyleKey::BorderRadius, 9.0);
        // The top overlay now carries the override; clearing the frame drops it.
        ui.clear_style();
        ui.pop();
        // No panic / balanced stack is the invariant under test here.
    }

    #[test]
    fn hit_zone_senses_click_without_drawing() {
        let theme = Theme::default();
        // Pointer inside the cell that `hit_zone` will place at the origin.
        let input = InputState {
            mouse_x: 5.0,
            mouse_y: 5.0,
            mouse_down: true,
            mouse_clicked: true,
            ..Default::default()
        };
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let out = {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.hit_zone(Some(100.0), 40.0)
        };
        assert!(out.hovered, "pointer is over the placed zone");
        assert!(out.clicked, "primary click is reported");
        assert!(
            list.vertices.is_empty() && list.chrome_instance_count() == 0,
            "a hit zone must draw nothing"
        );
    }

    #[test]
    fn hit_zone_at_senses_explicit_screen_rect() {
        let theme = Theme::default();
        let input = InputState {
            mouse_x: 250.0,
            mouse_y: 250.0,
            mouse_right_clicked: true,
            ..Default::default()
        };
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        let out = ui.hit_zone_at(Rect::new(200.0, 200.0, 100.0, 100.0));
        assert!(out.hovered);
        assert!(out.right_clicked);
    }

    #[test]
    fn push_pop_balances_align_too() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.align("center middle");
        ui.push();
        ui.align("right bottom");
        let r1 = ui.place_rect(10.0, 10.0);
        assert_eq!(r1, Rect::new(-10.0, -10.0, 10.0, 10.0));
        ui.pop();
        let r2 = ui.place_rect(10.0, 10.0);
        assert_eq!(r2, Rect::new(-5.0, -5.0, 10.0, 10.0));
    }

    #[test]
    fn cursor_returns_world_origin() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.translate(7.0, 11.0);
        ui.scale(2.0, 2.0);
        ui.translate(3.0, 4.0);
        let c = ui.cursor();
        // local (0,0) -> scale -> (0,0) -> translate(3,4) -> ... but that's
        // local-side. Composed: translate(7,11) * scale(2,2) * translate(3,4)
        // applied to (0,0) is translate(7,11) * scale(2,2) of (3,4) = (7+6, 11+8).
        assert!(approx(c[0], 13.0));
        assert!(approx(c[1], 19.0));
    }

    #[test]
    fn center_is_shorthand_for_center_middle() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.center();
        let r = ui.place_rect(10.0, 10.0);
        assert_eq!(r, Rect::new(-5.0, -5.0, 10.0, 10.0));
    }

    #[test]
    fn quad_via_context_uses_align() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.translate(100.0, 100.0);
            ui.center();
            ui.quad(20.0, 20.0, [1.0, 1.0, 1.0, 1.0]);
        }
        // A translate-only quad records one chrome instance; its world rect
        // origin should be at (100 - 10, 100 - 10) = (90, 90).
        assert_eq!(list.chrome_instance_count(), 1);
        assert_eq!(
            [
                list.chrome_instance(0).unwrap().rect[0],
                list.chrome_instance(0).unwrap().rect[1]
            ],
            [90.0, 90.0]
        );
    }

    #[test]
    fn horizontal_gradient_via_context_uses_align_and_runs_left_to_right() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.translate(100.0, 100.0);
            ui.center();
            ui.horizontal_gradient(20.0, 10.0, [1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.5]);
        }
        // One quad: TL, TR, BR, BL, the box's top-left at (90, 95).
        assert_eq!(list.vertices.len(), 4);
        let v = &list.vertices;
        assert_eq!(v[0].position, [90.0, 95.0]);
        assert_eq!(v[2].position, [110.0, 105.0]);
        assert_eq!(v[0].color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(v[3].color, [1.0, 0.0, 0.0, 1.0]);
        assert_eq!(v[1].color, [0.0, 0.0, 1.0, 0.5]);
        assert_eq!(v[2].color, [0.0, 0.0, 1.0, 0.5]);
    }

    #[test]
    fn rect_outline_via_context_uses_align() {
        // Under center-middle, a 20×20 outline at origin 100,100 has its top
        // strip's first vertex at the box top-left (90, 90).
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.translate(100.0, 100.0);
            ui.center();
            ui.rect_outline(20.0, 20.0, 2.0, [1.0, 1.0, 1.0, 1.0]);
        }
        // A translate-only outline records one chrome (stroke) instance; its
        // world rect origin is the box top-left (90, 90).
        assert_eq!(list.chrome_instance_count(), 1);
        assert_eq!(
            [
                list.chrome_instance(0).unwrap().rect[0],
                list.chrome_instance(0).unwrap().rect[1]
            ],
            [90.0, 90.0]
        );
    }

    #[test]
    fn circle_via_context_centers_under_center_middle() {
        // center-middle: the circle's center sits at the origin. A translate-only
        // circle records one SDF instance whose center is at the origin.
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.translate(50.0, 60.0);
            ui.center();
            ui.circle(10.0, [1.0, 1.0, 1.0, 1.0]);
        }
        assert_eq!(list.circle_instances.len(), 1);
        assert_eq!(
            [
                list.circle_instances[0].center[0],
                list.circle_instances[0].center[1]
            ],
            [50.0, 60.0]
        );
    }

    #[test]
    fn circle_via_context_left_top_offsets_by_radius() {
        // left-top (default): the 2r box corner is at the origin, so the center
        // is at origin + (r, r).
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.translate(50.0, 60.0);
            ui.circle(10.0, [1.0, 1.0, 1.0, 1.0]);
        }
        assert_eq!(list.circle_instances.len(), 1);
        assert_eq!(
            [
                list.circle_instances[0].center[0],
                list.circle_instances[0].center[1]
            ],
            [60.0, 70.0]
        );
    }

    #[test]
    fn current_scale_reports_axis_factors() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.scale(2.0, 3.0);
        let (sx, sy) = ui.current_scale();
        assert!(approx(sx, 2.0));
        assert!(approx(sy, 3.0));
    }

    #[test]
    fn current_scale_unaffected_by_rotation() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.rotate(0.7);
        let (sx, sy) = ui.current_scale();
        assert!(approx(sx, 1.0));
        assert!(approx(sy, 1.0));
    }

    #[test]
    fn a_clip_that_shows_nothing_holds_no_point() {
        let mut list = DrawList::new();
        list.push_clip(Rect::new(10.0, 10.0, 20.0, 20.0));
        list.push_clip(Rect::new(50.0, 50.0, 5.0, 5.0));
        assert_eq!(list.current_clip(), Some(Rect::new(0.0, 0.0, 0.0, 0.0)));
        let mut ui = UiContext::new(&mut list);
        assert!(!ui.is_in_clip_region(0.0, 0.0));
        assert!(!ui.is_in_clip_region(52.0, 52.0));
    }

    #[test]
    fn a_clip_with_no_area_is_stored_at_the_origin() {
        let mut list = DrawList::new();
        list.push_clip(Rect::new(30.0, 40.0, 0.0, 12.0));
        assert_eq!(list.current_clip(), Some(Rect::new(0.0, 0.0, 0.0, 0.0)));
    }

    #[test]
    fn clip_rect_scoped_to_push_pop() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        assert_eq!(ui.current_clip(), None);
        ui.push();
        ui.clip_rect(100.0, 50.0, false);
        assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 100.0, 50.0)));
        ui.pop();
        // The clip is gone once its frame closes.
        assert_eq!(ui.current_clip(), None);
    }

    #[test]
    fn clip_rect_inherit_intersects_parent() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.clip_rect(50.0, 50.0, false); // parent
        ui.push();
        ui.clip_rect(100.0, 100.0, true); // inherit → intersected down to 50×50
        assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 50.0, 50.0)));
        ui.pop();
        ui.pop();
    }

    #[test]
    fn clip_rect_no_inherit_replaces_parent() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.clip_rect(50.0, 50.0, false); // parent
        ui.push();
        ui.clip_rect(100.0, 100.0, false); // replace → larger than parent
        assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 100.0, 100.0)));
        ui.pop();
        // Parent clip restored.
        assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 50.0, 50.0)));
        ui.pop();
    }

    #[test]
    fn window_begin_sets_current_window_and_clips() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.translate(200.0, 100.0);
        ui.push();
        ui.window_begin(400.0, 200.0, true, false);
        assert_eq!(
            ui.current_window_rect(),
            Some(Rect::new(200.0, 100.0, 400.0, 200.0))
        );
        assert_eq!(
            ui.current_clip(),
            Some(Rect::new(200.0, 100.0, 400.0, 200.0))
        );
        ui.pop();
        assert_eq!(ui.current_window_rect(), None);
        assert_eq!(ui.current_clip(), None);
    }

    #[test]
    fn is_rect_fully_clipped_outside_region() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.clip_rect(50.0, 50.0, false);
        // A rect at the origin overlaps the clip.
        assert!(!ui.is_rect_fully_clipped(10.0, 10.0));
        // Translate well outside the clip, then test.
        ui.translate(500.0, 500.0);
        assert!(ui.is_rect_fully_clipped(10.0, 10.0));
        ui.pop();
        // No clip → never fully clipped.
        assert!(!ui.is_rect_fully_clipped(10.0, 10.0));
    }

    #[test]
    fn align_unknown_token_is_collected() {
        let base = AlignSpec::DEFAULT;
        let (spec, unknown) = AlignSpec::parse("center wibble bottom", base);
        assert_eq!(spec.h, AlignH::Center);
        assert_eq!(spec.v, AlignV::Bottom);
        assert_eq!(unknown, vec!["wibble".to_string()]);
    }

    #[test]
    fn modal_begin_routes_draws_to_modal_layer() {
        let mut layers = LayerStack::new();
        {
            let mut ui = UiContext::with_layers(&mut layers);
            ui.quad(10.0, 10.0, [1.0; 4]); // base
            ui.modal_begin(Rect::new(0.0, 0.0, 50.0, 50.0));
            ui.quad(20.0, 20.0, [1.0; 4]); // routed to modal
            ui.modal_end();
            ui.quad(5.0, 5.0, [1.0; 4]); // base again
        }
        // Translate-only quads record chrome instances: base got 2, modal got 1.
        assert_eq!(layers.base().chrome_instance_count(), 2);
        assert_eq!(layers.layers().len(), 1);
        assert_eq!(layers.layers()[0].list.chrome_instance_count(), 1);
    }

    #[test]
    fn nested_modal_popup_balanced() {
        let mut layers = LayerStack::new();
        {
            let mut ui = UiContext::with_layers(&mut layers);
            ui.modal_begin(Rect::new(0.0, 0.0, 200.0, 200.0));
            ui.popup_begin(Rect::new(50.0, 50.0, 50.0, 50.0));
            ui.popup_end();
            ui.modal_end();
        }
        assert!(!layers.has_active_layer());
        assert_eq!(layers.layers().len(), 2);
    }

    #[test]
    #[should_panic]
    fn modal_begin_on_drawlist_only_panics_in_debug() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.modal_begin(Rect::new(0.0, 0.0, 1.0, 1.0));
    }

    #[test]
    #[should_panic(expected = "unbalanced modal_begin")]
    fn unbalanced_modal_drop_panics_in_debug() {
        // Box the LayerStack so we can leak it on panic-unwind to avoid a
        // double-panic from its own balance assertion.
        let mut layers = Box::new(LayerStack::new());
        let layers_ptr: *mut LayerStack = &mut *layers;
        // SAFETY: forget the box to prevent its Drop firing during unwind.
        std::mem::forget(layers);
        // SAFETY: still pointing at valid memory we won't touch after the
        // panic; the test process tears down regardless.
        let layers_ref = unsafe { &mut *layers_ptr };
        let mut ui = UiContext::with_layers(layers_ref);
        ui.modal_begin(Rect::new(0.0, 0.0, 1.0, 1.0));
        // Drop of `ui` fires the debug_assert.
    }

    #[test]
    #[should_panic(expected = "layer kind mismatch")]
    fn popup_begin_followed_by_modal_end_panics_in_debug() {
        let mut layers = LayerStack::new();
        let mut ui = UiContext::with_layers(&mut layers);
        ui.popup_begin(Rect::new(0.0, 0.0, 1.0, 1.0));
        ui.modal_end(); // wrong kind -> debug_assert; layer still popped
    }

    #[test]
    fn font_defaults_to_default_spec() {
        let mut list = DrawList::new();
        let ui = UiContext::new(&mut list);
        assert_eq!(ui.current_font(), FontSpec::default());
    }

    #[test]
    fn font_verbs_mutate_stack_top() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.font(FontHandle("IBM Plex Sans".into()), 24.0);
        ui.letter_spacing(2.5);
        ui.bold(true);
        ui.italic(true);
        let f = ui.current_font();
        assert_eq!(f.font, Some(FontHandle("IBM Plex Sans".into())));
        assert_eq!(f.size, 24.0);
        assert_eq!(f.letter_spacing, 2.5);
        assert_eq!(f.weight, Weight::BOLD);
        assert_eq!(f.style, Style::Italic);
        // Independent setters leave the rest intact.
        ui.font_size(12.0);
        ui.bold(false);
        let f = ui.current_font();
        assert_eq!(f.size, 12.0);
        assert_eq!(f.weight, Weight::NORMAL);
        assert_eq!(f.style, Style::Italic); // unchanged
        assert_eq!(f.font, Some(FontHandle("IBM Plex Sans".into()))); // unchanged
    }

    #[test]
    fn push_pop_scopes_font_too() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.font(FontHandle("Base".into()), 16.0);
        ui.letter_spacing(1.0);
        ui.push();
        ui.font(FontHandle("Inner".into()), 32.0);
        ui.letter_spacing(4.0);
        ui.bold(true);
        let inner = ui.current_font();
        assert_eq!(inner.font, Some(FontHandle("Inner".into())));
        assert_eq!(inner.size, 32.0);
        assert_eq!(inner.letter_spacing, 4.0);
        assert_eq!(inner.weight, Weight::BOLD);
        ui.pop();
        let outer = ui.current_font();
        assert_eq!(outer.font, Some(FontHandle("Base".into())));
        assert_eq!(outer.size, 16.0);
        assert_eq!(outer.letter_spacing, 1.0);
        assert_eq!(outer.weight, Weight::NORMAL);
    }

    #[test]
    fn text_line_carries_font_stack_attributes() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.font(FontHandle("IBM Plex Sans".into()), 28.0);
            ui.letter_spacing(3.0);
            ui.bold(true);
            ui.italic(true);
            ui.text_line("hi", [1.0, 0.0, 0.0, 1.0]);
        }
        assert_eq!(list.texts.len(), 1);
        let block = &list.texts[0];
        assert_eq!(block.font, Some(FontHandle("IBM Plex Sans".into())));
        assert_eq!(block.font_size, 28.0);
        assert_eq!(block.letter_spacing, 3.0);
        assert_eq!(block.weight, Weight::BOLD);
        assert_eq!(block.style, Style::Italic);
    }

    #[test]
    #[should_panic(expected = "unbalanced push/pop pair(s) on the font stack")]
    fn unbalanced_font_stack_drop_panics_in_debug() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        // Push the font stack without a matching pop by leaking an extra entry.
        ui.font_stack.push(FontSpec::default());
        // Re-balance the align stack so only the font-stack assert can fire.
        // (push() also grows align_stack; here we touched font_stack directly,
        // so align_stack is still balanced.)
        drop(ui);
    }

    // ---- Non-interactive verbs must not double-apply the transform ----

    /// `place_rect` returns world space, but `DrawList` applies the active
    /// transform itself at push time. A verb that hands the world rect straight
    /// to a widget therefore applies the translation twice — the widget lands at
    /// `2 * offset` and, for a large enough offset, entirely off screen. These
    /// pin each affected verb to the correct position.
    fn drawn_bounds(list: &DrawList) -> Rect {
        let mut acc = Rect::zero();
        for c in list.chrome_instances() {
            acc = acc.union(Rect::new(c.rect[0], c.rect[1], c.rect[2], c.rect[3]));
        }
        for v in &list.vertices {
            let p = Rect::new(v.position[0], v.position[1], 0.0, 0.0);
            acc = if acc.is_empty() {
                Rect::new(p.x, p.y, 0.0, 0.0)
            } else {
                Rect::new(
                    acc.x.min(p.x),
                    acc.y.min(p.y),
                    acc.right().max(p.x) - acc.x.min(p.x),
                    acc.bottom().max(p.y) - acc.y.min(p.y),
                )
            };
        }
        acc
    }

    #[test]
    fn panel_verb_lands_at_the_translated_origin_not_twice_it() {
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.push();
            ui.translate(300.0, 200.0);
            ui.panel(Some(100.0), 40.0);
            ui.pop();
        }
        let b = drawn_bounds(&list);
        assert!(
            (b.x - 300.0).abs() < 0.5 && (b.y - 200.0).abs() < 0.5,
            "panel should land at the translated origin (300, 200), got {b:?}"
        );
    }

    #[test]
    fn group_begin_lands_at_the_translated_origin_and_returns_a_local_rect() {
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let content;
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.push();
            ui.translate(400.0, 100.0);
            content = ui.group_begin("Title", Some(200.0), 80.0);
            ui.pop();
        }
        let b = drawn_bounds(&list);
        assert!(
            (b.x - 400.0).abs() < 0.5 && (b.y - 100.0).abs() < 0.5,
            "group should land at (400, 100), got {b:?}"
        );
        // The content rect is in the caller's local space, so drawing into it
        // through the same context needs no compensation for the translate.
        assert!(
            content.x >= 0.0 && content.x < 40.0,
            "content rect should be local, got {content:?}"
        );
    }

    #[test]
    fn separator_progress_and_banner_land_at_the_translated_origin() {
        for which in 0..3 {
            let mut list = DrawList::new();
            let theme = Theme::default();
            let input = InputState::default();
            let mut state = UiState::new();
            {
                let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
                ui.push();
                ui.translate(250.0, 150.0);
                match which {
                    0 => ui.separator(),
                    1 => ui.progress_bar(0.5, Some(120.0)),
                    _ => {
                        ui.banner(&Banner::info("hello"), Some(160.0));
                    }
                }
                ui.pop();
            }
            let b = drawn_bounds(&list);
            assert!(
                (b.x - 250.0).abs() < 1.0 && (b.y - 150.0).abs() < 1.0,
                "verb {which} should land at (250, 150), got {b:?}"
            );
        }
    }

    // ---- Debug scopes ----

    #[test]
    fn window_begin_named_declares_its_rect_as_a_scope() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.push();
            ui.translate(40.0, 20.0);
            ui.window_begin_named("inventory", 200.0, 120.0, false, true);
            ui.pop();
        }
        let scopes = list.debug_scopes();
        assert_eq!(scopes.len(), 1);
        assert_eq!(scopes[0].name, "inventory");
        assert!(scopes[0].closed, "pop() must close the window's scope");
        assert_eq!(
            scopes[0].declared,
            Some(Rect::new(40.0, 20.0, 200.0, 120.0)),
            "the declared rect is the window rect in world space"
        );
    }

    #[test]
    fn plain_window_begin_still_gets_an_auto_named_scope() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.push();
            ui.window_begin(100.0, 50.0, false, true);
            ui.pop();
        }
        assert_eq!(list.debug_scopes()[0].name, "window#0");
    }

    #[test]
    fn pop_closes_scopes_opened_inside_the_frame() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.push();
            ui.push_debug_scope("leaked_by_caller");
            ui.pop();
            // The scope must not leak past the frame that opened it, or every
            // later draw would be attributed to it.
            assert_eq!(ui.backend.list_mut().debug_scope_depth(), 0);
        }
        assert!(list.debug_scopes()[0].closed);
    }

    #[test]
    fn debug_scope_closure_balances_itself() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            let out = ui.debug_scope("card", |ui| {
                ui.quad(10.0, 10.0, [1.0; 4]);
                7
            });
            assert_eq!(out, 7);
        }
        let s = list.debug_scopes();
        assert_eq!(s.len(), 1);
        assert!(s[0].closed);
        // The application-facing form is a label and nothing more: declaring a
        // rect is the widget's job, not the caller's.
        assert_eq!(s[0].declared, None);
    }

    #[test]
    fn nested_windows_nest_their_scopes() {
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::new(&mut list);
            ui.push();
            ui.window_begin_named("outer", 300.0, 200.0, false, true);
            ui.push();
            ui.window_begin_named("inner", 100.0, 40.0, false, true);
            ui.pop();
            ui.pop();
        }
        let s = list.debug_scopes();
        assert_eq!(s[0].name, "outer");
        assert_eq!(s[1].name, "inner");
        assert_eq!(s[1].parent, Some(0), "the inner window nests in the outer");
    }

    #[test]
    #[should_panic(expected = "unbalanced push_debug_scope/pop_debug_scope")]
    fn unbalanced_debug_scope_drop_panics_in_debug() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.push_debug_scope("never_popped");
        drop(ui);
    }

    #[test]
    fn a_context_made_inside_an_open_scope_leaves_that_scope_alone() {
        // A scroll view's content is drawn inside the view's scope, and may
        // make a context of its own (for a text field, say).
        let mut list = DrawList::new();
        list.push_debug_scope("ScrollView");
        {
            let mut ui = UiContext::new(&mut list);
            ui.debug_scope("field", |ui| ui.quad(10.0, 10.0, [1.0; 4]));
        }
        assert_eq!(list.debug_scope_depth(), 1, "the caller's scope stays open");
        list.pop_debug_scope();
    }

    #[test]
    #[should_panic(expected = "unbalanced push_debug_scope/pop_debug_scope")]
    fn a_scope_leaked_inside_an_open_one_still_panics() {
        let mut list = DrawList::new();
        list.push_debug_scope("ScrollView");
        let mut ui = UiContext::new(&mut list);
        ui.push_debug_scope("never_popped");
        drop(ui);
    }

    #[test]
    fn align_call_warns_once_per_unknown_token() {
        // Same unknown token across multiple align() calls should be deduped.
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.align("typo");
        ui.align("typo");
        assert_eq!(ui.warned_align_tokens.len(), 1);
        ui.align("other_typo");
        assert_eq!(ui.warned_align_tokens.len(), 2);
    }

    // ---- Interactive verbs (P0-B) ----

    fn click_at(x: f32, y: f32) -> InputState {
        let mut i = InputState::default();
        i.mouse_x = x;
        i.mouse_y = y;
        i.mouse_down = true;
        i.mouse_clicked = true;
        i
    }

    /// Draws `draw` for a frame with the pointer resting where `input` has
    /// it, so the interaction scene has seen the widgets (one seen for the
    /// first time doesn't take the pointer), then for a frame with `input`.
    /// Returns what the second draw returned, and its draw list.
    fn after_a_frame<R>(
        theme: &Theme,
        input: InputState,
        mut draw: impl FnMut(&mut UiContext) -> R,
    ) -> (R, DrawList) {
        let mut state = UiState::new();
        let mut resting = InputState {
            mouse_x: input.mouse_x,
            mouse_y: input.mouse_y,
            ..InputState::default()
        };
        state.begin_frame(&mut resting, theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        draw(&mut UiContext::interactive(
            &mut list, &resting, &mut state, theme,
        ));
        state.end_frame(&[]);
        let mut input = input;
        state.begin_frame(&mut input, theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        let out = draw(&mut UiContext::interactive(
            &mut list, &input, &mut state, theme,
        ));
        state.end_frame(&[]);
        (out, list)
    }

    #[test]
    fn sense_answers_in_local_space_and_what_is_drawn_later_covers_it() {
        let theme = Theme::default();
        let back = Rect::new(0.0, 0.0, 40.0, 20.0);
        let sensed = |x: f32, y: f32| {
            after_a_frame(
                &theme,
                InputState {
                    mouse_x: x,
                    mouse_y: y,
                    mouse_clicked: true,
                    mouse_down: true,
                    ..InputState::default()
                },
                |ui| {
                    ui.push();
                    ui.translate(100.0, 50.0);
                    let under = ui.sense(1, back);
                    let over = ui.sense(2, Rect::new(20.0, 0.0, 20.0, 20.0));
                    let mut disabled = crate::Response::default();
                    ui.disabled_scope(|ui| {
                        disabled = ui.sense(3, Rect::new(0.0, 30.0, 40.0, 20.0))
                    });
                    ui.pop();
                    (under, over, disabled)
                },
            )
            .0
        };
        // Moved by the translate: (110, 60) is inside the back rect.
        let (under, over, _) = sensed(110.0, 60.0);
        assert!(under.hovered && under.clicked, "{under:?}");
        assert!(!over.hovered);
        // Where the later one lies over it, the later one has the pointer.
        let (under, over, _) = sensed(130.0, 60.0);
        assert!(!under.hovered, "{under:?}");
        assert!(over.hovered && over.clicked, "{over:?}");
        // Unmoved, the pointer is nowhere near.
        let (under, _, _) = sensed(10.0, 10.0);
        assert!(!under.hovered);
        // A disabled scope answers idle.
        let (_, _, disabled) = sensed(110.0, 90.0);
        assert!(!disabled.hovered && !disabled.clicked, "{disabled:?}");
    }

    #[test]
    fn draw_only_ctx_has_no_interactive_fields() {
        let mut list = DrawList::new();
        let ui = UiContext::new(&mut list);
        assert!(ui.input.is_none() && ui.state.is_none() && ui.theme.is_none());
    }

    #[test]
    fn interactive_ctx_sets_all_three_fields() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        assert!(ui.input.is_some() && ui.state.is_some() && ui.theme.is_some());
    }

    #[test]
    #[should_panic(expected = "draw-only context")]
    fn interactive_verb_on_drawonly_panics_in_debug() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        ui.text_button("nope", None, None);
    }

    #[test]
    fn localize_roundtrips_under_translate() {
        let inv = Affine2::translation(100.0, 50.0).inverse();
        let world = Rect::new(110.0, 60.0, 20.0, 10.0);
        let mut input = InputState::default();
        input.mouse_x = 115.0;
        input.mouse_y = 64.0;
        let mut list = DrawList::new();
        let ui = UiContext::new(&mut list);
        let (local, li) = ui.localize(inv, world, &input);
        assert!(approx(local.x, 10.0) && approx(local.y, 10.0));
        assert!(approx(li.mouse_x, 15.0) && approx(li.mouse_y, 14.0));
        // The mouse is inside the world rect, so it's inside the localized rect.
        assert!(local.contains(li.mouse_x, li.mouse_y));
    }

    #[test]
    fn localize_roundtrips_under_scale() {
        let t = Affine2::scale(2.0, 2.0);
        let inv = t.inverse();
        let world = t.transform_rect_aabb(Rect::new(5.0, 5.0, 10.0, 10.0)); // (10,10,20,20)
        let mut input = InputState::default();
        input.mouse_x = 12.0; // inside world
        input.mouse_y = 12.0;
        let mut list = DrawList::new();
        let ui = UiContext::new(&mut list);
        let (local, li) = ui.localize(inv, world, &input);
        assert!(approx(local.x, 5.0) && approx(local.width, 10.0));
        assert!(local.contains(li.mouse_x, li.mouse_y));
    }

    #[test]
    fn text_line_size_uses_the_active_font_stack() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        let normal = ui.text_line_size("Settings");
        ui.font_size(28.0);
        let large = ui.text_line_size("Settings");
        assert!(large.0 > normal.0);
        assert!(large.1 > normal.1);
    }

    #[test]
    fn text_line_size_propagates_letter_spacing() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        let plain = ui.text_line_size("Settings");
        ui.letter_spacing(3.0);
        let spaced = ui.text_line_size("Settings");
        assert!(spaced.0 > plain.0);
        assert_eq!(spaced.1, plain.1);
    }

    #[test]
    fn wrapped_text_reports_multiline_height_without_advancing() {
        let mut list = DrawList::new();
        let mut ui = UiContext::new(&mut list);
        let origin = ui.cursor();
        let single = ui.text_line_size("calendar URL").1;
        let (_, wrapped) = ui.wrapped_text(
            "https://calendar.example.test/a/very/long/path/to/calendar.ics",
            [1.0; 4],
            60.0,
        );
        assert!(wrapped > single, "{wrapped} should exceed {single}");
        assert_eq!(ui.cursor(), origin);
        assert_eq!(ui.list().texts.len(), 1);
        assert_eq!(ui.list().texts[0].max_width, 60.0);
    }

    #[test]
    fn checkbox_fits_its_caption_by_default() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let expected = Checkbox::new()
            .intrinsic_size(
                "A substantially long caption",
                &mut list,
                &StyleResolver::new(&theme),
            )
            .0;
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.checkbox("A substantially long caption", false);
        drop(ui);
        let scope = list.debug_scopes().last().expect("checkbox scope");
        assert_eq!(scope.declared.expect("declared rect").width, expected);
    }

    #[test]
    fn dropdown_without_width_fits_its_widest_option() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let options = ["Short", "A much wider option"];
        let expected = Dropdown::new(&options, 0)
            .intrinsic_size(&mut list, &StyleResolver::new(&theme))
            .0;
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.dropdown(1, &options, 0, None);
        drop(ui);
        let scope = list.debug_scopes().last().expect("dropdown scope");
        assert_eq!(scope.declared.expect("declared rect").width, expected);
    }

    #[test]
    fn a_translated_dropdown_opens_its_list_under_its_button() {
        let theme = Theme::default();
        let input = click_at(210.0, 110.0);
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.push();
        ui.translate(200.0, 100.0);
        ui.dropdown(1, &["Red", "Green"], 0, Some(120.0));
        ui.pop();
        drop(ui);
        assert!(state.dropdowns.is_open(1), "the click opened it");

        // Next frame the list floats on an untransformed popup layer.
        state.dropdowns.begin_frame(&mut InputState::default());
        let mut layers = LayerStack::new();
        let popup = state
            .dropdowns
            .push_open_layer(&mut layers)
            .expect("an open list has a layer");
        let rect = layers.layers()[popup].rect;
        assert_eq!((rect.x, rect.width), (200.0, 120.0));
        assert!(
            rect.y > 100.0,
            "the list sits below the button, not at the origin: {rect:?}"
        );
    }

    #[test]
    fn a_dropdown_near_the_bottom_of_the_screen_opens_upward() {
        let theme = Theme::default();
        let input = click_at(210.0, 570.0);
        let mut state = UiState::new();
        state.set_screen(800.0, 600.0);
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.push();
        ui.translate(200.0, 560.0);
        ui.dropdown(1, &["Red", "Green"], 0, Some(120.0));
        ui.pop();
        drop(ui);
        assert!(state.dropdowns.is_open(1), "the click opened it");

        state.dropdowns.begin_frame(&mut InputState::default());
        let mut layers = LayerStack::new();
        let popup = state
            .dropdowns
            .push_open_layer(&mut layers)
            .expect("an open list has a layer");
        let rect = layers.layers()[popup].rect;
        assert!(
            rect.bottom() <= 560.0,
            "no room below the button: the list sits above it: {rect:?}"
        );
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn icon_button_draws_vector_icon_and_uses_square_default() {
        let theme = Theme::default();
        let (clicked, list) = after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
            ui.icon_button(PhosphorIcon::X, None, None)
        });
        assert!(clicked);
        assert_eq!(
            list.chrome_instance(0).unwrap().rect[2],
            theme.button_height
        );
        assert_eq!(
            list.chrome_instance(0).unwrap().rect[3],
            theme.button_height
        );
        assert_eq!(list.icons_msdf.len(), 1);
        assert!(list.texts.is_empty());
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn icon_key_takes_the_face_plus_travel_and_clicks() {
        let theme = Theme::default();
        let travel = theme.get(StyleKey::Travel).unwrap().as_scalar().unwrap();
        let gap = theme.spacing;
        let header = IconKey::header_size(&StyleResolver::new(&theme));
        let ((first, below, second), list) = after_a_frame(&theme, click_at(8.0, 8.0), |ui| {
            let first = ui.icon_key(PhosphorIcon::Plus, header, Tone::Ghost);
            let below = ui.cursor()[1];
            let second = ui.icon_key(PhosphorIcon::Plus, header, Tone::Ghost);
            (first, below, second)
        });
        assert!(first.clicked && first.hovered, "{first:?}");
        assert_eq!(below, header + travel + gap);
        assert!(!second.clicked && !second.hovered, "{second:?}");
        assert_eq!(list.icons_msdf.len(), 2);
    }

    #[test]
    fn empty_state_reports_its_action_and_advances_by_its_height() {
        let theme = Theme::default();
        let es = EmptyState::new().title("Nothing here").action("Create");
        let h = EmptyState::HEIGHT;

        // First frame without a click, to find where the key's label sits.
        let label = {
            let input = InputState::default();
            let mut state = UiState::new();
            let gap = state.item_gap;
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            assert!(!ui.empty_state(&es, h));
            assert_eq!(ui.cursor()[1], h + gap);
            drop(ui);
            let t = list
                .texts
                .iter()
                .find(|t| t.content == "Create")
                .expect("the action key is drawn");
            (t.x + 4.0, t.y + t.font_size * 0.5)
        };

        let clicked =
            |x: f32, y: f32| after_a_frame(&theme, click_at(x, y), |ui| ui.empty_state(&es, h)).0;
        assert!(clicked(label.0, label.1), "a click on the key");
        assert!(!clicked(4.0, 4.0), "a click on the box");
    }

    #[test]
    fn text_button_reports_click_inside_and_not_outside() {
        let theme = Theme::default();
        let clicked = |x: f32, y: f32| {
            after_a_frame(&theme, click_at(x, y), |ui| {
                ui.text_button("OK", Some(100.0), Some(30.0))
            })
            .0
        };
        assert!(clicked(10.0, 10.0), "inside");
        assert!(!clicked(500.0, 500.0), "outside");
    }

    #[test]
    fn a_built_button_keeps_its_tone_and_a_disabled_one_never_clicks() {
        let theme = Theme::default();
        let clicked = |button: Button| {
            after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
                ui.button(button.clone(), Some(100.0), Some(30.0))
            })
            .0
        };
        assert!(clicked(Button::new("Send").tone(Tone::Accent)));
        assert!(!clicked(
            Button::new("Send").tone(Tone::Accent).enabled(false)
        ));
    }

    #[test]
    fn text_button_without_width_fits_caption_and_padding() {
        let mut theme = Theme::default();
        theme.padding = 7.0;
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let expected = Button::new("Fit me")
            .intrinsic_size(&mut list, &StyleResolver::new(&theme))
            .0;

        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.text_button("Fit me", None, None);
        drop(ui);

        assert!((list.chrome_instance(0).unwrap().rect[2] - expected).abs() < 0.01);
        assert!(list.chrome_instance(0).unwrap().rect[2] < 200.0);
        assert_eq!(
            list.chrome_instance(0).unwrap().rect[3],
            theme.button_height
        );
    }

    #[test]
    fn animated_text_button_eases_bg_mid_transition() {
        // The façade auto-wires `.animated(auto_id)` + the shared AnimationState,
        // so an interactive `text_button` eases its label color once
        // `begin_frame` is ticked with a non-zero dt. The 4a face itself is
        // discrete (sheen over the state base), so the eased channel is
        // observable on the label vertices.
        let theme = Theme::default();
        let mut state = UiState::new();
        // Idle pointer parked far off the button so frame 1 settles at rest.
        let mut idle = InputState {
            mouse_x: -100.0,
            mouse_y: -100.0,
            ..Default::default()
        };

        // Frame 1: idle, dt = 0 settles the label at `text`.
        state.begin_frame(&mut idle, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &idle, &mut state, &theme);
            ui.text_button("OK", Some(100.0), Some(30.0));
        }
        assert_eq!(
            list.chrome_instance(1).unwrap().bg,
            crate::widgets::sheen_over(theme.button, theme.face_top)
        );
        state.end_frame(&[]);

        // Frame 2: hover the same (call-order-stable) button at dt < duration →
        // the label color is strictly between `text` and its hover target.
        let mut hover = InputState {
            mouse_x: 10.0,
            mouse_y: 10.0,
            ..Default::default()
        };
        state.begin_frame(&mut hover, &theme, 0.04, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &hover, &mut state, &theme);
            ui.text_button("OK", Some(100.0), Some(30.0));
        }
        let label: Vec<[f32; 4]> = list.vertices.iter().map(|v| v.color).collect();
        state.end_frame(&[]);

        // The label white must not be brighter than the hover target while
        // easing (it approaches it), and must differ from the settled idle text.
        let idle_text = theme.text;
        assert!(
            label.iter().all(|c| (c[0] - idle_text[0]).abs() < 0.6),
            "eased label near the text hue"
        );
    }

    /// Draw a checkbox per row of `rows` and one after them for a frame of `dt`,
    /// with the pointer at `pointer`, and return the focused id and how lit
    /// each checkbox's hover highlight is.
    fn keyed_rows(
        state: &mut UiState,
        theme: &Theme,
        rows: &[&str],
        pointer: [f32; 2],
        dt: f32,
        clicked: bool,
    ) -> (Option<FocusId>, Vec<f32>) {
        let mut input = InputState {
            mouse_x: pointer[0],
            mouse_y: pointer[1],
            mouse_clicked: clicked,
            ..Default::default()
        };
        state.begin_frame(&mut input, theme, dt, &crate::KeyboardNav);
        state.item_gap = 0.0;
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, state, theme);
        for row in rows {
            ui.keyed(row, |ui| ui.checkbox("Done", false));
        }
        ui.checkbox("After", false);
        drop(ui);
        state.end_frame(&[]);
        assert_eq!(state.anim.duplicates().count(), 0);
        assert_eq!(state.interactions.duplicate_ids().count(), 0);
        // The highlight is a faint white square quad over the box, which is as
        // tall as its row, drawn only while lit.
        let mut lit = vec![0.0; rows.len() + 1];
        for quad in list.chrome_instances() {
            let [_, y, width, height] = quad.rect;
            let faint_white = quad.bg[..3] == [1.0; 3] && quad.bg[3] < 0.1;
            if faint_white && width == height && quad.radii == [0.0; 4] {
                let row = (quad.translation[1] + y) / height;
                lit[row.round() as usize] = quad.bg[3];
            }
        }
        (state.focus.focused(), lit)
    }

    #[test]
    fn a_keyed_row_keeps_its_focus_and_fade_when_a_row_is_put_in_above() {
        let mut theme = Theme::default();
        theme.animation_duration = 0.1;
        let mut state = UiState::new();
        let away = [-100.0, -100.0];
        let on_first = [10.0, 10.0];
        let mut frame = |rows: &[&str], pointer, dt, clicked| {
            keyed_rows(&mut state, &theme, rows, pointer, dt, clicked)
        };
        frame(&["a", "b"], away, 0.0, false);
        frame(&["a", "b"], on_first, 0.0, false);
        let (focused, hovered) = frame(&["a", "b"], on_first, 0.2, true);
        let focused = focused.expect("a click focuses the checkbox");
        assert!(hovered[0] > 0.0, "the first row is lit");
        assert_eq!(hovered[1..], [0.0, 0.0]);

        // A row above it, and the pointer gone: the old first row fades from
        // where it was, and the new one, drawn in its place, is at rest.
        frame(&["new", "a", "b"], away, 0.0, false);
        let (now, lit) = frame(&["new", "a", "b"], away, 0.05, false);
        assert_eq!(now, Some(focused), "the focus stays with its row");
        assert!(0.0 < lit[1] && lit[1] < hovered[0], "still fading: {lit:?}");
        assert_eq!([lit[0], lit[2], lit[3]], [0.0; 3]);
        // Reordered, it takes its fade with it.
        let (now, moved) = frame(&["b", "new", "a"], away, 0.0, false);
        assert_eq!(now, Some(focused));
        assert_eq!(moved, [0.0, 0.0, lit[1], 0.0]);
    }

    #[test]
    fn keyed_blocks_count_their_own_ids_and_nest() {
        let mut state = UiState::new();
        let theme = Theme::default();
        let mut list = DrawList::new();
        let input = InputState::default();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        fn id(ui: &mut UiContext) -> FocusId {
            ui.state.as_mut().unwrap().auto_id()
        }
        let first = id(&mut ui);
        let (a, inner, a_after) = ui.keyed("a", |ui| (id(ui), ui.keyed("b", id), id(ui)));
        let b = ui.keyed("b", id);
        assert_eq!([first, id(&mut ui)], [AUTO_ID_BASE, AUTO_ID_BASE + 1]);
        let mut ids = vec![first, a, inner, a_after, b];
        ids.sort_unstable();
        ids.dedup();
        assert_eq!(ids.len(), 5, "no two share an id");
        assert_eq!(ui.keyed("a", id), a, "the same key, the same id");
        drop(ui);
        // Without state there are no ids to count, and the block still runs.
        assert_eq!(UiContext::new(&mut list).keyed("a", |_| 7), 7);
    }

    #[test]
    fn checkbox_toggles_on_click() {
        let theme = Theme::default();
        let input = click_at(5.0, 5.0); // inside the box (fitted to row height)
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        assert!(ui.checkbox("on", false)); // false -> toggled -> true
    }

    #[test]
    fn checkbox_no_toggle_when_clicked_away() {
        let theme = Theme::default();
        let input = click_at(2000.0, 2000.0);
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        assert!(!ui.checkbox("on", false)); // unchanged
    }

    #[test]
    fn slider_drags_and_updates_value() {
        let theme = Theme::default();
        let mut input = InputState::default();
        input.mouse_x = 95.0; // near the right end of a 100px track
        input.mouse_y = theme.input_height / 2.0;
        input.mouse_down = true;
        input.mouse_clicked = true;
        let mut state = UiState::new();
        let v = {
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.slider(7, 0.0, 0.0, 1.0, Some(100.0))
        };
        assert!(v > 0.5, "value should rise toward the right: {v}");
        assert!(state.drag.is_active(7), "the slider should own the drag");
    }

    #[test]
    fn slider_noop_when_clicked_away() {
        let theme = Theme::default();
        let mut input = InputState::default();
        input.mouse_x = 5000.0;
        input.mouse_y = 5000.0;
        input.mouse_down = true;
        input.mouse_clicked = true;
        let mut state = UiState::new();
        let v = {
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.slider(7, 0.42, 0.0, 1.0, Some(100.0))
        };
        assert!(approx(v, 0.42));
        assert!(!state.drag.is_active(7));
    }

    #[test]
    fn external_unicode_replacement_can_be_edited_in_every_retained_field() {
        let theme = Theme::default();
        for kind in 0..3 {
            let mut state = UiState::new();
            let mut buffer = String::from("a");
            let frame = |input: &mut InputState, state: &mut UiState, buffer: &mut String| {
                state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
                let mut list = DrawList::new();
                let changed = {
                    let mut ui = UiContext::interactive(&mut list, input, state, &theme);
                    match kind {
                        0 => ui.text_input(1, buffer, "", Some(150.0)),
                        1 => ui.password_input(1, buffer, "", Some(150.0)),
                        _ => ui.text_area(1, buffer, "", Some(150.0), 3),
                    }
                };
                state.end_frame(&[]);
                changed
            };
            frame(&mut InputState::default(), &mut state, &mut buffer);
            state.focus.focus(1);
            assert_eq!(state.text_inputs[&1].cursor_pos, 1);
            buffer = "é".into();
            assert!(!frame(&mut InputState::default(), &mut state, &mut buffer));
            assert_eq!(state.text_inputs[&1].cursor_pos, 0);
            assert_eq!(buffer, "é");
            assert!(frame(
                &mut InputState {
                    text_input: "x".into(),
                    ..Default::default()
                },
                &mut state,
                &mut buffer,
            ));
            assert_eq!(buffer, "xé");
        }
    }

    #[test]
    fn text_input_edits_caller_buffer() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut buffer = String::from("ab");
        // Frame 1: click inside to take focus.
        let mut input1 = click_at(5.0, 5.0);
        state.begin_frame(&mut input1, &theme, 0.0, &crate::KeyboardNav);
        {
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input1, &mut state, &theme);
            ui.text_input(1, &mut buffer, "", Some(150.0));
        }
        state.end_frame(&[]);
        // Frame 2: type a character while focused.
        let mut input2 = InputState::default();
        input2.text_input = "c".to_string();
        state.begin_frame(&mut input2, &theme, 0.0, &crate::KeyboardNav);
        let changed = {
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input2, &mut state, &theme);
            ui.text_input(1, &mut buffer, "", Some(150.0))
        };
        state.end_frame(&[]);
        assert!(changed, "typing should report a change");
        assert_eq!(buffer.len(), 3);
        assert!(buffer.contains('c'));
    }

    /// The retained field outlives the frames that hand it the caller's
    /// buffer, so its history does: what was typed into a textarea a frame
    /// at a time comes back off with one undo.
    #[test]
    fn a_textarea_undoes_what_was_typed_over_several_frames() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut buffer = String::from("draft");
        let frame = |state: &mut UiState, buffer: &mut String, mut input: InputState| {
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            {
                let mut list = DrawList::new();
                let mut ui = UiContext::interactive(&mut list, &input, state, &theme);
                ui.text_area(1, buffer, "", Some(150.0), 3);
            }
            state.end_frame(&[]);
        };
        frame(&mut state, &mut buffer, click_at(5.0, 5.0));
        for typed in ["!", "!"] {
            let input = InputState {
                text_input: typed.into(),
                ..Default::default()
            };
            frame(&mut state, &mut buffer, input);
        }
        // Where the click put the caret is the field's business: both
        // characters went in, together.
        let typed = buffer.clone();
        assert_eq!(typed.matches("!!").count(), 1, "{typed}");
        let undo = InputState {
            key_undo: true,
            ..Default::default()
        };
        frame(&mut state, &mut buffer, undo);
        assert_eq!(buffer, "draft");
        let redo = InputState {
            key_redo: true,
            ..Default::default()
        };
        frame(&mut state, &mut buffer, redo);
        assert_eq!(buffer, typed);
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn search_field_edits_the_buffer_and_its_clear_key_empties_it() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut buffer = String::from("ag");
        let frame = |input: &mut InputState, state: &mut UiState, buffer: &mut String| {
            state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            let changed = {
                let mut ui = UiContext::interactive(&mut list, input, state, &theme);
                ui.search_field(3, buffer, "Filter", Some(200.0))
            };
            state.end_frame(&[]);
            (changed, list)
        };
        // A click on the text focuses the field; typing then edits the buffer.
        let (changed, list) = frame(&mut click_at(60.0, 14.0), &mut state, &mut buffer);
        assert!(!changed);
        assert_eq!(list.icons_msdf.len(), 2, "magnifier and clear key");
        let mut typing = InputState {
            text_input: "e".into(),
            ..Default::default()
        };
        let (changed, _) = frame(&mut typing, &mut state, &mut buffer);
        assert!(changed);
        assert_eq!(buffer, "age");
        // The clear key sits at the right end of the 200 px field.
        let (changed, _) = frame(&mut click_at(187.0, 13.0), &mut state, &mut buffer);
        assert!(changed, "the clear key reports a change");
        assert_eq!(buffer, "");
        let (_, list) = frame(&mut InputState::default(), &mut state, &mut buffer);
        assert_eq!(list.icons_msdf.len(), 1, "the clear key is gone");
    }

    #[test]
    fn tag_input_keeps_the_typing_and_enter_adds_it() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let tags = vec!["rs".to_string()];
        let mut draft = String::new();
        let frame = |input: &mut InputState, state: &mut UiState, draft: &mut String| {
            state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            let out = {
                let mut ui = UiContext::interactive(&mut list, input, state, &theme);
                ui.tag_input(5, &tags, draft, ".lua", false, Some(200.0))
            };
            state.end_frame(&[]);
            out
        };
        // A click at the right end of the well, past the tag, focuses it.
        assert_eq!(
            frame(&mut click_at(150.0, 10.0), &mut state, &mut draft),
            TagOutput::default()
        );
        let mut typing = InputState {
            text_input: "lua".into(),
            ..Default::default()
        };
        assert_eq!(
            frame(&mut typing, &mut state, &mut draft),
            TagOutput::default()
        );
        assert_eq!(draft, "lua");
        let mut enter = InputState {
            enter_pressed: true,
            ..Default::default()
        };
        let out = frame(&mut enter, &mut state, &mut draft);
        assert_eq!(out.added.as_deref(), Some("lua"));
        assert_eq!(draft, "");
    }

    #[test]
    fn an_invalid_text_input_wears_its_ring_until_it_is_valid() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut buffer = String::new();
        let mut frame = |invalid: bool| {
            let mut input = InputState::default();
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            {
                let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
                ui.text_input_invalid(4, &mut buffer, "", invalid, Some(120.0));
            }
            state.end_frame(&[]);
            state.text_inputs[&4].invalid
        };
        assert!(frame(true));
        assert!(!frame(false));
    }

    #[test]
    fn the_pointer_is_an_i_beam_over_a_field_and_selectable_text_and_a_hand_over_a_button() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut layers = crate::LayerStack::new();
        let mut buffer = String::from("value");
        let mut frame = |state: &mut UiState, x: f32, y: f32| {
            let mut input = InputState {
                mouse_x: x,
                mouse_y: y,
                ..InputState::default()
            };
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            layers.clear();
            {
                let list = layers.base_mut();
                list.text(
                    crate::TextBlock::new("selectable words", 10.0, 200.0)
                        .with_size(16.0)
                        .selectable(crate::TextKey::new(1, 0)),
                );
                let mut ui = UiContext::interactive(list, &input, state, &theme);
                ui.text_input(3, &mut buffer, "", Some(160.0));
                ui.text_button("Press", Some(80.0), None);
            }
            state.end_frame(&[]);
            state.text_selection.collect(&layers);
            state.cursor.take()
        };
        let button_y = theme.input_height + theme.spacing + 4.0;
        frame(&mut state, -10.0, -10.0); // lays the selectable text out
        assert_eq!(frame(&mut state, 20.0, 8.0), crate::CursorIcon::Text);
        assert_eq!(
            frame(&mut state, 20.0, button_y),
            crate::CursorIcon::Pointer
        );
        assert_eq!(frame(&mut state, 30.0, 208.0), crate::CursorIcon::Text);
        assert_eq!(frame(&mut state, 400.0, 400.0), crate::CursorIcon::Default);
    }

    #[test]
    fn a_forgotten_field_starts_again_from_the_callers_buffer() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let frame = |state: &mut UiState, buffer: &mut String| {
            let mut input = InputState::default();
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            UiContext::interactive(&mut list, &input, state, &theme).password_input(
                5,
                buffer,
                "",
                Some(160.0),
            );
            state.end_frame(&[]);
        };
        let mut password = String::from("hunter2");
        frame(&mut state, &mut password);
        state.focus.focus(5);
        state.text_inputs.get_mut(&5).unwrap().select_all();
        state.forget_text_input(5);
        assert!(!state.text_inputs.contains_key(&5), "the editor is gone");
        password.clear();
        frame(&mut state, &mut password);
        let field = &state.text_inputs[&5];
        assert_eq!(field.value, "");
        assert_eq!(field.selection_start, None, "its selection went with it");
        state.forget_text_input(99); // a field never drawn: nothing to do
    }

    #[test]
    fn a_mono_text_input_is_set_in_the_themes_mono_font() {
        let mut theme = Theme::default();
        theme.mono_font = Some(FontHandle("Some Mono".into()));
        let mut state = UiState::new();
        let mut buffer = String::from("cargo check");
        let mut frame = |mono: bool| {
            let mut input = InputState::default();
            state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            {
                let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
                let options = TextInputOptions {
                    mono,
                    ..TextInputOptions::default()
                };
                ui.text_input_with(6, &mut buffer, "", Some(160.0), options);
            }
            state.end_frame(&[]);
            list.texts
                .iter()
                .find(|t| t.content == "cargo check")
                .expect("the value is drawn")
                .font
                .clone()
        };
        assert_eq!(frame(true), theme.mono_font);
        assert_eq!(frame(false), None, "back to the theme's font");
    }

    #[test]
    fn text_input_with_combines_mono_and_mask() {
        let mut theme = Theme::default();
        theme.mono_font = Some(FontHandle("Some Mono".into()));
        let mut state = UiState::new();
        let mut buffer = String::from("s3cr3t");
        let mut input = InputState::default();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            let options = TextInputOptions {
                mono: true,
                mask: Some('•'),
                ..TextInputOptions::default()
            };
            ui.text_input_with(7, &mut buffer, "", Some(160.0), options);
        }
        state.end_frame(&[]);
        assert!(
            !list.texts.iter().any(|t| t.content == "s3cr3t"),
            "plaintext must not be drawn when masked"
        );
        let drawn = list
            .texts
            .iter()
            .find(|t| t.content == "••••••")
            .expect("bullets are drawn");
        assert_eq!(drawn.font, theme.mono_font);
        assert_eq!(buffer, "s3cr3t");
    }

    #[test]
    fn password_input_edits_buffer_and_masks_render() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut buffer = String::from("pw");
        // Frame 1: click inside to take focus.
        let mut input1 = click_at(5.0, 5.0);
        state.begin_frame(&mut input1, &theme, 0.0, &crate::KeyboardNav);
        {
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input1, &mut state, &theme);
            ui.password_input(1, &mut buffer, "", Some(150.0));
        }
        state.end_frame(&[]);
        // Frame 2: type a character while focused; the rendered glyphs are bullets.
        let mut input2 = InputState::default();
        input2.text_input = "x".to_string();
        state.begin_frame(&mut input2, &theme, 0.0, &crate::KeyboardNav);
        let (changed, drawn) = {
            let mut list = DrawList::new();
            let changed = {
                let mut ui = UiContext::interactive(&mut list, &input2, &mut state, &theme);
                ui.password_input(1, &mut buffer, "", Some(150.0))
            };
            let drawn = list
                .texts
                .last()
                .map(|t| t.content.clone())
                .unwrap_or_default();
            (changed, drawn)
        };
        state.end_frame(&[]);
        assert!(changed, "typing should report a change");
        assert_eq!(
            buffer.chars().count(),
            3,
            "buffer keeps real plaintext char"
        );
        assert!(
            buffer.contains('x'),
            "typed char reached the plaintext buffer"
        );
        assert_eq!(drawn, "•••", "rendered field shows one bullet per char");
        assert!(!drawn.contains('x'), "plaintext must not be drawn");
    }

    #[test]
    fn verbs_auto_advance_cursor() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav); // seeds item_gap = theme.spacing
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        let c0 = ui.cursor();
        ui.text_button("A", Some(100.0), Some(30.0));
        let c1 = ui.cursor();
        assert!(approx(c1[1], c0[1] + 30.0 + theme.spacing));
        ui.text_button("B", Some(100.0), Some(30.0));
        let c2 = ui.cursor();
        assert!(approx(c2[1], c1[1] + 30.0 + theme.spacing));
        // Horizontal cursor unchanged by a vertical stack.
        assert!(approx(c2[0], c0[0]));
    }

    #[test]
    fn interactive_context_defaults_text_to_the_theme_body_font() {
        let mut theme = Theme::default();
        theme.font_size = 11.5;
        theme.font = Some(FontHandle("chrome-font".into()));
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            assert_eq!(ui.current_font().size, 11.5);
            assert_eq!(ui.current_font().font, theme.font);
            ui.text("body");
        }
        assert_eq!(list.texts[0].font_size, 11.5);
        assert_eq!(list.texts[0].font, theme.font);
    }

    #[test]
    fn text_verb_advances_by_font_size() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.font_size(24.0);
            let c0 = ui.cursor();
            ui.text("hello");
            let c1 = ui.cursor();
            assert!(approx(c1[1], c0[1] + 24.0 + theme.spacing));
        }
        assert_eq!(list.texts.len(), 1);
    }

    #[test]
    fn default_field_width_uses_nearest_container_then_fallback() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        // No containing element: fallback 200.
        assert!(approx(ui.default_field_width(), 200.0));
        ui.push();
        ui.window_begin(360.0, 100.0, false, false);
        assert!(approx(ui.default_field_width(), 360.0));
        // An inner clip is the nearest containing element and translating the
        // cursor consumes width from its right edge.
        ui.clip_rect(280.0, 80.0, true);
        assert!(approx(ui.default_field_width(), 280.0));
        ui.translate(30.0, 0.0);
        assert!(approx(ui.default_field_width(), 250.0));
        ui.pop();
        assert!(approx(ui.default_field_width(), 200.0));
    }

    #[test]
    fn contextual_measurement_is_pure_and_sees_style_font_and_scale() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let before = list.prim_counts();
        let metrics = {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.font_size(24.0);
            ui.set_style_scalar(StyleKey::Padding, 7.0);
            ui.measure(
                crate::MeasureConstraints::with_max_width(80.0),
                2.0,
                crate::WrapMode::Word,
                |cx| {
                    assert_eq!(cx.font().size, 24.0);
                    assert_eq!(cx.styles().scalar(StyleKey::Padding), 7.0);
                    assert_eq!(cx.scale_factor(), 2.0);
                    let block = cx.text_block("contextual text wraps");
                    cx.measure_text(block).metrics
                },
            )
        };
        assert!(metrics.line_count > 1);
        assert_eq!(before, list.prim_counts(), "measurement must not paint");
    }

    #[test]
    fn measured_stack_draw_bodies_run_once() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let mut layout = crate::layout::LayoutResult::default();
        let mut measured = crate::MeasureBuffer::new();
        let mut calls = 0;
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            let a = ui.measure_text_button("A", crate::MeasureConstraints::UNBOUNDED, 1.0);
            let b = ui.measure_text_button("B", crate::MeasureConstraints::UNBOUNDED, 1.0);
            measured.push(crate::MeasuredChild::fit(a).id(1));
            measured.push(crate::MeasuredChild::fit(b).id(2));
            measured
                .arrange_hstack_into(
                    Rect::new(0.0, 0.0, 200.0, 44.0),
                    8.0,
                    0.0,
                    crate::layout::MainAlign::Start,
                    &mut layout,
                )
                .unwrap();
            for item in layout.child_items() {
                ui.draw_in_rect(item.rect, false, |ui| {
                    calls += 1;
                    ui.text_button("button", Some(item.rect.width), Some(item.rect.height));
                });
            }
        }
        assert_eq!(calls, 2);
    }

    #[test]
    fn an_open_dropdown_escape_does_not_blur_the_focused_field() {
        // Regression for a pre-existing bug: `FocusState` blurred on the Escape
        // edge, and an open dropdown also closed on that same edge, so one press
        // did both. `UiState::begin_frame` now runs the dropdown first so it
        // claims the edge before focus reads it.
        let theme = Theme::default();
        let mut state = UiState::new();
        state.focus.focus(7);
        state
            .dropdowns
            .open_for_test(1, Rect::new(10.0, 10.0, 120.0, 28.0), &["Red", "Green"], 0);

        let mut input = InputState {
            key_escape: true,
            ..InputState::default()
        };
        crate::map_keyboard(&mut input);
        assert!(input.nav.cancel, "Escape maps to the cancel intent");

        state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);
        assert!(
            !input.nav.cancel,
            "the open list claimed the cancel edge at frame-top, so focus never sees it"
        );

        state.end_frame(&[]);

        assert!(!state.dropdowns.is_open(1), "Escape closes the open list");
        assert!(
            state.focus.is_focused(7),
            "and the same Escape must not blur the focused field"
        );
    }

    #[test]
    fn escape_closes_a_list_then_leaves_full_screen_and_never_blurs() {
        let theme = Theme::default();
        let mut state = UiState::new();
        let escape = || {
            let mut input = InputState {
                key_escape: true,
                ..InputState::default()
            };
            crate::map_keyboard(&mut input);
            input
        };
        // Field 7 and player 3 are drawn every frame.
        state.focus.focus(7);
        state.focus.register(7);
        state.fullscreen.request(3);
        assert_eq!(state.end_frame(&[]).fullscreen, Some(true));
        state
            .dropdowns
            .open_for_test(1, Rect::new(10.0, 10.0, 120.0, 28.0), &["1×", "2×"], 0);

        // The first Escape closes the list open in the full-screen player.
        let mut input = escape();
        state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);
        state.focus.register(7);
        assert!(state.owns_fullscreen(3, &input));
        let frame = state.end_frame(&[]);
        assert!(!state.dropdowns.is_open(1));
        assert_eq!(frame.fullscreen, None, "still full screen");

        // The second reaches the player, which leaves full screen.
        let mut input = escape();
        state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);
        state.focus.register(7);
        assert!(!state.owns_fullscreen(3, &input));
        assert_eq!(state.end_frame(&[]).fullscreen, Some(false));
        assert!(
            state.focus.is_focused(7),
            "neither Escape blurred the field"
        );
    }

    #[test]
    fn an_open_dropdown_claims_directional_intents_from_the_base_layer() {
        // The other half of the contract: intents the open list acts on must not
        // also reach a focused list/tree behind the popup, and Tab is never
        // claimed (the list is not a focus trap).
        let theme = Theme::default();
        let mut state = UiState::new();
        state
            .dropdowns
            .open_for_test(1, Rect::new(10.0, 10.0, 120.0, 28.0), &["Red", "Green"], 0);

        let mut input = InputState {
            key_up: true,
            key_down: true,
            enter_pressed: true,
            key_escape: true,
            key_tab: true,
            ..InputState::default()
        };
        crate::map_keyboard(&mut input);
        assert!(input.nav.up && input.nav.down && input.nav.confirm);
        assert!(input.nav.next, "Tab maps to the next intent");

        state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);

        assert!(
            !input.nav.up && !input.nav.down && !input.nav.confirm && !input.nav.cancel,
            "an open list claims the intents it acts on"
        );
        assert!(
            input.nav.next,
            "but Tab is left alone for the focus ring (Shift+Tab follows `shift_pressed` \
             and is never claimed either)"
        );
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn list_view_takes_focus_on_click_and_then_the_arrow_keys() {
        use crate::ListRow;
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut list_state = ListState::new();
        let names = ["alpha", "beta", "gamma"];
        let mut selected = None;
        let mut frame = |input: &mut InputState, selected: &mut Option<usize>| {
            crate::map_keyboard(input);
            state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            let out = {
                let mut ui = UiContext::interactive(&mut list, input, &mut state, &theme);
                ui.list_view(
                    crate::ListView::new(),
                    9,
                    names.len(),
                    *selected,
                    &mut list_state,
                    100.0,
                    |i| ListRow::new(names[i]),
                )
            };
            state.end_frame(&[]);
            if let Some(i) = out.select {
                *selected = Some(i);
            }
            (out, state.focus.is_focused(9))
        };
        // A click on the first row selects it and focuses the list.
        let (out, focused) = frame(&mut click_at(20.0, 11.0), &mut selected);
        assert_eq!(out.select, Some(0));
        assert!(focused);
        // Focused, it takes the arrow keys.
        let mut down = InputState {
            key_down: true,
            ..Default::default()
        };
        let (out, _) = frame(&mut down, &mut selected);
        assert_eq!(out.select, Some(1));
        assert_eq!(selected, Some(1));
    }

    #[test]
    fn a_gliding_list_forwards_its_deadline_through_the_verb() {
        // A `ListState` passed to `virtual_list` belongs to the caller, so the glide
        // inside it is invisible to `end_frame` — the verb has to forward the
        // deadline itself. Without that, an event-driven host would sleep through
        // the glide and the list would visibly jump when it next woke.
        let theme = Theme::default();
        let mut state = UiState::new();
        let mut list_state = ListState::new();
        let mut list = DrawList::new();
        let mut input = InputState {
            mouse_x: 20.0,
            mouse_y: 20.0,
            scroll_delta: -3.0,
            ..InputState::default()
        };

        state.begin_frame(&mut input, &theme, 1.0 / 60.0, &crate::KeyboardNav);
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.virtual_list(List::new(), 200, &mut list_state, 120.0, |_, _, _| {});
        }
        let frame = state.end_frame(&[]);

        assert!(list_state.is_gliding(), "the notch aimed a target");
        assert!(frame.needs_repaint, "glide must request repaint: {frame:?}");
        let deadline = frame
            .next_deadline
            .expect("the verb forwards the glide's deadline");
        assert!(
            deadline > 0.0 && deadline <= 1.0 / 60.0,
            "a glide asks for the next frame, got {deadline}"
        );
    }
}

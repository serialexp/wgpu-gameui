//! Hover/press transition animations — an easing clock for smoothing the
//! state-driven color changes widgets make (idle→hover→press, check/uncheck,
//! tab activate). By default those colors switch instantly
//! (`Theme::animation_duration` is `0.0`, as the Forge design wants); a theme
//! that sets a positive duration opts in, and an [`AnimationState`] eases them
//! over it.
//!
//! ## Model: animate *toward the resolved color*
//!
//! A widget still resolves its target color discretely each frame (e.g.
//! `if pressed { Pressed } else if hovered { Hover } else { Button }`). Instead
//! of drawing that target directly, it asks the [`AnimationState`] for the value
//! to draw *this* frame — the state holds the currently-displayed color per
//! [`AnimId`] and [`AnimSlot`] and walks it toward the target over `duration` seconds
//! with an [`Easing`] curve. When the target changes mid-transition the walk
//! re-bases from wherever it currently is, so it never blends two non-adjacent
//! states into a muddy in-between.
//!
//! ## Caller-owned, like every other state in this crate
//!
//! [`AnimationState`] is constructed by the caller, threaded by `&mut`, and
//! ticked once per frame ([`AnimationState::tick`]) with the frame delta —
//! mirroring [`TooltipLayer::tick`](crate::TooltipLayer) and the
//! `FocusState`/`DragCapture` ownership pattern. Widgets reach it through
//! [`DrawContext`](crate::DrawContext) (the optional `animations` field). With no
//! `AnimationState` threaded — or `animation_duration == 0` — every value is
//! returned unchanged, so rendering is byte-identical to the un-animated path.
//!
//! Per-widget continuity needs a stable id: widgets that take an id (or the
//! `UiContext` façade, which auto-assigns one per verb, in call order or under
//! the key of a `UiContext::keyed` block) animate; an id-less raw draw simply
//! snaps as before.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet};

use rustc_hash::FxBuildHasher;

use crate::WidgetId;

/// Easing curve applied to a normalized `0..1` transition progress.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Easing {
    /// Constant rate.
    Linear,
    /// Slow start, cubic.
    EaseIn,
    /// Fast start, settle out — the default for hover/press (feels responsive).
    #[default]
    EaseOut,
    /// Slow at both ends, cubic.
    EaseInOut,
}

/// Apply `easing` to `t`, which is clamped to `0..=1` first.
pub fn ease(easing: Easing, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match easing {
        Easing::Linear => t,
        Easing::EaseIn => t * t * t,
        Easing::EaseOut => {
            let u = 1.0 - t;
            1.0 - u * u * u
        }
        Easing::EaseInOut => {
            if t < 0.5 {
                4.0 * t * t * t
            } else {
                let u = -2.0 * t + 2.0;
                1.0 - (u * u * u) / 2.0
            }
        }
    }
}

/// Linear interpolation with **endpoint snapping**: `t <= 0` returns `a` and
/// `t >= 1` returns `b` bit-for-bit (so an un-animated / settled transition is
/// exactly the target, not an off-by-an-ULP approximation).
pub fn lerp(a: f32, b: f32, t: f32) -> f32 {
    if t <= 0.0 {
        a
    } else if t >= 1.0 {
        b
    } else {
        a + (b - a) * t
    }
}

/// Per-channel [`lerp`] of two RGBA colors (endpoint-snapping).
pub fn lerp_color(a: [f32; 4], b: [f32; 4], t: f32) -> [f32; 4] {
    if t <= 0.0 {
        a
    } else if t >= 1.0 {
        b
    } else {
        [
            a[0] + (b[0] - a[0]) * t,
            a[1] + (b[1] - a[1]) * t,
            a[2] + (b[2] - a[2]) * t,
            a[3] + (b[3] - a[3]) * t,
        ]
    }
}

/// Which visual property of a widget is being animated. Lets one `widget-id`
/// drive several independent transitions (a button's fill *and* border, a
/// checkbox's hover overlay *and* box fill).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AnimSlot {
    /// Background / fill of the chrome.
    Bg,
    /// Border / outline color.
    Border,
    /// Text / label color.
    Text,
    /// A translucent hover/press overlay's alpha.
    Overlay,
    /// An active/selection indicator (tab underline, etc.).
    Indicator,
    /// A toggled fill (checkbox box, radio dot).
    Fill,
}

/// Which widget a transition belongs to: its id, and the kind of widget it is.
///
/// The kind keeps one widget's colours out of another's: when an id is drawn
/// as a button in one frame and as a tab in the next, the tab starts at rest
/// rather than easing out of the button's colour.
///
/// A row of a list should have an id made from what the row shows
/// ([`WidgetId::hashed`], or [`UiContext::keyed`](crate::UiContext::keyed)
/// with the façade), not from its place: with places for ids, a row put in at
/// the top hands every row below it its neighbour's transition.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct AnimId {
    /// The kind of widget, such as `"Button"`.
    pub kind: &'static str,
    /// The widget.
    pub widget: WidgetId,
}

impl AnimId {
    /// The transitions of `widget`, a widget of `kind`.
    pub fn new(kind: &'static str, widget: impl Into<WidgetId>) -> Self {
        Self {
            kind,
            widget: widget.into(),
        }
    }
}

/// A value that can be drawn part way to another.
trait Tween: Copy + PartialEq {
    fn between(from: Self, to: Self, t: f32) -> Self;
}

impl Tween for f32 {
    fn between(from: Self, to: Self, t: f32) -> Self {
        lerp(from, to, t)
    }
}

impl Tween for [f32; 4] {
    fn between(from: Self, to: Self, t: f32) -> Self {
        lerp_color(from, to, t)
    }
}

/// One transition: walks `start`→`target` as `t` advances to the duration.
#[derive(Debug, Clone, Copy)]
struct Transition<T> {
    start: T,
    target: T,
    t: f32,
    /// The frame it was last drawn in.
    drawn: u64,
}

impl<T: Tween> Transition<T> {
    fn at_rest(target: T, duration: f32, frame: u64) -> Self {
        Self {
            start: target,
            target,
            t: duration.max(0.0),
            drawn: frame,
        }
    }

    fn current(&self, easing: Easing, duration: f32) -> T {
        let progress = if duration <= 0.0 {
            1.0
        } else {
            self.t / duration
        };
        T::between(self.start, self.target, ease(easing, progress))
    }

    /// Walk on by `dt` toward `target`, starting over from what is shown now
    /// if that is a new one.
    fn advance(&mut self, target: T, dt: f32, duration: f32, easing: Easing) {
        if self.target != target {
            self.start = self.current(easing, duration);
            self.target = target;
            self.t = 0.0;
        }
        if dt > 0.0 {
            self.t += dt;
            if self.t >= duration {
                self.t = duration;
                self.start = target; // settle exactly
            }
        }
    }
}

type Key = (AnimId, AnimSlot);
type Transitions<T> = HashMap<Key, Transition<T>, FxBuildHasher>;

/// Caller-owned store of in-flight hover/press transitions.
///
/// Construct with [`new`](Self::new), [`tick`](Self::tick) once per frame with
/// the frame delta, and thread `&mut` into widgets (via
/// [`DrawContext::with_animations`](crate::DrawContext::with_animations) or the
/// `UiContext` façade).
///
/// A transition lives as long as its widget is drawn: one missed frame drops
/// it, and the widget starts at rest when it comes back. [`cancel`](Self::cancel)
/// drops it sooner.
#[derive(Debug, Default)]
pub struct AnimationState {
    colors: Transitions<[f32; 4]>,
    scalars: Transitions<f32>,
    /// Counts [`tick`](Self::tick)s.
    frame: u64,
    dt: f32,
    /// Time left until the first transition drawn this frame finishes. Reset by
    /// `tick`; read through [`pending_deadline`](Self::pending_deadline).
    pending_deadline: Option<f32>,
    /// What was asked for twice this frame.
    duplicates: HashSet<Key, FxBuildHasher>,
    warned_duplicate: bool,
}

impl AnimationState {
    /// A fresh, empty animation store.
    pub fn new() -> Self {
        Self::default()
    }

    /// Advance the frame clock by `dt` seconds. Call **once per frame** before
    /// drawing. Also drops the transitions that weren't drawn last frame (so a
    /// UI whose widget set changes doesn't accumulate stale entries).
    pub fn tick(&mut self, dt: f32) {
        // Keep only what was drawn last frame; this frame's draws re-insert.
        let last = self.frame;
        self.colors.retain(|_, a| a.drawn == last);
        self.scalars.retain(|_, a| a.drawn == last);
        self.duplicates.clear();
        self.frame += 1;
        self.dt = dt.max(0.0);
        self.pending_deadline = None;
    }

    /// After this frame's draws: whether any transition is still in flight,
    /// and, if so, the earliest time (seconds from now) at which one finishes.
    /// `None` when everything has settled.
    pub fn pending_deadline(&self) -> Option<f32> {
        self.pending_deadline
    }

    /// Ease the stored color for `(id, slot)` toward `target` and return the
    /// value to draw this frame.
    ///
    /// - First time a key is seen (or `duration <= 0`): returns `target`
    ///   immediately (no fade-in pop, snap-to when disabled).
    /// - `dt == 0`: returns the stored value unchanged.
    /// - Otherwise advances by the frame `dt` along `easing`; a settled
    ///   transition returns `target` bit-for-bit.
    /// - Asked for again in the same frame, two widgets share an id: only the
    ///   first eases, the second gets its `target`, and the key is among the
    ///   [`duplicates`](Self::duplicates).
    pub fn animate_color(
        &mut self,
        id: AnimId,
        slot: AnimSlot,
        target: [f32; 4],
        duration: f32,
        easing: Easing,
    ) -> [f32; 4] {
        let clock = (self.frame, self.dt);
        let step = step(
            &mut self.colors,
            (id, slot),
            clock,
            target,
            duration,
            easing,
        );
        self.note((id, slot), step)
    }

    /// Scalar counterpart of [`animate_color`](Self::animate_color) — e.g. a
    /// hover overlay's alpha walking `0.0 ↔ 1.0`.
    pub fn animate_scalar(
        &mut self,
        id: AnimId,
        slot: AnimSlot,
        target: f32,
        duration: f32,
        easing: Easing,
    ) -> f32 {
        let clock = (self.frame, self.dt);
        let step = step(
            &mut self.scalars,
            (id, slot),
            clock,
            target,
            duration,
            easing,
        );
        self.note((id, slot), step)
    }

    /// Record what a [`step`] found, and return the value to draw.
    fn note<T>(&mut self, key: Key, step: Step<T>) -> T {
        match step {
            Step::Resting(value) => value,
            Step::Moving(value, remaining) => {
                let earliest = self
                    .pending_deadline
                    .map_or(remaining, |d| d.min(remaining));
                self.pending_deadline = Some(earliest);
                value
            }
            Step::Duplicate(value) => {
                self.duplicates.insert(key);
                if !std::mem::replace(&mut self.warned_duplicate, true) {
                    log::warn!(
                        "wgpu-gameui: two animated widgets drew as {:?} in one frame, and only the first is animated. Give each its own id (or call AnimationState::tick once per frame, if it isn't).",
                        key.0
                    );
                }
                value
            }
        }
    }

    /// The transitions asked for more than once since the last
    /// [`tick`](Self::tick): widgets of one kind that share an id. Each is
    /// listed once, in no order.
    pub fn duplicates(&self) -> impl Iterator<Item = (AnimId, AnimSlot)> + '_ {
        self.duplicates.iter().copied()
    }

    /// Forget every transition of `widget`, of any kind: the next time it is
    /// drawn it is at rest, at its target. For a widget that shows something
    /// else from one frame to the next, and should not ease between the two.
    pub fn cancel(&mut self, widget: impl Into<WidgetId>) {
        let widget = widget.into();
        self.colors.retain(|(id, _), _| id.widget != widget);
        self.scalars.retain(|(id, _), _| id.widget != widget);
    }

    /// Forget every transition: the next frame is drawn at rest, as after a
    /// change of theme or screen.
    pub fn cancel_all(&mut self) {
        self.colors.clear();
        self.scalars.clear();
    }

    /// Number of transitions tracked, in flight or settled.
    pub fn len(&self) -> usize {
        self.colors.len() + self.scalars.len()
    }

    /// Whether nothing is currently tracked.
    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}

/// What to draw for one transition this frame.
enum Step<T> {
    Resting(T),
    /// Still on its way, for this many seconds more.
    Moving(T, f32),
    /// Drawn already this frame.
    Duplicate(T),
}

fn step<T: Tween>(
    transitions: &mut Transitions<T>,
    key: Key,
    (frame, dt): (u64, f32),
    target: T,
    duration: f32,
    easing: Easing,
) -> Step<T> {
    let transition = match transitions.entry(key) {
        // First sight: appear at rest on the target.
        Entry::Vacant(entry) => {
            entry.insert(Transition::at_rest(target, duration, frame));
            return Step::Resting(target);
        }
        Entry::Occupied(entry) => entry.into_mut(),
    };
    if transition.drawn == frame {
        return Step::Duplicate(target);
    }
    if duration <= 0.0 {
        *transition = Transition::at_rest(target, duration, frame);
        return Step::Resting(target);
    }
    transition.drawn = frame;
    transition.advance(target, dt, duration, easing);
    let value = transition.current(easing, duration);
    if transition.t < duration {
        Step::Moving(value, duration - transition.t)
    } else {
        Step::Resting(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DUR: f32 = 0.1;
    const RED: [f32; 4] = [1.0, 0.0, 0.0, 1.0];
    const BLUE: [f32; 4] = [0.0, 0.0, 1.0, 1.0];

    fn id(widget: u64) -> AnimId {
        AnimId::new("test", widget)
    }

    #[test]
    fn ease_endpoints_and_clamp() {
        for e in [
            Easing::Linear,
            Easing::EaseIn,
            Easing::EaseOut,
            Easing::EaseInOut,
        ] {
            assert_eq!(ease(e, 0.0), 0.0, "{e:?} at 0");
            assert_eq!(ease(e, 1.0), 1.0, "{e:?} at 1");
            assert_eq!(ease(e, -5.0), 0.0, "{e:?} clamps low");
            assert_eq!(ease(e, 5.0), 1.0, "{e:?} clamps high");
        }
        assert_eq!(ease(Easing::Linear, 0.42), 0.42);
    }

    #[test]
    fn ease_is_monotonic() {
        for e in [
            Easing::Linear,
            Easing::EaseIn,
            Easing::EaseOut,
            Easing::EaseInOut,
        ] {
            let mut prev = -1.0;
            for i in 0..=20 {
                let v = ease(e, i as f32 / 20.0);
                assert!(v >= prev - 1e-6, "{e:?} not monotonic at {i}");
                prev = v;
            }
        }
    }

    #[test]
    fn lerp_endpoint_snap_is_bit_exact() {
        assert_eq!(lerp(3.0, 9.0, 0.0), 3.0);
        assert_eq!(lerp(3.0, 9.0, 1.0), 9.0);
        assert_eq!(lerp(3.0, 9.0, -0.1), 3.0);
        assert_eq!(lerp(3.0, 9.0, 1.1), 9.0);
        assert_eq!(lerp(3.0, 9.0, 0.5), 6.0);
        assert_eq!(lerp_color(RED, BLUE, 0.0), RED);
        assert_eq!(lerp_color(RED, BLUE, 1.0), BLUE);
        assert_eq!(lerp_color(RED, BLUE, 0.5), [0.5, 0.0, 0.5, 1.0]);
    }

    #[test]
    fn first_sight_returns_target_exactly() {
        let mut a = AnimationState::new();
        a.tick(1.0 / 60.0);
        assert_eq!(
            a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::EaseOut),
            RED
        );
    }

    #[test]
    fn zero_duration_snaps() {
        let mut a = AnimationState::new();
        a.tick(1.0 / 60.0);
        // First sight settled at RED.
        assert_eq!(
            a.animate_color(id(1), AnimSlot::Bg, RED, 0.0, Easing::EaseOut),
            RED
        );
        a.tick(1.0 / 60.0);
        // Target jumps to BLUE with duration 0 → snaps immediately.
        assert_eq!(
            a.animate_color(id(1), AnimSlot::Bg, BLUE, 0.0, Easing::EaseOut),
            BLUE
        );
    }

    #[test]
    fn transition_is_intermediate_then_settles() {
        let mut a = AnimationState::new();
        // Frame 1: settle at RED.
        a.tick(0.0);
        assert_eq!(
            a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear),
            RED
        );
        // Frame 2: target → BLUE, advance half the duration → strictly between.
        a.tick(DUR / 2.0);
        let mid = a.animate_color(id(1), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
        assert!(mid != RED && mid != BLUE, "mid-transition: {mid:?}");
        assert!(mid[2] > 0.0 && mid[2] < 1.0, "blue channel mid: {mid:?}");
        // Frame 3: advance past the end → settles exactly on BLUE.
        a.tick(DUR);
        let done = a.animate_color(id(1), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
        assert_eq!(done, BLUE);
    }

    #[test]
    fn dt_zero_holds_stored_value() {
        let mut a = AnimationState::new();
        a.tick(0.0);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        a.tick(DUR / 2.0);
        let mid = a.animate_color(id(1), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
        // dt==0 next frame: same target, value must not move.
        a.tick(0.0);
        let held = a.animate_color(id(1), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
        assert_eq!(held, mid, "dt==0 must hold the stored value");
    }

    #[test]
    fn retarget_midflight_rebases_smoothly() {
        let mut a = AnimationState::new();
        a.tick(0.0);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        a.tick(DUR / 2.0);
        let mid = a.animate_color(id(1), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
        // Reverse the target back to RED from the mid value — no jump.
        a.tick(0.0);
        let after = a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        assert_eq!(
            after, mid,
            "retarget on dt==0 must start from current value"
        );
    }

    #[test]
    fn scalar_overlay_alpha_animates() {
        let mut a = AnimationState::new();
        a.tick(0.0);
        assert_eq!(
            a.animate_scalar(id(7), AnimSlot::Overlay, 0.0, DUR, Easing::Linear),
            0.0
        );
        a.tick(DUR / 2.0);
        let mid = a.animate_scalar(id(7), AnimSlot::Overlay, 1.0, DUR, Easing::Linear);
        assert!(mid > 0.0 && mid < 1.0, "alpha mid: {mid}");
    }

    #[test]
    fn tick_reaps_undrawn_entries() {
        let mut a = AnimationState::new();
        a.tick(1.0 / 60.0);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        a.animate_color(id(2), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
        assert_eq!(a.len(), 2);
        // Next frame: only redraw id 1. id 2 wasn't drawn → reaped on the tick
        // after that.
        a.tick(1.0 / 60.0);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        a.tick(1.0 / 60.0);
        assert_eq!(a.len(), 1, "undrawn entry should be reaped");
    }

    #[test]
    fn distinct_slots_are_independent() {
        let mut a = AnimationState::new();
        a.tick(0.0);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        a.animate_color(id(1), AnimSlot::Border, BLUE, DUR, Easing::Linear);
        assert_eq!(a.len(), 2, "same id, two slots = two transitions");
    }

    /// Red at rest, then a frame `dt` later in which `next` is drawn blue.
    fn red_then_blue(a: &mut AnimationState, next: AnimId) -> [f32; 4] {
        a.tick(0.0);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        a.tick(DUR / 2.0);
        a.animate_color(next, AnimSlot::Bg, BLUE, DUR, Easing::Linear)
    }

    #[test]
    fn another_kind_of_widget_with_the_same_id_starts_at_rest() {
        let mut a = AnimationState::new();
        assert_ne!(red_then_blue(&mut a, id(1)), BLUE, "the same one eases");
        assert_eq!(red_then_blue(&mut a, AnimId::new("other", 1)), BLUE);
        assert_eq!(a.duplicates().count(), 0);
    }

    #[test]
    fn two_widgets_with_one_id_are_reported_and_settle() {
        let mut a = AnimationState::new();
        for frame in 0..4 {
            a.tick(DUR);
            let first = a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
            let second = a.animate_color(id(1), AnimSlot::Bg, BLUE, DUR, Easing::Linear);
            assert_eq!((first, second), (RED, BLUE), "frame {frame}");
            // They don't pull one transition back and forth for ever.
            assert_eq!(a.pending_deadline(), None, "frame {frame}");
            let duplicates: Vec<_> = a.duplicates().collect();
            assert_eq!(duplicates, [(id(1), AnimSlot::Bg)]);
        }
        a.tick(DUR);
        a.animate_color(id(1), AnimSlot::Bg, RED, DUR, Easing::Linear);
        assert_eq!(a.duplicates().count(), 0, "a frame's own");
    }

    #[test]
    fn a_cancelled_widget_is_drawn_at_rest() {
        let start = |a: &mut AnimationState| {
            a.tick(0.0);
            for widget in [1, 2] {
                a.animate_color(id(widget), AnimSlot::Bg, RED, DUR, Easing::Linear);
                a.animate_scalar(id(widget), AnimSlot::Overlay, 0.0, DUR, Easing::Linear);
            }
            a.tick(DUR / 2.0);
        };
        let draw = |a: &mut AnimationState, widget| {
            (
                a.animate_color(id(widget), AnimSlot::Bg, BLUE, DUR, Easing::Linear),
                a.animate_scalar(id(widget), AnimSlot::Overlay, 1.0, DUR, Easing::Linear),
            )
        };
        let mut a = AnimationState::new();
        start(&mut a);
        a.cancel(1u64);
        assert_eq!(draw(&mut a, 1), (BLUE, 1.0));
        assert_eq!(draw(&mut a, 2).1, 0.5, "the other goes on");
        start(&mut a);
        a.cancel_all();
        assert!(a.is_empty());
        assert_eq!(draw(&mut a, 2), (BLUE, 1.0));
    }
}

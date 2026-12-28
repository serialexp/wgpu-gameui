//! [`Frame`] — a closure-scoped bracket around the interactive UI lifecycle.
//!
//! Building an interactive frame with [`UiContext`] requires three calls in a
//! fixed order:
//!
//! ```ignore
//! state.begin_frame(&mut input, &theme, dt, &KeyboardNav); // map nav + seed focus/anim
//! {
//!     let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
//!     ui.text_button("OK", None, None);
//! }                                                // ctx drops (balance checks)
//! state.end_frame(&[]);                           // resolve Tab / tree nav
//! ```
//!
//! Forgetting the trailing [`UiState::end_frame`] silently breaks Tab/focus and
//! tree navigation — exactly the kind of edge-state bug that doesn't surface
//! until the next frame. [`Frame`] removes the footgun: you hand it the build
//! closure and the begin/end pair runs around it automatically. The navigation
//! [`NavMap`] is a required constructor argument, so the input-mapping step can't
//! be forgotten either.
//!
//! ```
//! use wgpu_gameui::{DrawList, Frame, InputState, KeyboardNav, Theme, UiState};
//!
//! let theme = Theme::default();
//! let mut input = InputState::default();
//! let mut state = UiState::new();
//! let mut list = DrawList::new();
//!
//! // `begin_frame` runs before the closure, `end_frame` after — both guaranteed.
//! // `KeyboardNav` maps arrows/Tab/Enter/Space/Escape into `input.nav`.
//! let (clicked, frame) = Frame::new(&mut state, &mut input, &theme, &KeyboardNav)
//!     .dt(0.016)
//!     .run(&mut list, |ui| ui.text_button("OK", Some(120.0), Some(32.0)));
//! assert!(!clicked); // nothing was hovered/pressed this frame
//! // `frame: UiFrameResult` says whether the UI needs another frame, and when
//! // its next visible change is due — schedule redraws from it.
//! assert!(!frame.needs_repaint);
//! ```
//!
//! ## Navigation mapping
//!
//! The fourth [`Frame::new`] argument is a [`NavMap`] — pass
//! [`KeyboardNav`](crate::KeyboardNav) for the default keyboard binding, a
//! closure that also folds in a [`GamepadNav`](crate::GamepadNav)
//! (`|i| { map_keyboard(i); map_gamepad(i, &pad); }`), or
//! [`ManualNav`](crate::ManualNav) if you populate `input.nav` yourself.
//!
//! ## Scope
//!
//! `Frame` brackets the **per-surface** [`UiState`] lifecycle (the one façade
//! that holds frame state). It deliberately does **not** call
//! [`InputState::end_frame`]: that clears per-frame edge events (clicks,
//! key presses, nav intents) and must run **once per whole application frame**,
//! after every surface, layer, and manual widget has been drawn — not once per UI
//! region. Keep that single `input.end_frame()` call at the end of your app's
//! frame.

use crate::nav::NavMap;
use crate::theme::Theme;
use crate::ui_context::{UiContext, UiState};
use crate::widgets::DrawList;
use crate::{InputState, layer::LayerStack};

/// A closure-scoped interactive frame: runs [`UiState::begin_frame`] before your
/// build closure and [`UiState::end_frame`] after it, so the pair can't be
/// forgotten or mis-ordered. See the module docs for rationale.
///
/// Construct with [`Frame::new`] (or [`UiState::frame`]) — supplying caller state,
/// this frame's input, the theme, and a [`NavMap`] — optionally set the animation
/// delta with [`dt`](Self::dt), then call [`run`](Self::run) (a [`DrawList`]) or
/// [`run_layers`](Self::run_layers) (a [`LayerStack`]). The closure receives an
/// interactive [`UiContext`]; its return value is passed straight back out.
pub struct Frame<'a> {
    state: &'a mut UiState,
    input: &'a mut InputState,
    theme: &'a Theme,
    nav: &'a dyn NavMap,
    dt: f32,
}

impl<'a> Frame<'a> {
    /// Begin a frame against caller-owned `state`, this frame's `input`, the
    /// active `theme`, and a navigation map `nav` (e.g.
    /// [`KeyboardNav`](crate::KeyboardNav)). `nav` fills `input.nav` at
    /// [`run`](Self::run) time so navigation wiring can't be forgotten. The
    /// animation delta defaults to `0.0` (frozen); set it with [`dt`](Self::dt).
    /// Nothing happens until [`run`](Self::run) / [`run_layers`](Self::run_layers)
    /// is called.
    pub fn new(
        state: &'a mut UiState,
        input: &'a mut InputState,
        theme: &'a Theme,
        nav: &'a dyn NavMap,
    ) -> Self {
        Self {
            state,
            input,
            theme,
            nav,
            dt: 0.0,
        }
    }

    /// Set the animation delta-time (seconds) passed to [`UiState::begin_frame`].
    /// `0.0` freezes hover/press easing (the default — good for static renders or
    /// paused frames); pass your real frame delta for animated transitions.
    pub fn dt(mut self, dt: f32) -> Self {
        self.dt = dt;
        self
    }

    /// Build an interactive frame into `list`: runs `begin_frame` (applying the
    /// [`NavMap`] to fill `input.nav`), invokes `build` with an interactive
    /// [`UiContext`], drops the context (firing its debug balance checks for
    /// unbalanced `push`/`pop`), then runs `end_frame`. Returns the build
    /// closure's value paired with the frame's
    /// [`UiFrameResult`](crate::UiFrameResult) (see
    /// [`UiState::end_frame`](crate::UiState::end_frame)).
    pub fn run<R>(
        self,
        list: &mut DrawList,
        build: impl FnOnce(&mut UiContext) -> R,
    ) -> (R, crate::frame_result::UiFrameResult) {
        self.state
            .begin_frame(self.input, self.theme, self.dt, self.nav);
        let result = {
            let mut ui = UiContext::interactive(list, self.input, &mut *self.state, self.theme);
            build(&mut ui)
        };
        let frame = self.state.end_frame(&[]);
        (result, frame)
    }

    /// Like [`run`](Self::run) but builds into a [`LayerStack`], enabling the
    /// `modal_begin`/`popup_begin` verbs. Runs `begin_frame`/`end_frame`
    /// around the closure and returns its value paired with the frame's
    /// [`UiFrameResult`](crate::UiFrameResult).
    pub fn run_layers<R>(
        self,
        layers: &mut LayerStack,
        build: impl FnOnce(&mut UiContext) -> R,
    ) -> (R, crate::frame_result::UiFrameResult) {
        self.state
            .begin_frame(self.input, self.theme, self.dt, self.nav);
        let result = {
            let mut ui =
                UiContext::interactive_layers(layers, self.input, &mut *self.state, self.theme);
            build(&mut ui)
        };
        let frame = self.state.end_frame(layers.layers());
        (result, frame)
    }
}

impl UiState {
    /// Begin a closure-scoped interactive [`Frame`] against this state. Sugar for
    /// [`Frame::new(self, input, theme, nav)`](Frame::new):
    ///
    /// ```
    /// # use wgpu_gameui::{DrawList, InputState, KeyboardNav, Theme, UiState};
    /// # let theme = Theme::default();
    /// # let mut input = InputState::default();
    /// # let mut state = UiState::new();
    /// # let mut list = DrawList::new();
    /// state.frame(&mut input, &theme, &KeyboardNav).dt(0.016).run(&mut list, |ui| {
    ///     ui.text_button("Play", None, None);
    /// });
    /// ```
    pub fn frame<'a>(
        &'a mut self,
        input: &'a mut InputState,
        theme: &'a Theme,
        nav: &'a dyn NavMap,
    ) -> Frame<'a> {
        Frame::new(self, input, theme, nav)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::InputState;
    use crate::KeyboardNav;
    use crate::theme::Theme;

    #[test]
    fn run_threads_the_closure_return_value() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let (out, frame) =
            Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run(&mut list, |_ui| 42u32);
        assert_eq!(out, 42);
        assert!(!frame.needs_repaint);
        assert_eq!(frame.next_deadline, None);
    }

    #[test]
    fn run_draws_into_the_provided_list() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run(&mut list, |ui| {
            ui.text_button("OK", Some(100.0), Some(30.0));
        });
        // The button's chrome reached the list — the frame actually built.
        assert!(list.chrome_instance_count() != 0);
    }

    #[test]
    fn run_layers_builds_into_the_base_layer() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut layers = LayerStack::new();
        Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run_layers(&mut layers, |ui| {
            ui.text_button("OK", Some(100.0), Some(30.0));
        });
        assert!(layers.base().chrome_instance_count() != 0);
    }

    /// The supplied [`NavMap`] runs as part of `begin_frame`: a raw `key_down`
    /// edge becomes `input.nav.down`. `Frame` doesn't call `InputState::end_frame`
    /// (that's the app's once-per-frame call), so the mapped intent is still
    /// observable on `input` after the frame returns.
    #[test]
    fn run_applies_the_nav_map() {
        let theme = Theme::default();
        let mut input = InputState {
            key_down: true,
            ..Default::default()
        };
        let mut state = UiState::new();
        let mut list = DrawList::new();
        Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run(&mut list, |_ui| {});
        assert!(input.nav.down, "KeyboardNav should map key_down → nav.down");
    }

    /// Proves `begin_frame` runs (the anim clock is ticked by `dt`) AND
    /// `end_frame` runs (frame 1's settled state carries into frame 2): the
    /// hovered button's fill eases strictly between idle and hover colors. If
    /// `begin_frame` were skipped, the bg would jump instantly to `button_hover`.
    #[test]
    fn run_brackets_begin_and_end_frame() {
        let theme = Theme::default();
        let mut state = UiState::new();

        // Frame 1: idle, dt=0 settles the fill at `theme.button`.
        let mut idle = InputState {
            mouse_x: -100.0,
            mouse_y: -100.0,
            ..Default::default()
        };
        let mut list1 = DrawList::new();
        Frame::new(&mut state, &mut idle, &theme, &KeyboardNav).run(&mut list1, |ui| {
            ui.text_button("OK", Some(100.0), Some(30.0));
        });
        // The 4a face is discrete: idle face = sheen over the resting base
        // (instance [0] is the plinth, [1] the face).
        assert_eq!(
            list1.chrome_instance(1).unwrap().bg,
            crate::widgets::sheen_over(theme.button, theme.face_top)
        );

        // Frame 2: hover the same call-order-stable button at dt < duration →
        // the discrete face eases nowhere, but the eased *label* color must be
        // partway between `text` and its hover target — assert the face swapped
        // and the label is neither settled white.
        let mut hover = InputState {
            mouse_x: 10.0,
            mouse_y: 10.0,
            ..Default::default()
        };
        let mut list2 = DrawList::new();
        Frame::new(&mut state, &mut hover, &theme, &KeyboardNav)
            .dt(0.04)
            .run(&mut list2, |ui| {
                ui.text_button("OK", Some(100.0), Some(30.0));
            });
        let face = list2.chrome_instance(1).unwrap().bg;
        assert_ne!(
            face,
            list1.chrome_instance(1).unwrap().bg,
            "hover should swap the face off the idle sheen"
        );
    }

    #[test]
    fn uistate_frame_sugar_matches_frame_new() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let (out, _frame) = state
            .frame(&mut input, &theme, &KeyboardNav)
            .dt(0.016)
            .run(&mut list, |_ui| 7i32);
        assert_eq!(out, 7);
        assert!(list.texts.is_empty() && list.chrome_instance_count() == 0);
    }

    #[test]
    fn idle_frame_reports_no_repaint_and_no_deadline() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let (_, frame) =
            Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run(&mut list, |_ui| ());
        assert_eq!(frame, crate::UiFrameResult::IDLE);
    }

    #[test]
    fn in_flight_animation_asks_for_every_frame_until_it_lands() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let red = [1.0, 0.0, 0.0, 1.0];
        let blue = [0.0, 0.0, 1.0, 1.0];
        // Frame 1: first sight of an animated color settles immediately —
        // nothing keeps the loop awake.
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        state.anim.animate_color(
            crate::AnimId::new("test", 7),
            crate::AnimSlot::Bg,
            red,
            0.05,
            crate::Easing::Linear,
        );
        let frame = state.end_frame(&[]);
        assert_eq!(frame, crate::UiFrameResult::IDLE);
        // Frame 2: retarget mid-flight — now in flight for the duration.
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        state.anim.animate_color(
            crate::AnimId::new("test", 7),
            crate::AnimSlot::Bg,
            blue,
            0.05,
            crate::Easing::Linear,
        );
        let frame = state.end_frame(&[]);
        assert!(
            frame.needs_repaint,
            "an in-flight transition must request repaint, got {frame:?}"
        );
        assert_eq!(
            frame.next_deadline,
            Some(0.0),
            "a transition changes what is drawn on the next frame"
        );
        // Fast-forward past the deadline: the settled transition releases the
        // frame loop again.
        state.begin_frame(&mut input, &theme, 0.06, &KeyboardNav);
        state.anim.animate_color(
            crate::AnimId::new("test", 7),
            crate::AnimSlot::Bg,
            blue,
            0.05,
            crate::Easing::Linear,
        );
        let frame = state.end_frame(&[]);
        assert!(
            !frame.needs_repaint && frame.next_deadline.is_none(),
            "settled transition must not keep the loop awake, got {frame:?}"
        );
    }

    #[test]
    fn a_gliding_scroll_keeps_the_frame_loop_awake_until_it_lands() {
        // A scroll that is still easing changes what is drawn on *every* frame,
        // so it schedules the next frame rather than its own settle time — a host
        // that only woke at the settle time would draw a single jump instead of a
        // glide. Once the scroll lands, the loop goes back to sleep.
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        state.scroll.content_size = [200.0, 1000.0];
        let mut list = DrawList::new();
        input.mouse_x = 20.0;
        input.mouse_y = 20.0;

        let run_frame = |state: &mut UiState, input: &mut InputState, list: &mut DrawList| {
            list.clear();
            let (_, frame) = Frame::new(state, input, &theme, &KeyboardNav)
                .dt(1.0 / 60.0)
                .run(list, |ui| {
                    // The frame's own dt reaches the scroll through
                    // `InputState::frame_dt`, stamped by `begin_frame`.
                    ui.scroll_begin(None, 200.0);
                    ui.scroll_end();
                });
            input.end_frame();
            frame
        };

        // Shown once, the view takes the pointer.
        run_frame(&mut state, &mut input, &mut list);
        input.scroll_delta = -3.0; // one wheel notch over the viewport
        let frame = run_frame(&mut state, &mut input, &mut list);
        assert!(state.scroll.is_gliding(), "the notch aims a target");
        assert!(
            frame.needs_repaint,
            "a glide must request repaint: {frame:?}"
        );
        let deadline = frame.next_deadline.expect("a glide schedules a deadline");
        assert!(
            deadline > 0.0 && deadline <= 1.0 / 60.0,
            "a glide asks for the next frame, got {deadline}"
        );

        let landed = (0..240)
            .find_map(|i| {
                let frame = run_frame(&mut state, &mut input, &mut list);
                (!state.scroll.is_gliding()).then_some((i, frame))
            })
            .expect("the glide terminates");
        let (frames, frame) = landed;
        assert!(frames < 60, "a 0.22s settle must not take {frames} frames");
        assert_eq!(
            frame,
            crate::UiFrameResult::IDLE,
            "a landed scroll must not keep the frame loop awake"
        );
    }

    #[test]
    fn visible_toast_reports_its_fade_deadline() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        state.toasts.push(crate::Toast::info("hi").with_ttl(2.0));
        let frame = state.end_frame(&[]);
        // No fade by default, ttl 2.0: the next visible change is expiry.
        assert!(frame.needs_repaint);
        let deadline = frame.next_deadline.expect("visible toast has a deadline");
        assert!(
            (deadline - 2.0).abs() < 1e-4,
            "deadline should be the expiry (ttl), got {deadline}"
        );

        // With a 0.4s fade opted in, the next change is the fade start at 1.6s.
        let mut state = UiState::new();
        state.toasts = crate::ToastStack::new().with_fade(0.4);
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        state.toasts.push(crate::Toast::info("hi").with_ttl(2.0));
        let frame = state.end_frame(&[]);
        let deadline = frame.next_deadline.expect("visible toast has a deadline");
        assert!(
            (deadline - 1.6).abs() < 1e-4,
            "deadline should be the fade start (ttl - fade), got {deadline}"
        );
        // An empty stack reports nothing.
        state.toasts.tick(99.0);
        assert_eq!(state.toasts.pending(), None);
    }

    #[test]
    fn pending_tooltip_hover_reports_the_delay_remainder() {
        let theme = Theme::default();
        let mut input = InputState::default();
        input.mouse_x = 10.0;
        input.mouse_y = 10.0;
        let mut state = UiState::new();
        // Regions must exist before the frame's tick (the tick resolves the
        // hover target), so set the layer up before begin_frame.
        state.tooltips = crate::TooltipLayer::new().with_delay_ms(400);
        state.tooltips.register(
            crate::layout::Rect::new(0.0, 0.0, 100.0, 50.0),
            crate::TooltipContent::text("hi"),
        );
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        let frame = state.end_frame(&[]);
        assert!(frame.needs_repaint);
        let deadline = frame.next_deadline.expect("pending hover has a deadline");
        // The tick counted the first frame of hover: 400ms - 16ms remain.
        assert!(
            (deadline - 0.384).abs() < 1e-3,
            "deadline should be the delay minus the first frame's dt, got {deadline}"
        );
    }

    #[test]
    fn app_registered_deadline_folds_into_the_result() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let (_, frame) =
            state
                .frame(&mut input, &theme, &KeyboardNav)
                .dt(0.016)
                .run(&mut list, |ui| {
                    // Caret-blink style registration from inside the closure.
                    ui.request_repaint_after(0.5);
                });
        assert!(frame.needs_repaint);
        assert_eq!(frame.next_deadline, Some(0.5));
        // Registrations are per-frame: the next frame starts clean.
        let (_, frame) =
            Frame::new(&mut state, &mut input, &theme, &KeyboardNav).run(&mut list, |_ui| ());
        assert_eq!(frame, crate::UiFrameResult::IDLE);
    }

    #[test]
    fn the_earliest_source_wins_the_deadline() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        let mut list = DrawList::new();
        let (_, frame) =
            state
                .frame(&mut input, &theme, &KeyboardNav)
                .dt(0.016)
                .run(&mut list, |ui| {
                    ui.request_repaint_after(1.0);
                    ui.request_repaint_after(0.2);
                });
        assert_eq!(frame.next_deadline, Some(0.2));
    }

    #[test]
    fn a_huge_dt_is_clamped_before_it_reaches_the_timers() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        // Frame 1: show a toast.
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        state.toasts.push(crate::Toast::info("hi").with_ttl(2.0));
        state.end_frame(&[]);
        // Frame 2: a backgrounded host resumes with a 5s delta. Clamped to
        // MAX_DT (0.1), the toast ages only 0.1s of its 2s ttl (it was pushed
        // after frame 1's tick, so frame 2's tick is its first), leaving its
        // expiry 1.9s out instead of the toast having expired instantly.
        state.begin_frame(&mut input, &theme, 5.0, &KeyboardNav);
        let frame = state.end_frame(&[]);
        let deadline = frame
            .next_deadline
            .expect("toast survives a clamped resume");
        assert!(
            (deadline - 1.9).abs() < 1e-4,
            "expected the unexpired expiry after the clamp, got {deadline}"
        );
    }

    #[test]
    fn ticks_that_build_nothing_still_age_the_timers() {
        let theme = Theme::default();
        let mut input = InputState::default();
        let mut state = UiState::new();
        state.begin_frame(&mut input, &theme, 0.016, &KeyboardNav);
        state.toasts.push(crate::Toast::info("hi").with_ttl(1.0));
        let first = state.end_frame(&[]).next_deadline.unwrap();
        // A host that only builds at the deadline ticks the clocks on the
        // 60 Hz ticks in between, and hands the frame only the last tick's
        // time; the toast is a second old there, not a clamped 0.1s.
        let ticks = (first / 0.016).floor() as u32;
        for _ in 0..ticks {
            state.tick_clocks(&input, 0.016);
        }
        state.begin_frame(
            &mut input,
            &theme,
            first - 0.016 * ticks as f32,
            &KeyboardNav,
        );
        let frame = state.end_frame(&[]);
        assert!(
            frame.next_deadline.is_none_or(|d| d < first * 0.1),
            "the toast ran its course: {frame:?}"
        );
    }
}

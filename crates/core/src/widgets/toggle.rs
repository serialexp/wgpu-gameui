//! Toggle switch — the design's slide switch (Gallery III "toggle").
//!
//! A pill (28×15 in Forge, sized by `SwitchWidth`/`SwitchHeight`): sunken dark trough when off, solid accent face when on, with
//! a light circular knob sliding between the ends. Click (or Space/Enter when
//! focused) flips it.

use crate::layout::Rect;
use crate::style::{StyleKey, StyleResolver};
use crate::text::TextBlock;

use super::material::draw_inset_shadow;
use super::{DrawContext, DrawList, FocusId};

/// A toggle switch widget. Persistent state (`on`) is caller-owned.
#[derive(Clone)]
pub struct Toggle {
    /// Stable focus id for the Tab ring / keyboard activation.
    focus_id: Option<FocusId>,
    /// Optional label drawn to the right of the switch.
    label: Option<String>,
}

impl Default for Toggle {
    fn default() -> Self {
        Self::new()
    }
}

impl Toggle {
    /// A bare switch.
    pub fn new() -> Self {
        Self {
            focus_id: None,
            label: None,
        }
    }

    /// Join the Tab ring under `id`; Space/Enter toggles while focused.
    pub fn focusable(mut self, id: FocusId) -> Self {
        self.focus_id = Some(id);
        self
    }

    /// The id set by [`focusable`](Self::focusable), if any.
    pub(crate) fn focus_id(&self) -> Option<FocusId> {
        self.focus_id
    }

    /// Draw a label to the right of the switch.
    pub fn label(mut self, label: impl Into<String>) -> Self {
        self.label = Some(label.into());
        self
    }

    /// Natural size: the switch, plus the label when set.
    pub fn intrinsic_size(&self, list: &mut DrawList, s: &StyleResolver) -> (f32, f32) {
        let mut w = s.scalar(StyleKey::SwitchWidth);
        if let Some(label) = &self.label {
            let block = s.text_block(label, 0.0, 0.0);
            w += 6.0 + list.measure_block(&block).0;
        }
        (
            w,
            s.scalar(StyleKey::SwitchHeight)
                .max(s.scalar(StyleKey::FontSize)),
        )
    }

    /// Draw the switch; returns the new state.
    pub fn draw(&self, on: bool, rect: Rect, ctx: &mut DrawContext) -> bool {
        ctx.area(rect, |ctx| self.draw_in_area(on, rect, ctx))
    }

    fn draw_in_area(&self, on: bool, rect: Rect, ctx: &mut DrawContext) -> bool {
        ctx.push_debug_scope_rect(
            crate::widgets::scope_name("Toggle", self.label.as_deref().unwrap_or("")),
            rect,
        );
        let input = ctx.input;
        let s = ctx.styles();
        let switch_h = s.scalar(StyleKey::SwitchHeight);
        let switch_rect = Rect::new(
            rect.x,
            rect.y,
            s.scalar(StyleKey::SwitchWidth).min(rect.width),
            switch_h.min(rect.height),
        );

        // Hit test the whole allocation (switch + label row).
        let hovered = rect.contains(input.mouse_x, input.mouse_y) && !input.mouse_consumed;
        if hovered {
            ctx.request_cursor(crate::CursorIcon::Pointer);
        }
        let clicked = hovered && input.mouse_clicked;

        let list = &mut *ctx.draw_list;
        // A pill: the theme's radius, never more than half the shorter side.
        let radius = s
            .scalar(StyleKey::PillRadius)
            .min(switch_rect.width.min(switch_rect.height) * 0.5);
        if on {
            let face = s.color(StyleKey::AccentFaceBottom);
            list.chrome_rect(switch_rect, radius, 1.0, face, [0.0, 0.0, 0.0, 0.65]);
        } else {
            let fill = s.color(StyleKey::InputBackground);
            list.chrome_rect(switch_rect, radius, 1.0, fill, [0.0, 0.0, 0.0, 0.65]);
        }
        // Inset shadow — always drawn (both on and off); the sunken track is
        // the toggle's depth cue regardless of state.
        draw_inset_shadow(list, &s, switch_rect, 3.0, 1.0);

        // Knob: a disc (height - 4: 11px in Forge's 15px track) at the active
        // end with the knob's vertical gradient and a 1px black border.
        let knob_d = (switch_rect.height - 4.0).max(0.0);
        let margin = 2.0;
        let knob_x = if on {
            switch_rect.x + switch_rect.width - knob_d - margin
        } else {
            switch_rect.x + margin
        };
        let cy = switch_rect.y + switch_rect.height * 0.5;
        list.chrome_rect_gradient(
            Rect::new(knob_x, cy - knob_d * 0.5, knob_d, knob_d),
            knob_d * 0.5,
            0.0,
            s.color(StyleKey::KnobTop),
            s.color(StyleKey::KnobBottom),
            [0.0; 4],
        );
        list.circle_outline(
            (knob_x + knob_d * 0.5, cy),
            knob_d * 0.5,
            1.0,
            [0.0, 0.0, 0.0, 0.6],
        );

        // Optional label.
        if let Some(label) = &self.label {
            let font_size = s.scalar(StyleKey::FontSize);
            let text_color = s.color(StyleKey::Text);
            let text_y = list.vcentered_text_y(
                rect.y,
                rect.height,
                font_size,
                s.theme().font.as_ref(),
                label,
            );
            list.text(
                TextBlock::new(label.as_str(), switch_rect.right() + 6.0, text_y)
                    .with_size(font_size)
                    .with_color_f32(text_color)
                    .with_font_opt(s.theme().font.clone()),
            );
        }

        // Keyboard focus + activation.
        let mut toggled = clicked;
        if let Some(id) = self.focus_id {
            ctx.register_focus(id);
            if clicked {
                ctx.focus.request(id);
            }
            if ctx.focus.is_focused(id) {
                if input.nav.confirm {
                    toggled = true;
                }
                ctx.draw_focus_ring(switch_rect);
            }
        }

        ctx.pop_debug_scope();
        toggled != on
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FocusState, InputState, Theme};

    fn ctx<'a>(
        list: &'a mut DrawList,
        focus: &'a mut FocusState,
        theme: &'a Theme,
        input: &'a InputState,
    ) -> DrawContext<'a> {
        DrawContext::new(list, focus, theme, input, 800.0, 600.0)
    }

    fn rect() -> Rect {
        Rect::new(10.0, 10.0, 60.0, 20.0)
    }

    fn click_at(x: f32, y: f32) -> InputState {
        InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_down: true,
            mouse_clicked: true,
            ..Default::default()
        }
    }

    /// The first chrome instance's (width, height, radius) for a drawn switch.
    fn trough(theme: &Theme) -> (f32, f32, f32) {
        let input = InputState::default();
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        Toggle::new().draw(
            true,
            Rect::new(0.0, 0.0, 100.0, 40.0),
            &mut ctx(&mut list, &mut focus, theme, &input),
        );
        let c = list.chrome_instance(0).unwrap();
        (c.rect[2], c.rect[3], c.radii[0])
    }

    #[test]
    fn switch_size_and_pill_radius_come_from_the_theme() {
        assert_eq!(trough(&Theme::forge()), (28.0, 15.0, 7.5));
        let (w, h, r) = trough(&Theme::overlay());
        assert_eq!((w, h), (46.0, 26.0));
        assert_eq!(r, 13.0, "fully round: clamped to half the height");
    }

    #[test]
    fn in_a_low_row_the_knob_shrinks_with_the_trough() {
        let theme = Theme::overlay();
        let input = InputState::default();
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        let row = Rect::new(0.0, 0.0, 60.0, 18.0);
        Toggle::new().draw(true, row, &mut ctx(&mut list, &mut focus, &theme, &input));
        for c in list.chrome_instances() {
            let [_, y, _, h] = c.rect;
            assert!(y >= row.y && y + h <= row.bottom(), "{:?}", c.rect);
        }
    }

    #[test]
    fn click_flips_the_state() {
        let theme = Theme::default();
        let input = click_at(12.0, 12.0);
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        let on = Toggle::new().draw(
            false,
            rect(),
            &mut ctx(&mut list, &mut focus, &theme, &input),
        );
        assert!(on, "clicking an off toggle turns it on");
    }

    #[test]
    fn draw_is_pure_no_state_leak() {
        // Same input, same output geometry — the widget keeps no state.
        let theme = Theme::default();
        let input = InputState::default();
        let mut a = DrawList::new();
        let mut focus = FocusState::new();
        Toggle::new().draw(true, rect(), &mut ctx(&mut a, &mut focus, &theme, &input));
        let mut b = DrawList::new();
        let mut focus = FocusState::new();
        Toggle::new().draw(true, rect(), &mut ctx(&mut b, &mut focus, &theme, &input));
        assert_eq!(a.chrome_instance_count(), b.chrome_instance_count());
    }

    #[test]
    fn on_switch_paints_accent_trough_off_paints_sunken() {
        let theme = Theme::default();
        let input = InputState::default();
        let mut on_list = DrawList::new();
        let mut focus = FocusState::new();
        Toggle::new().draw(
            true,
            rect(),
            &mut ctx(&mut on_list, &mut focus, &theme, &input),
        );
        let mut off_list = DrawList::new();
        let mut focus = FocusState::new();
        Toggle::new().draw(
            false,
            rect(),
            &mut ctx(&mut off_list, &mut focus, &theme, &input),
        );
        assert_eq!(
            on_list.chrome_instance(0).unwrap().bg,
            on_list.chrome_instance(0).unwrap().bg,
            "sanity"
        );
        assert_ne!(
            on_list.chrome_instance(0).unwrap().bg,
            off_list.chrome_instance(0).unwrap().bg,
            "on trough is the accent face, off is the sunken well"
        );
        // Both states draw the inset shadow (the track's depth cue is always
        // visible, matching the design), so chrome instance counts are equal.
        assert_eq!(
            off_list.chrome_instance_count(),
            on_list.chrome_instance_count(),
            "both states draw the same chrome (trough + inset shadow)"
        );
    }

    #[test]
    fn keyboard_toggles_only_when_focused() {
        let theme = Theme::default();
        let input = InputState {
            nav: crate::NavInput {
                confirm: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        let mut c = ctx(&mut list, &mut focus, &theme, &input);
        let out = Toggle::new().focusable(9).draw(false, rect(), &mut c);
        assert!(!out, "unfocused Space does nothing");

        // Focus it via a click, then Space toggles.
        let input = InputState {
            mouse_x: 12.0,
            mouse_y: 12.0,
            mouse_down: true,
            mouse_clicked: true,
            ..Default::default()
        };
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        let mut c = ctx(&mut list, &mut focus, &theme, &input);
        let _ = Toggle::new().focusable(9).draw(false, rect(), &mut c);
        assert!(focus.is_focused(9));
        let input = InputState {
            nav: crate::NavInput {
                confirm: true,
                ..Default::default()
            },
            ..Default::default()
        };
        let mut list = DrawList::new();
        let mut c = ctx(&mut list, &mut focus, &theme, &input);
        let out = Toggle::new().focusable(9).draw(false, rect(), &mut c);
        assert!(out, "focused Space toggles");
    }
}

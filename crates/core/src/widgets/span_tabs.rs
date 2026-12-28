//! Span tabs — a strip of equal-width view tabs spanning its whole width
//! (Forge `SpanTabs`: an app's "› Chat · ◫ Forum · ◧ Files" switcher).
//!
//! Each tab shares the width, holds an optional glyph, a label, an optional
//! count and an unsaved dot. The active tab is lit and sits two pixels lower
//! (on the strip's bottom rule); the others are sunken and sit two pixels
//! higher. Disabled tabs fade and don't click.

use crate::InputState;
use crate::layout::Rect;
use crate::shadow::{BoxShadow, CornerRadii};
use crate::style::{Ink, StyleKey, StyleResolver, TextSize};

use super::{DrawContext, DrawList, FocusId};

/// Space inside the strip's left and right edges, and between tabs.
const STRIP_PAD: f32 = 3.0;
const TAB_GAP: f32 = 1.0;
/// How far the active tab sits lower (and the others higher).
const STEP: f32 = 2.0;
/// What the label's side padding is short of the theme's
/// [`StyleKey::TabPadX`] (Forge's 10 px token draws 8 px here).
const TAB_PAD_INSET: f32 = 2.0;
/// Space between a tab's parts.
const PART_GAP: f32 = 6.0;
/// The glyph's size.
const GLYPH_SIZE: f32 = 10.0;
/// The unsaved dot's size.
const DOT: f32 = 5.0;

const DISABLED_ALPHA: f32 = 0.45;
/// The carve under a label (`--carve`).
const CARVE_ALPHA: u8 = 153;

/// One tab of a [`SpanTabs`] strip.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SpanTab<'a> {
    /// Its label.
    pub label: &'a str,
    /// A glyph before the label ("›", "◫").
    pub glyph: &'a str,
    /// A count after the label, if any.
    pub count: &'a str,
    /// Show the unsaved dot (only while it isn't the active tab).
    pub dirty: bool,
    /// Faded and not clickable.
    pub disabled: bool,
}

impl<'a> SpanTab<'a> {
    /// A tab labelled `label`.
    pub fn new(label: &'a str) -> Self {
        Self {
            label,
            ..Self::default()
        }
    }

    /// Put `glyph` before the label.
    pub fn glyph(mut self, glyph: &'a str) -> Self {
        self.glyph = glyph;
        self
    }

    /// Put `count` after the label.
    pub fn count(mut self, count: &'a str) -> Self {
        self.count = count;
        self
    }

    /// Show the unsaved dot.
    pub fn dirty(mut self, dirty: bool) -> Self {
        self.dirty = dirty;
        self
    }

    /// Fade it and ignore clicks.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }
}

/// A strip of equal-width view tabs.
#[derive(Clone, Copy, Debug)]
pub struct SpanTabs<'a> {
    tabs: &'a [SpanTab<'a>],
}

impl<'a> SpanTabs<'a> {
    /// A strip of `tabs`.
    pub fn new(tabs: &'a [SpanTab<'a>]) -> Self {
        Self { tabs }
    }

    /// Height of a span tab strip: the theme's [`StyleKey::DocTabHeight`]
    /// (`--h-doc-tab`).
    pub fn height(s: &StyleResolver) -> f32 {
        s.scalar(StyleKey::DocTabHeight)
    }

    /// The narrowest strip that shows every tab whole: tabs share the
    /// width equally, so each gets the room the widest one needs.
    pub fn natural_width(&self, list: &mut DrawList, s: &StyleResolver) -> f32 {
        let n = self.tabs.len();
        if n == 0 {
            return STRIP_PAD * 2.0;
        }
        let tab_pad = s.scalar(StyleKey::TabPadX) - TAB_PAD_INSET;
        let widest = (self.tabs.iter())
            .map(|tab| {
                let (glyph_w, count_w, dot_w) = part_widths(list, s, tab, tab.dirty);
                glyph_w + s.sans_width(list, tab.label, TextSize::Menu) + count_w + dot_w
            })
            .fold(0.0, f32::max);
        // Labels are measured unrounded; a pixel spare keeps them whole.
        let tab_w = (widest + tab_pad * 2.0 + 1.0).ceil();
        STRIP_PAD * 2.0 + TAB_GAP * (n - 1) as f32 + tab_w * n as f32
    }

    /// The rect of tab `i` in a strip filling `rect`, before its step.
    fn slot(&self, rect: Rect, i: usize) -> Rect {
        let n = self.tabs.len().max(1) as f32;
        let inner = (rect.width - STRIP_PAD * 2.0 - TAB_GAP * (n - 1.0)).max(0.0);
        let w = inner / n;
        Rect::new(
            rect.x + STRIP_PAD + i as f32 * (w + TAB_GAP),
            rect.y,
            w,
            rect.height,
        )
    }

    /// Draw the strip filling `rect` with tab `active` selected. Returns the
    /// index of a tab clicked this frame (never a disabled or the active one).
    ///
    /// Only the pointer works it; [`draw_focusable`](Self::draw_focusable)
    /// takes the keyboard and a gamepad too.
    pub fn draw(
        &self,
        rect: Rect,
        active: usize,
        list: &mut DrawList,
        s: &StyleResolver,
        input: &InputState,
    ) -> Option<usize> {
        self.paint(rect, active, list, s, input).clicked
    }

    /// Draw the strip as one stop of the Tab ring, under `id`: focus rests on
    /// the open tab, Left and Right (the arrow keys or a gamepad's) pick the
    /// enabled tab before or after it, round the ends, and Home and End the
    /// first and last. A click focuses the strip. Returns the index of the tab
    /// picked this frame, by either.
    pub fn draw_focusable(
        &self,
        rect: Rect,
        active: usize,
        id: FocusId,
        ctx: &mut DrawContext,
    ) -> Option<usize> {
        ctx.area(rect, |ctx| {
            ctx.push_debug_scope_rect("SpanTabs", rect);
            ctx.register_focus(id);
            let s = ctx.styles();
            let painted = self.paint(rect, active, ctx.draw_list, &s, ctx.input);
            if painted.hovers_another {
                ctx.request_cursor(crate::CursorIcon::Pointer);
            }
            let mut picked = painted.clicked;
            if picked.is_some() {
                ctx.focus.request(id);
            }
            if ctx.focus.is_focused(id) {
                picked = picked.or_else(|| self.keyed(active, ctx.input));
                if active < self.tabs.len() {
                    ctx.draw_focus_ring(self.face(rect, active, true));
                }
            }
            ctx.pop_debug_scope();
            picked
        })
    }

    /// The tab the keys pick from `active`, if it is another one.
    fn keyed(&self, active: usize, input: &InputState) -> Option<usize> {
        let n = self.tabs.len();
        let enabled = |&i: &usize| !self.tabs[i].disabled;
        let to = if input.nav.right != input.nav.left {
            let (at, right) = (active.min(n), input.nav.right);
            (1..n)
                .map(|step| (at + if right { step } else { n - step }) % n)
                .find(enabled)
        } else if input.key_home {
            (0..n).find(enabled)
        } else if input.key_end {
            (0..n).rev().find(enabled)
        } else {
            None
        };
        to.filter(|&to| to != active)
    }

    /// The face of tab `i` in a strip filling `rect`. The active tab reaches
    /// the rule; the others stop above it.
    fn face(&self, rect: Rect, i: usize, on: bool) -> Rect {
        let slot = self.slot(rect, i);
        let y = if on { slot.y + STEP } else { slot.y };
        Rect::new(slot.x, y, slot.width, slot.height - STEP - 1.0)
    }

    fn paint(
        &self,
        rect: Rect,
        active: usize,
        list: &mut DrawList,
        s: &StyleResolver,
        input: &InputState,
    ) -> Painted {
        let chrome = s.span_tabs();
        let (lit, rule) = (chrome.highlight, chrome.rule);
        list.vertical_gradient(rect, chrome.strip[0], chrome.strip[1]);
        list.quad(rect.x, rect.y, rect.width, lit.thickness, lit.color);
        list.quad(
            rect.x,
            rect.bottom() - rule.thickness,
            rect.width,
            rule.thickness,
            rule.color,
        );
        let radius = s.scalar(StyleKey::BorderRadius);
        let mut out = Painted::default();
        for (i, tab) in self.tabs.iter().enumerate() {
            let on = i == active;
            let r = self.face(rect, i, on);
            let hovered =
                !tab.disabled && !input.mouse_consumed && r.contains(input.mouse_x, input.mouse_y);
            if hovered && !on {
                out.hovers_another = true;
                if input.mouse_clicked {
                    out.clicked = Some(i);
                }
            }
            let fade = if tab.disabled { DISABLED_ALPHA } else { 1.0 };
            let a = |mut c: [f32; 4]| {
                c[3] *= fade;
                c
            };
            if on {
                let [top, bottom] = chrome.active;
                list.chrome_rect_gradient(r, radius, 1.0, top, bottom, chrome.active_edge);
                list.quad(
                    r.x + 1.0,
                    r.y + 1.0,
                    (r.width - 2.0).max(0.0),
                    chrome.active_highlight.thickness,
                    chrome.active_highlight.color,
                );
            } else {
                let face = if hovered { chrome.hover } else { chrome.idle };
                list.chrome_rect(r, radius, 1.0, a(face), a(chrome.idle_edge));
                list.box_shadow_inset(
                    r.inset(1.0),
                    CornerRadii::uniform(0.0),
                    BoxShadow {
                        color: a(chrome.idle_recess.color),
                        ..chrome.idle_recess
                    },
                );
            }
            draw_parts(list, s, tab, r, on, fade);
        }
        out
    }
}

/// What the pointer did on a strip as it was drawn.
#[derive(Default)]
struct Painted {
    clicked: Option<usize>,
    /// It is over a tab a click would open.
    hovers_another: bool,
}

/// The room a tab's glyph, count and (when `dot`) unsaved dot take beside
/// its label, each with the gap after it. Measured in the faces they are
/// drawn in.
fn part_widths(
    list: &mut DrawList,
    s: &StyleResolver,
    tab: &SpanTab,
    dot: bool,
) -> (f32, f32, f32) {
    let sans = s.theme().font.as_ref();
    let glyph_w = if tab.glyph.is_empty() {
        0.0
    } else {
        list.measure_text_with_font(tab.glyph, GLYPH_SIZE, None, sans)
            .0
            + PART_GAP
    };
    let count_w = if tab.count.is_empty() {
        0.0
    } else {
        s.mono_width(list, tab.count, TextSize::Meta) + PART_GAP
    };
    let dot_w = if dot { DOT + PART_GAP } else { 0.0 };
    (glyph_w, count_w, dot_w)
}

/// Lay a tab's glyph, label, count and dot out centred in `r`.
fn draw_parts(list: &mut DrawList, s: &StyleResolver, tab: &SpanTab, r: Rect, on: bool, fade: f32) {
    let (ink, glyph_ink) = match (tab.disabled, on) {
        (true, _) => (Ink::Disabled, Ink::DisabledGlyph),
        (false, true) => (Ink::Max, Ink::Icon),
        (false, false) => (Ink::Tab, Ink::Caption),
    };
    let tone = |mut c: [f32; 4]| {
        c[3] *= fade;
        c
    };
    let label_size = s.text_size(TextSize::Menu);
    let meta = s.text_size(TextSize::Meta);
    let dot = tab.dirty && !on;
    let (glyph_w, count_w, dot_w) = part_widths(list, s, tab, dot);
    let tab_pad = s.scalar(StyleKey::TabPadX) - TAB_PAD_INSET;
    let room = (r.width - tab_pad * 2.0 - glyph_w - count_w - dot_w).max(0.0);
    let label_w = s.sans_width(list, tab.label, TextSize::Menu).min(room);
    let total = glyph_w + label_w + count_w + dot_w;
    let mut x = r.x + ((r.width - total) * 0.5).max(tab_pad);
    let cy = r.y + r.height * 0.5;
    if !tab.glyph.is_empty() {
        list.text(
            s.sans_block(
                tab.glyph,
                x,
                crate::text::vcentered_line_y(r.y, r.height, GLYPH_SIZE),
                TextSize::Meta,
                glyph_ink,
            )
            .with_size(GLYPH_SIZE)
            .with_color_f32(tone(s.ink(glyph_ink))),
        );
        x += glyph_w;
    }
    list.text(
        s.sans_block(
            tab.label,
            x,
            crate::text::vcentered_line_y(r.y, r.height, label_size),
            TextSize::Menu,
            ink,
        )
        .with_color_f32(tone(s.ink(ink)))
        .with_shadow(0, 0, 0, CARVE_ALPHA, 0.0, -1.0, 0.0)
        .with_max_width(label_w + 0.5)
        .with_ellipsis(),
    );
    x += label_w + PART_GAP;
    if !tab.count.is_empty() {
        list.text(
            s.mono_block(
                tab.count,
                x,
                crate::text::vcentered_line_y(r.y, r.height, meta),
                TextSize::Meta,
                Ink::Caption,
            )
            .with_color_f32(tone(s.ink(Ink::Caption))),
        );
        x += count_w;
    }
    if dot {
        let color = s.color(StyleKey::AccentDirty);
        let mut glow = s.color(StyleKey::Accent);
        glow[3] = 0.65;
        let dot = Rect::new(x, cy - DOT * 0.5, DOT, DOT);
        list.box_shadow_outset(
            dot,
            CornerRadii::uniform(DOT * 0.5),
            BoxShadow {
                blur: 5.0,
                color: glow,
                ..BoxShadow::default()
            },
        );
        list.rounded_rect(dot, DOT * 0.5, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    fn tabs() -> [SpanTab<'static>; 4] {
        [
            SpanTab::new("Chat").glyph("›"),
            SpanTab::new("Forum").glyph("◫").dirty(true),
            SpanTab::new("Files").glyph("◧").count("12"),
            SpanTab::new("Terminal").glyph("⌗").disabled(true),
        ]
    }

    fn click(x: f32, y: f32) -> InputState {
        InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_clicked: true,
            ..Default::default()
        }
    }

    #[test]
    fn tabs_share_the_width_and_the_active_one_sits_lower() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let tabs = tabs();
        let strip = SpanTabs::new(&tabs);
        let rect = Rect::new(0.0, 0.0, 403.0, 27.0);
        let a = strip.slot(rect, 0);
        let d = strip.slot(rect, 3);
        assert_eq!(a.x, STRIP_PAD);
        assert!(
            (d.right() - (rect.width - STRIP_PAD)).abs() < 0.01,
            "the last ends at the pad"
        );
        assert!((a.width - d.width).abs() < 0.01);

        let mut list = DrawList::new();
        strip.draw(rect, 0, &mut list, &s, &InputState::default());
        let active = list
            .chrome_instances()
            .find(|c| [c.bg, c.bg2] == theme.chrome.span_tabs.active)
            .unwrap();
        assert_eq!(active.rect[1], STEP, "the active tab sits lower");
        for text in ["Chat", "Forum", "Files", "12", "›"] {
            assert!(list.texts.iter().any(|t| t.content == text), "{text}");
        }
    }

    #[test]
    fn the_height_and_label_padding_follow_the_theme() {
        let forge = Theme::forge();
        let overlay = Theme::overlay();
        assert_eq!(SpanTabs::height(&StyleResolver::new(&forge)), 27.0);
        assert_eq!(SpanTabs::height(&StyleResolver::new(&overlay)), 40.0);

        // A strip too narrow to centre the label pins it at the tab padding.
        let one = [SpanTab::new("Chat")];
        let label_x = |theme: &Theme| {
            let s = StyleResolver::new(theme);
            let mut list = DrawList::new();
            SpanTabs::new(&one).draw(
                Rect::new(0.0, 0.0, 30.0, 27.0),
                0,
                &mut list,
                &s,
                &InputState::default(),
            );
            list.texts.iter().find(|t| t.content == "Chat").unwrap().x
        };
        assert_eq!(label_x(&forge), STRIP_PAD + 8.0);
        assert_eq!(label_x(&overlay), STRIP_PAD + 12.0);
    }

    #[test]
    fn the_natural_width_shows_every_label_whole() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let tabs = tabs();
        let strip = SpanTabs::new(&tabs);
        let mut list = DrawList::new();
        let width = strip.natural_width(&mut list, &s);
        for active in 0..tabs.len() {
            let mut list = DrawList::new();
            strip.draw(
                Rect::new(0.0, 0.0, width, 27.0),
                active,
                &mut list,
                &s,
                &InputState::default(),
            );
            for tab in &tabs {
                let need = s.sans_width(&mut list, tab.label, TextSize::Menu);
                let text = list.texts.iter().find(|t| t.content == tab.label).unwrap();
                assert!(
                    text.max_width >= need,
                    "{} clipped to {} of {need}",
                    tab.label,
                    text.max_width
                );
            }
        }
        // A tab keeps under 2 px to spare (one pixel, then rounding up), and
        // a label is given half a pixel more than its room; 3 px less a tab
        // and the widest label (with its dot) no longer fits, whatever the
        // fractions its font measures.
        let narrower = width - 3.0 * tabs.len() as f32;
        let mut list = DrawList::new();
        strip.draw(
            Rect::new(0.0, 0.0, narrower, 27.0),
            0,
            &mut list,
            &s,
            &InputState::default(),
        );
        let clipped = tabs.iter().any(|tab| {
            let need = s.sans_width(&mut list, tab.label, TextSize::Menu);
            let text = list.texts.iter().find(|t| t.content == tab.label).unwrap();
            text.max_width < need
        });
        assert!(clipped, "the natural width is the narrowest that fits");
    }

    const ID: FocusId = 5;

    /// A focusable strip under `input`, focused or not: the tab picked, whether
    /// it holds the focus after, and whether a ring was drawn.
    fn focusable(
        tabs: &[SpanTab],
        active: usize,
        focused: bool,
        input: &InputState,
    ) -> (Option<usize>, bool, bool) {
        let theme = Theme::forge();
        let mut focus = crate::FocusState::new();
        if focused {
            focus.focus(ID);
            focus.set_focus_visible(true);
        }
        let mut list = DrawList::new();
        let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, input, 800.0, 600.0);
        let rect = Rect::new(0.0, 0.0, 400.0, 27.0);
        let picked = SpanTabs::new(tabs).draw_focusable(rect, active, ID, &mut ctx);
        let ring = list
            .chrome_instances()
            .any(|c| c.border == theme.focus_ring);
        (picked, focus.is_focused(ID), ring)
    }

    fn arrow(right: bool) -> InputState {
        let mut input = InputState::default();
        input.nav.right = right;
        input.nav.left = !right;
        input
    }

    #[test]
    fn a_focused_strip_moves_by_key_past_disabled_tabs_and_round_the_ends() {
        let mut tabs = tabs();
        tabs[1].disabled = true;
        let picked = |active, input: &InputState| focusable(&tabs, active, true, input).0;
        assert_eq!(picked(0, &arrow(true)), Some(2), "past the disabled Forum");
        assert_eq!(
            picked(2, &arrow(true)),
            Some(0),
            "past Terminal, round the end"
        );
        assert_eq!(picked(0, &arrow(false)), Some(2));
        let home = InputState {
            key_home: true,
            ..Default::default()
        };
        let end = InputState {
            key_end: true,
            ..Default::default()
        };
        assert_eq!(picked(2, &home), Some(0));
        assert_eq!(picked(0, &end), Some(2), "Terminal is disabled");
        assert_eq!(picked(0, &home), None, "already there");
        assert_eq!(
            focusable(&tabs, 0, false, &arrow(true)).0,
            None,
            "not focused"
        );
        // Nothing to go to, and no tabs at all.
        assert_eq!(focusable(&tabs[..2], 0, true, &arrow(true)).0, None);
        assert_eq!(focusable(&[], 0, true, &arrow(true)).0, None);
    }

    #[test]
    fn a_strip_is_a_tab_stop_with_its_ring_on_the_open_tab() {
        let tabs = tabs();
        let (_, _, ring) = focusable(&tabs, 0, true, &InputState::default());
        assert!(ring);
        let (_, focused, ring) = focusable(&tabs, 0, false, &InputState::default());
        assert!(!focused && !ring);
        let (picked, focused, _) = focusable(&tabs, 0, false, &click(250.0, 10.0));
        assert_eq!(picked, Some(2));
        assert!(focused, "a click focuses it");

        // Tab reaches it.
        let theme = Theme::forge();
        let mut focus = crate::FocusState::new();
        let mut tab = InputState::default();
        tab.nav.next = true;
        focus.begin_frame(&tab);
        let mut list = DrawList::new();
        let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &tab, 800.0, 600.0);
        SpanTabs::new(&tabs).draw_focusable(Rect::new(0.0, 0.0, 400.0, 27.0), 0, ID, &mut ctx);
        focus.end_frame(None);
        assert!(focus.is_focused(ID));
    }

    #[test]
    fn a_click_picks_an_enabled_other_tab() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let tabs = tabs();
        let strip = SpanTabs::new(&tabs);
        let rect = Rect::new(0.0, 0.0, 400.0, 27.0);
        let centre = |i: usize| {
            let slot = strip.slot(rect, i);
            (slot.x + slot.width * 0.5, 10.0)
        };
        let mut list = DrawList::new();
        let (x, y) = centre(2);
        assert_eq!(strip.draw(rect, 0, &mut list, &s, &click(x, y)), Some(2));
        let (x, y) = centre(3);
        assert_eq!(
            strip.draw(rect, 0, &mut list, &s, &click(x, y)),
            None,
            "disabled"
        );
        let (x, y) = centre(0);
        assert_eq!(
            strip.draw(rect, 0, &mut list, &s, &click(x, y)),
            None,
            "already active"
        );
    }
}

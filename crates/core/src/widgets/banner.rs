//! Banner — a persistent inline message (Forge `Banner`): a tone-tinted
//! strip with a 2 px rule down its leading edge, the tone's glyph, the message
//! in the tone's ink, and an optional key at the trailing edge (Retry,
//! Rebake).
//!
//! ```no_run
//! # use wgpu_gameui::{Banner, DrawContext, layout::Rect};
//! # fn demo(ctx: &mut DrawContext) {
//! let message = "Couldn't refresh: HTTP 502. Showing what GitHub said at 14:02.";
//! let banner = Banner::warning(message).code(18..26).action("Retry");
//! let h = banner.measure_height(ctx.draw_list, &ctx.styles(), 480.0);
//! if banner.draw(Rect::new(0.0, 0.0, 480.0, h), ctx) {
//!     // retry
//! }
//! # }
//! ```

use std::ops::Range;

use crate::color::{HUE_DANGER, oklch};
use crate::layout::Rect;
#[cfg(feature = "phosphor-icons")]
use crate::render::PhosphorIcon;
use crate::style::{Ink, TextSize};
use crate::text::{FaceRange, TextBlock};
use crate::{StyleKey, StyleResolver, Weight};

use super::{Button, DrawContext, DrawList, FocusId};

/// Severity level of a [`Banner`] / toast — selects its colours.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    /// Neutral informational notice (blue).
    Info,
    /// Success / confirmation (green).
    Success,
    /// Caution (amber).
    Warning,
    /// Failure / error (red).
    Error,
}

impl Severity {
    /// The [`StyleKey`] this severity resolves its accent through. This is the
    /// only fixed policy: the colors themselves live in the themeable palette, so
    /// a [`StyleOverlay`](crate::StyleOverlay) or custom [`Theme`](crate::Theme)
    /// can recolor severities without touching the widget.
    pub fn style_key(self) -> StyleKey {
        match self {
            Severity::Info => StyleKey::Info,
            Severity::Success => StyleKey::Success,
            Severity::Warning => StyleKey::Warning,
            Severity::Error => StyleKey::Error,
        }
    }

    /// Forge's accent color for this severity, resolver-free.
    ///
    /// Mirrors the [`Theme::forge`](crate::Theme::forge) severity palette so
    /// callers without a [`StyleResolver`] still get a color; the rendered
    /// path resolves through [`style_key`](Self::style_key), so the active
    /// theme wins.
    pub fn accent(self) -> [f32; 4] {
        match self {
            Severity::Info => [0.3692, 0.6736, 0.92, 1.0],
            Severity::Success => [0.3799, 0.7093, 0.3977, 1.0],
            Severity::Warning => crate::color::oklch(0.78, 0.14, 75.0, 1.0),
            Severity::Error => [0.8413, 0.2796, 0.2724, 1.0],
        }
    }
}

/// The 1 px edge around the strip (`--rule`).
const RULE: [f32; 4] = [0.0, 0.0, 0.0, 0.6];
/// The lit line just inside the top edge (`inset 0 1px 0`).
const TOP_LIGHT: [f32; 4] = [1.0, 1.0, 1.0, 0.05];
/// The info tone's wash.
const INFO_BG: [f32; 4] = [0.0, 0.0, 0.0, 0.35];
/// The error tone's glyph (`oklch(0.72 0.16 var(--hue-danger))`, a literal in
/// the design rather than a token).
fn danger_glyph() -> [f32; 4] {
    oklch(0.72, 0.16, HUE_DANGER, 1.0)
}
/// The leading rule's width; the other edges are 1 px.
const LEAD: f32 = 2.0;
/// Padding inside the edges: 9 px above and below, 10 px either side.
const PAD_X: f32 = 10.0;
const PAD_Y: f32 = 9.0;
/// Space between the glyph, the message and the action.
const GAP: f32 = 9.0;
/// The glyph's size (`--icon-key`) and how far it sits below the top of
/// the message.
const GLYPH: f32 = 14.0;
const GLYPH_DROP: f32 = 1.0;
/// The message's line height, as a multiple of its size.
const LINE: f32 = 1.5;

/// How a [`Severity`] looks as a banner.
struct Look {
    bg: [f32; 4],
    rule: [f32; 4],
    glyph: [f32; 4],
    ink: [f32; 4],
}

impl Look {
    /// Forge's three tones, and a success tone Forge doesn't have: the info
    /// wash, ruled and marked in the ok green.
    fn of(severity: Severity, s: &StyleResolver) -> Self {
        match severity {
            Severity::Info => Self {
                bg: INFO_BG,
                rule: s.color(StyleKey::Accent),
                glyph: s.color(StyleKey::AccentDirty),
                ink: s.ink(Ink::Row),
            },
            Severity::Success => Self {
                bg: INFO_BG,
                rule: s.color(StyleKey::StatusOk),
                glyph: s.color(StyleKey::StatusOk),
                ink: s.ink(Ink::Row),
            },
            Severity::Warning => Self {
                bg: s.color(StyleKey::WarnBannerBg),
                rule: s.color(StyleKey::WarnRule),
                glyph: s.color(StyleKey::WarnMeta),
                ink: s.color(StyleKey::WarnBannerInk),
            },
            Severity::Error => Self {
                bg: s.color(StyleKey::DangerBannerBg),
                rule: s.color(StyleKey::DangerRule),
                glyph: danger_glyph(),
                ink: s.color(StyleKey::DangerBannerInk),
            },
        }
    }
}

#[cfg(feature = "phosphor-icons")]
fn glyph_icon(severity: Severity) -> PhosphorIcon {
    match severity {
        Severity::Info => PhosphorIcon::Info,
        Severity::Success => PhosphorIcon::CheckCircle,
        Severity::Warning => PhosphorIcon::Warning,
        Severity::Error => PhosphorIcon::XCircle,
    }
}

/// Where a banner's parts go inside its rect.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Layout {
    glyph: Rect,
    /// The title's top, when there is one.
    title_y: Option<f32>,
    /// The message's top-left and the width it wraps at.
    message: Rect,
    action: Option<Rect>,
}

/// A persistent inline message: Forge `Banner`.
pub struct Banner<'a> {
    severity: Severity,
    title: Option<&'a str>,
    message: &'a str,
    code: Vec<Range<usize>>,
    action: Option<&'a str>,
    action_focus: Option<FocusId>,
}

impl<'a> Banner<'a> {
    /// A banner with an explicit severity.
    pub fn new(severity: Severity, message: &'a str) -> Self {
        Self {
            severity,
            title: None,
            message,
            code: Vec::new(),
            action: None,
            action_focus: None,
        }
    }

    /// Info banner.
    pub fn info(message: &'a str) -> Self {
        Self::new(Severity::Info, message)
    }
    /// Success banner.
    pub fn success(message: &'a str) -> Self {
        Self::new(Severity::Success, message)
    }
    /// Warning banner.
    pub fn warning(message: &'a str) -> Self {
        Self::new(Severity::Warning, message)
    }
    /// Error banner.
    pub fn error(message: &'a str) -> Self {
        Self::new(Severity::Error, message)
    }

    /// The banner's severity.
    pub fn severity(&self) -> Severity {
        self.severity
    }

    /// Add a semibold title line above the message, in the same ink.
    pub fn with_title(mut self, title: &'a str) -> Self {
        self.title = Some(title);
        self
    }

    /// Set the bytes `range` of the message in the theme's mono face: an
    /// error code, a path, a status. Call again for more ranges, in order.
    /// The range keeps the message's size: a face range can't change it.
    pub fn code(mut self, range: Range<usize>) -> Self {
        self.code.push(range);
        self
    }

    /// A key at the trailing edge, centred on the message (Retry, Rebake).
    /// [`draw`](Self::draw) returns whether it was pressed.
    pub fn action(mut self, label: &'a str) -> Self {
        self.action = Some(label);
        self
    }

    /// Let the action key take keyboard focus as `id`.
    pub fn action_focus(mut self, id: FocusId) -> Self {
        self.action_focus = Some(id);
        self
    }

    fn action_key(&self, label: &'a str, focus: Option<FocusId>) -> Button {
        let key = Button::new(label);
        match self.action_focus.or(focus) {
            Some(id) => key.focusable(id),
            None => key,
        }
    }

    fn message_block(
        &self,
        s: &StyleResolver,
        x: f32,
        y: f32,
        width: f32,
        ink: [f32; 4],
    ) -> TextBlock {
        let size = s.text_size(TextSize::Menu);
        let mut block = s
            .sans_block(self.message, x, y, TextSize::Menu, Ink::Row)
            .with_color_f32(ink)
            .with_line_height(size * LINE)
            .with_max_width(width);
        if !self.code.is_empty() {
            let mono = s.theme().mono_font.clone();
            block = block.with_face_ranges(
                self.code
                    .iter()
                    .map(|range| FaceRange {
                        range: range.clone(),
                        font: mono.clone(),
                        weight: Weight::NORMAL,
                        style: crate::Style::Normal,
                    })
                    .collect(),
            );
        }
        block
    }

    fn title_block(
        &self,
        title: &'a str,
        s: &StyleResolver,
        x: f32,
        y: f32,
        width: f32,
        ink: [f32; 4],
    ) -> TextBlock {
        let size = s.text_size(TextSize::Menu);
        s.sans_block(title, x, y, TextSize::Menu, Ink::Row)
            .with_color_f32(ink)
            .with_weight(Weight::SEMIBOLD)
            .with_line_height(size * LINE)
            .with_max_width(width)
    }

    /// Where the parts go when the banner fills `rect`.
    fn layout(&self, list: &mut DrawList, s: &StyleResolver, rect: Rect) -> Layout {
        let left = rect.x + LEAD + PAD_X;
        let right = rect.x + rect.width - 1.0 - PAD_X;
        let top = rect.y + 1.0 + PAD_Y;
        let text_x = left + GLYPH + GAP;
        let action = self.action.map(|label| {
            let (w, h) = self.action_key(label, None).intrinsic_size(list, s);
            (w, h)
        });
        let text_right = match action {
            Some((w, _)) => right - w - GAP,
            None => right,
        };
        let width = (text_right - text_x).max(0.0);
        let title_h = match self.title {
            Some(title) => {
                list.measure_block(&self.title_block(title, s, 0.0, 0.0, width, [0.0; 4]))
                    .1
            }
            None => 0.0,
        };
        let message_h = list
            .measure_block(&self.message_block(s, 0.0, 0.0, width, [0.0; 4]))
            .1;
        let text_h = title_h + message_h;
        let action = action.map(|(w, h)| {
            // Centred on the message, as `align-self: center` does.
            let mid = top + text_h.max(GLYPH + GLYPH_DROP) * 0.5;
            Rect::new(right - w, (mid - h * 0.5).max(rect.y + 1.0), w, h)
        });
        Layout {
            glyph: Rect::new(left, top + GLYPH_DROP, GLYPH, GLYPH),
            title_y: self.title.map(|_| top),
            message: Rect::new(text_x, top + title_h, width, message_h),
            action,
        }
    }

    /// The height this banner needs at `width`: its edges and padding around
    /// the tallest of the glyph, the wrapped text and the action key.
    pub fn measure_height(&self, list: &mut DrawList, style: &StyleResolver, width: f32) -> f32 {
        let l = self.layout(list, style, Rect::new(0.0, 0.0, width, 0.0));
        let text_bottom = l.message.y + l.message.height;
        let glyph_bottom = l.glyph.y + l.glyph.height;
        let action_bottom = l.action.map_or(0.0, |a| a.y + a.height);
        text_bottom.max(glyph_bottom).max(action_bottom) + PAD_Y + 1.0
    }

    /// Draw the banner filling `rect`. Returns whether the action key was
    /// pressed (or activated from the keyboard) this frame.
    pub fn draw(&self, rect: Rect, ctx: &mut DrawContext) -> bool {
        self.draw_focus_or(rect, ctx, None)
    }

    /// [`draw`](Self::draw), the action key taking focus as `focus` unless
    /// the caller chose an id with [`action_focus`](Self::action_focus).
    pub(crate) fn draw_focus_or(
        &self,
        rect: Rect,
        ctx: &mut DrawContext,
        focus: Option<FocusId>,
    ) -> bool {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return false;
        }
        let s = ctx.styles();
        // Named by `title` (author-written) and never by `message`, which can be
        // arbitrarily long — scope names are not truncated.
        ctx.draw_list.push_debug_scope_rect(
            crate::widgets::scope_name("Banner", self.title.unwrap_or_default()),
            rect,
        );
        let look = Look::of(self.severity, &s);
        let radius = s.scalar(StyleKey::BorderRadius).min(1.0);
        let list = &mut *ctx.draw_list;
        // The wash inside a 1 px rule, then the tone's 2 px leading rule over
        // the left edge and the lit line under the top edge.
        list.chrome_rect(rect, radius, 1.0, look.bg, RULE);
        list.quad(rect.x, rect.y, LEAD, rect.height, look.rule);
        list.quad(
            rect.x + LEAD,
            rect.y + 1.0,
            (rect.width - LEAD - 1.0).max(0.0),
            1.0,
            TOP_LIGHT,
        );

        let layout = self.layout(list, &s, rect);
        #[cfg(feature = "phosphor-icons")]
        super::Icon::new(glyph_icon(self.severity))
            .tint(look.glyph)
            .draw(layout.glyph, list);
        #[cfg(not(feature = "phosphor-icons"))]
        list.text(
            s.sans_block(
                super::StatusIcon::tone_glyph(self.severity),
                layout.glyph.x,
                layout.glyph.y,
                TextSize::Menu,
                Ink::Row,
            )
            .with_color_f32(look.glyph),
        );
        if let (Some(title), Some(y)) = (self.title, layout.title_y) {
            let block = self.title_block(
                title,
                &s,
                layout.message.x,
                y,
                layout.message.width,
                look.ink,
            );
            list.text(block);
        }
        let m = layout.message;
        list.text(self.message_block(&s, m.x, m.y, m.width, look.ink));
        list.pop_debug_scope();

        match (self.action, layout.action) {
            (Some(label), Some(r)) => self.action_key(label, focus).draw(r, ctx),
            _ => false,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::color::text_color;
    use crate::{FocusState, InputState, StyleOverlay, StyleValue, Theme};

    fn away() -> InputState {
        InputState {
            mouse_x: -100.0,
            mouse_y: -100.0,
            ..InputState::default()
        }
    }

    /// Draw `banner` into `rect` under `theme` with `input`; the list and
    /// whether its action was pressed.
    fn draw_with(
        banner: &Banner,
        rect: Rect,
        theme: &Theme,
        overlay: Option<&StyleOverlay>,
        input: &InputState,
    ) -> (DrawList, bool) {
        let mut list = DrawList::new();
        let mut focus = FocusState::new();
        let mut ctx = DrawContext::new(&mut list, &mut focus, theme, input, 800.0, 600.0);
        if let Some(overlay) = overlay {
            ctx = ctx.with_style(overlay);
        }
        let pressed = banner.draw(rect, &mut ctx);
        (list, pressed)
    }

    fn draw(banner: &Banner, rect: Rect) -> (DrawList, bool) {
        draw_with(banner, rect, &Theme::forge(), None, &away())
    }

    const RECT: Rect = Rect {
        x: 10.0,
        y: 20.0,
        width: 400.0,
        height: 40.0,
    };

    #[test]
    fn severity_maps_to_themeable_style_keys() {
        assert_eq!(Severity::Info.style_key(), StyleKey::Info);
        assert_eq!(Severity::Success.style_key(), StyleKey::Success);
        assert_eq!(Severity::Warning.style_key(), StyleKey::Warning);
        assert_eq!(Severity::Error.style_key(), StyleKey::Error);
    }

    #[test]
    fn default_accent_matches_themed_palette() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        for sev in [
            Severity::Info,
            Severity::Success,
            Severity::Warning,
            Severity::Error,
        ] {
            assert_eq!(sev.accent(), s.color(sev.style_key()), "{sev:?}");
        }
    }

    #[test]
    fn each_tone_draws_the_forge_wash_rule_and_ink() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let cases = [
            (
                Severity::Info,
                INFO_BG,
                s.color(StyleKey::Accent),
                s.ink(Ink::Row),
            ),
            (
                Severity::Warning,
                theme.warn_banner_bg,
                theme.warn_rule,
                theme.warn_banner_ink,
            ),
            (
                Severity::Error,
                theme.danger_banner_bg,
                theme.danger_rule,
                theme.danger_banner_ink,
            ),
        ];
        for (severity, bg, rule, ink) in cases {
            let (list, _) = draw(&Banner::new(severity, "Saved"), RECT);
            let wash = list.chrome_instance(0).expect("the wash");
            assert_eq!(wash.bg, bg, "{severity:?} wash");
            assert_eq!(wash.border, RULE, "{severity:?} edge");
            let lead = list.chrome_instance(1).expect("the leading rule");
            assert_eq!(lead.bg, rule, "{severity:?} rule");
            assert_eq!(lead.rect, [RECT.x, RECT.y, LEAD, RECT.height]);
            let text = &list.texts[0];
            assert_eq!(text.color, text_color(ink), "{severity:?} ink");
            assert_eq!(text.font_size, s.text_size(TextSize::Menu));
            assert_eq!(text.line_height, s.text_size(TextSize::Menu) * LINE);
        }
    }

    #[test]
    fn the_tone_colours_follow_the_style_system() {
        let theme = Theme::forge();
        let mut overlay = StyleOverlay::new();
        let custom = [0.10, 0.20, 0.30, 1.0];
        overlay.set(StyleKey::WarnRule, StyleValue::Color(custom));
        let (list, _) = draw_with(&Banner::warning("x"), RECT, &theme, Some(&overlay), &away());
        assert_eq!(list.chrome_instance(1).unwrap().bg, custom);
    }

    #[cfg(feature = "phosphor-icons")]
    #[test]
    fn each_tone_has_its_glyph() {
        let theme = Theme::forge();
        for (severity, glyph) in [
            (Severity::Info, theme.accent_dirty),
            (Severity::Success, theme.status_ok),
            (Severity::Warning, theme.warn_meta),
            (Severity::Error, danger_glyph()),
        ] {
            let (list, _) = draw(&Banner::new(severity, "x"), RECT);
            assert_eq!(list.icons_msdf.len(), 1, "{severity:?}");
            let icon = &list.icons_msdf[0];
            assert_eq!(icon.tint, glyph, "{severity:?}");
            assert_eq!(
                icon.local,
                Rect::new(
                    RECT.x + LEAD + PAD_X,
                    RECT.y + 1.0 + PAD_Y + GLYPH_DROP,
                    GLYPH,
                    GLYPH
                ),
            );
        }
    }

    #[test]
    fn the_message_starts_after_the_glyph_and_wraps_before_the_action() {
        let (list, _) = draw(&Banner::warning("Couldn't refresh").action("Retry"), RECT);
        let message = list
            .texts
            .iter()
            .find(|t| t.content == "Couldn't refresh")
            .unwrap();
        assert_eq!(message.x, RECT.x + LEAD + PAD_X + GLYPH + GAP);
        assert_eq!(message.y, RECT.y + 1.0 + PAD_Y);
        let key = list
            .texts
            .iter()
            .find(|t| t.content == "Retry")
            .expect("the key's caption");
        assert!(
            message.x + message.max_width + GAP <= key.x,
            "the message wraps before the key"
        );
    }

    #[test]
    fn the_action_reports_a_press() {
        let banner = Banner::error("Disk full").action("Retry");
        let theme = Theme::forge();
        let mut list = DrawList::new();
        let layout = banner.layout(&mut list, &StyleResolver::new(&theme), RECT);
        let key = layout.action.expect("an action key");
        let click = |x: f32, y: f32| InputState {
            mouse_x: x,
            mouse_y: y,
            mouse_clicked: true,
            mouse_down: true,
            ..InputState::default()
        };
        let mid = (key.x + key.width * 0.5, key.y + key.height * 0.5);
        let (_, pressed) = draw_with(&banner, RECT, &theme, None, &click(mid.0, mid.1));
        assert!(pressed, "a click on the key");
        let (_, pressed) = draw_with(&banner, RECT, &theme, None, &click(RECT.x + 30.0, mid.1));
        assert!(!pressed, "a click on the message");
        let (_, pressed) = draw(&banner, RECT);
        assert!(!pressed, "no click");
    }

    #[test]
    fn code_ranges_are_set_in_the_mono_face() {
        let theme = Theme::forge();
        let (list, _) = draw(
            &Banner::warning("Couldn't refresh: HTTP 502.").code(18..26),
            RECT,
        );
        let message = &list.texts[0];
        assert_eq!(message.face_ranges.len(), 1);
        assert_eq!(message.face_ranges[0].range, 18..26);
        assert_eq!(message.face_ranges[0].font, theme.mono_font);
    }

    #[test]
    fn a_title_sits_above_the_message() {
        let (list, _) = draw(&Banner::error("Disk full").with_title("Error"), RECT);
        assert_eq!(list.texts[0].content, "Error");
        assert_eq!(list.texts[1].content, "Disk full");
        assert!(list.texts[1].y > list.texts[0].y);
    }

    #[test]
    fn the_height_holds_the_padding_and_the_tallest_part() {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        let line = s.text_size(TextSize::Menu) * LINE;
        let plain = Banner::info("hello").measure_height(&mut list, &s, 400.0);
        assert_eq!(
            plain,
            1.0 + PAD_Y + line.max(GLYPH + GLYPH_DROP) + PAD_Y + 1.0
        );

        let titled = Banner::info("hello")
            .with_title("Heads up")
            .measure_height(&mut list, &s, 400.0);
        assert!(titled > plain, "a title makes the banner taller");

        let msg = "This is a reasonably long message that should wrap onto multiple lines.";
        let wide = Banner::info(msg).measure_height(&mut list, &s, 600.0);
        let narrow = Banner::info(msg).measure_height(&mut list, &s, 160.0);
        assert!(narrow > wide, "narrower banner wraps to more lines");

        let keyed = Banner::info("hello")
            .action("Retry")
            .measure_height(&mut list, &s, 400.0);
        let key_h = s.scalar(StyleKey::ButtonHeight);
        assert!(keyed >= 2.0 + key_h, "the key fits inside the edges");
    }
}

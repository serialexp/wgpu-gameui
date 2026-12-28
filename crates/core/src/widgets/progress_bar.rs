//! Progress bar widget.

use crate::layout::Rect;
use crate::text::TextBlock;
use crate::{StyleKey, StyleResolver};

use super::DrawList;
use super::material::draw_inset_shadow;

/// How a [`ProgressBar`] picks its fill color from its value — the caller-owned
/// *semantic policy*. The [`Theme`](crate::Theme) only supplies the palette
/// (`ProgressFill` / `ProgressFillLow` / `ProgressFillMedium`); this type decides
/// which one a given value maps to, so "low = bad" is a choice the call site
/// makes rather than something baked into the widget or theme.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum ProgressFill {
    /// One color across the whole range, from any style key. Use this for neutral
    /// progress (downloads, loading) where low isn't "bad".
    Solid(StyleKey),
    /// Three-band "stat" coloring (health/hunger bars): `value < low` →
    /// [`ProgressFillLow`](StyleKey::ProgressFillLow), `value < medium` →
    /// [`ProgressFillMedium`](StyleKey::ProgressFillMedium), otherwise
    /// [`ProgressFill`](StyleKey::ProgressFill). Thresholds are caller-tunable.
    Stat {
        /// Below this fraction, use the "low" color band.
        low: f32,
        /// Below this fraction (but >= `low`), use the "medium" color band.
        medium: f32,
    },
}

impl Default for ProgressFill {
    /// The classic stat banding (`low` < 0.25, `medium` < 0.5) — preserves the
    /// historical built-in behavior, now as an overridable default.
    fn default() -> Self {
        ProgressFill::Stat {
            low: 0.25,
            medium: 0.5,
        }
    }
}

impl ProgressFill {
    /// Resolve the fill color for `value` under `style`.
    fn color(self, value: f32, style: &StyleResolver) -> [f32; 4] {
        match self {
            ProgressFill::Solid(key) => style.color(key),
            ProgressFill::Stat { low, medium } => {
                if value < low {
                    style.color(StyleKey::ProgressFillLow)
                } else if value < medium {
                    style.color(StyleKey::ProgressFillMedium)
                } else {
                    style.color(StyleKey::ProgressFill)
                }
            }
        }
    }
}

/// Progress bar widget - shows a value as a filled bar.
pub struct ProgressBar {
    /// Fill fraction in `0.0..=1.0`.
    pub value: f32, // 0.0 to 1.0
    /// Whether to overlay the value as a percentage label.
    pub show_text: bool, // Show percentage text
    /// Caller-owned color policy. Defaults to [`ProgressFill::default`] (stat
    /// banding); set via [`with_fill`](Self::with_fill) for solid or custom bands.
    pub fill: ProgressFill,
    /// `Some(step)` draws Forge's indeterminate sweep at that step of its
    /// clock instead of a fill (see [`ProgressBar::indeterminate`]).
    pub sweep: Option<u64>,
    /// Forge `ProgressBar slim`: no track at all, only the fill or the sweep,
    /// for a 2 px bar laid along an edge (see [`ProgressBar::slim`]).
    pub slim: bool,
}

/// The height Forge gives a slim bar.
pub const SLIM_HEIGHT: f32 = 2.0;

/// How often an indeterminate bar's sweep moves (Forge steps it from a
/// 120 ms clock rather than animating it every frame).
pub const INDETERMINATE_STEP: std::time::Duration = std::time::Duration::from_millis(120);

/// The step of the indeterminate clock `elapsed` after it started.
pub fn indeterminate_step(elapsed: std::time::Duration) -> u64 {
    (elapsed.as_millis() / INDETERMINATE_STEP.as_millis()) as u64
}

/// How long after `elapsed` the indeterminate clock takes its next step: when
/// a bar drawn now moves, for [`DrawList::repaint_after`](crate::DrawList::repaint_after).
pub fn indeterminate_next_step(elapsed: std::time::Duration) -> std::time::Duration {
    let step = INDETERMINATE_STEP.as_millis();
    let into = elapsed.as_millis() % step;
    std::time::Duration::from_millis((step - into) as u64)
}

/// The sweep's width, as a share of the track.
const SWEEP_W: f32 = 0.34;

/// Where the sweep's left edge is at `step`, as a share of the track: it
/// enters from the left, 3% a step, and wraps once it has left on the right.
fn sweep_left(step: u64) -> f32 {
    ((step * 3) % 134) as f32 / 100.0 - SWEEP_W
}

impl ProgressBar {
    /// Create a bar with `value` clamped to `0.0..=1.0` and default stat fill.
    pub fn new(value: f32) -> Self {
        Self {
            value: value.clamp(0.0, 1.0),
            show_text: false,
            fill: ProgressFill::default(),
            sweep: None,
            slim: false,
        }
    }

    /// Forge's slim bar: drawn with no trough, border or shadow, only the
    /// fill or the indeterminate sweep, at full opacity. Meant for a
    /// [`SLIM_HEIGHT`] strip along a header's or panel's edge, where it says
    /// something is busy without taking room.
    pub fn slim(mut self) -> Self {
        self.slim = true;
        self
    }

    /// An indeterminate bar (Forge `ProgressBar indeterminate`): a 34% wide
    /// accent sweep crossing the track, at `step` of its clock
    /// ([`indeterminate_step`]). The caller redraws every
    /// [`INDETERMINATE_STEP`] while one shows.
    pub fn indeterminate(step: u64) -> Self {
        Self {
            sweep: Some(step),
            ..Self::new(0.0)
        }
    }

    /// Create from a u8 value (0-255 scale).
    pub fn from_u8(value: u8) -> Self {
        Self::new(value as f32 / 255.0)
    }

    /// Create from a u8 value with a custom max.
    pub fn from_u8_max(value: u8, max: u8) -> Self {
        if max == 0 {
            Self::new(0.0)
        } else {
            Self::new(value as f32 / max as f32)
        }
    }

    /// Toggle the overlaid percentage label.
    pub fn with_text(mut self, show: bool) -> Self {
        self.show_text = show;
        self
    }

    /// Set the fill color policy (solid vs stat banding). See [`ProgressFill`].
    pub fn with_fill(mut self, fill: ProgressFill) -> Self {
        self.fill = fill;
        self
    }

    /// Draw the progress bar at the given rect.
    pub fn draw(&self, rect: Rect, list: &mut DrawList, style: &StyleResolver) {
        list.push_debug_scope_rect("ProgressBar", rect);
        let border_radius = style.scalar(StyleKey::BorderRadius).min(rect.height * 0.5);
        let track = Rect::new(rect.x, rect.y, rect.width, rect.height);
        if !self.slim {
            // Track: the sunken well (dark trough + inset shadow + under line).
            list.chrome_rect(
                track,
                border_radius,
                1.0,
                style.color(StyleKey::ProgressBackground),
                [0.0, 0.0, 0.0, 0.6],
            );
            draw_inset_shadow(
                list,
                style,
                track,
                style.scalar(StyleKey::InnerShadowDepth),
                1.0,
            );
        }
        // A slim bar has no border to keep clear of.
        let inner = if self.slim { track } else { track.inset(1.0) };

        if let Some(step) = self.sweep {
            // `linear-gradient(90deg, transparent, --accent-sweep,
            // transparent)`, clipped by the track: at 0.85 opacity in a
            // track, at full opacity when slim.
            if inner.width > 0.0 && inner.height > 0.0 {
                let mut sweep = style.color(StyleKey::AccentSweep);
                if !self.slim {
                    sweep[3] *= 0.85;
                }
                let clear = [sweep[0], sweep[1], sweep[2], 0.0];
                let w = inner.width * SWEEP_W;
                let x = inner.x + inner.width * sweep_left(step);
                list.push_clip(inner);
                list.horizontal_gradient(
                    Rect::new(x, inner.y, w * 0.5, inner.height),
                    clear,
                    sweep,
                );
                list.horizontal_gradient(
                    Rect::new(x + w * 0.5, inner.y, w * 0.5, inner.height),
                    sweep,
                    clear,
                );
                list.pop_clip();
            }
            list.pop_debug_scope();
            return;
        }

        // Fill - color from the caller-owned policy, painted as the accent
        // gradient (brighter at the top) with a 1px top highlight.
        let fill_color = self.fill.color(self.value, style);

        let fill_width = (rect.width * self.value).min(inner.width.max(0.0));
        if fill_width > 0.0 {
            let fill_rect = Rect::new(inner.x, inner.y, fill_width, inner.height.max(0.0));
            list.chrome_rect_gradient(
                fill_rect,
                border_radius,
                0.0,
                fill_color,
                [
                    fill_color[0] * 0.8,
                    fill_color[1] * 0.8,
                    fill_color[2] * 0.82,
                    fill_color[3],
                ],
                [0.0; 4],
            );
            let hl = style.color(StyleKey::EdgeHighlight);
            list.quad(
                fill_rect.x,
                fill_rect.y,
                fill_rect.width,
                1.0,
                [hl[0], hl[1], hl[2], 0.35],
            );
        }

        // Text (percentage)
        if self.show_text {
            let pct = (self.value * 100.0) as u32;
            let text = format!("{}%", pct);
            let font_size = rect.height * 0.7;
            let (text_width, _) =
                list.measure_text_with_font(&text, font_size, None, style.theme().font.as_ref());
            let text_x = rect.x + (rect.width - text_width) / 2.0;
            let text_y = list.vcentered_text_y(
                rect.y,
                rect.height,
                font_size,
                style.theme().font.as_ref(),
                &text,
            );

            let text_color = style.color(StyleKey::Text);
            let block = TextBlock::new(&text, text_x, text_y)
                .with_size(font_size)
                .with_color_f32(text_color)
                .with_font_opt(style.theme().font.clone());
            list.text(block);
        }
        list.pop_debug_scope();
    }

    /// Draw with a label to the left.
    pub fn draw_labeled(
        &self,
        label: &str,
        label_width: f32,
        rect: Rect,
        list: &mut DrawList,
        style: &StyleResolver,
    ) {
        // Unlike the other thin wrappers this one is scoped, because it passes a
        // *derived* rect inward: `ProgressBar (labeled)` declaring `rect` with a
        // child `ProgressBar` declaring `bar_rect` is the layout fact worth
        // recording, and the only thing that catches label_width >= rect.width.
        list.push_debug_scope_rect(crate::widgets::scope_name("ProgressBar", label), rect);

        // Label on the left
        let font_size = style.scalar(StyleKey::FontSize) * 0.75;
        let label_y = list.vcentered_text_y(
            rect.y,
            rect.height,
            font_size,
            style.theme().font.as_ref(),
            label,
        );
        let text_color = style.color(StyleKey::Text);
        let label_block = TextBlock::new(label, rect.x, label_y)
            .with_size(font_size)
            .with_color_f32(text_color)
            .with_font_opt(style.theme().font.clone());
        list.text(label_block);

        // Progress bar on the right
        let bar_rect = Rect::new(
            rect.x + label_width,
            rect.y,
            rect.width - label_width,
            rect.height,
        );
        self.draw(bar_rect, list, style);
        list.pop_debug_scope();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    fn theme() -> Theme {
        Theme::default()
    }

    /// The fill quad is the second chrome instance (background is first).
    fn fill_color(bar: &ProgressBar, theme: &Theme) -> [f32; 4] {
        // The draw path paints exactly this policy color as the fill's gradient
        // top (the visual layering around it is covered by the gallery).
        let style = StyleResolver::new(theme);
        bar.fill.color(bar.value, &style)
    }

    #[test]
    fn the_next_step_comes_when_the_step_changes() {
        let ms = std::time::Duration::from_millis;
        for elapsed in [0, 1, 119, 120, 250, 1_000] {
            let next = indeterminate_next_step(ms(elapsed));
            assert!(next > ms(0) && next <= INDETERMINATE_STEP, "{elapsed} ms");
            let at = ms(elapsed) + next;
            assert_eq!(indeterminate_step(at), indeterminate_step(ms(elapsed)) + 1);
            assert_eq!(
                indeterminate_step(at - ms(1)),
                indeterminate_step(ms(elapsed))
            );
        }
    }

    #[test]
    fn the_sweep_steps_across_and_wraps() {
        assert_eq!(indeterminate_step(std::time::Duration::from_millis(0)), 0);
        assert_eq!(indeterminate_step(std::time::Duration::from_millis(119)), 0);
        assert_eq!(indeterminate_step(std::time::Duration::from_millis(240)), 2);
        assert!(
            (sweep_left(0) + SWEEP_W).abs() < 1e-6,
            "starts off the left"
        );
        assert!((sweep_left(1) - (0.03 - SWEEP_W)).abs() < 1e-6);
        // 134% of travel: at step 44 only 2% is left on the track; 45 wraps.
        assert!((sweep_left(44) - 0.98).abs() < 1e-6, "leaving on the right");
        assert!((sweep_left(45) - (0.01 - SWEEP_W)).abs() < 1e-6, "wrapped");
    }

    #[test]
    fn an_indeterminate_bar_draws_a_clipped_sweep_and_no_fill() {
        let theme = theme();
        let style = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        ProgressBar::indeterminate(20).draw(Rect::new(0.0, 0.0, 200.0, 7.0), &mut list, &style);
        assert_eq!(
            list.chrome_instance_count(),
            ProgressBar::indeterminate(0).sweep.map_or(0, |_| {
                let mut plain = DrawList::new();
                // A bare track draws the same chrome as the sweep's.
                ProgressBar::new(0.0).draw(Rect::new(0.0, 0.0, 200.0, 7.0), &mut plain, &style);
                plain.chrome_instance_count()
            }),
            "only the track is chrome; the sweep is two gradient quads"
        );
        assert!(!list.vertices.is_empty(), "the sweep's gradient quads");
        assert_eq!(list.clip_len(), 0, "its clip is popped");
    }

    /// The brightest colour among the sweep's gradient vertices.
    fn sweep_peak(list: &DrawList) -> [f32; 4] {
        list.vertices
            .iter()
            .map(|v| v.color)
            .fold([0.0; 4], |a, c| if c[3] > a[3] { c } else { a })
    }

    #[test]
    fn the_sweep_is_the_accent_sweep_colour() {
        let theme = theme();
        let style = StyleResolver::new(&theme);
        let rect = Rect::new(0.0, 0.0, 200.0, 7.0);
        let mut list = DrawList::new();
        ProgressBar::indeterminate(20).draw(rect, &mut list, &style);
        let mut tracked = theme.accent_sweep;
        tracked[3] *= 0.85;
        assert_eq!(sweep_peak(&list), tracked, "0.85 opacity in a track");

        let mut list = DrawList::new();
        ProgressBar::indeterminate(20).slim().draw(
            Rect::new(0.0, 0.0, 200.0, SLIM_HEIGHT),
            &mut list,
            &style,
        );
        assert_eq!(sweep_peak(&list), theme.accent_sweep, "full opacity slim");
    }

    #[test]
    fn a_slim_bar_has_no_track_and_sweeps_its_full_height() {
        let theme = theme();
        let style = StyleResolver::new(&theme);
        let rect = Rect::new(10.0, 20.0, 200.0, SLIM_HEIGHT);
        let mut list = DrawList::new();
        ProgressBar::indeterminate(20)
            .slim()
            .draw(rect, &mut list, &style);
        assert_eq!(list.chrome_instance_count(), 0, "no trough or border");
        let ys: Vec<f32> = list.vertices.iter().map(|v| v.position[1]).collect();
        assert!(ys.contains(&20.0) && ys.contains(&22.0), "{ys:?}");

        // A slim determinate bar is only its fill and the fill's top highlight
        // (Forge keeps `inset 0 1px 0` on the fill at any size).
        let mut list = DrawList::new();
        ProgressBar::new(0.5).slim().draw(rect, &mut list, &style);
        assert_eq!(
            list.chrome_instance_count(),
            2,
            "the fill and its highlight"
        );
    }

    #[test]
    fn default_policy_is_stat_banding() {
        assert_eq!(
            ProgressFill::default(),
            ProgressFill::Stat {
                low: 0.25,
                medium: 0.5
            }
        );
        assert_eq!(ProgressBar::new(0.5).fill, ProgressFill::default());
    }

    #[test]
    fn stat_banding_picks_palette_by_threshold() {
        let t = theme();
        assert_eq!(fill_color(&ProgressBar::new(0.10), &t), t.progress_fill_low);
        assert_eq!(
            fill_color(&ProgressBar::new(0.40), &t),
            t.progress_fill_medium
        );
        assert_eq!(fill_color(&ProgressBar::new(0.90), &t), t.progress_fill);
    }

    #[test]
    fn custom_thresholds_shift_the_bands() {
        let t = theme();
        // With low=0.5 the 0.40 value now reads as "low" rather than "medium".
        let bar = ProgressBar::new(0.40).with_fill(ProgressFill::Stat {
            low: 0.5,
            medium: 0.8,
        });
        assert_eq!(fill_color(&bar, &t), t.progress_fill_low);
    }

    #[test]
    fn solid_fill_ignores_value() {
        let t = theme();
        // A neutral solid bar uses one key regardless of value (low isn't "bad").
        let low = ProgressBar::new(0.05).with_fill(ProgressFill::Solid(StyleKey::Accent));
        let high = ProgressBar::new(0.95).with_fill(ProgressFill::Solid(StyleKey::Accent));
        assert_eq!(fill_color(&low, &t), t.accent);
        assert_eq!(fill_color(&high, &t), t.accent);
    }
}

//! One status line; see [`SettingStatus`].

use crate::color::{HUE_DANGER, HUE_WARN, oklch};
use crate::layout::Rect;
use crate::shadow::{BoxShadow, CornerRadii};
use crate::{DrawList, Ink, Status, StyleKey, StyleResolver, TextBlock, TextSize, status_dot};

/// The dot's diameter, the gap between the dot, the word and the detail, and
/// the height of each line.
const DOT: f32 = 6.0;
const GAP: f32 = 6.0;
const LINE_H: f32 = 14.0;
/// How far a lit dot's glow blurs out (Forge: `round(size × 0.9)`).
const GLOW_BLUR: f32 = 5.0;
/// The dot's dark ring and the light along its top edge.
const RING: [f32; 4] = [0.0, 0.0, 0.0, 0.55];
const TOP_EDGE: [f32; 4] = [1.0, 1.0, 1.0, 0.35];

/// What a [`SettingStatus`] reports, which picks its dot and its word's ink
/// (Forge's `StatusDot` tones).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SettingStatusTone {
    /// Healthy: a green dot, glowing.
    Ok,
    /// Nothing to report: a grey dot, unlit.
    #[default]
    Idle,
    /// Working on it (a test running): an accent dot, glowing.
    Running,
    /// Waiting (connecting): an amber dot, glowing; the word in the soft
    /// warning ink.
    Waiting,
    /// Failed: a red dot, glowing; the word in the danger hint.
    Error,
    /// Switched off, or not saved yet: an empty socket; the word in the
    /// caption ink.
    Off,
}

impl SettingStatusTone {
    /// The dot's fill and glow under `styles`, or `None` for the empty
    /// socket of [`Off`](Self::Off). An [`Idle`](Self::Idle) dot's glow is
    /// clear.
    pub fn dot(self, styles: &StyleResolver) -> Option<([f32; 4], [f32; 4])> {
        let fade = |c: [f32; 4], alpha: f32| [c[0], c[1], c[2], alpha];
        let hue = |lightness: f32, chroma: f32, hue: f32| {
            let fill = oklch(lightness, chroma, hue, 1.0);
            Some((fill, fade(fill, 0.55)))
        };
        match self {
            Self::Ok => {
                let ok = styles.color(StyleKey::StatusOk);
                Some((ok, fade(ok, 0.6)))
            }
            Self::Idle => Some((oklch(0.62, 0.01, 250.0, 1.0), [0.0; 4])),
            Self::Running => Some((
                styles.color(StyleKey::AccentTick),
                styles.color(StyleKey::AccentGlow),
            )),
            Self::Waiting => hue(0.8, 0.14, HUE_WARN),
            Self::Error => hue(0.68, 0.17, HUE_DANGER),
            Self::Off => None,
        }
    }

    /// The word's ink.
    fn ink(self, styles: &StyleResolver) -> [f32; 4] {
        match self {
            Self::Ok | Self::Idle | Self::Running => styles.ink(Ink::Muted),
            Self::Waiting => styles.color(StyleKey::WarnSoftInk),
            Self::Error => styles.color(StyleKey::DangerHint),
            Self::Off => styles.ink(Ink::Caption),
        }
    }
}

/// One status line: a 6 px dot, a short mono word in the tone's ink
/// ("connected", "down"), and a sentence of detail in the muted ink that
/// wraps under itself. A custom settings page draws it in a list row or an
/// editor (a server's connection, a rule's problem):
///
/// ```ignore
/// let status = SettingStatus::new(SettingStatusTone::Error)
///     .label("down")
///     .detail("Connection refused.");
/// // When planning the row:
/// let height = status.height(width, list, layout.styles);
/// // When drawing it:
/// status.draw((frame.left, frame.right), top, ui.list(), frame.styles);
/// ```
#[derive(Clone, Copy, Debug, Default)]
pub struct SettingStatus<'a> {
    tone: SettingStatusTone,
    label: Option<&'a str>,
    detail: Option<&'a str>,
}

impl<'a> SettingStatus<'a> {
    /// A status line in `tone`, with only its dot.
    pub fn new(tone: SettingStatusTone) -> Self {
        Self {
            tone,
            ..Self::default()
        }
    }

    /// The word after the dot. An empty word shows nothing.
    pub fn label(mut self, text: &'a str) -> Self {
        self.label = (!text.is_empty()).then_some(text);
        self
    }

    /// The sentence after the word. An empty one shows nothing.
    pub fn detail(mut self, text: &'a str) -> Self {
        self.detail = (!text.is_empty()).then_some(text);
        self
    }

    /// How tall the line is at `width`: one 14 px line, or as many as the
    /// detail wraps to.
    pub fn height(&self, width: f32, list: &mut DrawList, styles: &StyleResolver) -> f32 {
        let (_, detail) = self.blocks((0.0, width), 0.0, list, styles);
        detail.map_or(LINE_H, |block| list.measure_block(&block).1.max(LINE_H))
    }

    /// The word's and the detail's blocks when drawn from `top` between
    /// `left` and `right`.
    fn blocks(
        &self,
        (left, right): (f32, f32),
        top: f32,
        list: &mut DrawList,
        styles: &StyleResolver,
    ) -> (Option<TextBlock>, Option<TextBlock>) {
        let mut x = left + DOT + GAP;
        let word = self.label.map(|text| {
            let block = styles
                .mono_block(text, x, top, TextSize::Meta, Ink::Muted)
                .with_color_f32(self.tone.ink(styles))
                .with_line_height(LINE_H);
            x += list.measure_block(&block).0 + GAP;
            block
        });
        let detail = self.detail.map(|text| {
            styles
                .sans_block(text, x, top, TextSize::Dense, Ink::Muted)
                .with_line_height(LINE_H)
                .with_max_width((right - x).max(0.0))
        });
        (word, detail)
    }

    /// Draw the line from `top` between `left` and `right`.
    pub fn draw(&self, edges: (f32, f32), top: f32, list: &mut DrawList, styles: &StyleResolver) {
        let (word, detail) = self.blocks(edges, top, list, styles);
        // The dot sits on the middle of the x-height of the font beside it:
        // the word's, or the detail's when there is no word.
        let middle = match word.as_ref().or(detail.as_ref()) {
            Some(block) => {
                let m = list.block_vmetrics(block);
                block.y + (m.baseline_ratio - m.x_ratio / 2.0) * block.font_size
            }
            None => top + LINE_H / 2.0,
        };
        let center = (edges.0 + DOT / 2.0, middle);
        match self.tone.dot(styles) {
            Some((fill, glow)) => lit_dot(list, center, fill, glow),
            None => status_dot(list, styles, center, Status::Off),
        }
        for block in [word, detail].into_iter().flatten() {
            list.text(block);
        }
    }
}

/// A lit 6 px dot centred on `center`: its glow, a dark ring,
/// the face, and a light line along its top edge.
fn lit_dot(list: &mut DrawList, center: (f32, f32), fill: [f32; 4], glow: [f32; 4]) {
    let r = DOT / 2.0;
    let rect = Rect::new(center.0 - r, center.1 - r, DOT, DOT);
    let radii = CornerRadii::uniform(r);
    // A clear glow (an idle dot's) draws nothing.
    list.box_shadow_outset(
        rect,
        radii,
        BoxShadow {
            blur: GLOW_BLUR,
            color: glow,
            ..BoxShadow::default()
        },
    );
    list.box_shadow_outset(
        rect,
        radii,
        BoxShadow {
            spread: 1.0,
            color: RING,
            ..BoxShadow::default()
        },
    );
    list.rounded_rect(rect, r, fill);
    list.box_shadow_inset(
        rect,
        radii,
        BoxShadow {
            offset: [0.0, 1.0],
            color: TOP_EDGE,
            inset: true,
            ..BoxShadow::default()
        },
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    const EDGES: (f32, f32) = (20.0, 420.0);
    const TOP: f32 = 50.0;
    const DETAIL: &str =
        "Connection refused by work.example.com:9876. Retrying every 30 seconds until it answers.";

    fn drawn(status: &SettingStatus, edges: (f32, f32)) -> DrawList {
        let theme = Theme::forge();
        let mut list = DrawList::new();
        status.draw(edges, TOP, &mut list, &StyleResolver::new(&theme));
        list
    }

    fn text<'l>(list: &'l DrawList, content: &str) -> &'l TextBlock {
        list.texts
            .iter()
            .find(|block| block.content == content)
            .unwrap_or_else(|| panic!("no {content:?} drawn"))
    }

    /// The dot's face: the 6 px rounded rect drawn in `fill`.
    fn face(list: &DrawList, fill: [f32; 4]) -> [f32; 4] {
        list.chrome_instances()
            .find(|quad| quad.bg == fill)
            .map(|quad| quad.rect)
            .expect("the dot's face")
    }

    #[test]
    fn one_line_is_14px_and_a_long_detail_wraps_in_14px_lines() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        let short = SettingStatus::new(SettingStatusTone::Ok).label("connected");
        assert_eq!(short.height(400.0, &mut list, &styles), 14.0);
        let narrow = SettingStatus::new(SettingStatusTone::Error)
            .label("down")
            .detail(DETAIL);
        let height = narrow.height(200.0, &mut list, &styles);
        assert!(height >= 28.0, "wraps: {height}");
        assert_eq!(height % 14.0, 0.0, "whole lines: {height}");
        assert_eq!(narrow.height(2000.0, &mut list, &styles), 14.0);
    }

    #[test]
    fn the_dot_then_the_mono_word_then_the_detail_6px_apart() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let status = SettingStatus::new(SettingStatusTone::Error)
            .label("down")
            .detail(DETAIL);
        let list = drawn(&status, EDGES);
        let (fill, _) = SettingStatusTone::Error.dot(&styles).expect("lit");
        let dot = face(&list, fill);
        assert_eq!((dot[0], dot[2], dot[3]), (EDGES.0, 6.0, 6.0));
        let word = text(&list, "down");
        assert_eq!(word.x, EDGES.0 + 12.0);
        assert_eq!(word.font_size, 10.0);
        assert_eq!(word.font, theme.mono_font);
        let mut measure = DrawList::new();
        let word_w = measure.measure_block(word).0;
        let detail = text(&list, DETAIL);
        assert_eq!(detail.x, word.x + word_w + 6.0);
        assert_eq!(detail.font_size, 10.5);
        assert_eq!(detail.line_height, 14.0);
        assert_eq!(detail.max_width, EDGES.1 - detail.x, "wraps under itself");
        assert_eq!(
            detail.color,
            crate::color::text_color(styles.ink(Ink::Muted))
        );
        assert_eq!((word.y, detail.y), (TOP, TOP), "one line box");
    }

    #[test]
    fn without_a_word_the_detail_follows_the_dot() {
        let list = drawn(
            &SettingStatus::new(SettingStatusTone::Idle).detail("Not checked yet."),
            EDGES,
        );
        assert_eq!(text(&list, "Not checked yet.").x, EDGES.0 + 12.0);
        // An empty word or detail is none at all.
        let list = drawn(
            &SettingStatus::new(SettingStatusTone::Idle)
                .label("")
                .detail(""),
            EDGES,
        );
        assert!(list.texts.is_empty());
    }

    #[test]
    fn the_word_takes_the_tones_ink() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let muted = styles.ink(Ink::Muted);
        for (tone, ink) in [
            (SettingStatusTone::Ok, muted),
            (SettingStatusTone::Idle, muted),
            (SettingStatusTone::Running, muted),
            (SettingStatusTone::Waiting, theme.warn_soft_ink),
            (SettingStatusTone::Error, theme.danger_hint),
            (SettingStatusTone::Off, styles.ink(Ink::Caption)),
        ] {
            let list = drawn(&SettingStatus::new(tone).label("word"), EDGES);
            assert_eq!(
                text(&list, "word").color,
                crate::color::text_color(ink),
                "{tone:?}"
            );
        }
    }

    #[test]
    fn the_dot_sits_on_the_middle_of_the_words_x_height() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let list = drawn(
            &SettingStatus::new(SettingStatusTone::Ok).label("connected"),
            EDGES,
        );
        let mut measure = DrawList::new();
        let word = text(&list, "connected");
        let m = measure.block_vmetrics(word);
        let baseline = word.y + m.baseline_ratio * word.font_size;
        let middle = baseline - m.x_ratio * word.font_size / 2.0;
        let (fill, _) = SettingStatusTone::Ok.dot(&styles).expect("lit");
        let dot = face(&list, fill);
        assert!(
            (dot[1] + 3.0 - middle).abs() < 0.01,
            "dot centre {} vs x-height middle {middle}",
            dot[1] + 3.0
        );
        assert_eq!(fill, theme.status_ok);
    }

    #[test]
    fn lit_tones_glow_idle_does_not_and_off_is_a_socket() {
        let theme = Theme::forge();
        let styles = StyleResolver::new(&theme);
        let glows = |tone: SettingStatusTone| {
            let list = drawn(&SettingStatus::new(tone), EDGES);
            list.shadow_instance_count()
        };
        // A lit dot: its glow, its dark ring and its light top edge.
        for tone in [
            SettingStatusTone::Ok,
            SettingStatusTone::Running,
            SettingStatusTone::Waiting,
            SettingStatusTone::Error,
        ] {
            assert_eq!(glows(tone), 3, "{tone:?}");
        }
        // Idle is a grey dot with the ring and edge but no glow.
        assert_eq!(glows(SettingStatusTone::Idle), 2);
        let fills: Vec<_> = [
            SettingStatusTone::Ok,
            SettingStatusTone::Idle,
            SettingStatusTone::Running,
            SettingStatusTone::Waiting,
            SettingStatusTone::Error,
        ]
        .map(|tone| tone.dot(&styles).expect("lit").0)
        .to_vec();
        for (i, a) in fills.iter().enumerate() {
            for b in &fills[i + 1..] {
                assert_ne!(a, b, "each tone its own colour");
            }
        }
        assert_eq!(SettingStatusTone::Off.dot(&styles), None);
        let off = drawn(&SettingStatus::new(SettingStatusTone::Off), EDGES);
        assert_eq!(off.prim_counts().circle_instances, 2, "the socket");
    }
}

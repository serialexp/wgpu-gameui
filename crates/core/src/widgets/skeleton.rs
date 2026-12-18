//! Skeleton — the stand-in for content still loading (Forge `Skeleton`).
//!
//! Two forms: a bare [`bar`](Skeleton::bar), for one value still loading
//! inside a row, a header or a chip slot; and [`lines`](Skeleton::lines), a
//! few bars in a deep well, for a block of text still loading. Both are
//! painted with Forge's shimmer: a faint white band that brightens toward
//! the middle of every 180 px and dims again. Forge leaves the shimmer still
//! (its `--motion-shimmer` is unset), and so does this: a skeleton never asks
//! for another frame.
//!
//! The older animated bar is [`skeleton`](super::skeleton).
//!
//! ```no_run
//! # use wgpu_gameui::{Skeleton, layout::Rect};
//! # fn demo(list: &mut wgpu_gameui::DrawList, s: &wgpu_gameui::StyleResolver) {
//! Skeleton::bar().draw(Rect::new(0.0, 0.0, 120.0, 9.0), list, s);
//! let lines = Skeleton::lines(&[0.86, 0.64, 0.4]);
//! lines.draw(Rect::new(0.0, 20.0, 300.0, lines.height()), list, s);
//! # }
//! ```

use crate::chrome::{Background, GradientAxis};
use crate::layout::Rect;
use crate::shadow::{BoxShadow, CornerRadii};
use crate::style::{StyleKey, StyleResolver};

use super::DrawList;

/// The shimmer's dim and bright ends: white at 5% and 12%.
const SHIMMER_DIM: [f32; 4] = [1.0, 1.0, 1.0, 0.05];
const SHIMMER_BRIGHT: [f32; 4] = [1.0, 1.0, 1.0, 0.12];
/// The shimmer repeats every 180 px, brightest halfway.
const SHIMMER_TILE: f32 = 180.0;
/// A line's height in the lines form.
pub const SKELETON_LINE_H: f32 = 9.0;
/// The space between lines, and the well's padding.
const LINE_GAP: f32 = 6.0;
const WELL_PAD: f32 = 9.0;
/// The well's recess: `inset 0 2px 5px rgba(0,0,0,.6)`.
const WELL_RECESS: ([f32; 2], f32, [f32; 4]) = ([0.0, 2.0], 5.0, [0.0, 0.0, 0.0, 0.6]);

#[derive(Debug, Clone, Copy, PartialEq)]
enum Form<'a> {
    Bar { round: bool },
    Lines(&'a [f32]),
}

/// A stand-in for content still loading: Forge `Skeleton`.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Skeleton<'a> {
    form: Form<'a>,
}

impl<'a> Skeleton<'a> {
    /// Forge's default lines: 90%, 70% and 48% of the well's width.
    pub const DEFAULT_LINES: &'static [f32] = &[0.9, 0.7, 0.48];

    /// One bare shimmer bar filling the rect it is drawn in, with the
    /// theme's small corner.
    pub fn bar() -> Self {
        Self {
            form: Form::Bar { round: false },
        }
    }

    /// Make a bar a pill (or a dot, when it is square).
    pub fn round(mut self) -> Self {
        if let Form::Bar { round } = &mut self.form {
            *round = true;
        }
        self
    }

    /// Bars in a deep well, one per entry of `widths`, each that share of
    /// the well's inner width (`0.0..=1.0`).
    pub fn lines(widths: &'a [f32]) -> Self {
        Self {
            form: Form::Lines(widths),
        }
    }

    /// The height the lines form needs: its well's edges and padding around
    /// its lines. A bar is as tall as the rect it is drawn in, so it has none
    /// of its own.
    pub fn height(&self) -> f32 {
        match self.form {
            Form::Bar { .. } => 0.0,
            Form::Lines(widths) => {
                let n = widths.len() as f32;
                2.0 + 2.0 * WELL_PAD + n * SKELETON_LINE_H + (n - 1.0).max(0.0) * LINE_GAP
            }
        }
    }

    /// Draw the skeleton filling `rect`.
    pub fn draw(&self, rect: Rect, list: &mut DrawList, s: &StyleResolver) {
        if rect.width <= 0.0 || rect.height <= 0.0 {
            return;
        }
        list.push_debug_scope_rect("Skeleton", rect);
        let radius = s.scalar(StyleKey::BorderRadius);
        match self.form {
            Form::Bar { round } => {
                let radius = if round {
                    rect.width.min(rect.height) * 0.5
                } else {
                    radius
                };
                shimmer(list, rect, radius);
            }
            Form::Lines(widths) => {
                let border = s.scalar(StyleKey::BorderWidth);
                list.chrome_rect(
                    rect,
                    radius,
                    border,
                    s.color(StyleKey::WellDeep),
                    s.color(StyleKey::EdgeHard),
                );
                let inner = rect.inset(border);
                let (offset, blur, color) = WELL_RECESS;
                list.box_shadow_inset(
                    inner,
                    CornerRadii::uniform((radius - border).max(0.0)),
                    BoxShadow {
                        offset,
                        blur,
                        color,
                        inset: true,
                        ..BoxShadow::default()
                    },
                );
                let content = inner.inset(WELL_PAD);
                let mut y = content.y;
                for &share in widths {
                    let w = content.width * share.clamp(0.0, 1.0);
                    shimmer(list, Rect::new(content.x, y, w, SKELETON_LINE_H), radius);
                    y += SKELETON_LINE_H + LINE_GAP;
                }
            }
        }
        list.pop_debug_scope();
    }
}

/// The shimmer's colour `x` px from the start of a tile.
fn shimmer_at(x: f32) -> [f32; 4] {
    let half = SHIMMER_TILE * 0.5;
    let x = x.rem_euclid(SHIMMER_TILE);
    let t = if x <= half {
        x / half
    } else {
        (SHIMMER_TILE - x) / half
    };
    let a = SHIMMER_DIM[3] * (1.0 - t) + SHIMMER_BRIGHT[3] * t;
    [1.0, 1.0, 1.0, a]
}

/// Paint `rect` with the shimmer, `linear-gradient(90deg, dim, bright,
/// dim)` repeating every [`SHIMMER_TILE`] from its left edge: one
/// horizontal gradient per half tile, the outer corners rounded by
/// `radius`.
fn shimmer(list: &mut DrawList, rect: Rect, radius: f32) {
    if rect.width <= 0.0 || rect.height <= 0.0 {
        return;
    }
    let half = SHIMMER_TILE * 0.5;
    let radius = radius.min(rect.width * 0.5).min(rect.height * 0.5);
    let mut x = 0.0;
    while x < rect.width {
        let mut end = ((x / half).floor() + 1.0) * half;
        // A tail narrower than the corner joins the piece before it, so
        // the rounded end is drawn whole.
        if rect.width - end < radius {
            end = rect.width;
        }
        let end = end.min(rect.width);
        let left = if x == 0.0 { radius } else { 0.0 };
        let right = if end == rect.width { radius } else { 0.0 };
        list.paint_quad_background(
            Rect::new(rect.x + x, rect.y, end - x, rect.height),
            Background::LinearGradient {
                start: shimmer_at(x),
                end: shimmer_at(end),
                axis: GradientAxis::Horizontal,
            },
            CornerRadii::new(left, right, right, left),
        );
        x = end;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Theme;

    fn draw(skeleton: Skeleton, rect: Rect) -> DrawList {
        let theme = Theme::forge();
        let s = StyleResolver::new(&theme);
        let mut list = DrawList::new();
        skeleton.draw(rect, &mut list, &s);
        list
    }

    #[test]
    fn the_shimmer_brightens_to_the_middle_of_each_tile() {
        assert_eq!(shimmer_at(0.0), SHIMMER_DIM);
        assert_eq!(shimmer_at(90.0), SHIMMER_BRIGHT);
        assert_eq!(shimmer_at(180.0), SHIMMER_DIM);
        assert!((shimmer_at(45.0)[3] - 0.085).abs() < 1e-6);
        assert_eq!(shimmer_at(270.0), SHIMMER_BRIGHT, "it repeats");
    }

    #[test]
    fn a_short_bar_is_one_gradient_with_the_theme_corner() {
        let list = draw(Skeleton::bar(), Rect::new(5.0, 6.0, 40.0, 12.0));
        assert_eq!(list.chrome_instance_count(), 1);
        let bar = list.chrome_instance(0).unwrap();
        assert_eq!(bar.rect, [5.0, 6.0, 40.0, 12.0]);
        assert_eq!(bar.bg, SHIMMER_DIM);
        assert_eq!(bar.bg2, shimmer_at(40.0));
        let r = Theme::forge().border_radius;
        assert_eq!(bar.radii, [r, r, r, r]);
        assert_eq!(list.next_repaint(), None, "the shimmer stands still");
    }

    #[test]
    fn a_long_bar_is_cut_at_each_half_tile_and_rounded_only_at_its_ends() {
        let list = draw(Skeleton::bar().round(), Rect::new(0.0, 0.0, 200.0, 8.0));
        let pieces: Vec<_> = list.chrome_instances().collect();
        let rects: Vec<_> = pieces.iter().map(|p| p.rect).collect();
        assert_eq!(
            rects,
            vec![
                [0.0, 0.0, 90.0, 8.0],
                [90.0, 0.0, 90.0, 8.0],
                [180.0, 0.0, 20.0, 8.0]
            ]
        );
        assert_eq!(pieces[0].radii, [4.0, 0.0, 0.0, 4.0]);
        assert_eq!(pieces[1].radii, [0.0; 4]);
        assert_eq!(pieces[2].radii, [0.0, 4.0, 4.0, 0.0]);
        assert_eq!(pieces[1].bg, SHIMMER_BRIGHT, "brightest at 90 px");
    }

    #[test]
    fn a_tail_narrower_than_the_corner_joins_the_piece_before() {
        let list = draw(Skeleton::bar().round(), Rect::new(0.0, 0.0, 93.0, 10.0));
        let rects: Vec<_> = list.chrome_instances().map(|p| p.rect).collect();
        assert_eq!(rects, vec![[0.0, 0.0, 93.0, 10.0]]);
    }

    #[test]
    fn a_round_square_bar_is_a_dot() {
        let list = draw(Skeleton::bar().round(), Rect::new(0.0, 0.0, 9.0, 9.0));
        assert_eq!(list.chrome_instance(0).unwrap().radii, [4.5; 4]);
    }

    #[test]
    fn lines_sit_in_a_deep_well_at_their_shares_of_its_width() {
        let theme = Theme::forge();
        let lines = Skeleton::lines(&[0.5, 1.0]);
        assert_eq!(
            lines.height(),
            2.0 + 18.0 + 2.0 * SKELETON_LINE_H + LINE_GAP
        );
        let rect = Rect::new(10.0, 20.0, 222.0, lines.height());
        let list = draw(lines, rect);
        let well = list.chrome_instance(0).unwrap();
        assert_eq!(well.bg, theme.well_deep);
        assert_eq!(well.border, theme.edge_hard);
        let shadow = list.shadow_instances().next().expect("the recess");
        assert_eq!(shadow.translation[3], 1.0, "inset");
        // The inner width is 222 - 2 - 18 = 202.
        let bars: Vec<_> = list.chrome_instances().skip(1).map(|p| p.rect).collect();
        assert_eq!(
            bars[0],
            [20.0, 30.0, 90.0, SKELETON_LINE_H],
            "first piece of 101 px"
        );
        assert_eq!(bars[1], [110.0, 30.0, 11.0, SKELETON_LINE_H]);
        assert_eq!(bars[2][1], 30.0 + SKELETON_LINE_H + LINE_GAP, "second line");
        let second: f32 = bars[2..].iter().map(|b| b[2]).sum();
        assert_eq!(second, 202.0);
    }
}

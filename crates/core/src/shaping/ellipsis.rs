//! Where a text is cut to end in an ellipsis. An ellipsized line is read
//! from the text laid out unwrapped (the layout measuring the block reads
//! too), a clamped text from its last allowed line laid out wrapped, and
//! both against the ellipsis's width laid out on its own: [`cut`] and
//! [`clamp`] read how much of the text fits before the '…'.

use super::{ShapedGlyph, ShapedLayout};

/// How far a text may run past its room and still count as fitting. Room
/// worked out by layout arithmetic (a key's width less its padding) lands a
/// rounding error either side of the width it was made from; a hundredth of
/// a pixel covers that and is far below anything that shows.
const SLACK: f32 = 0.01;

/// Whether `width` of text fits in `room`, give or take a rounding error.
pub(crate) fn fits(width: f32, room: f32) -> bool {
    width <= room + SLACK
}

/// How many bytes of `content`, laid out unwrapped as `layout`, fit in
/// `budget` before the ellipsis, with trailing whitespace dropped. Whole
/// clusters are kept from the start of the text, in its own order, so
/// right-to-left text keeps its start rather than whatever is drawn leftmost.
pub(super) fn cut(layout: &ShapedLayout, content: &str, budget: f32) -> usize {
    cut_from(&layout.glyphs, content, 0, budget)
}

/// Where `content`, laid out wrapped as `layout`, is cut to show `lines`
/// lines, the last ending in an ellipsis within `budget`: `None` when it
/// has no more lines than that. The lines before the last are kept whole;
/// of the last, whole clusters from its start that fit in `budget`, with
/// trailing whitespace dropped, so the '…' follows the last word kept, or
/// the line's end when it ends at a line break.
pub(super) fn clamp(
    layout: &ShapedLayout,
    content: &str,
    lines: usize,
    budget: f32,
) -> Option<usize> {
    if layout.lines.len() <= lines {
        return None;
    }
    let last = &layout.lines[lines.max(1) - 1];
    let glyphs = &layout.glyphs[last.glyphs.start as usize..last.glyphs.end as usize];
    Some(cut_from(glyphs, content, last.byte_start as usize, budget))
}

/// How many bytes of `content` are kept when `glyphs`, which lay out the
/// bytes from `start` on, are cut to fit `budget`: `start`, and whole
/// clusters after it in the content's order while their advances fit, with
/// trailing whitespace dropped.
fn cut_from(glyphs: &[ShapedGlyph], content: &str, start: usize, budget: f32) -> usize {
    // Each glyph's cluster, as ascending bytes, and its advance.
    let mut glyphs: Vec<(u32, u32, f32)> = glyphs
        .iter()
        .map(|g| {
            (
                g.byte_start.min(g.byte_end),
                g.byte_start.max(g.byte_end),
                g.advance,
            )
        })
        .collect();
    glyphs.sort_by_key(|&(start, _, _)| start);
    let mut width = 0.0;
    let mut cut = start as u32;
    for cluster in glyphs.chunk_by(|a, b| a.0 == b.0) {
        width += cluster.iter().map(|&(_, _, advance)| advance).sum::<f32>();
        if !fits(width, budget) {
            break;
        }
        cut = cluster.iter().map(|&(_, end, _)| end).fold(cut, u32::max);
    }
    let cut = (cut as usize).min(content.len());
    content[..cut].trim_end().len()
}

#[cfg(test)]
#[path = "ellipsis_tests.rs"]
mod tests;

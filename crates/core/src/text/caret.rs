//! Where the caret stands in laid-out text, and what a selection covers.

use super::*;

/// A place the caret can stand in laid-out text, with its line's geometry:
/// what click-to-place hit testing, vertical navigation, line-relative
/// Home/End and per-line selection rectangles read.
/// [`DrawList::caret_layout`](crate::DrawList::caret_layout) gives one per
/// cluster boundary of a block, from the layout it is drawn with.
///
/// `byte` is an **absolute** byte offset into the whole text. `x` is the caret
/// x from the block's left edge. `line` is the **visual** line ordinal (a soft
/// wrap produces a new visual line even without a `\n`), top-to-bottom.
/// `line_top` is the y of the top of that visual line; `line_height` its
/// height.
///
/// Where a wrap breaks a word, the byte it breaks at ends one line and starts
/// the next; [`caret_for_byte`] returns the first (end-of-line) one.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CaretPos {
    /// Absolute byte offset into the whole text (buffer-line base pre-added).
    pub byte: usize,
    /// Caret x from the block's left edge.
    pub x: f32,
    /// Visual line ordinal, top-to-bottom (a soft wrap starts a new visual line).
    pub line: usize,
    /// Y of the top of this visual line.
    pub line_top: f32,
    /// Height of this visual line.
    pub line_height: f32,
}

/// The entries of `layout` on visual line `line`, given each entry's line: a
/// caret or visual layout keeps its entries line by line, top to bottom.
pub(crate) fn on_line<T>(layout: &[T], line: usize, line_of: fn(&T) -> usize) -> &[T] {
    let start = layout.partition_point(|e| line_of(e) < line);
    let len = layout[start..].partition_point(|e| line_of(e) == line);
    &layout[start..start + len]
}

/// The caret position at (or just after) `byte`: the first entry whose byte is
/// `>= byte`, falling back to the last entry. Valid cursor positions always have
/// an exact match because every cluster boundary is recorded.
pub fn caret_for_byte(layout: &[CaretPos], byte: usize) -> CaretPos {
    // A layout keeps its lines in order, and they hold ascending runs of the
    // text, so every caret of a line before the first one reaching `byte` is
    // before it. Only within a line, where right-to-left text keeps its
    // carets in visual order, are the bytes out of order: find that line,
    // then the caret on it.
    let reaches = |p: &CaretPos| {
        on_line(layout, p.line, |q| q.line)
            .iter()
            .any(|q| q.byte >= byte)
    };
    let line_start = layout.partition_point(|p| !reaches(p));
    layout[line_start..]
        .iter()
        .copied()
        .find(|p| p.byte >= byte)
        .or_else(|| layout.last().copied())
        .unwrap_or(CaretPos {
            byte: 0,
            x: 0.0,
            line: 0,
            line_top: 0.0,
            line_height: 0.0,
        })
}

/// Hit-test a point (relative to the text block's top-left origin) to a byte
/// offset: pick the visual line whose `[line_top, line_top+line_height)` band
/// brackets `y` (clamping above the first / below the last line), then the
/// nearest caret `x` on that line.
pub fn byte_at_point(layout: &[CaretPos], x: f32, y: f32) -> usize {
    let Some(target_line) = line_at(layout, y) else {
        return 0;
    };

    let mut best_byte = 0usize;
    let mut best_dx = f32::MAX;
    for p in on_line(layout, target_line, |p| p.line) {
        let dx = (p.x - x).abs();
        if dx < best_dx {
            best_dx = dx;
            best_byte = p.byte;
        }
    }
    best_byte
}

/// The visual line whose `[line_top, line_top+line_height)` band brackets
/// `y`, clamping above the first line and below the last; `None` for no
/// carets.
fn line_at(layout: &[CaretPos], y: f32) -> Option<usize> {
    let first = layout.first()?;
    let last = layout.last()?;
    Some(if y < first.line_top {
        first.line
    } else if y >= last.line_top + last.line_height {
        last.line
    } else {
        // Lines are kept top to bottom, so the first caret whose line ends
        // below `y` is on the line holding it, if any does.
        layout
            .get(layout.partition_point(|p| p.line_top + p.line_height <= y))
            .filter(|p| y >= p.line_top)
            .map_or(last.line, |p| p.line)
    })
}

/// Hit-test a point (relative to the text block's top-left origin) to the
/// character **under** it rather than the caret nearest it: on the visual
/// line [`byte_at_point`] picks from `carets`, the start byte of the glyph
/// whose cell holds `x`, so either half of a character is that character,
/// whichever way it reads. Left or right of the line, the glyph at that end;
/// on an empty line, where the line starts. What a double-click picks its
/// word around.
///
/// `carets` and `glyphs` are one block's
/// [`caret_layout`](crate::DrawList::caret_layout) and
/// [`visual_layout`](crate::DrawList::visual_layout). The lines come from the
/// carets, which an empty line has too; the character from the glyphs, since
/// in right-to-left text a character's start stop is on its right edge, and
/// where two runs meet two stops share an x, so the stops alone don't say
/// which character a point is over.
pub fn byte_under_point(carets: &[CaretPos], glyphs: &[VisualGlyph], x: f32, y: f32) -> usize {
    let Some(line) = line_at(carets, y) else {
        return 0;
    };
    visual_hit(on_line(glyphs, line, |g| g.line), x).map_or_else(
        || {
            on_line(carets, line, |p| p.line)
                .first()
                .map_or(0, |p| p.byte)
        },
        |hit| hit.under,
    )
}

/// Move the caret to the visual line `dir` steps away (`-1` up, `+1` down),
/// landing at the caret nearest `desired_x` on that line (sticky-column vertical
/// navigation). Returns `byte` unchanged when already at the top/bottom line.
pub fn byte_on_adjacent_line(layout: &[CaretPos], byte: usize, dir: i32, desired_x: f32) -> usize {
    if layout.is_empty() {
        return byte;
    }
    let cur = caret_for_byte(layout, byte);
    let min_line = layout.first().unwrap().line as i32;
    let max_line = layout.last().unwrap().line as i32;
    let target = cur.line as i32 + dir;
    if target < min_line || target > max_line {
        return byte;
    }
    let target = target as usize;

    let mut best_byte = byte;
    let mut best_dx = f32::MAX;
    for p in on_line(layout, target, |p| p.line) {
        let dx = (p.x - desired_x).abs();
        if dx < best_dx {
            best_dx = dx;
            best_byte = p.byte;
        }
    }
    best_byte
}

/// One laid-out glyph cell in **visual** order, the primitive bidi-aware editing
/// builds on. cosmic-text lays glyphs out left-to-right on screen after bidi
/// reordering, so `[x, x + w]` is always the visual cell (positive `w`) regardless
/// of direction; `byte_start`/`byte_end` are the **logical** (ascending) byte range
/// the cell covers in the caller's text (the direction-mark prefix, if any, is
/// already subtracted out). `rtl` is the glyph's own bidi level parity — it can
/// differ from neighbours within one visual line (mixed bidi).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualGlyph {
    /// Logical (ascending) start byte of the cell in the caller's text.
    pub byte_start: usize,
    /// Logical (ascending) end byte of the cell in the caller's text.
    pub byte_end: usize,
    /// Visual left edge of the cell, from the block's left edge.
    pub x: f32,
    /// Visual cell width (always positive, after bidi reordering).
    pub w: f32,
    /// Visual line ordinal the cell sits on, top-to-bottom.
    pub line: usize,
    /// Y of the top of this visual line.
    pub line_top: f32,
    /// Height of this visual line.
    pub line_height: f32,
    /// Whether this glyph's own bidi level is right-to-left (may differ from
    /// neighbours within a mixed-bidi line).
    pub rtl: bool,
}

/// A selection-highlight rectangle, relative to the text block's top-left origin.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SelRect {
    /// Left edge, relative to the text block's top-left origin.
    pub x: f32,
    /// Top edge, relative to the text block's top-left origin.
    pub y: f32,
    /// Width of the highlight rectangle.
    pub w: f32,
    /// Height of the highlight rectangle.
    pub h: f32,
}

/// Selection-highlight rectangles for the logical byte range `[sel_start, sel_end)`
/// over a block's [`visual_layout`](crate::DrawList::visual_layout). Per visual line, the glyphs whose logical range
/// overlaps the selection are taken at their visual extents `[x, x+w]`, sorted, and
/// merged into contiguous spans — so a selection that straddles an LTR↔RTL boundary
/// yields the several disjoint rectangles it visually occupies, not one bogus span.
pub fn selection_rects(glyphs: &[VisualGlyph], sel_start: usize, sel_end: usize) -> Vec<SelRect> {
    let mut out: Vec<SelRect> = Vec::new();
    if sel_start >= sel_end || glyphs.is_empty() {
        return out;
    }
    const EPS: f32 = 0.5; // merge near-touching advances into one rect
    // The glyphs are kept line by line.
    for line in glyphs.chunk_by(|a, b| a.line == b.line) {
        let mut spans: Vec<(f32, f32, f32, f32)> = line
            .iter()
            .filter(|g| g.byte_start < sel_end && g.byte_end > sel_start)
            .map(|g| (g.x, g.x + g.w, g.line_top, g.line_height))
            .collect();
        if spans.is_empty() {
            continue;
        }
        spans.sort_by(|a, b| a.0.total_cmp(&b.0));
        let (lt, lh) = (spans[0].2, spans[0].3);
        let mut cur = (spans[0].0, spans[0].1);
        for &(s, e, _, _) in &spans[1..] {
            if s <= cur.1 + EPS {
                cur.1 = cur.1.max(e);
            } else {
                out.push(SelRect {
                    x: cur.0,
                    y: lt,
                    w: cur.1 - cur.0,
                    h: lh,
                });
                cur = (s, e);
            }
        }
        out.push(SelRect {
            x: cur.0,
            y: lt,
            w: cur.1 - cur.0,
            h: lh,
        });
    }
    out
}

/// The byte offset the caret lands on when moved one step in the **visual**
/// direction (`dir < 0` = screen-left, `dir > 0` = screen-right) from `cursor_byte`,
/// over a block's [`visual_layout`](crate::DrawList::visual_layout). Caret stops are the visual edges of each glyph
/// cell, mapped to a byte by the glyph's own bidi level (LTR: `start` at the left
/// edge, `end` at the right; RTL: the reverse), so Left/Right always move the caret
/// the way it moves on screen even across direction runs. Wraps to the adjacent
/// visual line's extreme at a line end. Returns `cursor_byte` unchanged when there
/// is nowhere to go.
///
/// Where a direction boundary gives a byte two stops (the end of one run, the
/// start of the other), the move starts from the one at `at`, the x the caret
/// is drawn at, when given; otherwise from the leftmost for a left move and
/// the rightmost for a right move. Returns the byte and the x of the stop
/// moved to, which the caret is drawn at ([`visual_caret_pos`]); `None` for
/// the x when there is nowhere to go.
pub fn visual_caret_neighbor(
    glyphs: &[VisualGlyph],
    cursor_byte: usize,
    dir: i32,
    at: Option<f32>,
) -> (usize, Option<f32>) {
    if glyphs.is_empty() || dir == 0 {
        return (cursor_byte, None);
    }
    let stops = caret_stops(glyphs);

    let of_byte = || stops.iter().filter(|s| s.byte == cursor_byte);
    let cur = match at {
        Some(at) => of_byte().min_by(|a, b| (a.x - at).abs().total_cmp(&(b.x - at).abs())),
        None if dir < 0 => of_byte().min_by(|a, b| a.x.total_cmp(&b.x)),
        None => of_byte().max_by(|a, b| a.x.total_cmp(&b.x)),
    };
    let Some(&CaretStop { x: cur_x, line, .. }) = cur else {
        return (cursor_byte, None);
    };
    const EPS: f32 = 0.01;

    // Nearest stop strictly in the visual direction on the same line.
    let same_line = if dir < 0 {
        stops
            .iter()
            .filter(|s| s.line == line && s.x < cur_x - EPS)
            .max_by(|a, b| a.x.total_cmp(&b.x))
    } else {
        stops
            .iter()
            .filter(|s| s.line == line && s.x > cur_x + EPS)
            .min_by(|a, b| a.x.total_cmp(&b.x))
    };
    if let Some(s) = same_line {
        return (s.byte, Some(s.x));
    }

    // Off the end of the line: wrap to the adjacent visual line's extreme.
    let target = line as i32 + dir.signum();
    if target < 0 {
        return (cursor_byte, None);
    }
    let target = target as usize;
    let wrapped = if dir < 0 {
        stops
            .iter()
            .filter(|s| s.line == target)
            .max_by(|a, b| a.x.total_cmp(&b.x))
    } else {
        stops
            .iter()
            .filter(|s| s.line == target)
            .min_by(|a, b| a.x.total_cmp(&b.x))
    };
    wrapped.map_or((cursor_byte, None), |s| (s.byte, Some(s.x)))
}

/// A direction-aware caret stop: the byte that begins at visual position `x` on
/// visual line `line`. Each glyph cell contributes two stops (its two visual
/// edges); for an RTL cell the logical-start byte is the *right* edge and the
/// logical-end byte the *left* edge (the reverse of an LTR cell).
#[derive(Debug, Clone, Copy)]
struct CaretStop {
    byte: usize,
    x: f32,
    line: usize,
    line_top: f32,
    line_height: f32,
}

/// Build the level-aware caret stops for a visual glyph layout — the shared
/// basis for [`visual_caret_neighbor`] (visual cursor movement) and
/// [`visual_caret_pos`] (edge-correct caret rendering).
fn caret_stops(glyphs: &[VisualGlyph]) -> Vec<CaretStop> {
    let mut stops = Vec::with_capacity(glyphs.len() * 2);
    for g in glyphs {
        let (left_byte, right_byte) = if g.rtl {
            (g.byte_end, g.byte_start)
        } else {
            (g.byte_start, g.byte_end)
        };
        stops.push(CaretStop {
            byte: left_byte,
            x: g.x,
            line: g.line,
            line_top: g.line_top,
            line_height: g.line_height,
        });
        stops.push(CaretStop {
            byte: right_byte,
            x: g.x + g.w,
            line: g.line,
            line_top: g.line_top,
            line_height: g.line_height,
        });
    }
    stops
}

/// Edge-correct caret geometry for laid-out text.
///
/// [`CaretPos`] places every caret at a glyph cell's **left** edge
/// (`byte = glyph.start → x = glyph.x`), which is wrong for RTL glyphs —
/// there the logical-start byte sits at the cell's *right* edge. A
/// caret drawn from those tables would land on the wrong side in RTL/bidi text.
/// This returns the visual position where `byte` *logically begins*, honouring
/// each glyph's resolved direction, so a rendered caret matches the visual
/// movement produced by [`visual_caret_neighbor`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VisualCaret {
    /// Visual x where the byte logically begins, from the block's left edge,
    /// edge-corrected for the glyph's direction.
    pub x: f32,
    /// Visual line ordinal the caret sits on, top-to-bottom.
    pub line: usize,
    /// Y of the top of this visual line.
    pub line_top: f32,
    /// Height of this visual line.
    pub line_height: f32,
}

/// Hit-test `x` against the first visual line of `glyphs`: the byte of the
/// caret stop nearest `x`, each glyph's edges mapped to bytes by its direction
/// as [`visual_caret_pos`] maps them, and the byte of the character under `x`
/// (the nearest end's, beyond the text), with the x of that stop. `None` for
/// no glyphs. What a single-line field picks a click's byte from.
pub(crate) fn visual_hit(glyphs: &[VisualGlyph], x: f32) -> Option<VisualHit> {
    let line = glyphs.first()?.line;
    let on_line = || glyphs.iter().filter(move |g| g.line == line);
    let edges = |g: &VisualGlyph| {
        if g.rtl {
            (g.byte_end, g.byte_start)
        } else {
            (g.byte_start, g.byte_end)
        }
    };
    let leftmost = on_line().min_by(|a, b| a.x.total_cmp(&b.x))?;
    let rightmost = on_line().max_by(|a, b| (a.x + a.w).total_cmp(&(b.x + b.w)))?;
    if x < leftmost.x {
        return Some(VisualHit {
            caret: edges(leftmost).0,
            caret_x: leftmost.x,
            under: leftmost.byte_start,
        });
    }
    let over = on_line()
        .find(|g| x >= g.x && x < g.x + g.w)
        .unwrap_or(rightmost);
    let (left, right) = edges(over);
    let (caret, caret_x) = if x < over.x + over.w / 2.0 {
        (left, over.x)
    } else {
        (right, over.x + over.w)
    };
    Some(VisualHit {
        caret,
        caret_x,
        under: over.byte_start,
    })
}

/// What [`visual_hit`] found under a point.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct VisualHit {
    /// The byte of the caret stop nearest the point.
    pub caret: usize,
    /// That stop's x: where the caret is drawn, which a byte at a direction
    /// boundary doesn't say alone.
    pub caret_x: f32,
    /// The byte of the character under the point.
    pub under: usize,
}

/// Resolve the edge-correct caret geometry for `byte` against a visual glyph
/// layout. Returns `None` when the layout is empty or no glyph boundary matches
/// `byte` (the caller should fall back to a line-start position). When a byte
/// has two stops (a direction boundary), the one nearest `near` is chosen:
/// the x a click or an arrow put the caret at. Without it, the leftmost.
pub fn visual_caret_pos(
    glyphs: &[VisualGlyph],
    byte: usize,
    near: Option<f32>,
) -> Option<VisualCaret> {
    if glyphs.is_empty() {
        return None;
    }
    let stops = caret_stops(glyphs);
    let of_byte = stops.iter().filter(|s| s.byte == byte);
    match near {
        Some(near) => of_byte.min_by(|a, b| (a.x - near).abs().total_cmp(&(b.x - near).abs())),
        None => of_byte.min_by(|a, b| a.x.total_cmp(&b.x)),
    }
    .map(|s| VisualCaret {
        x: s.x,
        line: s.line,
        line_top: s.line_top,
        line_height: s.line_height,
    })
}

/// The runs `text` is shaped in when parts of it are in other faces: each of
/// `faces` in its own face, the bytes between them in `base`. The ranges
/// address content that starts `offset` bytes into `text` (after a direction
/// prefix) and is `shown` bytes long (what an ellipsis left of it); a range is
/// cut at `shown`, and one that is out of order, empty, or off a character
/// boundary is skipped.
pub(crate) fn face_runs<'s, 'a>(
    text: &'s str,
    offset: usize,
    shown: usize,
    faces: &'a [FaceRange],
    base: &Attrs<'a>,
) -> Vec<(&'s str, Attrs<'a>)> {
    // Positions in `text`; the gaps between faces, the prefix and an ellipsis
    // included, are in the block's face.
    let mut runs = Vec::with_capacity(faces.len() * 2 + 1);
    let mut at = 0;
    for face in faces {
        let start = offset + face.range.start;
        let end = offset + face.range.end.min(shown);
        let fits = at <= start
            && start < end
            && text.is_char_boundary(start)
            && text.is_char_boundary(end);
        if !fits {
            continue;
        }
        if at < start {
            runs.push((&text[at..start], base.clone()));
        }
        let family = face
            .font
            .as_ref()
            .map_or(Family::SansSerif, |font| Family::Name(font.family()));
        let attrs = base
            .clone()
            .family(family)
            .weight(face.weight)
            .style(face.style);
        runs.push((&text[start..end], attrs));
        at = end;
    }
    if at < text.len() {
        runs.push((&text[at..], base.clone()));
    }
    runs
}

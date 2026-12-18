//! Forge's text glyphs that the fonts and the icon set don't cover, drawn
//! with shapes so they look the same everywhere.

use crate::layout::Rect;

use super::DrawList;

/// `◧`: a square outline `side` px wide with its left half filled, centred
/// in `cell` on whole pixels. Forge uses it as the default row glyph of a
/// drag list and as a file field's file glyph.
pub(crate) fn half_square(list: &mut DrawList, cell: Rect, side: f32, color: [f32; 4]) {
    let x = (cell.x + (cell.width - side) * 0.5).round();
    let y = (cell.y + (cell.height - side) * 0.5).round();
    list.chrome_rect(Rect::new(x, y, side, side), 0.0, 1.0, [0.0; 4], color);
    list.quad(x, y, (side * 0.5).ceil(), side, color);
}

/// `▴`: a small triangle pointing up, filling `cell`'s width and height on
/// whole pixels. Forge puts it after a status zone that opens a drop-up.
pub(crate) fn up_triangle(list: &mut DrawList, cell: Rect, color: [f32; 4]) {
    let left = cell.x.round();
    let right = (cell.x + cell.width).round();
    let top = cell.y.round();
    let bottom = (cell.y + cell.height).round();
    list.triangle(
        ((left + right) * 0.5, top),
        (right, bottom),
        (left, bottom),
        color,
    );
}

/// `✓`: a check mark `side` px square, centred in `cell`. The mono fonts
/// draw U+2713 as a radical sign, or not at all.
pub(crate) fn check_mark(list: &mut DrawList, cell: Rect, side: f32, color: [f32; 4]) {
    let x = cell.x + (cell.width - side) * 0.5;
    let y = cell.y + (cell.height - side) * 0.5;
    let at = |u: f32, v: f32| [x + u * side, y + v * side];
    let width = (side * 0.16).max(1.2);
    list.line(at(0.08, 0.55), at(0.38, 0.85), width, color);
    list.line(at(0.38, 0.85), at(0.92, 0.18), width, color);
}

/// `✗`: a cross `side` px square, centred in `cell`.
pub(crate) fn cross_mark(list: &mut DrawList, cell: Rect, side: f32, color: [f32; 4]) {
    let x = cell.x + (cell.width - side) * 0.5;
    let y = cell.y + (cell.height - side) * 0.5;
    let at = |u: f32, v: f32| [x + u * side, y + v * side];
    let width = (side * 0.14).max(1.1);
    list.line(at(0.15, 0.15), at(0.85, 0.85), width, color);
    list.line(at(0.85, 0.15), at(0.15, 0.85), width, color);
}

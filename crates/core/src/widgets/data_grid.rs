//! A grid over a query result: thousands of rows and dozens of columns that
//! are never turned into strings ahead of time. The caller keeps its cells
//! however it likes (columnar vectors, say) behind [`GridData`]; the grid asks
//! only for the cells in view, writing each into one reused `String`.
//!
//! - Rows and columns are both virtualised: a frame touches the rows and the
//!   columns that cross the viewport, nothing else.
//! - Column widths come once per result from the header and a sample of the
//!   first [`WIDTH_SAMPLE`] rows, in characters of the mono font, clamped to
//!   each column's own bounds.
//! - Sorting is a permutation of row indices, worked out once when the sort
//!   changes (clicking a header: ascending, descending, off), never per frame.
//!   NULLs sort last both ways.
//! - With no rows the grid keeps its columns and shows "0 rows" over blank
//!   striped rows that fade out.
//!
//! [`DataGridOutput`] counts the cells drawn and sampled, so a check at scale
//! can assert how much work a frame did.

use std::cmp::Ordering;

use crate::layout::Rect;
use crate::text::{TextAlign, TextBlock};
use crate::{Ink, InputState, StyleKey, StyleResolver, TextSize};

use super::DrawList;
use super::glyphs;
use super::scroll_view::{ScrollState, ScrollView};
use super::table::Align;

/// A row's height.
pub const DATA_GRID_ROW_HEIGHT: f32 = 22.0;
/// The header's height: the column's name over its type.
pub const DATA_GRID_HEADER_HEIGHT: f32 = 34.0;
/// The row-number gutter's width.
pub const DATA_GRID_GUTTER_WIDTH: f32 = 40.0;
/// Rows read to size the columns.
pub const WIDTH_SAMPLE: usize = 200;
/// Space either side of a cell's text.
const CELL_PAD: f32 = 9.0;
/// Blank rows under an empty result's "0 rows".
const GHOST_ROWS: usize = 11;
/// Pixels a sideways wheel notch moves.
const SIDEWAYS_SPEED: f32 = 20.0;

/// The cells a [`DataGrid`] draws, kept however the caller likes.
pub trait GridData {
    /// How many rows there are.
    fn rows(&self) -> usize;
    /// How many columns there are.
    fn columns(&self) -> usize;
    /// Column `column`'s header and sizing.
    fn column(&self, column: usize) -> GridColumn<'_>;
    /// Write the cell's text on one line into `out` (already empty) and say
    /// how to draw it. Only the first `max_chars` characters are shown, so a
    /// long value need not be written in full.
    fn cell(&self, row: usize, column: usize, max_chars: usize, out: &mut String) -> GridCell;
    /// Whether the cell is NULL (sorted last).
    fn is_null(&self, row: usize, column: usize) -> bool;
    /// The order of two cells of `column`, neither of them NULL.
    fn compare(&self, column: usize, a: usize, b: usize) -> Ordering;
}

/// A column's header and how wide it may be.
#[derive(Clone, Copy, Debug)]
pub struct GridColumn<'a> {
    /// The column's name, the header's first line.
    pub name: &'a str,
    /// The line under the name: the column's type.
    pub detail: &'a str,
    /// Where its cells (and header) sit across the column.
    pub align: Align,
    /// The narrowest it is drawn.
    pub min_width: f32,
    /// The widest its sampled cells make it.
    pub max_width: f32,
}

/// How a cell is drawn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum GridCell {
    /// The text written, in this ink (`None`: the cell ink).
    Text(Option<[f32; 4]>),
    /// A `NULL` chip.
    Null,
    /// ✓ or ✗, centred.
    Check(bool),
}

/// The column the rows are sorted by.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridSort {
    /// The column sorted by.
    pub column: usize,
    /// Largest first (NULLs stay last).
    pub descending: bool,
}

/// A cell: its row in the data (not its place on screen) and its column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GridPick {
    /// The row in the data.
    pub row: usize,
    /// The column.
    pub column: usize,
}

/// What a [`DataGrid`] keeps between frames.
#[derive(Debug, Default)]
pub struct DataGridState {
    /// Where the body is scrolled to.
    pub scroll: ScrollState,
    /// The result the widths, order and selection are for.
    key: Option<u64>,
    /// The mono advance the widths were worked out in.
    advance: f32,
    widths: Vec<f32>,
    /// Where each column starts, and the end of the last: `columns + 1` long.
    starts: Vec<f32>,
    sort: Option<GridSort>,
    /// The data row drawn at each place.
    order: Vec<u32>,
    selected: Option<GridPick>,
    /// One cell's text at a time.
    scratch: String,
}

impl DataGridState {
    /// The column the rows are sorted by, if any.
    pub fn sort(&self) -> Option<GridSort> {
        self.sort
    }

    /// The selected cell, if any.
    pub fn selected(&self) -> Option<GridPick> {
        self.selected
    }

    /// Select a cell (or none).
    pub fn select(&mut self, pick: Option<GridPick>) {
        self.selected = pick;
    }

    /// The data rows in the order they are drawn.
    pub fn order(&self) -> &[u32] {
        &self.order
    }

    /// Column widths as worked out for the result drawn last.
    pub fn widths(&self) -> &[f32] {
        &self.widths
    }
}

/// What a frame of [`DataGrid::draw`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataGridOutput {
    /// A cell clicked this frame (it is now the selected one).
    pub clicked: Option<GridPick>,
    /// The cell under the pointer.
    pub hovered: Option<GridPick>,
    /// A header was clicked and the rows sorted again.
    pub sort_changed: bool,
    /// Cells written and drawn this frame.
    pub cells_drawn: usize,
    /// Cells read to size the columns this frame (only when the result is new).
    pub cells_sampled: usize,
    /// Rows compared by the sort this frame, as `compare` calls.
    pub compared: usize,
    /// The pointer is over the grid.
    pub mouse_over: bool,
}

/// A grid over `data`, which `key` names: a new key starts over (widths,
/// sort, selection, scroll).
pub struct DataGrid<'a> {
    data: &'a dyn GridData,
    key: u64,
    empty_hint: Option<&'a str>,
    keyboard: bool,
}

impl<'a> DataGrid<'a> {
    /// A grid over `data`, the result `key` names.
    pub fn new(data: &'a dyn GridData, key: u64) -> Self {
        Self {
            data,
            key,
            empty_hint: None,
            keyboard: false,
        }
    }

    /// What an empty result says beside "0 rows".
    pub fn with_empty_hint(mut self, hint: &'a str) -> Self {
        self.empty_hint = Some(hint);
        self
    }

    /// The grid has the keyboard: the arrow keys move the selected cell.
    pub fn with_keyboard(mut self, keyboard: bool) -> Self {
        self.keyboard = keyboard;
        self
    }

    /// Draw the grid into `rect`: the header, the row numbers and the rows
    /// in view; a click on a header sorts, on a cell selects it.
    pub fn draw(
        &self,
        rect: Rect,
        state: &mut DataGridState,
        list: &mut DrawList,
        style: &StyleResolver,
        input: &mut InputState,
    ) -> DataGridOutput {
        list.push_debug_scope_rect("DataGrid", rect);
        let mut out = DataGridOutput::default();
        let rows = self.data.rows();
        let columns = self.data.columns();
        let advance = style.mono_width(list, "0000000000", TextSize::Dense) / 10.0;

        let new_result = state.key != Some(self.key)
            || state.order.len() != rows
            || state.widths.len() != columns;
        if new_result {
            state.key = Some(self.key);
            state.sort = None;
            state.selected = None;
            state.scroll.reset();
            state.order.clear();
            state.order.extend(0..rows as u32);
        }
        if new_result || (state.advance - advance).abs() > 0.01 {
            state.advance = advance;
            out.cells_sampled = self.size_columns(state, advance);
        }

        let header = Rect::new(
            rect.x,
            rect.y,
            rect.width,
            DATA_GRID_HEADER_HEIGHT.min(rect.height),
        );
        let body = Rect::new(
            rect.x + DATA_GRID_GUTTER_WIDTH,
            header.y + header.height,
            (rect.width - DATA_GRID_GUTTER_WIDTH).max(0.0),
            (rect.height - header.height).max(0.0),
        );
        out.mouse_over = rect.contains(input.mouse_x, input.mouse_y) && !input.mouse_consumed;

        // The header takes its click before the body sees the mouse.
        let header_pick = self.header_pick(state, header, input);
        if let Some(column) = header_pick {
            state.sort = match state.sort {
                Some(sort) if sort.column == column && !sort.descending => Some(GridSort {
                    column,
                    descending: true,
                }),
                Some(sort) if sort.column == column => None,
                _ => Some(GridSort {
                    column,
                    descending: false,
                }),
            };
            out.compared = self.sort_rows(state);
            out.sort_changed = true;
        }

        let content_w = state.starts.last().copied().unwrap_or(0.0);
        state.scroll.content_size = [content_w, rows as f32 * DATA_GRID_ROW_HEIGHT];
        self.sideways(state, body, input);
        if self.keyboard {
            self.keys(state, body, input);
        }

        let view = ScrollView::new(body).themed(style);
        let begun = view.begin(&mut state.scroll, list, input);
        let inner = begun.inner;
        let [off_x, off_y] = state.scroll.offset;
        let hovered = self.pick_at(state, inner, input);
        out.hovered = hovered;
        if let Some(pick) = hovered
            && input.mouse_clicked
        {
            state.selected = Some(pick);
            out.clicked = Some(pick);
        }
        if rows == 0 {
            self.draw_ghosts(state, inner, list, style);
        } else {
            out.cells_drawn = self.draw_rows(state, inner, hovered, list, style);
        }
        view.end(&mut state.scroll, list, style, input, begun);

        self.draw_header(state, header, inner, off_x, input, list, style);
        self.draw_gutter(state, rect, inner, off_y, list, style);
        list.pop_debug_scope();
        out
    }

    /// Work the column widths out from the header and the first rows; the
    /// number of cells read.
    fn size_columns(&self, state: &mut DataGridState, advance: f32) -> usize {
        let sample = self.data.rows().min(WIDTH_SAMPLE);
        let mut read = 0;
        state.widths.clear();
        state.starts.clear();
        state.starts.push(0.0);
        for column in 0..self.data.columns() {
            let head = self.data.column(column);
            let cap = (head.max_width / advance.max(1.0)).ceil() as usize + 1;
            let mut chars = head
                .name
                .chars()
                .count()
                .max(head.detail.chars().count() + 2);
            for row in 0..sample {
                if chars >= cap {
                    break;
                }
                state.scratch.clear();
                let shown = match self.data.cell(row, column, cap, &mut state.scratch) {
                    GridCell::Text(_) => state.scratch.chars().take(cap).count(),
                    GridCell::Null => 4,
                    GridCell::Check(_) => 1,
                };
                read += 1;
                chars = chars.max(shown);
            }
            let width = (chars as f32 * advance + 2.0 * CELL_PAD + 4.0)
                .clamp(head.min_width, head.max_width.max(head.min_width));
            state.widths.push(width);
            let end = state.starts.last().copied().unwrap_or(0.0) + width;
            state.starts.push(end);
        }
        read
    }

    /// Order the rows by the sort (or as they came); the `compare` calls made.
    fn sort_rows(&self, state: &mut DataGridState) -> usize {
        state.order.clear();
        state.order.extend(0..self.data.rows() as u32);
        let Some(sort) = state.sort else {
            return 0;
        };
        let data = self.data;
        let mut compared = 0;
        state.order.sort_by(|&a, &b| {
            let (a, b) = (a as usize, b as usize);
            match (data.is_null(a, sort.column), data.is_null(b, sort.column)) {
                (true, true) => Ordering::Equal,
                (true, false) => Ordering::Greater,
                (false, true) => Ordering::Less,
                (false, false) => {
                    compared += 1;
                    let order = data.compare(sort.column, a, b);
                    if sort.descending {
                        order.reverse()
                    } else {
                        order
                    }
                }
            }
        });
        compared
    }

    /// The column whose header was clicked.
    fn header_pick(
        &self,
        state: &DataGridState,
        header: Rect,
        input: &mut InputState,
    ) -> Option<usize> {
        let names = Rect::new(
            header.x + DATA_GRID_GUTTER_WIDTH,
            header.y,
            (header.width - DATA_GRID_GUTTER_WIDTH).max(0.0),
            header.height,
        );
        if !input.mouse_clicked
            || input.mouse_consumed
            || !names.contains(input.mouse_x, input.mouse_y)
        {
            return None;
        }
        let x = input.mouse_x - names.x + state.scroll.offset[0];
        let column = column_at(&state.starts, x)?;
        input.mouse_consumed = true;
        Some(column)
    }

    /// A sideways wheel (or shift and the wheel) scrolls the columns.
    fn sideways(&self, state: &mut DataGridState, body: Rect, input: &mut InputState) {
        if input.mouse_consumed
            || input.scroll_consumed
            || !body.contains(input.mouse_x, input.mouse_y)
        {
            return;
        }
        let delta = if input.scroll_delta_x != 0.0 {
            input.scroll_delta_x
        } else if input.shift_pressed && input.scroll_delta != 0.0 {
            let delta = input.scroll_delta;
            input.scroll_delta = 0.0;
            delta
        } else {
            return;
        };
        let target = state.scroll.target[0] - delta * SIDEWAYS_SPEED;
        state.scroll.scroll_to(0, target.max(0.0));
        input.scroll_delta_x = 0.0;
    }

    /// The arrow keys move the selected cell, and the view follows it.
    fn keys(&self, state: &mut DataGridState, body: Rect, input: &InputState) {
        let Some(pick) = state.selected else {
            return;
        };
        let (rows, columns) = (self.data.rows(), self.data.columns());
        if rows == 0 || columns == 0 {
            return;
        }
        let Some(place) = state.order.iter().position(|&row| row as usize == pick.row) else {
            return;
        };
        let (mut place, mut column) = (place, pick.column.min(columns - 1));
        if input.key_up {
            place = place.saturating_sub(1);
        } else if input.key_down {
            place = (place + 1).min(rows - 1);
        } else if input.key_left {
            column = column.saturating_sub(1);
        } else if input.key_right {
            column = (column + 1).min(columns - 1);
        } else {
            return;
        }
        state.selected = Some(GridPick {
            row: state.order[place] as usize,
            column,
        });
        let view_h = (body.height - DATA_GRID_ROW_HEIGHT).max(DATA_GRID_ROW_HEIGHT);
        let top = place as f32 * DATA_GRID_ROW_HEIGHT;
        state
            .scroll
            .scroll_range_into_view(1, top, top + DATA_GRID_ROW_HEIGHT, view_h);
        let (left, right) = (state.starts[column], state.starts[column + 1]);
        state
            .scroll
            .scroll_range_into_view(0, left, right, body.width);
    }

    /// The cell under the pointer.
    fn pick_at(&self, state: &DataGridState, inner: Rect, input: &InputState) -> Option<GridPick> {
        if input.mouse_consumed || !inner.contains(input.mouse_x, input.mouse_y) {
            return None;
        }
        let y = input.mouse_y - inner.y + state.scroll.offset[1];
        let place = (y / DATA_GRID_ROW_HEIGHT).floor();
        if place < 0.0 || place as usize >= state.order.len() {
            return None;
        }
        let x = input.mouse_x - inner.x + state.scroll.offset[0];
        let column = column_at(&state.starts, x)?;
        Some(GridPick {
            row: state.order[place as usize] as usize,
            column,
        })
    }

    /// The rows in view, in content space (the scroll view has translated);
    /// the cells drawn.
    fn draw_rows(
        &self,
        state: &mut DataGridState,
        inner: Rect,
        hovered: Option<GridPick>,
        list: &mut DrawList,
        style: &StyleResolver,
    ) -> usize {
        let [off_x, off_y] = state.scroll.offset;
        let rows = state.order.len();
        let (first, last) = visible_rows(rows, off_y, inner.height);
        let (first_col, last_col) = visible_columns(&state.starts, off_x, inner.width);
        let content_w = state.starts.last().copied().unwrap_or(0.0);
        let band_w = content_w.max(inner.width + off_x);

        let zebra = style.color(StyleKey::RowZebra);
        let hover = style.color(StyleKey::RowHover);
        let rule = style.color(StyleKey::RowRule);
        let edge = style.color(StyleKey::EdgeHard);
        let accent = style.color(StyleKey::Accent);
        let cell_ink = style.ink(Ink::Cell);
        let caption_ink = style.ink(Ink::Caption);
        let null_ink = style.ink(Ink::Disabled);
        let ok_ink = style.color(StyleKey::StatusOk);
        let size = style.text_size(TextSize::Dense);
        let caption = style.text_size(TextSize::Caption);
        let mono = style.theme().mono_font.clone();
        let advance = state.advance.max(1.0);
        let text_dy = list.x_centered_text_y(DATA_GRID_ROW_HEIGHT / 2.0, size, mono.as_ref());
        let caption_dy = list.x_centered_text_y(DATA_GRID_ROW_HEIGHT / 2.0, caption, mono.as_ref());
        let null_w = style.mono_width(list, "NULL", TextSize::Caption) + 8.0;

        // Row backgrounds and rules across the whole band in view.
        for place in first..last {
            let y = inner.y + place as f32 * DATA_GRID_ROW_HEIGHT;
            let row = state.order[place] as usize;
            let fill = if hovered.is_some_and(|pick| pick.row == row) {
                Some(hover)
            } else if place % 2 == 1 {
                Some(zebra)
            } else {
                None
            };
            if let Some(fill) = fill {
                list.quad(inner.x, y, band_w, DATA_GRID_ROW_HEIGHT, fill);
            }
            list.quad(inner.x, y + DATA_GRID_ROW_HEIGHT - 1.0, band_w, 1.0, rule);
        }

        let mut drawn = 0;
        for column in first_col..last_col {
            let x = inner.x + state.starts[column];
            let width = state.widths[column];
            let head = self.data.column(column);
            let room = (width - 2.0 * CELL_PAD).max(1.0);
            // Enough characters to fill the cell in any font (a proportional
            // one fits more narrow letters than the mono advance says), so a
            // long value is written only as far as can show.
            let cap = 3 * (room / advance).ceil() as usize + 1;
            list.quad(
                x,
                inner.y + first as f32 * DATA_GRID_ROW_HEIGHT,
                1.0,
                (last - first) as f32 * DATA_GRID_ROW_HEIGHT,
                with_alpha(edge, 0.3),
            );
            list.push_clip(Rect::new(x, inner.y + off_y, width, inner.height));
            for place in first..last {
                let row = state.order[place] as usize;
                let y = inner.y + place as f32 * DATA_GRID_ROW_HEIGHT;
                let cell = Rect::new(x, y, width, DATA_GRID_ROW_HEIGHT);
                if state.selected == Some(GridPick { row, column }) {
                    list.quad(
                        cell.x,
                        cell.y,
                        cell.width,
                        cell.height,
                        with_alpha(accent, 0.14),
                    );
                    list.rect_outline(cell, 1.0, accent);
                }
                state.scratch.clear();
                let look = self.data.cell(row, column, cap, &mut state.scratch);
                drawn += 1;
                match look {
                    GridCell::Text(ink) => {
                        cut_chars(&mut state.scratch, cap);
                        list.text(
                            TextBlock::new(state.scratch.as_str(), x + CELL_PAD, y + text_dy)
                                .with_size(size)
                                .with_color_f32(ink.unwrap_or(cell_ink))
                                .with_font_opt(mono.clone())
                                .with_max_width(room)
                                .with_align(text_align(head.align))
                                .with_ellipsis(),
                        );
                    }
                    GridCell::Null => {
                        let chip_x = place_in(head.align, x + CELL_PAD, room, null_w);
                        let chip_y = y + (DATA_GRID_ROW_HEIGHT - 14.0) / 2.0;
                        list.rounded_rect(Rect::new(chip_x, chip_y, null_w, 14.0), 2.0, hover);
                        list.text(
                            TextBlock::new("NULL", chip_x + 4.0, y + caption_dy)
                                .with_size(caption)
                                .with_color_f32(null_ink)
                                .with_font_opt(mono.clone())
                                .with_style(cosmic_text::Style::Italic),
                        );
                    }
                    GridCell::Check(on) => {
                        let side = (size * 0.8).round();
                        if on {
                            glyphs::check_mark(list, cell, side, ok_ink);
                        } else {
                            glyphs::cross_mark(list, cell, side * 0.8, caption_ink);
                        }
                    }
                }
            }
            list.pop_clip();
        }
        drawn
    }

    /// An empty result: "0 rows" and the hint, over blank rows that fade.
    fn draw_ghosts(
        &self,
        state: &DataGridState,
        inner: Rect,
        list: &mut DrawList,
        style: &StyleResolver,
    ) {
        let off_x = state.scroll.offset[0];
        let content_w = state.starts.last().copied().unwrap_or(0.0);
        let band_w = content_w.max(inner.width + off_x);
        let zebra = style.color(StyleKey::RowZebra);
        let rule = style.color(StyleKey::RowRule);
        let edge = style.color(StyleKey::EdgeHard);
        let mono = style.theme().mono_font.clone();
        let caption = style.text_size(TextSize::Caption);
        let row_size = style.text_size(TextSize::Row);

        // The note row, kept at the left edge of the view.
        let y = inner.y;
        list.quad(inner.x, y + DATA_GRID_ROW_HEIGHT - 1.0, band_w, 1.0, rule);
        let x = inner.x + off_x + CELL_PAD;
        let chip_w = style.mono_width(list, "0 rows", TextSize::Caption) + 10.0;
        let chip = Rect::new(x, y + (DATA_GRID_ROW_HEIGHT - 14.0) / 2.0, chip_w, 14.0);
        list.rounded_rect(chip, 2.0, style.color(StyleKey::RowHover));
        let cy = DATA_GRID_ROW_HEIGHT / 2.0;
        let dy = list.x_centered_text_y(cy, caption, mono.as_ref());
        list.text(
            TextBlock::new("0 rows", x + 5.0, y + dy)
                .with_size(caption)
                .with_color_f32(style.ink(Ink::Row))
                .with_font_opt(mono.clone()),
        );
        if let Some(hint) = self.empty_hint {
            let font = style.theme().font.clone();
            let dy = list.x_centered_text_y(cy, row_size, font.as_ref());
            list.text(
                TextBlock::new(hint, x + chip_w + 8.0, y + dy)
                    .with_size(row_size)
                    .with_color_f32(style.ink(Ink::Caption))
                    .with_font_opt(font)
                    .with_style(cosmic_text::Style::Italic),
            );
        }

        for i in 0..GHOST_ROWS {
            let fade = 1.0 - i as f32 * 0.085;
            let y = inner.y + (i + 1) as f32 * DATA_GRID_ROW_HEIGHT;
            if i % 2 == 1 {
                list.quad(
                    inner.x,
                    y,
                    band_w,
                    DATA_GRID_ROW_HEIGHT,
                    with_alpha(zebra, fade),
                );
            }
            list.quad(
                inner.x,
                y + DATA_GRID_ROW_HEIGHT - 1.0,
                band_w,
                1.0,
                with_alpha(rule, fade),
            );
            for start in &state.starts[..state.starts.len().saturating_sub(1)] {
                list.quad(
                    inner.x + start,
                    y,
                    1.0,
                    DATA_GRID_ROW_HEIGHT,
                    with_alpha(edge, 0.3 * fade),
                );
            }
        }
    }

    /// The column names and types, scrolled sideways with the body.
    #[allow(clippy::too_many_arguments)]
    fn draw_header(
        &self,
        state: &DataGridState,
        header: Rect,
        inner: Rect,
        off_x: f32,
        input: &InputState,
        list: &mut DrawList,
        style: &StyleResolver,
    ) {
        if header.height <= 0.0 {
            return;
        }
        let top = style.color(StyleKey::FaceTop);
        let bottom = style.color(StyleKey::FaceBottom);
        let edge = style.color(StyleKey::EdgeHard);
        list.quad_gradient(header, [top, top, bottom, bottom]);
        list.quad(
            header.x,
            header.y,
            header.width,
            1.0,
            style.color(StyleKey::EdgeHighlight),
        );
        list.quad(
            header.x,
            header.y + header.height - 1.0,
            header.width,
            1.0,
            edge,
        );
        // The corner over the gutter.
        list.quad(
            header.x,
            header.y,
            DATA_GRID_GUTTER_WIDTH,
            header.height - 1.0,
            style.color(StyleKey::SideFill),
        );
        list.quad(
            header.x + DATA_GRID_GUTTER_WIDTH - 1.0,
            header.y,
            1.0,
            header.height,
            edge,
        );

        let names = Rect::new(inner.x, header.y, inner.width, header.height);
        if names.width <= 0.0 {
            return;
        }
        let (first, last) = visible_columns(&state.starts, off_x, inner.width);
        let mono = style.theme().mono_font.clone();
        let dense = style.text_size(TextSize::Dense);
        let caption = style.text_size(TextSize::Caption);
        let name_y = list.x_centered_text_y(header.y + 12.0, dense, mono.as_ref());
        let type_y = list.x_centered_text_y(header.y + 24.0, caption, mono.as_ref());
        let glyph_w = style.mono_width(list, "▾", TextSize::Dense) + 4.0;
        let hover_on = !input.mouse_consumed && names.contains(input.mouse_x, input.mouse_y);
        list.push_clip_viewport(names);
        for column in first..last {
            let x = names.x + state.starts[column] - off_x;
            let width = state.widths[column];
            let head = self.data.column(column);
            if hover_on && input.mouse_x >= x && input.mouse_x < x + width {
                list.quad(
                    x,
                    header.y,
                    width,
                    header.height - 1.0,
                    style.color(StyleKey::RowHover),
                );
            }
            list.quad(x, header.y, 1.0, header.height - 1.0, edge);
            let sorted = state.sort.filter(|sort| sort.column == column);
            let room = (width - 2.0 * CELL_PAD).max(1.0);
            let name_room = if sorted.is_some() {
                (room - glyph_w).max(1.0)
            } else {
                room
            };
            let name_ink = if sorted.is_some() {
                style.ink(Ink::Max)
            } else {
                style.ink(Ink::Title)
            };
            let name = TextBlock::new(head.name, 0.0, name_y)
                .with_size(dense)
                .with_color_f32(name_ink)
                .with_font_opt(mono.clone())
                .with_max_width(name_room)
                .with_ellipsis();
            let name_w = list.measure_block(&name).0.min(name_room);
            let line_w = name_w + if sorted.is_some() { glyph_w } else { 0.0 };
            let name_x = place_in(head.align, x + CELL_PAD, room, line_w);
            let mut name = name;
            name.x = name_x;
            list.text(name);
            if let Some(sort) = sorted {
                let glyph = if sort.descending { "▾" } else { "▴" };
                list.text(
                    TextBlock::new(glyph, name_x + name_w + 4.0, name_y)
                        .with_size(dense)
                        .with_color_f32(style.color(StyleKey::Accent))
                        .with_font_opt(mono.clone()),
                );
            }
            list.text(
                TextBlock::new(head.detail, x + CELL_PAD, type_y)
                    .with_size(caption)
                    .with_color_f32(style.ink(Ink::Caption))
                    .with_font_opt(mono.clone())
                    .with_max_width(room)
                    .with_align(text_align(head.align))
                    .with_ellipsis(),
            );
        }
        list.pop_clip();
    }

    /// The row numbers, scrolled up and down with the body: the data row's
    /// number, so a sorted grid still says which row it is.
    fn draw_gutter(
        &self,
        state: &DataGridState,
        rect: Rect,
        inner: Rect,
        off_y: f32,
        list: &mut DrawList,
        style: &StyleResolver,
    ) {
        let gutter = Rect::new(rect.x, inner.y, DATA_GRID_GUTTER_WIDTH, inner.height);
        if gutter.height <= 0.0 {
            return;
        }
        list.quad(
            gutter.x,
            gutter.y,
            gutter.width,
            gutter.height,
            style.color(StyleKey::SideFill),
        );
        list.quad(
            gutter.x + gutter.width - 1.0,
            gutter.y,
            1.0,
            gutter.height,
            style.color(StyleKey::EdgeHard),
        );
        let (first, last) = visible_rows(state.order.len(), off_y, inner.height);
        let mono = style.theme().mono_font.clone();
        let caption = style.text_size(TextSize::Caption);
        let dy = list.x_centered_text_y(DATA_GRID_ROW_HEIGHT / 2.0, caption, mono.as_ref());
        let selected = state.selected.map(|pick| pick.row);
        list.push_clip_viewport(gutter);
        let mut number = String::new();
        for place in first..last {
            let row = state.order[place] as usize;
            let y = inner.y + place as f32 * DATA_GRID_ROW_HEIGHT - off_y;
            number.clear();
            push_number(&mut number, row + 1);
            let ink = if selected == Some(row) {
                style.color(StyleKey::Accent)
            } else {
                style.ink(Ink::DisabledGlyph)
            };
            list.text(
                TextBlock::new(number.as_str(), gutter.x, y + dy)
                    .with_size(caption)
                    .with_color_f32(ink)
                    .with_font_opt(mono.clone())
                    .with_max_width(gutter.width - 8.0)
                    .with_align(TextAlign::Right),
            );
        }
        list.pop_clip();
    }
}

/// The places crossing `[off_y, off_y + height)` of `rows` rows: first and
/// one past last.
fn visible_rows(rows: usize, off_y: f32, height: f32) -> (usize, usize) {
    let first = ((off_y / DATA_GRID_ROW_HEIGHT).floor().max(0.0) as usize).min(rows);
    let last = (((off_y + height) / DATA_GRID_ROW_HEIGHT).ceil().max(0.0) as usize).min(rows);
    (first, last.max(first))
}

/// Where something `width` wide goes in `room` from `x`.
fn place_in(align: Align, x: f32, room: f32, width: f32) -> f32 {
    match align {
        Align::Left => x,
        Align::Center => x + (room - width) / 2.0,
        Align::Right => x + room - width,
    }
}

fn text_align(align: Align) -> TextAlign {
    match align {
        Align::Left => TextAlign::Left,
        Align::Center => TextAlign::Center,
        Align::Right => TextAlign::Right,
    }
}

/// Cut `text` to its first `cap` characters.
fn cut_chars(text: &mut String, cap: usize) {
    if let Some((at, _)) = text.char_indices().nth(cap) {
        text.truncate(at);
    }
}

/// The column at `x` in content space.
fn column_at(starts: &[f32], x: f32) -> Option<usize> {
    let columns = starts.len().checked_sub(1)?;
    if x < 0.0 || columns == 0 || x >= starts[columns] {
        return None;
    }
    let after = starts[1..].partition_point(|&end| end <= x);
    (after < columns).then_some(after)
}

/// The columns crossing `[off_x, off_x + width)`: first and one past last.
fn visible_columns(starts: &[f32], off_x: f32, width: f32) -> (usize, usize) {
    let columns = starts.len().saturating_sub(1);
    if columns == 0 {
        return (0, 0);
    }
    let first = starts[1..]
        .partition_point(|&end| end <= off_x)
        .min(columns);
    let last = starts[..columns]
        .partition_point(|&start| start < off_x + width)
        .max(first);
    (first, last)
}

fn push_number(out: &mut String, n: usize) {
    use std::fmt::Write;
    let _ = write!(out, "{n}");
}

fn with_alpha(color: [f32; 4], alpha: f32) -> [f32; 4] {
    [color[0], color[1], color[2], color[3] * alpha]
}

#[cfg(test)]
#[path = "data_grid_tests.rs"]
mod tests;

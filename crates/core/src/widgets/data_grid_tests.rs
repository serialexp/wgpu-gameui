use super::*;
use crate::Theme;

/// Integer columns, `None` for NULL; cell `(row, column)` is `cells[column][row]`.
struct Ints {
    names: Vec<String>,
    cells: Vec<Vec<Option<i64>>>,
    min_width: f32,
}

impl Ints {
    fn new(columns: usize, rows: usize, value: impl Fn(usize, usize) -> Option<i64>) -> Self {
        Self {
            names: (0..columns).map(|c| format!("c{c}")).collect(),
            cells: (0..columns)
                .map(|c| (0..rows).map(|r| value(r, c)).collect())
                .collect(),
            min_width: 64.0,
        }
    }
}

impl GridData for Ints {
    fn rows(&self) -> usize {
        self.cells.first().map_or(0, Vec::len)
    }
    fn columns(&self) -> usize {
        self.cells.len()
    }
    fn column(&self, column: usize) -> GridColumn<'_> {
        GridColumn {
            name: &self.names[column],
            detail: "int8",
            align: Align::Right,
            min_width: self.min_width,
            max_width: 240.0,
        }
    }
    fn cell(&self, row: usize, column: usize, _max_chars: usize, out: &mut String) -> GridCell {
        match self.cells[column][row] {
            Some(n) => {
                push_number(out, n as usize);
                GridCell::Text(None)
            }
            None => GridCell::Null,
        }
    }
    fn is_null(&self, row: usize, column: usize) -> bool {
        self.cells[column][row].is_none()
    }
    fn compare(&self, column: usize, a: usize, b: usize) -> Ordering {
        self.cells[column][a].cmp(&self.cells[column][b])
    }
}

const VIEW: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 800.0,
    height: 400.0,
};

fn frame(grid: &DataGrid, state: &mut DataGridState, input: &mut InputState) -> DataGridOutput {
    let theme = Theme::default();
    let mut list = DrawList::new();
    grid.draw(VIEW, state, &mut list, &StyleResolver::new(&theme), input)
}

fn idle() -> InputState {
    InputState {
        mouse_x: -100.0,
        mouse_y: -100.0,
        ..InputState::default()
    }
}

fn click(x: f32, y: f32) -> InputState {
    InputState {
        mouse_x: x,
        mouse_y: y,
        mouse_clicked: true,
        mouse_down: true,
        ..InputState::default()
    }
}

/// The most cells the view can show: its rows (and a part row) by its
/// columns at their narrowest (and a part column at either side).
fn most_in_view(min_width: f32) -> usize {
    let rows = ((VIEW.height - DATA_GRID_HEADER_HEIGHT) / DATA_GRID_ROW_HEIGHT).ceil() as usize + 1;
    let columns = ((VIEW.width - DATA_GRID_GUTTER_WIDTH) / min_width).ceil() as usize + 1;
    rows * columns
}

#[test]
fn a_big_result_samples_its_widths_once_and_draws_only_what_is_in_view() {
    let data = Ints::new(20, 10_000, |r, c| Some((r * 31 + c) as i64));
    let grid = DataGrid::new(&data, 1);
    let mut state = DataGridState::default();

    let first = frame(&grid, &mut state, &mut idle());
    assert_eq!(first.cells_sampled, 20 * WIDTH_SAMPLE);
    assert!(first.cells_drawn > 0);
    assert!(
        first.cells_drawn <= most_in_view(64.0),
        "{} cells drawn",
        first.cells_drawn
    );

    let again = frame(&grid, &mut state, &mut idle());
    assert_eq!(again.cells_sampled, 0, "widths are kept between frames");
    assert_eq!(again.cells_drawn, first.cells_drawn);

    // At the bottom right it draws as few, and the last row is there.
    state.scroll.snap_to(1, 10_000.0 * DATA_GRID_ROW_HEIGHT);
    state.scroll.snap_to(0, 100_000.0);
    let end = frame(&grid, &mut state, &mut idle());
    assert!(end.cells_drawn <= most_in_view(64.0));
    let bottom = VIEW.height - 13.0 - DATA_GRID_ROW_HEIGHT / 2.0 - 1.0;
    let picked = frame(&grid, &mut state, &mut click(VIEW.width - 20.0, bottom));
    assert_eq!(
        picked.clicked,
        Some(GridPick {
            row: 9_999,
            column: 19
        })
    );
}

#[test]
fn a_wide_result_draws_only_the_columns_in_view() {
    let data = Ints::new(200, 50, |r, c| Some((r + c) as i64));
    let grid = DataGrid::new(&data, 1);
    let mut state = DataGridState::default();
    let out = frame(&grid, &mut state, &mut idle());
    assert!(out.cells_drawn <= most_in_view(64.0), "{}", out.cells_drawn);
    assert_eq!(out.cells_sampled, 200 * 50);
}

#[test]
fn widths_come_from_the_header_and_the_sampled_rows_clamped() {
    // Column 0 is short but for a value past the sample; column 1 is long.
    let data = Ints::new(2, WIDTH_SAMPLE + 5, |r, c| match (r, c) {
        (r, 0) if r == WIDTH_SAMPLE + 2 => Some(i64::MAX),
        (_, 0) => Some(7),
        (_, _) => Some(i64::MAX),
    });
    let short = Ints::new(2, WIDTH_SAMPLE + 5, |_, c| {
        if c == 0 { Some(7) } else { Some(i64::MAX) }
    });
    let widths = |data: &Ints| {
        let mut state = DataGridState::default();
        frame(&DataGrid::new(data, 1), &mut state, &mut idle());
        state.widths().to_vec()
    };
    let (sampled, plain) = (widths(&data), widths(&short));
    assert_eq!(
        sampled[0], plain[0],
        "a value past the sample doesn't widen it"
    );
    assert!(sampled[0] >= 64.0, "at least the minimum");
    assert!(
        sampled[1] > sampled[0] && sampled[1] <= 240.0,
        "{sampled:?}"
    );
}

#[test]
fn a_header_sorts_ascending_then_descending_then_not_with_nulls_last() {
    let values = [Some(3), None, Some(1), Some(2), None];
    let data = Ints::new(1, values.len(), |r, _| values[r]);
    let grid = DataGrid::new(&data, 1);
    let mut state = DataGridState::default();
    frame(&grid, &mut state, &mut idle());
    let header = (DATA_GRID_GUTTER_WIDTH + 10.0, 10.0);

    let out = frame(&grid, &mut state, &mut click(header.0, header.1));
    assert!(out.sort_changed);
    assert_eq!(state.order(), &[2, 3, 0, 1, 4]);
    assert_eq!(
        state.sort(),
        Some(GridSort {
            column: 0,
            descending: false
        })
    );

    frame(&grid, &mut state, &mut click(header.0, header.1));
    assert_eq!(
        state.order(),
        &[0, 3, 2, 1, 4],
        "descending, NULLs still last"
    );

    frame(&grid, &mut state, &mut click(header.0, header.1));
    assert_eq!(state.sort(), None);
    assert_eq!(state.order(), &[0, 1, 2, 3, 4]);
}

#[test]
fn sorting_ten_thousand_rows_compares_n_log_n_times_once() {
    let data = Ints::new(3, 10_000, |r, _| Some(((r * 7_919) % 10_007) as i64));
    let grid = DataGrid::new(&data, 1);
    let mut state = DataGridState::default();
    frame(&grid, &mut state, &mut idle());
    let sorted = frame(
        &grid,
        &mut state,
        &mut click(DATA_GRID_GUTTER_WIDTH + 10.0, 10.0),
    );
    // A merge sort's bound: n ⌈log₂ n⌉ comparisons.
    let bound = 10_000 * 14;
    assert!(
        sorted.compared > 0 && sorted.compared <= bound + 10_000,
        "{}",
        sorted.compared
    );
    let next = frame(&grid, &mut state, &mut idle());
    assert_eq!(
        next.compared, 0,
        "the order is kept, not sorted again per frame"
    );
    let order = state.order();
    assert!(
        order
            .windows(2)
            .all(|w| data.cells[0][w[0] as usize] <= data.cells[0][w[1] as usize])
    );
}

#[test]
fn a_click_picks_the_data_row_under_a_sort() {
    let values = [Some(30), Some(10), Some(20)];
    let data = Ints::new(1, 3, |r, _| values[r]);
    let grid = DataGrid::new(&data, 1);
    let mut state = DataGridState::default();
    frame(&grid, &mut state, &mut idle());
    frame(
        &grid,
        &mut state,
        &mut click(DATA_GRID_GUTTER_WIDTH + 10.0, 10.0),
    );
    // The first row drawn is data row 1 (10).
    let y = DATA_GRID_HEADER_HEIGHT + DATA_GRID_ROW_HEIGHT / 2.0;
    let out = frame(
        &grid,
        &mut state,
        &mut click(DATA_GRID_GUTTER_WIDTH + 10.0, y),
    );
    assert_eq!(out.clicked, Some(GridPick { row: 1, column: 0 }));
    assert_eq!(state.selected(), Some(GridPick { row: 1, column: 0 }));
}

#[test]
fn the_arrow_keys_move_the_selected_cell_in_drawn_order() {
    let values = [Some(30), Some(10), Some(20)];
    let data = Ints::new(2, 3, |r, _| values[r]);
    let grid = DataGrid::new(&data, 1).with_keyboard(true);
    let mut state = DataGridState::default();
    frame(&grid, &mut state, &mut idle());
    frame(
        &grid,
        &mut state,
        &mut click(DATA_GRID_GUTTER_WIDTH + 10.0, 10.0),
    );
    state.select(Some(GridPick { row: 1, column: 0 }));
    let down = InputState {
        key_down: true,
        ..idle()
    };
    frame(&grid, &mut state, &mut down.clone());
    assert_eq!(
        state.selected(),
        Some(GridPick { row: 2, column: 0 }),
        "20 comes after 10"
    );
    let right = InputState {
        key_right: true,
        ..idle()
    };
    frame(&grid, &mut state, &mut right.clone());
    frame(&grid, &mut state, &mut right.clone());
    assert_eq!(
        state.selected(),
        Some(GridPick { row: 2, column: 1 }),
        "stops at the last column"
    );
}

#[test]
fn a_new_result_starts_over() {
    let data = Ints::new(2, 10, |r, _| Some(r as i64));
    let mut state = DataGridState::default();
    let grid = DataGrid::new(&data, 1);
    frame(&grid, &mut state, &mut idle());
    frame(
        &grid,
        &mut state,
        &mut click(DATA_GRID_GUTTER_WIDTH + 10.0, 10.0),
    );
    state.select(Some(GridPick { row: 3, column: 1 }));
    assert!(state.sort().is_some());

    let other = DataGrid::new(&data, 2);
    let out = frame(&other, &mut state, &mut idle());
    assert_eq!(state.sort(), None);
    assert_eq!(state.selected(), None);
    assert!(out.cells_sampled > 0, "measured again");
}

#[test]
fn an_empty_result_keeps_its_columns_and_draws_no_cells() {
    let data = Ints::new(3, 0, |_, _| None);
    let grid = DataGrid::new(&data, 1).with_empty_hint("nothing matched");
    let mut state = DataGridState::default();
    let out = frame(&grid, &mut state, &mut idle());
    assert_eq!(out.cells_drawn, 0);
    assert_eq!(state.widths().len(), 3);
    let none = frame(
        &grid,
        &mut state,
        &mut click(DATA_GRID_GUTTER_WIDTH + 10.0, 60.0),
    );
    assert_eq!(none.clicked, None);
}

#[test]
fn a_cell_is_cut_to_its_cap_on_a_character_boundary() {
    let cut = |s: &str, cap| {
        let mut s = s.to_owned();
        cut_chars(&mut s, cap);
        s
    };
    assert_eq!(cut("abc", 3), "abc");
    assert_eq!(cut("abcd", 3), "abc");
    assert_eq!(cut("ééééé", 2), "éé");
    assert_eq!(cut("", 4), "");
}

#[test]
fn columns_are_found_by_where_they_start() {
    let starts = [0.0, 50.0, 120.0, 200.0];
    assert_eq!(column_at(&starts, 0.0), Some(0));
    assert_eq!(column_at(&starts, 49.9), Some(0));
    assert_eq!(column_at(&starts, 50.0), Some(1));
    assert_eq!(column_at(&starts, 199.0), Some(2));
    assert_eq!(column_at(&starts, 200.0), None);
    assert_eq!(column_at(&starts, -1.0), None);
    assert_eq!(visible_columns(&starts, 0.0, 60.0), (0, 2));
    assert_eq!(visible_columns(&starts, 60.0, 10.0), (1, 2));
    assert_eq!(visible_columns(&starts, 130.0, 500.0), (2, 3));
    assert_eq!(visible_columns(&[0.0], 0.0, 100.0), (0, 0));
}

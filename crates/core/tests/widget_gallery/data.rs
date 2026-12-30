//! Trees, tables, grids and lists.

use super::*;

pub(super) fn tree_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    sprites: &Sprites,
) {
    let Sprites {
        ball,
        board,
        suitcase,
        ..
    } = *sprites;
    // Tree view (outliner): a seeded hierarchy — an expanded branch with
    // indented children (one selected), a collapsed branch, and a root leaf.
    // Each row carries a leading "visibility" icon plus trailing
    // rename/delete icons (their own hit targets), demonstrating the
    // scene/layer-outliner shape. Idle input, so nothing toggles.
    flow.section(list, Category::Data, "Tree", "");
    let r = flow.cell(list, "Tree view (outliner)", 200.0, 110.0);
    {
        const VIS: u32 = 1;
        const RENAME: u32 = 2;
        const DEL: u32 = 3;
        let mut tree = TreeState::new();
        tree.set_expanded(1, true); // "Materials" expanded
        tree.set_expanded(4, false); // "Foliage" collapsed
        tree.select(3); // "Metal" selected
        let idle = InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        let leading = [TreeAction::sprite(VIS, ball)];
        let trailing = [
            TreeAction::sprite(RENAME, board),
            TreeAction::sprite(DEL, suitcase),
        ];
        let rows: [(u64, &str, bool, usize); 5] = [
            (1, "Materials", false, 0),
            (2, "Wood", true, 1),
            (3, "Metal", true, 1),
            (4, "Foliage", false, 0),
            (5, "Stone", true, 0),
        ];
        for (i, (id, label, leaf, depth)) in rows.iter().enumerate() {
            let row = Rect::new(r.x, r.y + i as f32 * 22.0, r.width, 22.0);
            let mut tctx = DrawContext::new(list, focus, theme, &idle, W as f32, 600.0);
            TreeNode::new(label)
                .with_leaf(*leaf)
                .with_depth(*depth)
                .with_leading(&leading)
                .with_trailing(&trailing)
                .draw(*id, row, &mut tree, &mut tctx);
        }
    }

    // The Forge tree: Phosphor glyphs per node, a trailing eye, the
    // accent selection ("Metal"), a disabled leaf ("locked.mat", with its
    // dim glyph) and the hover wash ("Foliage", under the pointer).
    #[cfg(feature = "phosphor-icons")]
    {
        use wgpu_gameui::{Ink, TreeIcon};
        let r = flow.cell(
            list,
            "Tree — glyphs · selected · disabled · hovered",
            220.0,
            132.0,
        );
        {
            list.quad(r.x, r.y, r.width, r.height, theme.panel);
            const VIS: u32 = 1;
            let mut tree = TreeState::new();
            tree.set_expanded(1, true);
            tree.select(3);
            let rows: [(u64, &str, bool, usize, bool); 6] = [
                (1, "Materials", false, 0, false),
                (2, "wood.mat", true, 1, false),
                (3, "metal.mat", true, 1, false),
                (4, "locked.mat", true, 1, true),
                (5, "Foliage", false, 0, false),
                (6, "stone.mat", true, 0, false),
            ];
            let hover = InputState {
                mouse_x: r.x + 80.0,
                mouse_y: r.y + 4.0 * 22.0 + 11.0,
                ..InputState::default()
            };
            let eye_tint = StyleResolver::new(theme).ink(Ink::Empty);
            let trailing = [TreeAction::phosphor(VIS, PhosphorIcon::Eye).with_tint(eye_tint)];
            for (i, &(id, label, leaf, depth, disabled)) in rows.iter().enumerate() {
                let glyph = match (leaf, tree.is_expanded(id)) {
                    (true, _) => PhosphorIcon::File,
                    (false, true) => PhosphorIcon::FolderOpen,
                    (false, false) => PhosphorIcon::Folder,
                };
                let row = Rect::new(r.x, r.y + i as f32 * 22.0, r.width, 22.0);
                let mut tctx = DrawContext::new(list, focus, theme, &hover, W as f32, 600.0);
                TreeNode::new(label)
                    .with_leaf(leaf)
                    .with_depth(depth)
                    .with_glyph(TreeIcon::Phosphor(glyph))
                    .with_disabled(disabled)
                    .with_slot_size(14.0)
                    .with_trailing(&trailing)
                    .draw(id, row, &mut tree, &mut tctx);
            }
        }
    }

    // The V2 Disk tab: project folders under "Projects" carry their
    // monogram thumb, the selected one ("agent-ui") in its accent look,
    // a disabled one faded.
    #[cfg(feature = "phosphor-icons")]
    {
        use wgpu_gameui::{Thumb, TreeIcon};
        let r = flow.cell(list, "Tree — project thumbs", 220.0, 110.0);
        list.quad(r.x, r.y, r.width, r.height, theme.panel);
        let mut tree = TreeState::new();
        tree.set_expanded(1, true);
        tree.select(2);
        let idle = InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        let rows: [(u64, &str, usize, bool, bool); 5] = [
            (1, "Projects", 0, false, false),
            (2, "agent-ui", 1, true, false),
            (3, "wgpu-gameui", 1, true, false),
            (4, "archived", 1, true, true),
            (5, ".dotfiles", 0, false, false),
        ];
        for (i, &(id, label, depth, project, disabled)) in rows.iter().enumerate() {
            let row = Rect::new(r.x, r.y + i as f32 * 22.0, r.width, 22.0);
            let mut tctx = DrawContext::new(list, focus, theme, &idle, W as f32, 600.0);
            let mut node = TreeNode::new(label)
                .with_depth(depth)
                .with_disabled(disabled);
            node = if project {
                node.with_thumb(Thumb::new().name(label))
            } else {
                node.with_glyph(TreeIcon::Phosphor(PhosphorIcon::Folder))
            };
            node.draw(id, row, &mut tree, &mut tctx);
        }
    }
}

pub(super) fn table_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &mut InputState,
    sprites: &Sprites,
) {
    let Sprites {
        duck,
        board,
        suitcase,
        ..
    } = *sprites;
    // The same 12 overflowing rows, drawn twice: at rest, and scrolled to a
    // target, so the clip and the moved scrubber are visible in a still
    // image. (The *easing* itself is motion and cannot show up in a PNG —
    // `scroll_view`'s unit tests cover the glide.)
    let scroll_rows = |list: &mut DrawList, vp: Rect| {
        for i in 0..12usize {
            let y = vp.y + i as f32 * 22.0;
            let bg = if i % 2 == 0 {
                [0.16, 0.18, 0.24, 1.0]
            } else {
                [0.10, 0.12, 0.18, 1.0]
            };
            // `vp` already excludes the scrollbar gutter, so fill it
            // edge-to-edge; the row only pads its own text.
            list.quad(vp.x, y + 2.0, vp.width, 18.0, bg);
            list.text(
                TextBlock::new(format!("Item #{:02}", i), vp.x + 8.0, y + 3.0)
                    .with_size(12.0)
                    .with_color(180, 190, 210),
            );
        }
    };

    flow.section(list, Category::Layout, "ScrollArea", "ScrollView");
    let r = flow.cell(list, "Scroll view", 180.0, 100.0);
    list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
    let mut scroll_state = ScrollState::default();
    scroll_state.content_size = [160.0, 300.0];
    ScrollView::new(r).vertical_only().draw(
        &mut scroll_state,
        list,
        &StyleResolver::new(theme),
        input,
        scroll_rows,
    );

    let r = flow.cell(list, "Scroll view (scrolled)", 180.0, 100.0);
    list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
    let mut scrolled_state = ScrollState::default();
    scrolled_state.content_size = [160.0, 300.0];
    // `snap_to`, not a bare `offset` write: the drawn offset eases toward its
    // target, so a one-frame render has to seed both to sit still.
    scrolled_state.snap_to(1, 66.0);
    ScrollView::new(r).vertical_only().draw(
        &mut scrolled_state,
        list,
        &StyleResolver::new(theme),
        input,
        scroll_rows,
    );

    let columns = &[
        TableColumn::new("Name", ColumnWidth::Fixed(100.0)),
        TableColumn::new("Score", ColumnWidth::Fixed(60.0)),
        TableColumn::new("Status", ColumnWidth::Flex(1.0)),
    ];
    let rows = vec![
        vec![
            TableCell::new("Alice"),
            TableCell::new("95"),
            TableCell::new("Pass"),
        ],
        vec![
            TableCell::new("Bob"),
            TableCell::new("72"),
            TableCell::new("Pass"),
        ],
        vec![
            TableCell::new("Charlie"),
            TableCell::new("48"),
            TableCell::new("Fail"),
        ],
    ];
    flow.section(list, Category::Data, "Table", "");
    let r = flow.cell(list, "Table", 270.0, 88.0);
    list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
    Table::new(columns).draw(
        r,
        &rows,
        &mut ScrollState::default(),
        list,
        &StyleResolver::new(theme),
        input,
    );
    let r = flow.cell(list, "Striped · first row hovered", 270.0, 92.0);
    let mut over = InputState {
        mouse_x: r.x + 60.0,
        mouse_y: r.y + 34.0,
        ..InputState::default()
    };
    Table::new(columns).with_zebra_stripe(true).draw(
        r,
        &rows,
        &mut ScrollState::default(),
        list,
        &StyleResolver::new(theme),
        &mut over,
    );

    // A query result: columns the caller keeps however it likes, only
    // the cells in view drawn. Numbers right, flags centred, NULL chips,
    // a sort on `total` and a selected cell; then an empty result.
    flow.section(
        list,
        Category::Data,
        "DataGrid",
        "sorted, a cell selected; 0 rows",
    );
    {
        struct Orders;
        const IDS: [i64; 6] = [4127, 4130, 4128, 4131, 4129, 4132];
        const WHO: [Option<&str>; 6] = [
            Some("ada@example.com"),
            Some("lin@example.com"),
            None,
            Some("kim@example.com"),
            Some(""),
            Some("ray@example.com"),
        ];
        const TOTAL: [Option<i64>; 6] =
            [Some(1250), Some(80), Some(4400), None, Some(310), Some(99)];
        const PAID: [bool; 6] = [true, false, true, false, true, true];
        impl GridData for Orders {
            fn rows(&self) -> usize {
                6
            }
            fn columns(&self) -> usize {
                4
            }
            fn column(&self, column: usize) -> GridColumn<'_> {
                let (name, detail, align) = [
                    ("id", "int8", Align::Right),
                    ("email", "text", Align::Left),
                    ("total", "numeric", Align::Right),
                    ("paid", "bool", Align::Center),
                ][column];
                GridColumn {
                    name,
                    detail,
                    align,
                    min_width: 56.0,
                    max_width: 240.0,
                }
            }
            fn cell(&self, row: usize, column: usize, _: usize, out: &mut String) -> GridCell {
                let number = wgpu_gameui::color::oklch(0.83, 0.07, 230.0, 1.0);
                match column {
                    0 => {
                        out.push_str(&IDS[row].to_string());
                        GridCell::Text(Some(number))
                    }
                    1 => match WHO[row] {
                        None => GridCell::Null,
                        Some("") => {
                            out.push_str("''");
                            GridCell::Text(Some(wgpu_gameui::color::oklch(0.5, 0.0, 0.0, 1.0)))
                        }
                        Some(who) => {
                            out.push_str(who);
                            GridCell::Text(None)
                        }
                    },
                    2 => match TOTAL[row] {
                        None => GridCell::Null,
                        Some(n) => {
                            out.push_str(&format!("{}.{:02}", n / 100, n % 100));
                            GridCell::Text(Some(number))
                        }
                    },
                    _ => GridCell::Check(PAID[row]),
                }
            }
            fn is_null(&self, row: usize, column: usize) -> bool {
                match column {
                    1 => WHO[row].is_none(),
                    2 => TOTAL[row].is_none(),
                    _ => false,
                }
            }
            fn compare(&self, column: usize, a: usize, b: usize) -> std::cmp::Ordering {
                match column {
                    0 => IDS[a].cmp(&IDS[b]),
                    1 => WHO[a].cmp(&WHO[b]),
                    2 => TOTAL[a].cmp(&TOTAL[b]),
                    _ => PAID[a].cmp(&PAID[b]),
                }
            }
        }
        let r = flow.cell(list, "Sorted by total, descending", 330.0, 190.0);
        let mut grid = DataGridState::default();
        let idle = || InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        let style = StyleResolver::new(theme);
        let mut scratch = DrawList::new();
        DataGrid::new(&Orders, 1).draw(r, &mut grid, &mut scratch, &style, &mut idle());
        let header = InputState {
            mouse_x: r.x + DATA_GRID_GUTTER_WIDTH + grid.widths()[0] + grid.widths()[1] + 10.0,
            mouse_y: r.y + 10.0,
            mouse_clicked: true,
            ..idle()
        };
        // Two clicks on `total`'s header: descending.
        for _ in 0..2 {
            DataGrid::new(&Orders, 1).draw(r, &mut grid, &mut scratch, &style, &mut header.clone());
        }
        grid.select(Some(GridPick { row: 0, column: 2 }));
        DataGrid::new(&Orders, 1).draw(r, &mut grid, list, &style, &mut idle());

        struct Nothing;
        impl GridData for Nothing {
            fn rows(&self) -> usize {
                0
            }
            fn columns(&self) -> usize {
                3
            }
            fn column(&self, column: usize) -> GridColumn<'_> {
                let name = ["shipment_id", "status", "created_at"][column];
                let detail = ["int8", "text", "timestamptz"][column];
                GridColumn {
                    name,
                    detail,
                    align: Align::Left,
                    min_width: 64.0,
                    max_width: 240.0,
                }
            }
            fn cell(&self, _: usize, _: usize, _: usize, _: &mut String) -> GridCell {
                GridCell::Null
            }
            fn is_null(&self, _: usize, _: usize) -> bool {
                true
            }
            fn compare(&self, _: usize, _: usize, _: usize) -> std::cmp::Ordering {
                std::cmp::Ordering::Equal
            }
        }
        let r = flow.cell(list, "0 rows", 330.0, 190.0);
        DataGrid::new(&Nothing, 2)
            .with_empty_hint("The query ran and matched nothing.")
            .draw(r, &mut DataGridState::default(), list, &style, &mut idle());
    }

    // Forge's `Key` is our `Pressable`: the key every clickable key is
    // built on, with the content drawn by the caller. An image button is
    // an `Image` in a pressable.
    flow.section(list, Category::Keys, "Key", "Pressable, holding an Image");
    {
        let image = |sprite| {
            move |key: &PressState, ctx: &mut DrawContext| {
                Image::sprite(sprite)
                    .fit(ImageFit::Contain)
                    .natural_size(48.0, 48.0)
                    .draw(key.face.inset(4.0), ctx.draw_list);
            }
        };
        for (label, key, sprite) in [
            ("Default", Pressable::new(), duck),
            (
                "Ghost",
                Pressable::new().tone(wgpu_gameui::Tone::Ghost),
                board,
            ),
            ("Held", Pressable::new().held(true), suitcase),
            ("Disabled", Pressable::new().enabled(false), suitcase),
            ("Bare", Pressable::new().bare(), board),
        ] {
            let r = flow.cell(list, label, 40.0, 42.0);
            key.draw(r, &mut ctx(list, focus, theme, input), image(sprite));
        }
        // The pointer over the key: the face lightens, and a bare key
        // gets its wash over the image.
        for (label, key, sprite) in [
            ("Default, hovered", Pressable::new(), duck),
            ("Bare, hovered", Pressable::new().bare(), board),
        ] {
            let r = flow.cell(list, label, 40.0, 42.0);
            let hover = InputState {
                mouse_x: r.x + 20.0,
                mouse_y: r.y + 20.0,
                ..InputState::default()
            };
            key.draw(r, &mut ctx(list, focus, theme, &hover), image(sprite));
        }
    }
}

pub(super) fn list_sections(flow: &mut Flow, list: &mut DrawList, theme: &Theme) {
    // ---- Lists / Grids (virtualized) --------------------------------
    flow.section(list, Category::Data, "List", "virtualized list and grid");

    // (a) Vertical list: 12 rows, one selected + one hovered (seeded by
    // pointing the idle mouse at row 4 so the hover background shows).
    {
        let items: [&str; 12] = [
            "Sword", "Shield", "Potion", "Bow", "Arrow", "Helmet", "Gauntlet", "Boots", "Ring",
            "Amulet", "Scroll", "Torch",
        ];
        let r = flow.cell(list, "List (selectable)", 150.0, 150.0);
        list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
        let hover = InputState {
            mouse_x: r.x + 20.0,
            mouse_y: r.y + 22.0 * 4.0 + 8.0,
            ..InputState::default()
        };
        let mut state = ListState::new();
        state.select_one(1); // "Shield" selected
        let mut hover_in = hover;
        List::new()
            .with_item_height(22.0)
            .with_zebra(true)
            .selection(SelectionMode::Single)
            .draw(
                r,
                items.len(),
                &mut state,
                list,
                &StyleResolver::new(theme),
                &mut hover_in,
                |list, cell, it: ListItem| {
                    // Debug: outline the cell rect handed to the closure, so
                    // the item's content padding is visible.
                    list.rect_outline(cell, 1.0, [1.0, 0.25, 0.8, 0.9]);
                    // Dark ink only on the focused accent fill; the held
                    // (unfocused) selection is a light wash.
                    let c = if it.selected && it.focused {
                        (20, 24, 34)
                    } else {
                        (200, 210, 230)
                    };
                    list.text(
                        TextBlock::new(items[it.index], cell.x + 8.0, cell.y + 4.0)
                            .with_size(13.0)
                            .with_color(c.0, c.1, c.2),
                    );
                },
            );
    }

    // (b) Grid: 4 columns of colored tiles with an index label.
    {
        let r = flow.cell(list, "Grid (4 cols)", 150.0, 150.0);
        list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
        let mut state = ListState::new();
        state.select_one(5);
        let mut idle_in = InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        List::new()
            .with_item_height(32.0)
            .columns(4)
            .with_gap(6.0, 6.0)
            .selection(SelectionMode::Multi)
            .draw(
                r,
                24,
                &mut state,
                list,
                &StyleResolver::new(theme),
                &mut idle_in,
                |list, cell, it: ListItem| {
                    // Debug: outline the cell rect handed to the closure.
                    list.rect_outline(cell, 1.0, [1.0, 0.25, 0.8, 0.9]);
                    // Tile fill: a hue ramp so the grid reads as distinct cells.
                    let t = it.index as f32 / 24.0;
                    let fill = if it.selected {
                        [0.95, 0.85, 0.30, 1.0]
                    } else {
                        [0.20 + 0.5 * t, 0.30, 0.55 - 0.3 * t, 1.0]
                    };
                    list.rounded_rect(
                        Rect::new(
                            cell.x + 2.0,
                            cell.y + 2.0,
                            cell.width - 4.0,
                            cell.height - 4.0,
                        ),
                        3.0,
                        fill,
                    );
                    list.text(
                        TextBlock::new(format!("{}", it.index), cell.x + 6.0, cell.y + 9.0)
                            .with_size(12.0)
                            .with_color(240, 245, 255),
                    );
                },
            );
    }

    // (c) Tall list in a short cell: shows the scrollbar + virtualization
    // (1000 items, scrolled partway down).
    {
        let r = flow.cell(list, "Virtualized (1000)", 150.0, 110.0);
        list.rounded_rect(r, 4.0, [0.06, 0.07, 0.10, 1.0]);
        let mut state = ListState::new();
        state.scroll_to_row(21, 0.0); // scrolled partway, 420 px down
        let mut idle_in = InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        List::new().with_item_height(20.0).draw(
            r,
            1000,
            &mut state,
            list,
            &StyleResolver::new(theme),
            &mut idle_in,
            |list, cell, it: ListItem| {
                // Debug: outline the cell rect handed to the closure. The
                // cell already excludes the scrollbar gutter (ScrollView
                // reserves it), so the item fills the cell edge-to-edge and
                // only pads its *own* text.
                list.rect_outline(cell, 1.0, [1.0, 0.25, 0.8, 0.9]);
                let bg = if it.index.is_multiple_of(2) {
                    [0.13, 0.15, 0.20, 1.0]
                } else {
                    [0.09, 0.11, 0.16, 1.0]
                };
                list.quad(cell.x, cell.y, cell.width, cell.height, bg);
                list.text(
                    TextBlock::new(format!("Row #{:04}", it.index), cell.x + 8.0, cell.y + 3.0)
                        .with_size(12.0)
                        .with_color(180, 190, 210),
                );
            },
        );
    }

    // ---- ListView (the design's dense sidebar list) -----------------
    #[cfg(feature = "phosphor-icons")]
    {
        flow.section(
            list,
            Category::Data,
            "ListView",
            "highlight · focus-aware selection · two-line · empty",
        );
        use wgpu_gameui::{ListRow, ListView};

        let projects = [
            ListRow::new("agent-ui"),
            ListRow::new("claude-code-ui"),
            ListRow::new("wgpu-gameui"),
            ListRow::new("magic-agents"),
            ListRow::new("old-agent-prototype").disabled(true),
            ListRow::new("serialexp"),
        ];
        let sessions = [
            ListRow::new("Fix websocket reconnect")
                .subtitle("01a01043 · 38 msgs")
                .meta("2h"),
            ListRow::new("Port the sidebar to gameui")
                .subtitle("7c2e91f0 · 112 msgs")
                .meta("1d"),
            ListRow::new("Untitled")
                .subtitle("e41b77aa · 0 msgs")
                .meta("3w"),
        ];
        let folders = [
            ListRow::new("crates")
                .glyph(PhosphorIcon::Folder)
                .mono(true),
            ListRow::new("docs").glyph(PhosphorIcon::Folder).mono(true),
            ListRow::new("Cargo.toml")
                .glyph(PhosphorIcon::File)
                .mono(true),
        ];
        // (label, rows, view, selected, hovered row)
        type Case<'a> = (
            &'a str,
            &'a [ListRow<'a>],
            ListView<'a>,
            Option<usize>,
            Option<usize>,
        );
        let cases: [Case; 5] = [
            (
                "Focused · highlight \"ag\" · hover",
                &projects,
                ListView::new().highlight("ag").focused(true),
                Some(0),
                Some(3),
            ),
            (
                "Unfocused (held selection)",
                &projects,
                ListView::new().highlight("ag"),
                Some(0),
                None,
            ),
            (
                "Two-line (sessions)",
                &sessions,
                ListView::new().two_line(true).focused(true),
                Some(1),
                None,
            ),
            ("Glyphs · mono", &folders, ListView::new(), Some(0), None),
            (
                "Empty",
                &[],
                ListView::new().empty("No projects match \"zz\""),
                None,
                None,
            ),
        ];
        for (label, rows, view, selected, hover) in cases {
            let r = flow.cell(list, label, 200.0, 140.0);
            list.rounded_rect(r, 2.0, [0.06, 0.07, 0.085, 1.0]);
            let row_h = view.row_height(&StyleResolver::new(theme));
            let mut view_input = InputState {
                mouse_x: hover.map_or(-1.0, |_| r.x + 40.0),
                mouse_y: hover.map_or(-1.0, |i| r.y + (i as f32 + 0.5) * row_h),
                ..InputState::default()
            };
            view.draw(
                r,
                rows.len(),
                selected,
                &mut ListState::new(),
                list,
                &StyleResolver::new(theme),
                &mut view_input,
                |i| rows[i],
            );
        }
    }

    // ---- GroupList · Thumb · status dot · hue chip (V2 sidebar) -----
    #[cfg(feature = "phosphor-icons")]
    {
        flow.section(list, Category::Sidebar, "GroupList", "grouped sessions");
        use wgpu_gameui::{
            GroupHeader, GroupItem, GroupLayout, GroupList, GroupListState, GroupMore, GroupRow,
            Status, Thumb, status_dot,
        };
        let s = StyleResolver::new(theme);
        let rows = [
            GroupRow::Header(
                GroupHeader::new("agent-ui")
                    .count("3 / 5")
                    .thumb(Thumb::new().name("agent-ui")),
            ),
            GroupRow::Item(
                GroupItem::new("Session context menu close option")
                    .subtitle("@merry-tiger · 447 msgs · 1 comp")
                    .chip("claude opus", 45.0)
                    .meta("now")
                    .status(Status::Running),
            ),
            GroupRow::Item(
                GroupItem::new("README repo description")
                    .subtitle("@warm-otter · 6002 msgs · 15 comp")
                    .chip("claude opus", 45.0)
                    .meta("40m"),
            ),
            GroupRow::Item(
                GroupItem::new("Async I/O audit (all kinds)")
                    .subtitle("@brisk-lynx · 1204 msgs · 3 comp")
                    .chip("gothab · codex", 255.0)
                    .meta("1h")
                    .status(Status::Unread),
            ),
            GroupRow::More(GroupMore::new("2 older", "3d – 8d")),
            GroupRow::Header(
                GroupHeader::new("AJME-54")
                    .count("2 / 2")
                    .asking("1")
                    .thumb(Thumb::new().name("AJME-54")),
            ),
            GroupRow::Item(
                GroupItem::new("The human has a comment on PR 12")
                    .subtitle("@calm-fox · 1169 msgs · 9 comp")
                    .chip("claude opus", 45.0)
                    .meta("6m")
                    .status(Status::Waiting),
            ),
            GroupRow::Item(
                GroupItem::new("Pick a storage engine")
                    .subtitle("@keen-heron · 88 msgs")
                    .notice("2 questions · Which database should it use?")
                    .chip("codex", 160.0)
                    .meta("2m")
                    .status(Status::Asking),
            ),
            GroupRow::Header(
                GroupHeader::new("quiet projects")
                    .count("2")
                    .thumb(Thumb::new().glyph(PhosphorIcon::Rows))
                    .mono(false)
                    .dim(true),
            ),
            GroupRow::Header(
                GroupHeader::new("claude-code-ui")
                    .count("1")
                    .open(true)
                    .depth(1)
                    .thumb(Thumb::new().name("claude-code-ui")),
            ),
            GroupRow::Item(
                GroupItem::new("86d6a50a")
                    .subtitle("@wise-otter · 197 msgs")
                    .chip("claude opus", 45.0)
                    .meta("9d")
                    .dim(true)
                    .depth(1),
            ),
            GroupRow::Header(
                GroupHeader::new("dotfiles")
                    .count("1")
                    .open(false)
                    .depth(1)
                    .thumb(Thumb::new().name("dotfiles")),
            ),
        ];
        let layout = GroupLayout::from_kinds(rows.iter().map(GroupRow::kind));
        // (label, selected, hovered row)
        let cases = [
            (
                "Sidebar · selected · running · waiting · asking · unread",
                Some(2),
                None,
            ),
            ("Hovered row (⋯ key)", Some(1), Some(3)),
        ];
        for (label, selected, hover) in cases {
            let r = flow.cell(list, label, 272.0, layout.height());
            list.rounded_rect(r, 0.0, [0.06, 0.07, 0.085, 1.0]);
            let mut input = InputState {
                mouse_x: hover.map_or(-1.0, |_| r.x + 120.0),
                mouse_y: hover.map_or(-1.0, |i| r.y + layout.top(i) + 10.0),
                ..InputState::default()
            };
            GroupList::new().draw(
                r,
                &layout,
                selected,
                &mut GroupListState::new(),
                list,
                &s,
                &mut input,
                |i| rows[i],
            );
        }

        // An item heading nested items (a steering session and its
        // sub-sessions): its fold in the gutter, theirs on a rail.
        let family = [
            GroupRow::Header(
                GroupHeader::new("agent-ui")
                    .count("4")
                    .asking("1")
                    .thumb(Thumb::new().name("agent-ui")),
            ),
            GroupRow::Item(
                GroupItem::new("Ship steering sessions")
                    .notice("@keen-heron · pick a migration order")
                    .chip_tone("steers 3", BadgeTone::Hue(230.0))
                    .meta("now")
                    .status(Status::Running)
                    .fold(true),
            ),
            GroupRow::Item(
                GroupItem::new("Sidebar families")
                    .subtitle("@calm-otter · running")
                    .meta("now")
                    .status(Status::Running)
                    .depth(1)
                    .rail(false),
            ),
            GroupRow::Item(
                GroupItem::new("Migrations")
                    .notice("@keen-heron · needs you")
                    .meta("2m")
                    .status(Status::Asking)
                    .depth(1)
                    .rail(false),
            ),
            GroupRow::Item(
                GroupItem::new("Server routes")
                    .subtitle("@warm-fox · done")
                    .chip_tone("gothab", BadgeTone::Draft)
                    .meta("1h")
                    .depth(1)
                    .rail(true),
            ),
            GroupRow::Item(
                GroupItem::new("Release notes")
                    .subtitle("2 done")
                    .chip_tone("steers 2", BadgeTone::Hue(230.0))
                    .meta("1d")
                    .fold(false),
            ),
        ];
        let layout = GroupLayout::from_kinds(family.iter().map(GroupRow::kind));
        let r = flow.cell(
            list,
            "Nested · fold · rail · neutral chip",
            272.0,
            layout.height(),
        );
        list.rounded_rect(r, 0.0, [0.06, 0.07, 0.085, 1.0]);
        GroupList::new().draw(
            r,
            &layout,
            Some(3),
            &mut GroupListState::new(),
            list,
            &s,
            &mut InputState::default(),
            |i| family[i],
        );

        // Thin lines under an item (its pull requests), and a forge
        // chip on the header; the second line is selected.
        let danger = s.color(wgpu_gameui::StyleKey::DangerHint);
        let warn = s.color(wgpu_gameui::StyleKey::WarnMeta);
        let soft = s.color(wgpu_gameui::StyleKey::WarnSoftInk);
        let pulls = [
            GroupRow::Header(
                GroupHeader::new("agent-ui")
                    .count("2")
                    .chip("github", BadgeTone::Muted(250.0))
                    .thumb(Thumb::new().name("agent-ui")),
            ),
            GroupRow::Item(
                GroupItem::new("Revert store I/O to sync")
                    .subtitle("@brisk-lynx · 3 PRs")
                    .chip("claude opus", 45.0)
                    .meta("6m"),
            ),
            GroupRow::Line(
                wgpu_gameui::GroupLine::new("#31", "Store I/O back to sync for 0.4").status(
                    "✗",
                    "Failing checks",
                    danger,
                ),
            ),
            GroupRow::Line(
                wgpu_gameui::GroupLine::new("#33", "hooks: map stdin write errors").status(
                    "●",
                    "With agent",
                    warn,
                ),
            ),
            GroupRow::Line(
                wgpu_gameui::GroupLine::new("#29", "Cache shaped runs in the transcript")
                    .status("◆", "Ready to merge", soft)
                    .last(true),
            ),
            GroupRow::Item(
                GroupItem::new("README for 0.4")
                    .subtitle("@warm-otter · 12 msgs")
                    .chip("claude opus", 45.0)
                    .meta("now")
                    .status(Status::Running),
            ),
        ];
        let layout = GroupLayout::from_kinds(pulls.iter().map(GroupRow::kind));
        let r = flow.cell(list, "Lines · rail · forge chip", 272.0, layout.height());
        list.rounded_rect(r, 0.0, [0.06, 0.07, 0.085, 1.0]);
        GroupList::new().draw(
            r,
            &layout,
            Some(3),
            &mut GroupListState::new(),
            list,
            &s,
            &mut InputState::default(),
            |i| pulls[i],
        );

        flow.section(
            list,
            Category::Data,
            "Thumb",
            "leading row visual; project thumbs also show under Tree",
        );
        let r = flow.cell(
            list,
            "Monogram 10/14/24 · swatch · glyph · slot",
            240.0,
            60.0,
        );
        let mut x = r.x;
        for size in [10.0, 14.0, 24.0] {
            Thumb::new()
                .name("agent-ui")
                .size(size)
                .draw(x, r.y, list, &s);
            x += size + 8.0;
        }
        Thumb::new()
            .color([0.8, 0.4, 0.2, 1.0])
            .draw(x, r.y, list, &s);
        x += 22.0;
        Thumb::new()
            .glyph(PhosphorIcon::Rows)
            .draw(x, r.y, list, &s);
        x += 22.0;
        Thumb::new().size(24.0).draw(x, r.y, list, &s);
        // On a selected row.
        let accent = Rect::new(r.x, r.y + 34.0, 240.0, 22.0);
        list.quad(
            accent.x,
            accent.y,
            accent.width,
            accent.height,
            theme.selection,
        );
        let mut x = accent.x + 6.0;
        for thumb in [
            Thumb::new().name("sorry-pulumi2"),
            Thumb::new().glyph(PhosphorIcon::Folder),
            Thumb::new(),
        ] {
            thumb.selected(true).draw(x, accent.y + 4.0, list, &s);
            x += 22.0;
        }

        flow.section(
            list,
            Category::Feedback,
            "StatusDot",
            "session state on a row",
        );
        // Idle deliberately draws no dot; it holds the fourth slot empty.
        let r = flow.cell(
            list,
            "Running · waiting · asking · unread · (idle)",
            200.0,
            16.0,
        );
        let mut x = r.x + 4.0;
        for status in [
            Status::Running,
            Status::Waiting,
            Status::Asking,
            Status::Unread,
            Status::Idle,
        ] {
            status_dot(list, &s, (x, r.y + 8.0), status);
            x += 16.0;
        }
        // Hue dots: the badge hues (provider chips), at the same
        // lightness and chroma whatever the hue.
        let r = flow.cell(list, "Hue 25 · 80 · 145 · 200 · 255 · 300", 200.0, 16.0);
        let mut x = r.x + 4.0;
        for hue in [25.0, 80.0, 145.0, 200.0, 255.0, 300.0] {
            status_dot(list, &s, (x, r.y + 8.0), Status::Hue(hue));
            x += 16.0;
        }
    }
}

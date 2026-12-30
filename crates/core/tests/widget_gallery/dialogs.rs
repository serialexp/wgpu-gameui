//! Dialogs and the inspector.

use super::*;

pub(super) fn dialog_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    theme: &Theme,
    input: &InputState,
) {
    let s = StyleResolver::new(theme);
    flow.section(
        list,
        Category::Dialogs,
        "AlertDialog",
        "one message, one key · mono detail",
    );
    {
        let r = flow.cell(list, "Error with detail", 340.0, 300.0);
        dialog_stage(list, &s, r, "AlertDialog · error");
        let mut state = AlertDialogState::new();
        state.open();
        let mut dialog_focus = FocusState::new();
        AlertDialog::new("Couldn't open level")
            .tone(Severity::Error)
            .message("Another editor has this level open. Close it there, then try again.")
            .detail("EBUSY: city_block_07.lvl\nlocked by pid 48213 (forge-editor)")
            .width(290.0)
            .draw(
                910,
                r,
                &mut state,
                &mut ctx(list, &mut dialog_focus, theme, input),
            );
    }

    flow.section(
        list,
        Category::Dialogs,
        "ConfirmDialog",
        "destructive · focus starts on Cancel",
    );
    {
        let r = flow.cell(list, "Destructive, don't ask", 340.0, 300.0);
        dialog_stage(list, &s, r, "ConfirmDialog · destructive");
        let mut state = ConfirmDialogState::new();
        state.open();
        let mut dialog_focus = FocusState::new();
        ConfirmDialog::new("Delete 3 prefabs?")
            .destructive(true)
            .message("Instances in open levels become unlinked meshes. This can't be undone.")
            .confirm_label("Delete")
            .dont_ask_label("Don't ask again")
            .width(300.0)
            .draw(
                920,
                r,
                &mut state,
                &mut ctx(list, &mut dialog_focus, theme, input),
            );
    }

    flow.section(
        list,
        Category::Dialogs,
        "PromptDialog",
        "one value · validated after the first edit",
    );
    {
        let taken = |v: &str| {
            let v = v.trim();
            if v != "Props" && ["Terrain", "Props", "Lighting"].contains(&v) {
                Some("A layer with that name already exists".to_owned())
            } else if v.contains(['/', '\\']) {
                Some("Names can't contain / or \\".to_owned())
            } else {
                None
            }
        };
        let prompt = PromptDialog::new("Rename layer")
            .label("Name")
            .ok_label("Rename")
            .description("Scripts that look this layer up by name will need updating.")
            .hint("Shown in the outliner and layer menus.")
            .validate(&taken)
            .width(290.0);
        for (label, typed) in [("Opened", None), ("Invalid name", Some("Terrain"))] {
            let r = flow.cell(list, label, 340.0, 300.0);
            dialog_stage(list, &s, r, "PromptDialog · validated");
            let mut state = PromptDialogState::new();
            state.open("Props");
            let mut dialog_focus = FocusState::new();
            if let Some(text) = typed {
                // A frame of typing, off-screen, so the error shows.
                let mut scratch = DrawList::new();
                let typing = InputState {
                    text_input: text.to_owned(),
                    ..InputState::default()
                };
                prompt.draw(
                    930,
                    r,
                    &mut state,
                    &mut ctx(&mut scratch, &mut dialog_focus, theme, &typing),
                );
            }
            prompt.draw(
                930,
                r,
                &mut state,
                &mut ctx(list, &mut dialog_focus, theme, input),
            );
        }
    }

    flow.section(
        list,
        Category::Dialogs,
        "FileDialog",
        "open · save · choose folder, over the caller's disk",
    );
    {
        let mut disk = gallery_disk();
        let clock = Clock {
            now: 1_791_468_120,
            utc_offset: 0,
        };
        let places = [
            FilePlace::new("Projects", vec!["Projects".into()]),
            FilePlace::new("Home", Vec::new()).icon(PhosphorIcon::House),
        ];
        let mut recent = FileEntry::folder("forge-editor");
        recent.dir = Some(vec!["Projects".into()]);
        recent.modified = Some(clock.now - 3_600);
        let recent = [recent];
        let favourites = vec![FavouriteFolder {
            path: vec!["Projects".into(), "assets".into()],
            label: None,
        }];

        let r = flow.cell(
            list,
            "Choose folder · list, a folder selected",
            780.0,
            540.0,
        );
        dialog_stage(list, &s, r, "FileDialog · folder");
        let mut state = FileDialogState::new();
        state.set_favourites(favourites.clone());
        state.open(vec!["Projects".into()]);
        state.select("city-builder");
        let mut dialog_focus = FocusState::new();
        FileDialog::new(FileDialogMode::Folder)
            .title("Choose project")
            .places(&places)
            .recent(&recent)
            .clock(clock)
            .draw(
                940,
                r,
                &mut state,
                &mut disk,
                &mut ctx(list, &mut dialog_focus, theme, input),
            );

        let r = flow.cell(list, "Open · grid, type chips", 780.0, 540.0);
        dialog_stage(list, &s, r, "FileDialog · open");
        let mut state = FileDialogState::new();
        state.set_favourites(favourites.clone());
        state.set_view(FileView::Grid);
        state.open(vec!["Projects".into(), "assets".into()]);
        state.select("terrain.png");
        let mut dialog_focus = FocusState::new();
        FileDialog::new(FileDialogMode::Open)
            .title("Open asset")
            .places(&places)
            .recent(&recent)
            .accept(&["png", "lvl", "prefab", "ogg"])
            .clock(clock)
            .draw(
                940,
                r,
                &mut state,
                &mut disk,
                &mut ctx(list, &mut dialog_focus, theme, input),
            );

        let r = flow.cell(list, "Save · a name that exists", 780.0, 540.0);
        dialog_stage(list, &s, r, "FileDialog · save");
        let mut state = FileDialogState::new();
        state.set_favourites(favourites);
        state.open_with_name(
            vec!["Projects".into(), "assets".into()],
            "city_block_07.lvl",
        );
        let mut dialog_focus = FocusState::new();
        FileDialog::new(FileDialogMode::Save)
            .title("Save level as")
            .places(&places)
            .accept(&["lvl"])
            .save_ext("lvl")
            .clock(clock)
            .draw(
                940,
                r,
                &mut state,
                &mut disk,
                &mut ctx(list, &mut dialog_focus, theme, input),
            );
    }
}

pub(super) fn inspector_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    let s = StyleResolver::new(theme);
    flow.section(
        list,
        Category::Inspector,
        "PropertyRow",
        "scrub the label · step ▴▾ · mixed",
    );
    {
        let mut scrub = PropertyScrub::new();
        let mut capture = DragCapture::default();
        let rows = [
            (
                "Value",
                PropertyRow::new("Mass").unit("kg").step(1.0).precision(1),
                72.0,
            ),
            (
                "Mixed",
                PropertyRow::new("Mass").unit("kg").mixed(true),
                72.0,
            ),
            (
                "Read only",
                PropertyRow::new("Mass").unit("kg").read_only(),
                72.0,
            ),
        ];
        for (i, (label, row, value)) in rows.into_iter().enumerate() {
            let r = flow.cell(list, label, 220.0, PROPERTY_ROW_HEIGHT);
            row.draw(
                730 + i as u64,
                r,
                value,
                &mut scrub,
                &mut capture,
                &mut ctx(list, focus, theme, input),
            );
        }

        // A press on the label, then 24 px of drag: the label lights
        // and the value follows at 0.1 per px.
        let r = flow.cell(list, "Scrubbing", 220.0, PROPERTY_ROW_HEIGHT);
        let row = PropertyRow::new("Pos X").unit("m");
        let press = InputState {
            mouse_x: r.x + 15.0,
            mouse_y: r.y + PROPERTY_ROW_HEIGHT * 0.5,
            mouse_down: true,
            mouse_clicked: true,
            ..InputState::default()
        };
        let mut scratch = DrawList::new();
        row.draw(
            740,
            r,
            12.4,
            &mut scrub,
            &mut capture,
            &mut ctx(&mut scratch, focus, theme, &press),
        );
        let held = InputState {
            mouse_x: press.mouse_x + 24.0,
            mouse_clicked: false,
            ..press.clone()
        };
        row.draw(
            740,
            r,
            12.4,
            &mut scrub,
            &mut capture,
            &mut ctx(list, focus, theme, &held),
        );
    }

    flow.section(
        list,
        Category::Inspector,
        "PropertyGroup",
        "open · closed · hovered header",
    );
    {
        let mut scrub = PropertyScrub::new();
        let mut capture = DragCapture::default();
        let mut group = |list: &mut DrawList, r: Rect, open: bool, input: &InputState| {
            let mut stack = PropertyStack::new(r.x, r.y, r.width, 0.0);
            let mut open = open;
            PropertyGroup::new("Transform").summary("2").draw_in(
                &mut stack,
                &mut open,
                &mut ctx(list, focus, theme, input),
                |rows, ctx| {
                    for (i, (axis, v)) in [("X", 12.4), ("Y", 0.0)].into_iter().enumerate() {
                        PropertyRow::new(axis).label_width(11.0).unit("m").draw(
                            750 + i as u64,
                            rows.row(),
                            v,
                            &mut scrub,
                            &mut capture,
                            ctx,
                        );
                    }
                },
            );
            stack.bottom() - r.y
        };
        let open_h = group(
            &mut DrawList::new(),
            Rect::new(0.0, 0.0, 240.0, 0.0),
            true,
            input,
        );
        assert_eq!(
            open_h,
            PROPERTY_GROUP_HEADER_HEIGHT + 5.0 + 2.0 * PROPERTY_ROW_HEIGHT + PROPERTY_ROW_GAP
        );
        let r = flow.cell(list, "Open", 240.0, open_h);
        group(list, r, true, input);
        let r = flow.cell(list, "Closed", 240.0, PROPERTY_GROUP_HEADER_HEIGHT);
        group(list, r, false, input);
        let r = flow.cell(list, "Hovered", 240.0, PROPERTY_GROUP_HEADER_HEIGHT);
        let hover = InputState {
            mouse_x: r.x + 120.0,
            mouse_y: r.y + 10.0,
            ..InputState::default()
        };
        group(list, r, false, &hover);
    }

    flow.section(
        list,
        Category::Inspector,
        "FileField",
        "linked · mixed · empty",
    );
    {
        let file = FileRef {
            name: "brick_wall_02.ktx2",
            meta: "2048 × 2048 · BC7 · 4.1 MB",
        };
        let h = FileField::height(list, &s);
        let fields = [
            ("Linked", FileField::new("Albedo").file(Some(file))),
            ("Mixed", FileField::new("Albedo").mixed(true).mixed_count(3)),
            ("Empty", FileField::new("Normal")),
        ];
        for (label, field) in fields {
            let r = flow.cell(list, label, 250.0, h);
            field.draw(r, &mut ctx(list, focus, theme, input));
        }
    }

    flow.section(
        list,
        Category::Inspector,
        "Inspector",
        "one · three · none selected · scrolled",
    );
    {
        let bridge = InspectorSelection::Single {
            name: "Bridge_A",
            path: Some("Level_01 / Bridge_A"),
        };
        let cases = [
            (
                "One object, edited",
                Inspector::new(bridge).dirty(true),
                false,
                0.0,
            ),
            (
                "Three objects",
                Inspector::new(InspectorSelection::Multi { count: 3 }),
                true,
                0.0,
            ),
            (
                "Nothing selected",
                Inspector::new(InspectorSelection::None),
                false,
                0.0,
            ),
            (
                "Scrolled",
                Inspector::new(bridge).max_body_height(160.0),
                false,
                90.0,
            ),
        ];
        let shadows = s.inspector().shadows;
        for (label, inspector, mixed, scroll) in cases {
            let body = inspector_body(mixed);
            let mut state = InspectorState::new();
            // A frame off-screen measures the body, as the first frame
            // of a live inspector would.
            let mut scratch = DrawList::new();
            inspector.draw_with(
                Rect::new(0.0, 0.0, theme.inspector_width, 600.0),
                &mut state,
                &mut ctx(&mut scratch, focus, theme, input),
                &body,
            );
            state.scroll.snap_to(1, scroll);
            let h = inspector.height(theme.inspector_width, &state, list, &s);
            let r = shadowed_cell(flow, list, &shadows, label, theme.inspector_width, h);
            inspector.draw_with(r, &mut state, &mut ctx(list, focus, theme, input), &body);
        }
    }
}

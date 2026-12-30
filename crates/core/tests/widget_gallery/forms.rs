//! Form controls.

use super::*;

pub(super) fn form_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &InputState,
) {
    flow.section(list, Category::Forms, "Checkbox", "");
    let cb = Checkbox::new();
    let r = flow.cell(list, "Checkbox", 120.0, 20.0);
    cb.draw(false, "Off", r, &mut ctx(list, focus, theme, input));

    let r = flow.cell(list, "Checkbox (checked)", 120.0, 20.0);
    cb.draw(true, "On", r, &mut ctx(list, focus, theme, input));

    let r = flow.cell(list, "Checkbox (mixed)", 120.0, 20.0);
    Checkbox::new()
        .mixed(true)
        .draw(false, "Some", r, &mut ctx(list, focus, theme, input));

    flow.section(list, Category::Forms, "Radio", "");
    // Ask the group how big it needs to be rather than guessing: a
    // hand-written 76.0 here used to clip the third option's row.
    let radio_opts = ["Low", "Medium", "High"];
    let vertical = RadioGroup::new(&radio_opts);
    let (rw, rh) = vertical.measure(list, &StyleResolver::new(theme));
    let r = flow.cell(list, "Radio group", rw, rh);
    vertical.draw(1, r, &mut ctx(list, focus, theme, input));

    let horizontal = RadioGroup::new(&radio_opts).horizontal();
    let (rw, rh) = horizontal.measure(list, &StyleResolver::new(theme));
    let r = flow.cell(list, "Radio (horizontal)", rw, rh);
    horizontal.draw(0, r, &mut ctx(list, focus, theme, input));

    flow.section(list, Category::Forms, "ChoiceCard", "answers to pick");
    {
        use wgpu_gameui::{ChoiceCard, ChoiceMark};
        let s = StyleResolver::new(theme);
        let cards = [
            ChoiceCard::new("Postgres")
                .description("Runs as its own service, and keeps every write.")
                .selected(true),
            ChoiceCard::new("SQLite").description("One file next to the app."),
            ChoiceCard::new("Other")
                .description("Provide a custom answer")
                .dashed(true),
        ];
        let w = 260.0;
        let heights: Vec<f32> = cards.iter().map(|c| c.height(w, list, &s)).collect();
        let total = heights.iter().sum::<f32>() + 4.0 * (cards.len() - 1) as f32;
        let r = flow.cell(list, "Pick one · picked · other", w, total);
        let mut y = r.y;
        for (card, h) in cards.iter().zip(&heights) {
            card.draw(Rect::new(r.x, y, w, *h), list, &s, input);
            y += h + 4.0;
        }
        let checks = [
            ChoiceCard::new("Linux")
                .mark(ChoiceMark::Check)
                .selected(true),
            ChoiceCard::new("macOS")
                .mark(ChoiceMark::Check)
                .selected(true),
            ChoiceCard::new("Windows").mark(ChoiceMark::Check),
        ];
        let heights: Vec<f32> = checks.iter().map(|c| c.height(w, list, &s)).collect();
        let total = heights.iter().sum::<f32>() + 4.0 * (checks.len() - 1) as f32;
        let r = flow.cell(list, "Pick any", w, total);
        let mut y = r.y;
        for (card, h) in checks.iter().zip(&heights) {
            card.draw(Rect::new(r.x, y, w, *h), list, &s, input);
            y += h + 4.0;
        }
    }

    flow.section(list, Category::Forms, "ProgressBar", "");
    let r = flow.cell(list, "Progress bar", 150.0, 20.0);
    ProgressBar::new(0.65).draw(r, list, &StyleResolver::new(theme));

    // Stat banding (caller-owned policy): low/medium/high pick distinct colors.
    let r = flow.cell(list, "Progress (stat: low)", 150.0, 20.0);
    ProgressBar::new(0.15).draw(r, list, &StyleResolver::new(theme));
    let r = flow.cell(list, "Progress (stat: med)", 150.0, 20.0);
    ProgressBar::new(0.40).draw(r, list, &StyleResolver::new(theme));

    // Solid fill: neutral progress where "low" isn't bad.
    let r = flow.cell(list, "Progress (solid accent)", 150.0, 20.0);
    ProgressBar::new(0.30)
        .with_fill(ProgressFill::Solid(StyleKey::Accent))
        .draw(r, list, &StyleResolver::new(theme));

    // Busy with no known end: a sweep stepped by the caller's clock
    // (`indeterminate_step`); frozen at a step for the PNG.
    let r = flow.cell(list, "Progress (indeterminate)", 150.0, 7.0);
    ProgressBar::indeterminate(12).draw(r, list, &StyleResolver::new(theme));

    flow.section(list, Category::Forms, "Slider", "");
    let r = flow.cell(list, "Slider", 160.0, 24.0);
    let mut capture = DragCapture::default();
    Slider::new(0.0, 100.0).draw(
        40.0,
        0,
        &mut capture,
        r,
        &mut ctx(list, focus, theme, input),
    );
    for (label, id, mixed) in [("With value", 1, false), ("Mixed", 2, true)] {
        let r = flow.cell(list, label, 200.0, 24.0);
        Slider::new(0.0, 100.0)
            .with_value_display(true)
            .mixed(mixed)
            .draw(
                40.0,
                id,
                &mut capture,
                r,
                &mut ctx(list, focus, theme, input),
            );
    }

    // Drag handle / window-mover: a labelled title bar and a bare grip
    // handle. Static (idle) here — the live delta comes from a DragTracker.
    flow.section(list, Category::Windows, "DragHandle", "window mover");
    let r = flow.cell(list, "Drag handle (title bar)", 200.0, 24.0);
    let mut dh_cap = DragCapture::default();
    DragHandle::new().with_label("Inspector").draw(
        10,
        &mut dh_cap,
        r,
        &mut ctx(list, focus, theme, input),
    );

    let r = flow.cell(list, "Drag handle (grip)", 64.0, 24.0);
    DragHandle::new().draw(11, &mut dh_cap, r, &mut ctx(list, focus, theme, input));

    flow.section(list, Category::Layout, "SegmentedTabs", "Tabs");
    let r = flow.cell(list, "Tabs", 240.0, 30.0);
    Tabs::new(&["Tab A", "Tab B", "Tab C"]).draw(
        r,
        0,
        list,
        &StyleResolver::new(theme),
        input,
        None,
    );

    flow.section(list, Category::Forms, "TextField", "TextInput");
    let r = flow.cell(list, "Text input", 200.0, 28.0);
    TextInput::new(r.x, r.y, r.width, r.height)
        .with_value("Hello, wgpu-gameui!")
        .draw(0, &mut ctx(list, focus, theme, input));

    let r = flow.cell(list, "Unicode replacement + typing", 200.0, 28.0);
    {
        let mut field = TextInput::new(r.x, r.y, r.width, r.height).with_value("a");
        field.set_value("é · 界 · 🦀");
        field.process_keyboard(&InputState {
            text_input: "x".into(),
            ..Default::default()
        });
        field.draw(202, &mut ctx(list, focus, theme, input));
    }

    let r = flow.cell(list, "Text input (empty)", 200.0, 28.0);
    TextInput::new(r.x, r.y, r.width, r.height)
        .with_placeholder("Placeholder...")
        .draw(1, &mut ctx(list, focus, theme, input));

    let r = flow.cell(list, "Password (masked)", 200.0, 28.0);
    TextInput::new(r.x, r.y, r.width, r.height)
        .with_value("hunter2")
        .password()
        .draw(201, &mut ctx(list, focus, theme, input));

    // Text input mid-IME-composition: focused, with a non-empty preedit
    // spliced into the value at the caret and rendered underlined. Uses a
    // local focus+input so it doesn't disturb the shared focus owner above.
    let r = flow.cell(list, "Text input (composing)", 200.0, 28.0);
    {
        const COMPOSE_ID: u64 = 200;
        let compose_input = InputState {
            preedit: "nihongo".to_string(),
            ..Default::default()
        };
        let mut compose_focus = FocusState::new();
        compose_focus.focus(COMPOSE_ID);
        compose_focus.begin_frame(&compose_input);
        let mut field = TextInput::new(r.x, r.y, r.width, r.height).with_value("ab cd");
        field.cursor_pos = 3; // caret after "ab ", before "cd"
        field.draw(
            COMPOSE_ID,
            &mut DrawContext::new(
                list,
                &mut compose_focus,
                theme,
                &compose_input,
                W as f32,
                600.0,
            ),
        );
    }

    // Multi-line text area: focused, with two hard newlines and one line long
    // enough to wrap at the field width. Uses a local focus+input so it
    // doesn't disturb the shared focus owner above.
    flow.section(list, Category::Forms, "TextArea", "multiline TextInput");
    let r = flow.cell(list, "Text area (multiline)", 200.0, 86.0);
    {
        const AREA_ID: u64 = 201;
        let area_input = InputState::default();
        let mut area_focus = FocusState::new();
        area_focus.focus(AREA_ID);
        area_focus.begin_frame(&area_input);
        let mut field = TextInput::new(r.x, r.y, r.width, r.height)
            .with_multiline(true)
            .with_value("line one\nsecond line\nthis third line is long enough to wrap");
        field.cursor_pos = field.value.len();
        field.draw(
            AREA_ID,
            &mut DrawContext::new(list, &mut area_focus, theme, &area_input, W as f32, 600.0),
        );
    }

    // Number input / spin box: a focused float field showing the +/- step
    // buttons in the right column and an editable value.
    flow.section(list, Category::Forms, "NumberField", "NumberInput");
    let r = flow.cell(list, "Number input", 140.0, 28.0);
    {
        const NUM_ID: u64 = 202;
        let num_input = InputState::default();
        let mut num_focus = FocusState::new();
        num_focus.focus(NUM_ID);
        num_focus.begin_frame(&num_input);
        let mut field = TextInput::new(r.x, r.y, r.width, r.height);
        NumberInput::new()
            .with_range(0.0, 100.0)
            .with_step(1.0)
            .with_decimals(1)
            .draw(
                42.5,
                NUM_ID,
                &mut field,
                r,
                &mut DrawContext::new(list, &mut num_focus, theme, &num_input, W as f32, 600.0),
            );
    }

    // Number input with a custom formatter: zero-padded HH:MM fields, the
    // shape a daily-summary time picker needs. Both fields are unfocused so
    // the formatter owns the displayed text ("07" / "30", not "7" / "30").
    let r = flow.cell(list, "Number input (zero-pad HH:MM)", 150.0, 28.0);
    {
        let num_input = InputState::default();
        let mut num_focus = FocusState::new();
        num_focus.begin_frame(&num_input);
        let hh = |v: f64| format!("{:02}", v.round() as i64);
        let colon_w = 8.0;
        let field_w = (r.width - colon_w) / 2.0;
        let hh_rect = Rect::new(r.x, r.y, field_w, r.height);
        let mm_rect = Rect::new(r.x + field_w + colon_w, r.y, field_w, r.height);
        let mut hh_field = TextInput::new(hh_rect.x, hh_rect.y, hh_rect.width, hh_rect.height);
        let mut mm_field = TextInput::new(mm_rect.x, mm_rect.y, mm_rect.width, mm_rect.height);
        let mut draw = |id, value, field, rect| {
            NumberInput::new()
                .with_range(0.0, 59.0)
                .with_step(1.0)
                .with_formatter(hh)
                .draw(
                    value,
                    id,
                    field,
                    rect,
                    &mut DrawContext::new(list, &mut num_focus, theme, &num_input, W as f32, 600.0),
                )
        };
        draw(203, 7.0, &mut hh_field, hh_rect);
        draw(204, 30.0, &mut mm_field, mm_rect);
        // The ":" separator between the two fields.
        list.text(TextBlock::new(":", r.x + field_w, r.y + 4.0).with_size(theme.font_size));
    }
}

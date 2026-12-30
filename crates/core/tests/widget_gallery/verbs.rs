//! What `UiContext` draws.

use super::*;

pub(super) fn verb_sections(
    flow: &mut Flow,
    list: &mut DrawList,
    focus: &mut FocusState,
    theme: &Theme,
    input: &mut InputState,
) {
    // ---- Interactive verbs (UiContext) ------------------------------
    // The crate-side stateful façade: each verb places + localizes the raw
    // widget and auto-advances a vertical cursor. Rendered at rest (the
    // static InputState isn't interacting), so this just eyeballs layout +
    // crispness of the verb stack.
    flow.section(list, Category::Engine, "UiContext", "interactive verbs");
    {
        let r = flow.cell(list, "Stacked verbs", 200.0, 168.0);
        let mut vstate = UiState::new();
        // Static render: dt = 0 freezes the animation clock so the verbs draw
        // their resolved (settled) colors, keeping the PNG deterministic.
        vstate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
        let mut buf = String::from("editable");
        // Scope the `ui.translate` to this block: `UiContext::translate`
        // mutates the shared list's transform-stack top in place and is not
        // restored on drop, so without a push/pop bracket the translate
        // leaks and shifts every later base-layer cell (the whole Widgets
        // section) off-position.
        list.push_transform();
        {
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            ui.text("text() label");
            ui.text_button("text_button()", Some(200.0), None);
            let _ = ui.slider(0, 0.6, 0.0, 1.0, Some(200.0));
            let _ = ui.checkbox("checkbox()", true);
            let _ = ui.text_input(1, &mut buf, "type…", Some(200.0));
        }
        // The verbs auto-advanced the transform cursor down from `r.y`; the
        // delta is the stack's true painted height. Reserve it so the cell's
        // 168px nominal height doesn't let the next section overlap (the
        // stack is taller than that). Read before `pop_transform` restores it.
        let stack_h = list.current_transform().ty - r.y;
        list.pop_transform();
        flow.reserve(stack_h);
        vstate.end_frame(&[]);
    }

    // enabled_scope(): an enabled block beside a disabled_scope block — same
    // widgets, the right one grayed and inert. Visual check for the dim tint.
    {
        let r = flow.cell(list, "enabled_scope() / disabled_scope()", 200.0, 96.0);
        let mut estate = UiState::new();
        estate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
        list.push_transform();
        {
            let mut ui = UiContext::interactive(list, input, &mut estate, theme);
            ui.translate(r.x, r.y);
            // Enabled block: a button + checkbox at full colour.
            ui.text_button("Enabled", Some(200.0), None);
            let _ = ui.checkbox("on", true);
            // Disabled block: same widgets, grayed + inert.
            ui.disabled_scope(|ui| {
                ui.text_button("Disabled", Some(200.0), None);
                let _ = ui.checkbox("off", true);
            });
        }
        list.pop_transform();
        estate.end_frame(&[]);
    }

    // ---- Non-interactive themed verbs --------------------------------
    {
        let r = flow.cell(list, "separator()", 200.0, 12.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            ui.separator();
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "progress_bar()", 200.0, 30.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            ui.progress_bar(0.65, Some(200.0));
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "banner()", 200.0, 50.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            ui.banner(
                &Banner::warning("Banner message").action("Retry"),
                Some(200.0),
            );
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "group_begin()", 200.0, 80.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            // `group_begin` auto-advances the layout cursor past the group,
            // so wrap it in push/pop to discard that advance — `inner` is
            // local to the *pre*-group transform, and the label belongs
            // inside the group, not after it.
            ui.push();
            let inner = ui.group_begin("Group Title", Some(200.0), 80.0);
            ui.pop();
            ui.push();
            ui.translate(inner.x, inner.y);
            ui.text("Content");
            ui.pop();
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "panel()", 200.0, 50.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            // Same as the group above: discard `panel`'s auto-advance so the
            // label lands inside the panel rather than below it.
            ui.push();
            ui.panel(Some(200.0), 50.0);
            ui.pop();
            ui.push();
            ui.translate(12.0, 14.0);
            ui.text("Inside panel");
            ui.pop();
        }
        list.pop_transform();
    }

    // ---- More interactive verbs --------------------------------------
    {
        let r = flow.cell(list, "tabs()", 240.0, 32.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            vstate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
            {
                let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
                ui.translate(r.x, r.y);
                let _ = ui.tabs(&["Tab A", "Tab B", "Tab C"], 0);
            }
            vstate.end_frame(&[]);
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "pressable() + Image", 40.0, 40.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
            ui.translate(r.x, r.y);
            // An image button: the "eye" icon key the gallery renderer has,
            // in a pressable.
            let _ = ui.pressable(Pressable::new(), 32.0, 34.0, |key, ctx| {
                Image::key("eye")
                    .fit(ImageFit::Contain)
                    .natural_size(32.0, 32.0)
                    .draw(key.face.inset(6.0), ctx.draw_list);
            });
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "color_picker()", 200.0, 180.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            vstate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
            {
                let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
                ui.translate(r.x, r.y);
                let mut hsva = Hsva {
                    h: 200.0,
                    s: 0.8,
                    v: 0.9,
                    a: 1.0,
                };
                let _ = ui.color_picker(100, &mut hsva, Some(200.0));
            }
            vstate.end_frame(&[]);
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "drag_handle()", 200.0, 24.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            vstate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
            {
                let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
                ui.translate(r.x, r.y);
                let _ = ui.drag_handle(200, Some(200.0), 24.0);
            }
            vstate.end_frame(&[]);
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "scroll_begin()/end()", 200.0, 100.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            vstate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
            // The content is taller than the viewport, so scrollbars appear.
            vstate.scroll.content_size = [200.0, 200.0];
            {
                let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
                ui.translate(r.x, r.y);
                let inner = ui.scroll_begin(Some(200.0), 100.0);
                // `inner` is local to the caller's transform, so no
                // compensation for the translate above is needed.
                ui.push();
                ui.translate(inner.x, inner.y);
                ui.text("Row 1");
                ui.text("Row 2");
                ui.text("Row 3");
                ui.text("Row 4");
                ui.text("Row 5");
                ui.pop();
                ui.scroll_end();
            }
            vstate.end_frame(&[]);
        }
        list.pop_transform();
    }

    {
        let r = flow.cell(list, "dropdown()", 160.0, 30.0);
        list.push_transform();
        {
            let mut vstate = UiState::new();
            vstate.begin_frame(input, theme, 0.0, &wgpu_gameui::ManualNav);
            {
                let mut ui = UiContext::interactive(list, input, &mut vstate, theme);
                ui.translate(r.x, r.y);
                ui.dropdown(300, &["Alpha", "Beta", "Gamma"], 0, Some(160.0));
            }
            vstate.end_frame(&[]);
        }
        list.pop_transform();
    }

    flow.section(list, Category::Keys, "Button", "");

    let r = flow.cell(list, "Button", 100.0, 32.0);
    Button::draw_at("Button", r, true, &mut ctx(list, focus, theme, input));

    let r = flow.cell(list, "Button (bare)", 100.0, 32.0);
    Button::new("Bare")
        .bare()
        .draw(r, &mut ctx(list, focus, theme, input));

    let r = flow.cell(list, "Button (disabled)", 110.0, 32.0);
    Button::draw_at("Disabled", r, false, &mut ctx(list, focus, theme, input));

    // Forge Key tones: the accent and danger keys, enabled and disabled.
    for (label, caption, tone, enabled) in [
        ("Button (accent)", "Send", wgpu_gameui::Tone::Accent, true),
        ("Button (danger)", "Stop", wgpu_gameui::Tone::Danger, true),
        (
            "Button (accent, disabled)",
            "Send",
            wgpu_gameui::Tone::Accent,
            false,
        ),
        (
            "Button (danger, disabled)",
            "Stop",
            wgpu_gameui::Tone::Danger,
            false,
        ),
    ] {
        let r = flow.cell(list, label, 100.0, 32.0);
        Button::new(caption)
            .tone(tone)
            .enabled(enabled)
            .draw(r, &mut ctx(list, focus, theme, input));
    }

    // Keyboard-focused button: seed a local focus owner so the focus ring is
    // visible in the PNG without disturbing the shared focus state.
    let r = flow.cell(list, "Button (focused)", 110.0, 32.0);
    {
        const FOCUSED_BTN: u64 = 300;
        let btn_idle = InputState {
            mouse_x: -1.0,
            mouse_y: -1.0,
            ..InputState::default()
        };
        let mut btn_focus = FocusState::new();
        btn_focus.focus(FOCUSED_BTN);
        Button::new("Focused").focusable(FOCUSED_BTN).draw(
            r,
            &mut DrawContext::new(list, &mut btn_focus, theme, &btn_idle, W as f32, 600.0),
        );
    }
}

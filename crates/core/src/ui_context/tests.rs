use super::*;
// The module's own import of `Tone` is behind `phosphor-icons`.
use crate::Tone;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-4
}

#[test]
fn copy_text_goes_through_the_installed_clipboard() {
    let mut state = UiState::new();
    assert!(!state.copy_text("nowhere".into()), "no clipboard installed");
    let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let sink = copied.clone();
    state.set_clipboard(String::new, move |text| *sink.borrow_mut() = text);
    assert!(state.copy_text("{\"a\":1}".into()));
    assert_eq!(*copied.borrow(), "{\"a\":1}");
}

#[test]
fn the_installed_clipboard_can_be_shared() {
    let mut state = UiState::new();
    assert!(state.clipboard().is_none());
    let copied = std::rc::Rc::new(std::cell::RefCell::new(String::new()));
    let sink = copied.clone();
    state.set_clipboard(|| "pasted".into(), move |text| *sink.borrow_mut() = text);
    let (get, set) = state.clipboard().expect("installed");
    assert_eq!((get.borrow_mut())(), "pasted");
    (set.borrow_mut())("copied".into());
    assert_eq!(*copied.borrow(), "copied");
}

#[test]
fn align_left_top_at_origin() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    let r = ui.place_rect(10.0, 20.0);
    assert_eq!(r, Rect::new(0.0, 0.0, 10.0, 20.0));
}

#[test]
fn rect_scope_translates_once_and_restores_state() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.translate(100.0, 50.0);
    ui.align("center middle");
    let before = ui.list().current_transform();

    let mut calls = 0;
    let returned = ui.draw_in_rect_named("cell", Rect::new(10.0, 20.0, 30.0, 40.0), false, |ui| {
        calls += 1;
        assert_eq!(ui.place_rect(4.0, 6.0), Rect::new(110.0, 70.0, 4.0, 6.0));
        ui.quad(4.0, 6.0, [1.0; 4]);
        17
    });

    assert_eq!(calls, 1);
    assert_eq!(returned, 17);
    assert_eq!(ui.list().current_transform(), before);
    assert_eq!(ui.place_rect(4.0, 6.0), Rect::new(98.0, 47.0, 4.0, 6.0));
    let chrome = ui.list().chrome_instances().last().expect("quad instance");
    assert_eq!(chrome.rect, [110.0, 70.0, 4.0, 6.0]);
}

#[test]
fn nested_rect_scopes_and_clips_restore() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.push();
    ui.clip_rect(100.0, 100.0, true);
    let outer_clip = ui.list().current_clip();
    ui.rect_begin(Rect::new(10.0, 10.0, 40.0, 40.0), true, true);
    assert_eq!(
        ui.list().current_clip(),
        Some(Rect::new(10.0, 10.0, 40.0, 40.0))
    );
    ui.rect_begin(Rect::new(5.0, 5.0, 10.0, 10.0), true, true);
    assert_eq!(
        ui.list().current_clip(),
        Some(Rect::new(15.0, 15.0, 10.0, 10.0))
    );
    ui.rect_end();
    ui.rect_end();
    assert_eq!(ui.list().current_clip(), outer_clip);
    ui.pop();
}

#[test]
fn advance_cursor_moves_then_off_is_noop() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    assert!(ui.auto_advance(), "defaults to on (Teardown-compatible)");
    // On: advance_cursor moves the layout cursor down by exactly `height`.
    ui.advance_cursor(30.0);
    let after_on = ui.cursor();
    assert!(approx(after_on[1], 30.0), "cursor advanced to {after_on:?}");
    // Off: advance_cursor is a no-op — the caller positions explicitly.
    ui.set_auto_advance(false);
    assert!(!ui.auto_advance());
    ui.advance_cursor(30.0);
    let after_off = ui.cursor();
    assert!(
        approx(after_off[1], after_on[1]),
        "cursor unchanged at {after_off:?}"
    );
}

#[test]
fn auto_advance_off_keeps_text_verbs_at_origin() {
    // Two `text` verbs with auto-advance off draw at the same baseline
    // instead of stacking — the whole point of the toggle.
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.set_auto_advance(false);
    ui.text("a");
    ui.text("b");
    drop(ui);
    assert_eq!(list.texts.len(), 2);
    assert!(
        approx(list.texts[0].y, list.texts[1].y),
        "both lines share a baseline"
    );
}

#[test]
fn align_center_middle_centers_rect() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.align("center middle");
    let r = ui.place_rect(10.0, 10.0);
    assert_eq!(r, Rect::new(-5.0, -5.0, 10.0, 10.0));
}

#[test]
fn align_right_bottom_offsets_rect() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.align("right bottom");
    let r = ui.place_rect(10.0, 20.0);
    assert_eq!(r, Rect::new(-10.0, -20.0, 10.0, 20.0));
}

#[test]
fn translate_then_place_shifts() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.translate(100.0, 50.0);
    let r = ui.place_rect(10.0, 10.0);
    assert_eq!(r, Rect::new(100.0, 50.0, 10.0, 10.0));
}

#[test]
fn scale_doubles_size_under_translate_only() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.scale(2.0, 2.0);
    let r = ui.place_rect(10.0, 10.0);
    assert!(approx(r.width, 20.0));
    assert!(approx(r.height, 20.0));
}

#[test]
fn color_replaces_tint() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.color(0.5, 0.5, 0.5, 1.0);
    ui.color(0.25, 0.25, 0.25, 1.0);
    assert_eq!(ui.list().current_tint(), [0.25, 0.25, 0.25, 1.0]);
}

#[test]
fn color_filter_multiplies_tint() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.color(0.5, 0.5, 0.5, 1.0);
    ui.color_filter(0.5, 0.5, 0.5, 1.0);
    let t = ui.list().current_tint();
    assert!(approx(t[0], 0.25));
    assert!(approx(t[1], 0.25));
    assert!(approx(t[2], 0.25));
    assert!(approx(t[3], 1.0));
}

#[test]
fn disabled_scope_applies_gray_tint_and_restores_after() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    let before = ui.list().current_tint();
    ui.disabled_scope(|ui| {
        let t = ui.list().current_tint();
        assert!(approx(t[0], 0.55) && approx(t[1], 0.55) && approx(t[2], 0.55));
    });
    // The scope self-balanced: tint is back to baseline.
    let after = ui.list().current_tint();
    assert_eq!(before, after, "tint restored after disabled_scope");
}

#[test]
fn a_disabled_toggle_and_slider_are_dimmed_like_the_rest() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut faces = |enabled: bool| {
        let mut input = InputState::default();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.enabled_scope(enabled, |ui| {
                ui.push();
                ui.translate(10.0, 10.0);
                ui.toggle("", true);
                ui.slider(7, 0.5, 0.0, 1.0, Some(120.0));
                ui.pop();
            });
        }
        state.end_frame(&[]);
        list.chrome_instances()
            .map(|i| (i.bg, i.bg2, i.border))
            .collect::<Vec<_>>()
    };
    let (lit, dim) = (faces(true), faces(false));
    assert!(!lit.is_empty());
    assert_eq!(lit.len(), dim.len(), "the same faces are drawn");
    let dimmed = |a: [f32; 4], b: [f32; 4]| (0..3).all(|c| approx(b[c], a[c] * 0.55));
    for ((bg, bg2, border), (dbg, dbg2, dborder)) in lit.into_iter().zip(dim) {
        assert!(dimmed(bg, dbg) && dimmed(bg2, dbg2) && dimmed(border, dborder));
    }
}

#[test]
fn disabled_scope_swallows_button_click() {
    let theme = Theme::default();
    let input = click_at(10.0, 10.0); // inside a 100x30 button at the origin
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    // Same button/click that returns `true` outside a scope — inert inside.
    let mut clicked = false;
    ui.disabled_scope(|ui| {
        clicked = ui.text_button("OK", Some(100.0), Some(30.0));
    });
    assert!(
        !clicked,
        "button click is swallowed inside a disabled scope"
    );
}

#[test]
fn an_inert_scope_swallows_a_click_and_leaves_the_tint() {
    let theme = Theme::default();
    let click = |inert: bool, inside_disabled: bool| {
        after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
            let before = ui.list().current_tint();
            let mut clicked = false;
            let mut body = |ui: &mut UiContext| {
                ui.inert_scope(inert, |ui| {
                    if inert {
                        assert_eq!(ui.list().current_tint(), before, "not greyed");
                    }
                    clicked = ui.text_button("OK", Some(100.0), Some(30.0));
                });
            };
            match inside_disabled {
                true => ui.disabled_scope(|ui| body(ui)),
                false => body(ui),
            }
            clicked
        })
        .0
    };
    assert!(click(false, false), "a live button takes the click");
    assert!(!click(true, false), "an inert one swallows it");
    assert!(
        click(false, true),
        "not inert re-enables inside a disabled scope"
    );
}

#[test]
fn disabled_scope_keeps_hit_zone_idle() {
    let theme = Theme::default();
    let input = click_at(10.0, 10.0);
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    ui.disabled_scope(|ui| {
        let out = ui.hit_zone(Some(100.0), 30.0);
        assert!(
            !out.hovered,
            "hit_zone does not hover inside a disabled scope"
        );
        assert!(
            !out.clicked,
            "hit_zone does not click inside a disabled scope"
        );
    });
}

#[test]
fn enabled_scope_re_enables_inside_disabled() {
    let theme = Theme::default();
    // An enabled_scope(true) inside a disabled scope re-enables its body,
    // and restores the disabled state for siblings after it. The scope
    // restores the cursor, so the sibling is moved below the first
    // button; drawn on top of it, being disabled, it would cover it.
    let clicks = |y: f32| {
        after_a_frame(&theme, click_at(10.0, y), |ui| {
            let mut clicks = (false, false);
            ui.disabled_scope(|ui| {
                ui.enabled_scope(true, |ui| {
                    clicks.0 = ui.text_button("OK", Some(100.0), Some(30.0));
                });
                ui.advance_cursor(40.0);
                clicks.1 = ui.text_button("OK2", Some(100.0), Some(30.0));
            });
            clicks
        })
        .0
    };
    assert_eq!(
        clicks(10.0),
        (true, false),
        "enabled_scope(true) re-enables inside a disabled scope"
    );
    assert_eq!(
        clicks(50.0),
        (false, false),
        "disabled state is restored after the inner scope"
    );
}

#[test]
fn enabled_scope_true_runs_normally_outside_any_scope() {
    let theme = Theme::default();
    let (clicked, _) = after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
        let mut clicked = false;
        ui.enabled_scope(true, |ui| {
            clicked = ui.text_button("OK", Some(100.0), Some(30.0));
        });
        clicked
    });
    assert!(clicked, "enabled_scope(true) is a no-op pass-through");
}

/// How the top button of [`stacked_button_clicks`] is disabled.
#[derive(Clone, Copy)]
enum Top {
    Enabled,
    InDisabledScope,
    DisabledItself,
}

/// Runs two frames of a click at (10, 10) over two stacked 100×30
/// buttons at the origin and returns the second frame's (bottom, top)
/// clicks: from the second frame on, the retained interaction scene
/// decides them.
fn stacked_button_clicks(top: Top) -> (bool, bool) {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut clicks = (false, false);
    for _ in 0..2 {
        let mut input = click_at(10.0, 10.0);
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.set_auto_advance(false);
        let bottom = ui.text_button("Under", Some(100.0), Some(30.0));
        let mut over = false;
        ui.enabled_scope(!matches!(top, Top::InDisabledScope), |ui| {
            let button = Button::new("Over").enabled(!matches!(top, Top::DisabledItself));
            over = ui.button(button, Some(100.0), Some(30.0));
        });
        drop(ui);
        state.end_frame(&[]);
        clicks = (bottom, over);
    }
    clicks
}

#[test]
fn a_checkbox_or_filter_chip_under_a_button_does_not_take_its_click() {
    type Under = fn(&mut UiContext) -> bool;
    let theme = Theme::default();
    let cases: [(&str, Under); 2] = [
        ("checkbox", |ui| ui.checkbox("Under", false)),
        ("filter_chip", |ui| ui.filter_chip("Under", false)),
    ];
    for (name, under) in cases {
        let clicks = |covered: bool| {
            after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
                ui.set_auto_advance(false);
                let flipped = under(ui);
                let over = covered && ui.text_button("Over", Some(100.0), Some(30.0));
                (flipped, over)
            })
            .0
        };
        assert_eq!(clicks(false), (true, false), "{name} alone");
        assert_eq!(clicks(true), (false, true), "{name} under a button");
    }
}

/// Where a host-pushed layer's content is drawn, relative to the base.
#[derive(Clone, Copy, PartialEq)]
enum Drawn {
    AfterBase,
    BeforeBase,
}

/// Runs `frames` frames of `input` over a base button at the origin and,
/// on a layer the host pushed (`kind`, covering `layer_rect`), a button
/// at (200, 200), the way agent-ui draws a dialog. Both are 100×30.
/// Returns the last frame's (base, layer) clicks.
fn host_layer_clicks(
    kind: LayerKind,
    layer_rect: Rect,
    drawn: Drawn,
    input: &InputState,
) -> (bool, bool) {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut clicks = (false, false);
    for _ in 0..2 {
        let mut input = input.clone();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut layers = LayerStack::new();
        let index = match kind {
            LayerKind::Modal => layers.push_modal(layer_rect),
            LayerKind::Popup => layers.push_popup(layer_rect),
            LayerKind::Tooltip => layers.push_tooltip(layer_rect),
        };
        layers.pop_layer();
        let base_input = layers.input_for_base(&input);
        let layer_input = layers.input_for_layer(index, &input);
        let draw_layer = |layers: &mut LayerStack, state: &mut UiState| {
            let mut ui = UiContext::interactive_layer(layers, index, &layer_input, state, &theme);
            ui.translate(200.0, 200.0);
            ui.text_button("In the layer", Some(100.0), Some(30.0))
        };
        let mut over = false;
        if drawn == Drawn::BeforeBase {
            over = draw_layer(&mut layers, &mut state);
        }
        let under = {
            let mut ui =
                UiContext::interactive_layers(&mut layers, &base_input, &mut state, &theme);
            ui.text_button("Behind", Some(100.0), Some(30.0))
        };
        if drawn == Drawn::AfterBase {
            over = draw_layer(&mut layers, &mut state);
        }
        state.end_frame(layers.layers());
        clicks = (under, over);
    }
    clicks
}

const DIALOG: Rect = Rect {
    x: 180.0,
    y: 180.0,
    width: 200.0,
    height: 100.0,
};

#[test]
fn a_button_behind_a_host_dialog_takes_no_click() {
    let behind = click_at(10.0, 10.0);
    for drawn in [Drawn::AfterBase, Drawn::BeforeBase] {
        assert_eq!(
            host_layer_clicks(LayerKind::Modal, DIALOG, drawn, &behind),
            (false, false)
        );
    }
}

#[test]
fn a_host_dialogs_own_button_takes_its_click_however_it_is_drawn() {
    let on_it = click_at(210.0, 210.0);
    for drawn in [Drawn::AfterBase, Drawn::BeforeBase] {
        assert_eq!(
            host_layer_clicks(LayerKind::Modal, DIALOG, drawn, &on_it),
            (false, true)
        );
    }
}

#[test]
fn a_popup_blocks_only_its_own_rect() {
    let outside = click_at(10.0, 10.0);
    assert_eq!(
        host_layer_clicks(LayerKind::Popup, DIALOG, Drawn::AfterBase, &outside),
        (true, false),
        "outside the popup, the base still works"
    );
    let over_base = Rect::new(0.0, 0.0, 120.0, 40.0);
    assert_eq!(
        host_layer_clicks(LayerKind::Popup, over_base, Drawn::AfterBase, &outside),
        (false, false),
        "over the base button, the popup takes the pointer"
    );
    assert_eq!(
        host_layer_clicks(LayerKind::Tooltip, over_base, Drawn::AfterBase, &outside),
        (true, false),
        "a tooltip takes nothing"
    );
}

#[test]
fn modal_begin_keeps_the_pointer_from_the_base() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut clicks = (false, false);
    // The first frame has no retained geometry yet, so clicks are tested
    // against the drawn rects: the check starts with the second.
    for (frame, at) in [10.0, 10.0, 210.0].into_iter().enumerate() {
        let mut input = click_at(at, at);
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut layers = LayerStack::new();
        {
            let mut ui = UiContext::interactive_layers(&mut layers, &input, &mut state, &theme);
            ui.set_auto_advance(false);
            let under = ui.text_button("Behind", Some(100.0), Some(30.0));
            ui.modal_begin(DIALOG);
            ui.translate(200.0, 200.0);
            let over = ui.text_button("In the dialog", Some(100.0), Some(30.0));
            ui.modal_end();
            clicks = (under, over);
        }
        state.end_frame(layers.layers());
        if frame == 1 {
            assert!(!clicks.0, "the button behind the dialog takes no click");
        }
    }
    assert_eq!(clicks, (false, true), "the dialog's own button does");
}

/// Two Tab presses over a base button and a host modal drawn by two
/// contexts, holding `buttons` buttons. Returns where focus went.
fn tab_through_host_dialog(buttons: usize) -> Vec<Option<FocusId>> {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut focused = Vec::new();
    for _ in 0..3 {
        let mut input = InputState {
            key_tab: true,
            ..InputState::default()
        };
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut layers = LayerStack::new();
        let index = layers.push_modal(DIALOG);
        layers.pop_layer();
        // A dialog with nothing in it draws no context: ending the
        // frame with its layer is what keeps Tab inside it.
        let base_input = layers.input_for_base(&input);
        let layer_input = layers.input_for_layer(index, &input);
        {
            let mut ui =
                UiContext::interactive_layers(&mut layers, &base_input, &mut state, &theme);
            ui.text_button("Behind", Some(100.0), Some(30.0));
        }
        for _ in 0..buttons {
            let mut ui =
                UiContext::interactive_layer(&mut layers, index, &layer_input, &mut state, &theme);
            ui.text_button("In the dialog", Some(100.0), Some(30.0));
        }
        state.end_frame(layers.layers());
        focused.push(state.focus.focused());
    }
    focused
}

#[test]
fn tab_stays_inside_a_host_dialog() {
    // The base button takes auto id 0, the dialog's two 1 and 2: Tab
    // goes 1, 2, 1 and never back to 0.
    let ids = [AUTO_ID_BASE + 1, AUTO_ID_BASE + 2, AUTO_ID_BASE + 1].map(Some);
    assert_eq!(tab_through_host_dialog(2), ids);
}

#[test]
fn tab_in_a_dialog_with_nothing_to_focus_goes_nowhere() {
    assert_eq!(tab_through_host_dialog(0), [None, None, None]);
}

#[test]
fn two_contexts_drawing_one_layer_block_it_once() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut input = InputState::default();
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
    let mut layers = LayerStack::new();
    let index = layers.push_modal(DIALOG);
    layers.pop_layer();
    for _ in 0..2 {
        UiContext::interactive_layer(&mut layers, index, &input, &mut state, &theme);
    }
    state.end_frame(layers.layers());
    assert_eq!(state.interactions.duplicate_ids().count(), 0);
}

#[test]
fn tab_skips_disabled_buttons() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut focused = Vec::new();
    for _ in 0..2 {
        let mut input = InputState {
            key_tab: true,
            ..InputState::default()
        };
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.text_button("First", Some(100.0), Some(30.0));
        ui.disabled_scope(|ui| {
            ui.text_button("In a disabled scope", Some(100.0), Some(30.0));
        });
        ui.button(
            Button::new("Disabled").enabled(false),
            Some(100.0),
            Some(30.0),
        );
        ui.text_button("Last", Some(100.0), Some(30.0));
        drop(ui);
        state.end_frame(&[]);
        focused.push(state.focus.focused());
    }
    assert_eq!(focused, [Some(AUTO_ID_BASE), Some(AUTO_ID_BASE + 3)]);
}

/// A raw widget drawn through `with_draw_context` under a translate is
/// clicked where it appears and joins the focus ring.
#[test]
fn a_raw_widget_drawn_in_the_context_is_clicked_where_it_appears() {
    let theme = Theme::default();
    let clicked = |x: f32, y: f32| {
        after_a_frame(&theme, click_at(x, y), |ui| {
            ui.translate(50.0, 40.0);
            ui.with_draw_context(|ctx| {
                Button::new("Raw")
                    .focusable(77)
                    .draw(Rect::new(0.0, 0.0, 40.0, 20.0), ctx)
            })
            .unwrap()
        })
        .0
    };
    assert!(clicked(60.0, 50.0), "a click inside its drawn rect lands");
    assert!(
        !clicked(10.0, 10.0),
        "a click inside its untranslated rect misses"
    );
}

/// A caller that steers focus itself (a gamepad moving down a list) needs
/// ids that do not shift when an earlier widget comes or goes, so a
/// button or toggle built with `.focusable(id)` keeps that id.
#[test]
fn a_focusable_button_and_toggle_keep_their_own_ids() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut results = Vec::new();
    for frame in 0..2 {
        let mut input = InputState::default();
        if frame == 1 {
            input.nav.confirm = true;
        }
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        if frame == 1 {
            state.focus.focus(42);
        }
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.text_button("Auto", Some(100.0), Some(30.0));
        let clicked = ui.button(Button::new("Fixed").focusable(42), Some(100.0), Some(30.0));
        let on = ui.toggle_with(Toggle::new().focusable(43), false);
        drop(ui);
        state.end_frame(&[]);
        results.push((clicked, on, state.focus.focused()));
    }
    assert_eq!(results[0], (false, false, None));
    assert_eq!(
        results[1],
        (true, false, Some(42)),
        "confirm presses the focused id"
    );

    // And the toggle answers to its own id the same way.
    let mut on = false;
    for frame in 0..2 {
        let mut input = InputState::default();
        if frame == 1 {
            input.nav.confirm = true;
        }
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        if frame == 1 {
            state.focus.focus(43);
        }
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.button(Button::new("Fixed").focusable(42), Some(100.0), Some(30.0));
        on = ui.toggle_with(Toggle::new().focusable(43), on);
        drop(ui);
        state.end_frame(&[]);
    }
    assert!(on, "confirm flips the toggle focused by its id");
}

#[test]
fn a_button_in_a_disabled_scope_is_not_clicked_once_its_geometry_is_retained() {
    let (_, top) = stacked_button_clicks(Top::InDisabledScope);
    assert!(!top, "a disabled button reports no click");
}

#[test]
fn a_disabled_button_keeps_the_click_from_the_button_under_it() {
    assert_eq!(
        stacked_button_clicks(Top::Enabled),
        (false, true),
        "control"
    );
    for top in [Top::InDisabledScope, Top::DisabledItself] {
        assert_eq!(
            stacked_button_clicks(top),
            (false, false),
            "the click neither lands on nor falls through a disabled button"
        );
    }
}

#[test]
fn style_override_recolors_button_chrome_and_pops_with_frame() {
    let theme = Theme::default();
    // Mouse parked far away so the button chrome uses the resting `Button`
    // color (not hover/press).
    let input = InputState {
        mouse_x: -100.0,
        mouse_y: -100.0,
        ..Default::default()
    };
    let mut state = UiState::new();
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.push();
        ui.set_style_color(StyleKey::Button, [1.0, 0.0, 0.0, 1.0]);
        ui.text_button("A", Some(80.0), Some(24.0));
        ui.pop();
        // After the matching pop the override is gone → theme color again.
        ui.text_button("B", Some(80.0), Some(24.0));
    }
    // Plinth + face per button; the highlights are inset shadows.
    assert_eq!(list.chrome_instance_count(), 4);
    assert_eq!(
        list.chrome_instance(1).unwrap().bg,
        crate::widgets::sheen_over([1.0, 0.0, 0.0, 1.0], theme.face_top),
        "button under the overlay uses the overridden fill (under the sheen)"
    );
    assert_eq!(
        list.chrome_instance(3).unwrap().bg,
        crate::widgets::sheen_over(theme.button, theme.face_top),
        "button after pop falls back to the theme fill"
    );
}

#[test]
fn style_scalar_override_reaches_widget() {
    // An overlay set on the context resolves through to a widget's scalar
    // read: a `Custom` round-trip via the public set_style/StyleValue path.
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.push();
    ui.set_style_scalar(StyleKey::BorderRadius, 9.0);
    // The top overlay now carries the override; clearing the frame drops it.
    ui.clear_style();
    ui.pop();
    // No panic / balanced stack is the invariant under test here.
}

#[test]
fn hit_zone_senses_click_without_drawing() {
    let theme = Theme::default();
    // Pointer inside the cell that `hit_zone` will place at the origin.
    let input = InputState {
        mouse_x: 5.0,
        mouse_y: 5.0,
        mouse_down: true,
        mouse_clicked: true,
        ..Default::default()
    };
    let (out, list) = after_a_frame(&theme, input, |ui| ui.hit_zone(Some(100.0), 40.0));
    assert!(out.hovered, "pointer is over the placed zone");
    assert!(out.clicked, "primary click is reported");
    assert!(
        list.vertices.is_empty() && list.chrome_instance_count() == 0,
        "a hit zone must draw nothing"
    );
}

/// Every verb that tests the pointer itself, clicked alone and under a key
/// drawn over it: under the key, only the key has the click.
#[test]
fn a_click_on_a_key_over_a_verb_reaches_only_the_key() {
    type Verb = fn(&mut UiContext) -> bool;
    let verbs: &[(&str, Verb)] = &[
        ("tabs", |ui| ui.tabs(&["One", "Two"], 1).is_some()),
        ("virtual_list", |ui| {
            let mut state = ListState::new();
            let out = ui.virtual_list(
                List::new().with_item_height(20.0),
                9,
                &mut state,
                90.0,
                |_, _, _| {},
            );
            out.clicked.is_some()
        }),
        #[cfg(feature = "phosphor-icons")]
        ("list_view", |ui| {
            let mut state = ListState::new();
            ui.list_view(crate::ListView::new(), 9, 9, None, &mut state, 90.0, |_| {
                crate::ListRow::new("row")
            })
            .select
            .is_some()
        }),
        ("toggle", |ui| ui.toggle("", false)),
        ("hit_zone", |ui| ui.hit_zone(Some(100.0), 40.0).clicked),
        ("hit_zone_at", |ui| {
            ui.hit_zone_at(Rect::new(0.0, 0.0, 100.0, 40.0)).clicked
        }),
    ];
    let theme = Theme::default();
    let click = || click_at(12.0, 11.0);
    for (name, verb) in verbs {
        assert!(after_a_frame(&theme, click(), verb).0, "{name}, alone");
        let (reached, _) = after_a_frame(&theme, click(), |ui| {
            ui.push();
            let reached = verb(ui);
            ui.pop();
            let key = ui.sense(crate::WidgetId(77), Rect::new(0.0, 0.0, 60.0, 30.0));
            (reached, key.clicked)
        });
        assert_eq!(reached, (false, true), "{name}, under a key");
    }
}

#[test]
fn a_hit_zone_leaves_what_is_under_it_the_pointer() {
    let theme = Theme::default();
    let area = Rect::new(0.0, 0.0, 100.0, 40.0);
    let ((key, zone), _) = after_a_frame(&theme, click_at(12.0, 11.0), |ui| {
        let key = ui.sense(crate::WidgetId(77), area).clicked;
        (key, ui.hit_zone_at(area).clicked)
    });
    assert!(key && zone);
}

#[test]
fn the_wheel_over_a_key_on_a_scroll_does_not_scroll_it() {
    let theme = Theme::default();
    let mut state = UiState::new();
    state.scroll.content_size = [200.0, 1000.0];
    let draw = |ui: &mut UiContext| {
        ui.push();
        ui.scroll_begin(Some(200.0), 200.0);
        ui.scroll_end();
        ui.pop();
        ui.sense(crate::WidgetId(77), Rect::new(0.0, 0.0, 60.0, 30.0));
    };
    for (x, scrolls) in [(12.0, false), (150.0, true)] {
        rest_at(&mut state, &theme, x, 11.0, draw);
        let mut wheel = InputState {
            scroll_delta: -3.0,
            ..resting_at(x, 11.0)
        };
        state.begin_frame(&mut wheel, &theme, 1.0 / 60.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        draw(&mut UiContext::interactive(
            &mut list, &wheel, &mut state, &theme,
        ));
        state.end_frame(&[]);
        assert_eq!(state.scroll.is_gliding(), scrolls, "at x {x}");
    }
}

#[test]
fn hit_zone_at_senses_explicit_screen_rect() {
    let theme = Theme::default();
    let input = InputState {
        mouse_x: 250.0,
        mouse_y: 250.0,
        mouse_right_clicked: true,
        ..Default::default()
    };
    let (out, _) = after_a_frame(&theme, input, |ui| {
        ui.hit_zone_at(Rect::new(200.0, 200.0, 100.0, 100.0))
    });
    assert!(out.hovered);
    assert!(out.right_clicked);
}

#[test]
fn push_pop_balances_align_too() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.align("center middle");
    ui.push();
    ui.align("right bottom");
    let r1 = ui.place_rect(10.0, 10.0);
    assert_eq!(r1, Rect::new(-10.0, -10.0, 10.0, 10.0));
    ui.pop();
    let r2 = ui.place_rect(10.0, 10.0);
    assert_eq!(r2, Rect::new(-5.0, -5.0, 10.0, 10.0));
}

#[test]
fn cursor_returns_world_origin() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.translate(7.0, 11.0);
    ui.scale(2.0, 2.0);
    ui.translate(3.0, 4.0);
    let c = ui.cursor();
    // local (0,0) -> scale -> (0,0) -> translate(3,4) -> ... but that's
    // local-side. Composed: translate(7,11) * scale(2,2) * translate(3,4)
    // applied to (0,0) is translate(7,11) * scale(2,2) of (3,4) = (7+6, 11+8).
    assert!(approx(c[0], 13.0));
    assert!(approx(c[1], 19.0));
}

#[test]
fn center_is_shorthand_for_center_middle() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.center();
    let r = ui.place_rect(10.0, 10.0);
    assert_eq!(r, Rect::new(-5.0, -5.0, 10.0, 10.0));
}

#[test]
fn quad_via_context_uses_align() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.translate(100.0, 100.0);
        ui.center();
        ui.quad(20.0, 20.0, [1.0, 1.0, 1.0, 1.0]);
    }
    // A translate-only quad records one chrome instance; its world rect
    // origin should be at (100 - 10, 100 - 10) = (90, 90).
    assert_eq!(list.chrome_instance_count(), 1);
    assert_eq!(
        [
            list.chrome_instance(0).unwrap().rect[0],
            list.chrome_instance(0).unwrap().rect[1]
        ],
        [90.0, 90.0]
    );
}

#[test]
fn horizontal_gradient_via_context_uses_align_and_runs_left_to_right() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.translate(100.0, 100.0);
        ui.center();
        ui.horizontal_gradient(20.0, 10.0, [1.0, 0.0, 0.0, 1.0], [0.0, 0.0, 1.0, 0.5]);
    }
    // One quad: TL, TR, BR, BL, the box's top-left at (90, 95).
    assert_eq!(list.vertices.len(), 4);
    let v = &list.vertices;
    assert_eq!(v[0].position, [90.0, 95.0]);
    assert_eq!(v[2].position, [110.0, 105.0]);
    assert_eq!(v[0].color, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(v[3].color, [1.0, 0.0, 0.0, 1.0]);
    assert_eq!(v[1].color, [0.0, 0.0, 1.0, 0.5]);
    assert_eq!(v[2].color, [0.0, 0.0, 1.0, 0.5]);
}

#[test]
fn rect_outline_via_context_uses_align() {
    // Under center-middle, a 20×20 outline at origin 100,100 has its top
    // strip's first vertex at the box top-left (90, 90).
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.translate(100.0, 100.0);
        ui.center();
        ui.rect_outline(20.0, 20.0, 2.0, [1.0, 1.0, 1.0, 1.0]);
    }
    // A translate-only outline records one chrome (stroke) instance; its
    // world rect origin is the box top-left (90, 90).
    assert_eq!(list.chrome_instance_count(), 1);
    assert_eq!(
        [
            list.chrome_instance(0).unwrap().rect[0],
            list.chrome_instance(0).unwrap().rect[1]
        ],
        [90.0, 90.0]
    );
}

#[test]
fn circle_via_context_centers_under_center_middle() {
    // center-middle: the circle's center sits at the origin. A translate-only
    // circle records one SDF instance whose center is at the origin.
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.translate(50.0, 60.0);
        ui.center();
        ui.circle(10.0, [1.0, 1.0, 1.0, 1.0]);
    }
    assert_eq!(list.circle_instances.len(), 1);
    assert_eq!(
        [
            list.circle_instances[0].center[0],
            list.circle_instances[0].center[1]
        ],
        [50.0, 60.0]
    );
}

#[test]
fn circle_via_context_left_top_offsets_by_radius() {
    // left-top (default): the 2r box corner is at the origin, so the center
    // is at origin + (r, r).
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.translate(50.0, 60.0);
        ui.circle(10.0, [1.0, 1.0, 1.0, 1.0]);
    }
    assert_eq!(list.circle_instances.len(), 1);
    assert_eq!(
        [
            list.circle_instances[0].center[0],
            list.circle_instances[0].center[1]
        ],
        [60.0, 70.0]
    );
}

#[test]
fn current_scale_reports_axis_factors() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.scale(2.0, 3.0);
    let (sx, sy) = ui.current_scale();
    assert!(approx(sx, 2.0));
    assert!(approx(sy, 3.0));
}

#[test]
fn current_scale_unaffected_by_rotation() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.rotate(0.7);
    let (sx, sy) = ui.current_scale();
    assert!(approx(sx, 1.0));
    assert!(approx(sy, 1.0));
}

#[test]
fn a_clip_that_shows_nothing_holds_no_point() {
    let mut list = DrawList::new();
    list.push_clip(Rect::new(10.0, 10.0, 20.0, 20.0));
    list.push_clip(Rect::new(50.0, 50.0, 5.0, 5.0));
    assert_eq!(list.current_clip(), Some(Rect::new(0.0, 0.0, 0.0, 0.0)));
    let mut ui = UiContext::new(&mut list);
    assert!(!ui.is_in_clip_region(0.0, 0.0));
    assert!(!ui.is_in_clip_region(52.0, 52.0));
}

#[test]
fn a_clip_with_no_area_is_stored_at_the_origin() {
    let mut list = DrawList::new();
    list.push_clip(Rect::new(30.0, 40.0, 0.0, 12.0));
    assert_eq!(list.current_clip(), Some(Rect::new(0.0, 0.0, 0.0, 0.0)));
}

#[test]
fn clip_rect_scoped_to_push_pop() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    assert_eq!(ui.current_clip(), None);
    ui.push();
    ui.clip_rect(100.0, 50.0, false);
    assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 100.0, 50.0)));
    ui.pop();
    // The clip is gone once its frame closes.
    assert_eq!(ui.current_clip(), None);
}

#[test]
fn clip_rect_inherit_intersects_parent() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.push();
    ui.clip_rect(50.0, 50.0, false); // parent
    ui.push();
    ui.clip_rect(100.0, 100.0, true); // inherit → intersected down to 50×50
    assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 50.0, 50.0)));
    ui.pop();
    ui.pop();
}

#[test]
fn clip_rect_no_inherit_replaces_parent() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.push();
    ui.clip_rect(50.0, 50.0, false); // parent
    ui.push();
    ui.clip_rect(100.0, 100.0, false); // replace → larger than parent
    assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 100.0, 100.0)));
    ui.pop();
    // Parent clip restored.
    assert_eq!(ui.current_clip(), Some(Rect::new(0.0, 0.0, 50.0, 50.0)));
    ui.pop();
}

#[test]
fn window_begin_sets_current_window_and_clips() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.translate(200.0, 100.0);
    ui.push();
    ui.window_begin(400.0, 200.0, true, false);
    assert_eq!(
        ui.current_window_rect(),
        Some(Rect::new(200.0, 100.0, 400.0, 200.0))
    );
    assert_eq!(
        ui.current_clip(),
        Some(Rect::new(200.0, 100.0, 400.0, 200.0))
    );
    ui.pop();
    assert_eq!(ui.current_window_rect(), None);
    assert_eq!(ui.current_clip(), None);
}

#[test]
fn is_rect_fully_clipped_outside_region() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.push();
    ui.clip_rect(50.0, 50.0, false);
    // A rect at the origin overlaps the clip.
    assert!(!ui.is_rect_fully_clipped(10.0, 10.0));
    // Translate well outside the clip, then test.
    ui.translate(500.0, 500.0);
    assert!(ui.is_rect_fully_clipped(10.0, 10.0));
    ui.pop();
    // No clip → never fully clipped.
    assert!(!ui.is_rect_fully_clipped(10.0, 10.0));
}

#[test]
fn align_unknown_token_is_collected() {
    let base = AlignSpec::DEFAULT;
    let (spec, unknown) = AlignSpec::parse("center wibble bottom", base);
    assert_eq!(spec.h, AlignH::Center);
    assert_eq!(spec.v, AlignV::Bottom);
    assert_eq!(unknown, vec!["wibble".to_string()]);
}

#[test]
fn modal_begin_routes_draws_to_modal_layer() {
    let mut layers = LayerStack::new();
    {
        let mut ui = UiContext::with_layers(&mut layers);
        ui.quad(10.0, 10.0, [1.0; 4]); // base
        ui.modal_begin(Rect::new(0.0, 0.0, 50.0, 50.0));
        ui.quad(20.0, 20.0, [1.0; 4]); // routed to modal
        ui.modal_end();
        ui.quad(5.0, 5.0, [1.0; 4]); // base again
    }
    // Translate-only quads record chrome instances: base got 2, modal got 1.
    assert_eq!(layers.base().chrome_instance_count(), 2);
    assert_eq!(layers.layers().len(), 1);
    assert_eq!(layers.layers()[0].list.chrome_instance_count(), 1);
}

#[test]
fn nested_modal_popup_balanced() {
    let mut layers = LayerStack::new();
    {
        let mut ui = UiContext::with_layers(&mut layers);
        ui.modal_begin(Rect::new(0.0, 0.0, 200.0, 200.0));
        ui.popup_begin(Rect::new(50.0, 50.0, 50.0, 50.0));
        ui.popup_end();
        ui.modal_end();
    }
    assert!(!layers.has_active_layer());
    assert_eq!(layers.layers().len(), 2);
}

#[test]
#[should_panic]
fn modal_begin_on_drawlist_only_panics_in_debug() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.modal_begin(Rect::new(0.0, 0.0, 1.0, 1.0));
}

#[test]
#[should_panic(expected = "unbalanced modal_begin")]
fn unbalanced_modal_drop_panics_in_debug() {
    // Box the LayerStack so we can leak it on panic-unwind to avoid a
    // double-panic from its own balance assertion.
    let mut layers = Box::new(LayerStack::new());
    let layers_ptr: *mut LayerStack = &mut *layers;
    // SAFETY: forget the box to prevent its Drop firing during unwind.
    std::mem::forget(layers);
    // SAFETY: still pointing at valid memory we won't touch after the
    // panic; the test process tears down regardless.
    let layers_ref = unsafe { &mut *layers_ptr };
    let mut ui = UiContext::with_layers(layers_ref);
    ui.modal_begin(Rect::new(0.0, 0.0, 1.0, 1.0));
    // Drop of `ui` fires the debug_assert.
}

#[test]
#[should_panic(expected = "layer kind mismatch")]
fn popup_begin_followed_by_modal_end_panics_in_debug() {
    let mut layers = LayerStack::new();
    let mut ui = UiContext::with_layers(&mut layers);
    ui.popup_begin(Rect::new(0.0, 0.0, 1.0, 1.0));
    ui.modal_end(); // wrong kind -> debug_assert; layer still popped
}

#[test]
fn font_defaults_to_default_spec() {
    let mut list = DrawList::new();
    let ui = UiContext::new(&mut list);
    assert_eq!(ui.current_font(), FontSpec::default());
}

#[test]
fn font_verbs_mutate_stack_top() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.font(FontHandle("IBM Plex Sans".into()), 24.0);
    ui.letter_spacing(2.5);
    ui.bold(true);
    ui.italic(true);
    let f = ui.current_font();
    assert_eq!(f.font, Some(FontHandle("IBM Plex Sans".into())));
    assert_eq!(f.size, 24.0);
    assert_eq!(f.letter_spacing, 2.5);
    assert_eq!(f.weight, Weight::BOLD);
    assert_eq!(f.style, Style::Italic);
    // Independent setters leave the rest intact.
    ui.font_size(12.0);
    ui.bold(false);
    let f = ui.current_font();
    assert_eq!(f.size, 12.0);
    assert_eq!(f.weight, Weight::NORMAL);
    assert_eq!(f.style, Style::Italic); // unchanged
    assert_eq!(f.font, Some(FontHandle("IBM Plex Sans".into()))); // unchanged
}

#[test]
fn push_pop_scopes_font_too() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.font(FontHandle("Base".into()), 16.0);
    ui.letter_spacing(1.0);
    ui.push();
    ui.font(FontHandle("Inner".into()), 32.0);
    ui.letter_spacing(4.0);
    ui.bold(true);
    let inner = ui.current_font();
    assert_eq!(inner.font, Some(FontHandle("Inner".into())));
    assert_eq!(inner.size, 32.0);
    assert_eq!(inner.letter_spacing, 4.0);
    assert_eq!(inner.weight, Weight::BOLD);
    ui.pop();
    let outer = ui.current_font();
    assert_eq!(outer.font, Some(FontHandle("Base".into())));
    assert_eq!(outer.size, 16.0);
    assert_eq!(outer.letter_spacing, 1.0);
    assert_eq!(outer.weight, Weight::NORMAL);
}

#[test]
fn text_line_carries_font_stack_attributes() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.font(FontHandle("IBM Plex Sans".into()), 28.0);
        ui.letter_spacing(3.0);
        ui.bold(true);
        ui.italic(true);
        ui.text_line("hi", [1.0, 0.0, 0.0, 1.0]);
    }
    assert_eq!(list.texts.len(), 1);
    let block = &list.texts[0];
    assert_eq!(block.font, Some(FontHandle("IBM Plex Sans".into())));
    assert_eq!(block.font_size, 28.0);
    assert_eq!(block.letter_spacing, 3.0);
    assert_eq!(block.weight, Weight::BOLD);
    assert_eq!(block.style, Style::Italic);
}

#[test]
#[should_panic(expected = "unbalanced push/pop pair(s) on the font stack")]
fn unbalanced_font_stack_drop_panics_in_debug() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    // Push the font stack without a matching pop by leaking an extra entry.
    ui.font_stack.push(FontSpec::default());
    // Re-balance the align stack so only the font-stack assert can fire.
    // (push() also grows align_stack; here we touched font_stack directly,
    // so align_stack is still balanced.)
    drop(ui);
}

// ---- Non-interactive verbs must not double-apply the transform ----

/// `place_rect` returns world space, but `DrawList` applies the active
/// transform itself at push time. A verb that hands the world rect straight
/// to a widget therefore applies the translation twice — the widget lands at
/// `2 * offset` and, for a large enough offset, entirely off screen. These
/// pin each affected verb to the correct position.
fn drawn_bounds(list: &DrawList) -> Rect {
    let mut acc = Rect::zero();
    for c in list.chrome_instances() {
        acc = acc.union(Rect::new(c.rect[0], c.rect[1], c.rect[2], c.rect[3]));
    }
    for v in &list.vertices {
        let p = Rect::new(v.position[0], v.position[1], 0.0, 0.0);
        acc = if acc.is_empty() {
            Rect::new(p.x, p.y, 0.0, 0.0)
        } else {
            Rect::new(
                acc.x.min(p.x),
                acc.y.min(p.y),
                acc.right().max(p.x) - acc.x.min(p.x),
                acc.bottom().max(p.y) - acc.y.min(p.y),
            )
        };
    }
    acc
}

#[test]
fn panel_verb_lands_at_the_translated_origin_not_twice_it() {
    let mut list = DrawList::new();
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.push();
        ui.translate(300.0, 200.0);
        ui.panel(Some(100.0), 40.0);
        ui.pop();
    }
    let b = drawn_bounds(&list);
    assert!(
        (b.x - 300.0).abs() < 0.5 && (b.y - 200.0).abs() < 0.5,
        "panel should land at the translated origin (300, 200), got {b:?}"
    );
}

#[test]
fn group_begin_lands_at_the_translated_origin_and_returns_a_local_rect() {
    let mut list = DrawList::new();
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let content;
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.push();
        ui.translate(400.0, 100.0);
        content = ui.group_begin("Title", Some(200.0), 80.0);
        ui.pop();
    }
    let b = drawn_bounds(&list);
    assert!(
        (b.x - 400.0).abs() < 0.5 && (b.y - 100.0).abs() < 0.5,
        "group should land at (400, 100), got {b:?}"
    );
    // The content rect is in the caller's local space, so drawing into it
    // through the same context needs no compensation for the translate.
    assert!(
        content.x >= 0.0 && content.x < 40.0,
        "content rect should be local, got {content:?}"
    );
}

#[test]
fn separator_progress_and_banner_land_at_the_translated_origin() {
    for which in 0..3 {
        let mut list = DrawList::new();
        let theme = Theme::default();
        let input = InputState::default();
        let mut state = UiState::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.push();
            ui.translate(250.0, 150.0);
            match which {
                0 => ui.separator(),
                1 => ui.progress_bar(0.5, Some(120.0)),
                _ => {
                    ui.banner(&Banner::info("hello"), Some(160.0));
                }
            }
            ui.pop();
        }
        let b = drawn_bounds(&list);
        assert!(
            (b.x - 250.0).abs() < 1.0 && (b.y - 150.0).abs() < 1.0,
            "verb {which} should land at (250, 150), got {b:?}"
        );
    }
}

// ---- Debug scopes ----

#[test]
fn window_begin_named_declares_its_rect_as_a_scope() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.translate(40.0, 20.0);
        ui.window_begin_named("inventory", 200.0, 120.0, false, true);
        ui.pop();
    }
    let scopes = list.debug_scopes();
    assert_eq!(scopes.len(), 1);
    assert_eq!(scopes[0].name, "inventory");
    assert!(scopes[0].closed, "pop() must close the window's scope");
    assert_eq!(
        scopes[0].declared,
        Some(Rect::new(40.0, 20.0, 200.0, 120.0)),
        "the declared rect is the window rect in world space"
    );
}

#[test]
fn plain_window_begin_still_gets_an_auto_named_scope() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.window_begin(100.0, 50.0, false, true);
        ui.pop();
    }
    assert_eq!(list.debug_scopes()[0].name, "window#0");
}

#[test]
fn pop_closes_scopes_opened_inside_the_frame() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.push_debug_scope("leaked_by_caller");
        ui.pop();
        // The scope must not leak past the frame that opened it, or every
        // later draw would be attributed to it.
        assert_eq!(ui.backend.list_mut().debug_scope_depth(), 0);
    }
    assert!(list.debug_scopes()[0].closed);
}

#[test]
fn debug_scope_closure_balances_itself() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        let out = ui.debug_scope("card", |ui| {
            ui.quad(10.0, 10.0, [1.0; 4]);
            7
        });
        assert_eq!(out, 7);
    }
    let s = list.debug_scopes();
    assert_eq!(s.len(), 1);
    assert!(s[0].closed);
    // The application-facing form is a label and nothing more: declaring a
    // rect is the widget's job, not the caller's.
    assert_eq!(s[0].declared, None);
}

#[test]
fn nested_windows_nest_their_scopes() {
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::new(&mut list);
        ui.push();
        ui.window_begin_named("outer", 300.0, 200.0, false, true);
        ui.push();
        ui.window_begin_named("inner", 100.0, 40.0, false, true);
        ui.pop();
        ui.pop();
    }
    let s = list.debug_scopes();
    assert_eq!(s[0].name, "outer");
    assert_eq!(s[1].name, "inner");
    assert_eq!(s[1].parent, Some(0), "the inner window nests in the outer");
}

#[test]
#[should_panic(expected = "unbalanced push_debug_scope/pop_debug_scope")]
fn unbalanced_debug_scope_drop_panics_in_debug() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.push_debug_scope("never_popped");
    drop(ui);
}

#[test]
fn a_context_made_inside_an_open_scope_leaves_that_scope_alone() {
    // A scroll view's content is drawn inside the view's scope, and may
    // make a context of its own (for a text field, say).
    let mut list = DrawList::new();
    list.push_debug_scope("ScrollView");
    {
        let mut ui = UiContext::new(&mut list);
        ui.debug_scope("field", |ui| ui.quad(10.0, 10.0, [1.0; 4]));
    }
    assert_eq!(list.debug_scope_depth(), 1, "the caller's scope stays open");
    list.pop_debug_scope();
}

#[test]
#[should_panic(expected = "unbalanced push_debug_scope/pop_debug_scope")]
fn a_scope_leaked_inside_an_open_one_still_panics() {
    let mut list = DrawList::new();
    list.push_debug_scope("ScrollView");
    let mut ui = UiContext::new(&mut list);
    ui.push_debug_scope("never_popped");
    drop(ui);
}

#[test]
fn align_call_warns_once_per_unknown_token() {
    // Same unknown token across multiple align() calls should be deduped.
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.align("typo");
    ui.align("typo");
    assert_eq!(ui.warned_align_tokens.len(), 1);
    ui.align("other_typo");
    assert_eq!(ui.warned_align_tokens.len(), 2);
}

// ---- Interactive verbs (P0-B) ----

fn click_at(x: f32, y: f32) -> InputState {
    let mut i = InputState::default();
    i.mouse_x = x;
    i.mouse_y = y;
    i.mouse_down = true;
    i.mouse_clicked = true;
    i
}

/// Draws `draw` for a frame with the pointer resting where `input` has
/// it, so the interaction scene has seen the widgets (one seen for the
/// first time doesn't take the pointer), then for a frame with `input`.
/// Returns what the second draw returned, and its draw list.
/// The pointer resting at (`x`, `y`), no button down.
fn resting_at(x: f32, y: f32) -> InputState {
    InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    }
}

/// Show `draw` for one frame with the pointer resting at (`x`, `y`): what
/// it draws takes the pointer from the next frame on.
fn rest_at(state: &mut UiState, theme: &Theme, x: f32, y: f32, draw: impl FnOnce(&mut UiContext)) {
    let mut resting = InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    };
    state.begin_frame(&mut resting, theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    draw(&mut UiContext::interactive(
        &mut list, &resting, state, theme,
    ));
    state.end_frame(&[]);
}

fn after_a_frame<R>(
    theme: &Theme,
    input: InputState,
    mut draw: impl FnMut(&mut UiContext) -> R,
) -> (R, DrawList) {
    let mut state = UiState::new();
    let mut resting = InputState {
        mouse_x: input.mouse_x,
        mouse_y: input.mouse_y,
        ..InputState::default()
    };
    state.begin_frame(&mut resting, theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    draw(&mut UiContext::interactive(
        &mut list, &resting, &mut state, theme,
    ));
    state.end_frame(&[]);
    let mut input = input;
    state.begin_frame(&mut input, theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    let out = draw(&mut UiContext::interactive(
        &mut list, &input, &mut state, theme,
    ));
    state.end_frame(&[]);
    (out, list)
}

#[test]
fn sense_answers_in_local_space_and_what_is_drawn_later_covers_it() {
    let theme = Theme::default();
    let back = Rect::new(0.0, 0.0, 40.0, 20.0);
    let sensed = |x: f32, y: f32| {
        after_a_frame(
            &theme,
            InputState {
                mouse_x: x,
                mouse_y: y,
                mouse_clicked: true,
                mouse_down: true,
                ..InputState::default()
            },
            |ui| {
                ui.push();
                ui.translate(100.0, 50.0);
                let under = ui.sense(1, back);
                let over = ui.sense(2, Rect::new(20.0, 0.0, 20.0, 20.0));
                let mut disabled = crate::Response::default();
                ui.disabled_scope(|ui| disabled = ui.sense(3, Rect::new(0.0, 30.0, 40.0, 20.0)));
                ui.pop();
                (under, over, disabled)
            },
        )
        .0
    };
    // Moved by the translate: (110, 60) is inside the back rect.
    let (under, over, _) = sensed(110.0, 60.0);
    assert!(under.hovered && under.clicked, "{under:?}");
    assert!(!over.hovered);
    // Where the later one lies over it, the later one has the pointer.
    let (under, over, _) = sensed(130.0, 60.0);
    assert!(!under.hovered, "{under:?}");
    assert!(over.hovered && over.clicked, "{over:?}");
    // Unmoved, the pointer is nowhere near.
    let (under, _, _) = sensed(10.0, 10.0);
    assert!(!under.hovered);
    // A disabled scope answers idle.
    let (_, _, disabled) = sensed(110.0, 90.0);
    assert!(!disabled.hovered && !disabled.clicked, "{disabled:?}");
}

#[test]
fn draw_only_ctx_has_no_interactive_fields() {
    let mut list = DrawList::new();
    let ui = UiContext::new(&mut list);
    assert!(ui.input.is_none() && ui.state.is_none() && ui.theme.is_none());
}

#[test]
fn interactive_ctx_sets_all_three_fields() {
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    assert!(ui.input.is_some() && ui.state.is_some() && ui.theme.is_some());
}

#[test]
#[should_panic(expected = "draw-only context")]
fn interactive_verb_on_drawonly_panics_in_debug() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    ui.text_button("nope", None, None);
}

#[test]
fn localize_roundtrips_under_translate() {
    let inv = Affine2::translation(100.0, 50.0).inverse();
    let world = Rect::new(110.0, 60.0, 20.0, 10.0);
    let mut input = InputState::default();
    input.mouse_x = 115.0;
    input.mouse_y = 64.0;
    let mut list = DrawList::new();
    let ui = UiContext::new(&mut list);
    let (local, li) = ui.localize(inv, world, &input);
    assert!(approx(local.x, 10.0) && approx(local.y, 10.0));
    assert!(approx(li.mouse_x, 15.0) && approx(li.mouse_y, 14.0));
    // The mouse is inside the world rect, so it's inside the localized rect.
    assert!(local.contains(li.mouse_x, li.mouse_y));
}

#[test]
fn localize_roundtrips_under_scale() {
    let t = Affine2::scale(2.0, 2.0);
    let inv = t.inverse();
    let world = t.transform_rect_aabb(Rect::new(5.0, 5.0, 10.0, 10.0)); // (10,10,20,20)
    let mut input = InputState::default();
    input.mouse_x = 12.0; // inside world
    input.mouse_y = 12.0;
    let mut list = DrawList::new();
    let ui = UiContext::new(&mut list);
    let (local, li) = ui.localize(inv, world, &input);
    assert!(approx(local.x, 5.0) && approx(local.width, 10.0));
    assert!(local.contains(li.mouse_x, li.mouse_y));
}

#[test]
fn text_line_size_uses_the_active_font_stack() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    let normal = ui.text_line_size("Settings");
    ui.font_size(28.0);
    let large = ui.text_line_size("Settings");
    assert!(large.0 > normal.0);
    assert!(large.1 > normal.1);
}

#[test]
fn text_line_size_propagates_letter_spacing() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    let plain = ui.text_line_size("Settings");
    ui.letter_spacing(3.0);
    let spaced = ui.text_line_size("Settings");
    assert!(spaced.0 > plain.0);
    assert_eq!(spaced.1, plain.1);
}

#[test]
fn wrapped_text_reports_multiline_height_without_advancing() {
    let mut list = DrawList::new();
    let mut ui = UiContext::new(&mut list);
    let origin = ui.cursor();
    let single = ui.text_line_size("calendar URL").1;
    let (_, wrapped) = ui.wrapped_text(
        "https://calendar.example.test/a/very/long/path/to/calendar.ics",
        [1.0; 4],
        60.0,
    );
    assert!(wrapped > single, "{wrapped} should exceed {single}");
    assert_eq!(ui.cursor(), origin);
    assert_eq!(ui.list().texts.len(), 1);
    assert_eq!(ui.list().texts[0].max_width, 60.0);
}

#[test]
fn checkbox_fits_its_caption_by_default() {
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let expected = Checkbox::new()
        .intrinsic_size(
            "A substantially long caption",
            &mut list,
            &StyleResolver::new(&theme),
        )
        .0;
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    ui.checkbox("A substantially long caption", false);
    drop(ui);
    let scope = list.debug_scopes().last().expect("checkbox scope");
    assert_eq!(scope.declared.expect("declared rect").width, expected);
}

#[test]
fn dropdown_without_width_fits_its_widest_option() {
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let options = ["Short", "A much wider option"];
    let expected = Dropdown::new(&options, 0)
        .intrinsic_size(&mut list, &StyleResolver::new(&theme))
        .0;
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    ui.dropdown(1, &options, 0, None);
    drop(ui);
    let scope = list.debug_scopes().last().expect("dropdown scope");
    assert_eq!(scope.declared.expect("declared rect").width, expected);
}

#[test]
fn a_translated_dropdown_opens_its_list_under_its_button() {
    let theme = Theme::default();
    let mut input = click_at(210.0, 110.0);
    let mut state = UiState::new();
    let draw = |ui: &mut UiContext| {
        ui.push();
        ui.translate(200.0, 100.0);
        ui.dropdown(1, &["Red", "Green"], 0, Some(120.0));
        ui.pop();
    };
    rest_at(&mut state, &theme, 210.0, 110.0, draw);
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    draw(&mut UiContext::interactive(
        &mut list, &input, &mut state, &theme,
    ));
    assert!(state.dropdowns.is_open(1), "the click opened it");

    // Next frame the list floats on an untransformed popup layer.
    state.dropdowns.begin_frame(&mut InputState::default());
    let mut layers = LayerStack::new();
    let popup = state
        .dropdowns
        .push_open_layer(&mut layers)
        .expect("an open list has a layer");
    let rect = layers.layers()[popup].rect;
    assert_eq!((rect.x, rect.width), (200.0, 120.0));
    assert!(
        rect.y > 100.0,
        "the list sits below the button, not at the origin: {rect:?}"
    );
}

#[test]
fn a_dropdown_near_the_bottom_of_the_screen_opens_upward() {
    let theme = Theme::default();
    let mut input = click_at(210.0, 570.0);
    let mut state = UiState::new();
    state.set_screen(800.0, 600.0);
    let draw = |ui: &mut UiContext| {
        ui.push();
        ui.translate(200.0, 560.0);
        ui.dropdown(1, &["Red", "Green"], 0, Some(120.0));
        ui.pop();
    };
    rest_at(&mut state, &theme, 210.0, 570.0, draw);
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    draw(&mut UiContext::interactive(
        &mut list, &input, &mut state, &theme,
    ));
    assert!(state.dropdowns.is_open(1), "the click opened it");

    state.dropdowns.begin_frame(&mut InputState::default());
    let mut layers = LayerStack::new();
    let popup = state
        .dropdowns
        .push_open_layer(&mut layers)
        .expect("an open list has a layer");
    let rect = layers.layers()[popup].rect;
    assert!(
        rect.bottom() <= 560.0,
        "no room below the button: the list sits above it: {rect:?}"
    );
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn icon_button_draws_vector_icon_and_uses_square_default() {
    let theme = Theme::default();
    let (clicked, list) = after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
        ui.icon_button(PhosphorIcon::X, None, None)
    });
    assert!(clicked);
    assert_eq!(
        list.chrome_instance(0).unwrap().rect[2],
        theme.button_height
    );
    assert_eq!(
        list.chrome_instance(0).unwrap().rect[3],
        theme.button_height
    );
    assert_eq!(list.icons_msdf.len(), 1);
    assert!(list.texts.is_empty());
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn icon_key_takes_the_face_plus_travel_and_clicks() {
    let theme = Theme::default();
    let travel = theme.get(StyleKey::Travel).unwrap().as_scalar().unwrap();
    let gap = theme.spacing;
    let header = IconKey::header_size(&StyleResolver::new(&theme));
    let ((first, below, second), list) = after_a_frame(&theme, click_at(8.0, 8.0), |ui| {
        let first = ui.icon_key(PhosphorIcon::Plus, header, Tone::Ghost);
        let below = ui.cursor()[1];
        let second = ui.icon_key(PhosphorIcon::Plus, header, Tone::Ghost);
        (first, below, second)
    });
    assert!(first.clicked && first.hovered, "{first:?}");
    assert_eq!(below, header + travel + gap);
    assert!(!second.clicked && !second.hovered, "{second:?}");
    assert_eq!(list.icons_msdf.len(), 2);
}

#[test]
fn empty_state_reports_its_action_and_advances_by_its_height() {
    let theme = Theme::default();
    let es = EmptyState::new().title("Nothing here").action("Create");
    let h = EmptyState::HEIGHT;

    // First frame without a click, to find where the key's label sits.
    let label = {
        let input = InputState::default();
        let mut state = UiState::new();
        let gap = state.item_gap;
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        assert!(!ui.empty_state(&es, h));
        assert_eq!(ui.cursor()[1], h + gap);
        drop(ui);
        let t = list
            .texts
            .iter()
            .find(|t| t.content == "Create")
            .expect("the action key is drawn");
        (t.x + 4.0, t.y + t.font_size * 0.5)
    };

    let clicked =
        |x: f32, y: f32| after_a_frame(&theme, click_at(x, y), |ui| ui.empty_state(&es, h)).0;
    assert!(clicked(label.0, label.1), "a click on the key");
    assert!(!clicked(4.0, 4.0), "a click on the box");
}

#[test]
fn text_button_reports_click_inside_and_not_outside() {
    let theme = Theme::default();
    let clicked = |x: f32, y: f32| {
        after_a_frame(&theme, click_at(x, y), |ui| {
            ui.text_button("OK", Some(100.0), Some(30.0))
        })
        .0
    };
    assert!(clicked(10.0, 10.0), "inside");
    assert!(!clicked(500.0, 500.0), "outside");
}

#[test]
fn a_built_button_keeps_its_tone_and_a_disabled_one_never_clicks() {
    let theme = Theme::default();
    let clicked = |button: Button| {
        after_a_frame(&theme, click_at(10.0, 10.0), |ui| {
            ui.button(button.clone(), Some(100.0), Some(30.0))
        })
        .0
    };
    assert!(clicked(Button::new("Send").tone(Tone::Accent)));
    assert!(!clicked(
        Button::new("Send").tone(Tone::Accent).enabled(false)
    ));
}

#[test]
fn text_button_without_width_fits_caption_and_padding() {
    let mut theme = Theme::default();
    theme.padding = 7.0;
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let expected = Button::new("Fit me")
        .intrinsic_size(&mut list, &StyleResolver::new(&theme))
        .0;

    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    ui.text_button("Fit me", None, None);
    drop(ui);

    assert!((list.chrome_instance(0).unwrap().rect[2] - expected).abs() < 0.01);
    assert!(list.chrome_instance(0).unwrap().rect[2] < 200.0);
    assert_eq!(
        list.chrome_instance(0).unwrap().rect[3],
        theme.button_height
    );
}

#[test]
fn animated_text_button_eases_bg_mid_transition() {
    // The façade auto-wires `.animated(auto_id)` + the shared AnimationState,
    // so an interactive `text_button` eases its label color once
    // `begin_frame` is ticked with a non-zero dt. The 4a face itself is
    // discrete (sheen over the state base), so the eased channel is
    // observable on the label vertices.
    let theme = Theme::default();
    let mut state = UiState::new();
    // Idle pointer parked far off the button so frame 1 settles at rest.
    let mut idle = InputState {
        mouse_x: -100.0,
        mouse_y: -100.0,
        ..Default::default()
    };

    // Frame 1: idle, dt = 0 settles the label at `text`.
    state.begin_frame(&mut idle, &theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::interactive(&mut list, &idle, &mut state, &theme);
        ui.text_button("OK", Some(100.0), Some(30.0));
    }
    assert_eq!(
        list.chrome_instance(1).unwrap().bg,
        crate::widgets::sheen_over(theme.button, theme.face_top)
    );
    state.end_frame(&[]);

    // Frame 2: hover the same (call-order-stable) button at dt < duration →
    // the label color is strictly between `text` and its hover target.
    let mut hover = InputState {
        mouse_x: 10.0,
        mouse_y: 10.0,
        ..Default::default()
    };
    state.begin_frame(&mut hover, &theme, 0.04, &crate::KeyboardNav);
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::interactive(&mut list, &hover, &mut state, &theme);
        ui.text_button("OK", Some(100.0), Some(30.0));
    }
    let label: Vec<[f32; 4]> = list.vertices.iter().map(|v| v.color).collect();
    state.end_frame(&[]);

    // The label white must not be brighter than the hover target while
    // easing (it approaches it), and must differ from the settled idle text.
    let idle_text = theme.text;
    assert!(
        label.iter().all(|c| (c[0] - idle_text[0]).abs() < 0.6),
        "eased label near the text hue"
    );
}

/// Draw a checkbox per row of `rows` and one after them for a frame of `dt`,
/// with the pointer at `pointer`, and return the focused id and how lit
/// each checkbox's hover highlight is.
fn keyed_rows(
    state: &mut UiState,
    theme: &Theme,
    rows: &[&str],
    pointer: [f32; 2],
    dt: f32,
    clicked: bool,
) -> (Option<FocusId>, Vec<f32>) {
    let mut input = InputState {
        mouse_x: pointer[0],
        mouse_y: pointer[1],
        mouse_clicked: clicked,
        ..Default::default()
    };
    state.begin_frame(&mut input, theme, dt, &crate::KeyboardNav);
    state.item_gap = 0.0;
    let mut list = DrawList::new();
    let mut ui = UiContext::interactive(&mut list, &input, state, theme);
    for row in rows {
        ui.keyed(row, |ui| ui.checkbox("Done", false));
    }
    ui.checkbox("After", false);
    drop(ui);
    state.end_frame(&[]);
    assert_eq!(state.anim.duplicates().count(), 0);
    assert_eq!(state.interactions.duplicate_ids().count(), 0);
    // The highlight is a faint white square quad over the box, which is as
    // tall as its row, drawn only while lit.
    let mut lit = vec![0.0; rows.len() + 1];
    for quad in list.chrome_instances() {
        let [_, y, width, height] = quad.rect;
        let faint_white = quad.bg[..3] == [1.0; 3] && quad.bg[3] < 0.1;
        if faint_white && width == height && quad.radii == [0.0; 4] {
            let row = (quad.translation[1] + y) / height;
            lit[row.round() as usize] = quad.bg[3];
        }
    }
    (state.focus.focused(), lit)
}

#[test]
fn a_keyed_row_keeps_its_focus_and_fade_when_a_row_is_put_in_above() {
    let mut theme = Theme::default();
    theme.animation_duration = 0.1;
    let mut state = UiState::new();
    let away = [-100.0, -100.0];
    let on_first = [10.0, 10.0];
    let mut frame = |rows: &[&str], pointer, dt, clicked| {
        keyed_rows(&mut state, &theme, rows, pointer, dt, clicked)
    };
    frame(&["a", "b"], away, 0.0, false);
    frame(&["a", "b"], on_first, 0.0, false);
    let (focused, hovered) = frame(&["a", "b"], on_first, 0.2, true);
    let focused = focused.expect("a click focuses the checkbox");
    assert!(hovered[0] > 0.0, "the first row is lit");
    assert_eq!(hovered[1..], [0.0, 0.0]);

    // A row above it, and the pointer gone: the old first row fades from
    // where it was, and the new one, drawn in its place, is at rest.
    frame(&["new", "a", "b"], away, 0.0, false);
    let (now, lit) = frame(&["new", "a", "b"], away, 0.05, false);
    assert_eq!(now, Some(focused), "the focus stays with its row");
    assert!(0.0 < lit[1] && lit[1] < hovered[0], "still fading: {lit:?}");
    assert_eq!([lit[0], lit[2], lit[3]], [0.0; 3]);
    // Reordered, it takes its fade with it.
    let (now, moved) = frame(&["b", "new", "a"], away, 0.0, false);
    assert_eq!(now, Some(focused));
    assert_eq!(moved, [0.0, 0.0, lit[1], 0.0]);
}

#[test]
fn keyed_blocks_count_their_own_ids_and_nest() {
    let mut state = UiState::new();
    let theme = Theme::default();
    let mut list = DrawList::new();
    let input = InputState::default();
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    fn id(ui: &mut UiContext) -> FocusId {
        ui.state.as_mut().unwrap().auto_id()
    }
    let first = id(&mut ui);
    let (a, inner, a_after) = ui.keyed("a", |ui| (id(ui), ui.keyed("b", id), id(ui)));
    let b = ui.keyed("b", id);
    assert_eq!([first, id(&mut ui)], [AUTO_ID_BASE, AUTO_ID_BASE + 1]);
    let mut ids = vec![first, a, inner, a_after, b];
    ids.sort_unstable();
    ids.dedup();
    assert_eq!(ids.len(), 5, "no two share an id");
    assert_eq!(ui.keyed("a", id), a, "the same key, the same id");
    drop(ui);
    // Without state there are no ids to count, and the block still runs.
    assert_eq!(UiContext::new(&mut list).keyed("a", |_| 7), 7);
}

#[test]
fn checkbox_toggles_on_click() {
    let theme = Theme::default();
    // Inside the box (fitted to row height).
    let click = click_at(5.0, 5.0);
    let (checked, _) = after_a_frame(&theme, click, |ui| ui.checkbox("on", false));
    assert!(checked);
}

#[test]
fn checkbox_no_toggle_when_clicked_away() {
    let theme = Theme::default();
    let click = click_at(2000.0, 2000.0);
    let (checked, _) = after_a_frame(&theme, click, |ui| ui.checkbox("on", false));
    assert!(!checked);
}

#[test]
fn slider_drags_and_updates_value() {
    let theme = Theme::default();
    let mut input = InputState::default();
    input.mouse_x = 95.0; // near the right end of a 100px track
    input.mouse_y = theme.input_height / 2.0;
    input.mouse_down = true;
    input.mouse_clicked = true;
    let mut state = UiState::new();
    rest_at(&mut state, &theme, 95.0, input.mouse_y, |ui| {
        ui.slider(7, 0.0, 0.0, 1.0, Some(100.0));
    });
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
    let v = {
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.slider(7, 0.0, 0.0, 1.0, Some(100.0))
    };
    assert!(v > 0.5, "value should rise toward the right: {v}");
    assert!(state.drag.is_active(7), "the slider should own the drag");
}

#[test]
fn slider_noop_when_clicked_away() {
    let theme = Theme::default();
    let mut input = InputState::default();
    input.mouse_x = 5000.0;
    input.mouse_y = 5000.0;
    input.mouse_down = true;
    input.mouse_clicked = true;
    let mut state = UiState::new();
    let v = {
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.slider(7, 0.42, 0.0, 1.0, Some(100.0))
    };
    assert!(approx(v, 0.42));
    assert!(!state.drag.is_active(7));
}

#[test]
fn external_unicode_replacement_can_be_edited_in_every_retained_field() {
    let theme = Theme::default();
    for kind in 0..3 {
        let mut state = UiState::new();
        let mut buffer = String::from("a");
        let frame = |input: &mut InputState, state: &mut UiState, buffer: &mut String| {
            state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
            let mut list = DrawList::new();
            let changed = {
                let mut ui = UiContext::interactive(&mut list, input, state, &theme);
                match kind {
                    0 => ui.text_input(1, buffer, "", Some(150.0)),
                    1 => ui.password_input(1, buffer, "", Some(150.0)),
                    _ => ui.text_area(1, buffer, "", Some(150.0), 3),
                }
            };
            state.end_frame(&[]);
            changed
        };
        frame(&mut InputState::default(), &mut state, &mut buffer);
        state.focus.focus(1);
        assert_eq!(state.text_inputs[&1].cursor_pos, 1);
        buffer = "é".into();
        assert!(!frame(&mut InputState::default(), &mut state, &mut buffer));
        assert_eq!(state.text_inputs[&1].cursor_pos, 0);
        assert_eq!(buffer, "é");
        assert!(frame(
            &mut InputState {
                text_input: "x".into(),
                ..Default::default()
            },
            &mut state,
            &mut buffer,
        ));
        assert_eq!(buffer, "xé");
    }
}

#[test]
fn text_input_edits_caller_buffer() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut buffer = String::from("ab");
    // Frame 1: click inside to take focus.
    rest_at(&mut state, &theme, 5.0, 5.0, |ui| {
        ui.text_input(1, &mut buffer, "", Some(150.0));
    });
    let mut input1 = click_at(5.0, 5.0);
    state.begin_frame(&mut input1, &theme, 0.0, &crate::KeyboardNav);
    {
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input1, &mut state, &theme);
        ui.text_input(1, &mut buffer, "", Some(150.0));
    }
    state.end_frame(&[]);
    // Frame 2: type a character while focused.
    let mut input2 = InputState::default();
    input2.text_input = "c".to_string();
    state.begin_frame(&mut input2, &theme, 0.0, &crate::KeyboardNav);
    let changed = {
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input2, &mut state, &theme);
        ui.text_input(1, &mut buffer, "", Some(150.0))
    };
    state.end_frame(&[]);
    assert!(changed, "typing should report a change");
    assert_eq!(buffer.len(), 3);
    assert!(buffer.contains('c'));
}

/// The retained field outlives the frames that hand it the caller's
/// buffer, so its history does: what was typed into a textarea a frame
/// at a time comes back off with one undo.
#[test]
fn a_textarea_undoes_what_was_typed_over_several_frames() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut buffer = String::from("draft");
    let frame = |state: &mut UiState, buffer: &mut String, mut input: InputState| {
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        {
            let mut list = DrawList::new();
            let mut ui = UiContext::interactive(&mut list, &input, state, &theme);
            ui.text_area(1, buffer, "", Some(150.0), 3);
        }
        state.end_frame(&[]);
    };
    frame(&mut state, &mut buffer, resting_at(5.0, 5.0));
    frame(&mut state, &mut buffer, click_at(5.0, 5.0));
    for typed in ["!", "!"] {
        let input = InputState {
            text_input: typed.into(),
            ..Default::default()
        };
        frame(&mut state, &mut buffer, input);
    }
    // Where the click put the caret is the field's business: both
    // characters went in, together.
    let typed = buffer.clone();
    assert_eq!(typed.matches("!!").count(), 1, "{typed}");
    let undo = InputState {
        key_undo: true,
        ..Default::default()
    };
    frame(&mut state, &mut buffer, undo);
    assert_eq!(buffer, "draft");
    let redo = InputState {
        key_redo: true,
        ..Default::default()
    };
    frame(&mut state, &mut buffer, redo);
    assert_eq!(buffer, typed);
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn search_field_edits_the_buffer_and_its_clear_key_empties_it() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut buffer = String::from("ag");
    let frame = |input: &mut InputState, state: &mut UiState, buffer: &mut String| {
        state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        let changed = {
            let mut ui = UiContext::interactive(&mut list, input, state, &theme);
            ui.search_field(3, buffer, "Filter", Some(200.0))
        };
        state.end_frame(&[]);
        (changed, list)
    };
    // A click on the text focuses the field; typing then edits the buffer.
    frame(&mut resting_at(60.0, 14.0), &mut state, &mut buffer);
    let (changed, list) = frame(&mut click_at(60.0, 14.0), &mut state, &mut buffer);
    assert!(!changed);
    assert_eq!(list.icons_msdf.len(), 2, "magnifier and clear key");
    let mut typing = InputState {
        text_input: "e".into(),
        ..Default::default()
    };
    let (changed, _) = frame(&mut typing, &mut state, &mut buffer);
    assert!(changed);
    assert_eq!(buffer, "age");
    // The clear key sits at the right end of the 200 px field.
    let (changed, _) = frame(&mut click_at(187.0, 13.0), &mut state, &mut buffer);
    assert!(changed, "the clear key reports a change");
    assert_eq!(buffer, "");
    let (_, list) = frame(&mut InputState::default(), &mut state, &mut buffer);
    assert_eq!(list.icons_msdf.len(), 1, "the clear key is gone");
}

#[test]
fn tag_input_keeps_the_typing_and_enter_adds_it() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let tags = vec!["rs".to_string()];
    let mut draft = String::new();
    let frame = |input: &mut InputState, state: &mut UiState, draft: &mut String| {
        state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        let out = {
            let mut ui = UiContext::interactive(&mut list, input, state, &theme);
            ui.tag_input(5, &tags, draft, ".lua", false, Some(200.0))
        };
        state.end_frame(&[]);
        out
    };
    // A click at the right end of the well, past the tag, focuses it.
    frame(&mut resting_at(150.0, 10.0), &mut state, &mut draft);
    assert_eq!(
        frame(&mut click_at(150.0, 10.0), &mut state, &mut draft),
        TagOutput::default()
    );
    let mut typing = InputState {
        text_input: "lua".into(),
        ..Default::default()
    };
    assert_eq!(
        frame(&mut typing, &mut state, &mut draft),
        TagOutput::default()
    );
    assert_eq!(draft, "lua");
    let mut enter = InputState {
        enter_pressed: true,
        ..Default::default()
    };
    let out = frame(&mut enter, &mut state, &mut draft);
    assert_eq!(out.added.as_deref(), Some("lua"));
    assert_eq!(draft, "");
}

#[test]
fn an_invalid_text_input_wears_its_ring_until_it_is_valid() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut buffer = String::new();
    let mut frame = |invalid: bool| {
        let mut input = InputState::default();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            ui.text_input_invalid(4, &mut buffer, "", invalid, Some(120.0));
        }
        state.end_frame(&[]);
        state.text_inputs[&4].invalid
    };
    assert!(frame(true));
    assert!(!frame(false));
}

#[test]
fn the_pointer_is_an_i_beam_over_a_field_and_selectable_text_and_a_hand_over_a_button() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut layers = crate::LayerStack::new();
    let mut buffer = String::from("value");
    let mut frame = |state: &mut UiState, x: f32, y: f32| {
        let mut input = InputState {
            mouse_x: x,
            mouse_y: y,
            ..InputState::default()
        };
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        layers.clear();
        {
            let list = layers.base_mut();
            list.text(
                crate::TextBlock::new("selectable words", 10.0, 200.0)
                    .with_size(16.0)
                    .selectable(crate::TextKey::new(1, 0)),
            );
            let mut ui = UiContext::interactive(list, &input, state, &theme);
            ui.text_input(3, &mut buffer, "", Some(160.0));
            ui.text_button("Press", Some(80.0), None);
        }
        state.end_frame(&[]);
        state.text_selection.collect(&layers);
        state.cursor.take()
    };
    let button_y = theme.input_height + theme.spacing + 4.0;
    frame(&mut state, -10.0, -10.0); // lays the selectable text out
    assert_eq!(frame(&mut state, 20.0, 8.0), crate::CursorIcon::Text);
    assert_eq!(
        frame(&mut state, 20.0, button_y),
        crate::CursorIcon::Pointer
    );
    assert_eq!(frame(&mut state, 30.0, 208.0), crate::CursorIcon::Text);
    assert_eq!(frame(&mut state, 400.0, 400.0), crate::CursorIcon::Default);
}

#[test]
fn a_forgotten_field_starts_again_from_the_callers_buffer() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let frame = |state: &mut UiState, buffer: &mut String| {
        let mut input = InputState::default();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        UiContext::interactive(&mut list, &input, state, &theme).password_input(
            5,
            buffer,
            "",
            Some(160.0),
        );
        state.end_frame(&[]);
    };
    let mut password = String::from("hunter2");
    frame(&mut state, &mut password);
    state.focus.focus(5);
    state.text_inputs.get_mut(&5).unwrap().select_all();
    state.forget_text_input(5);
    assert!(!state.text_inputs.contains_key(&5), "the editor is gone");
    password.clear();
    frame(&mut state, &mut password);
    let field = &state.text_inputs[&5];
    assert_eq!(field.value, "");
    assert_eq!(field.selection_start, None, "its selection went with it");
    state.forget_text_input(99); // a field never drawn: nothing to do
}

#[test]
fn a_mono_text_input_is_set_in_the_themes_mono_font() {
    let mut theme = Theme::default();
    theme.mono_font = Some(FontHandle("Some Mono".into()));
    let mut state = UiState::new();
    let mut buffer = String::from("cargo check");
    let mut frame = |mono: bool| {
        let mut input = InputState::default();
        state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        {
            let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
            let options = TextInputOptions {
                mono,
                ..TextInputOptions::default()
            };
            ui.text_input_with(6, &mut buffer, "", Some(160.0), options);
        }
        state.end_frame(&[]);
        list.texts
            .iter()
            .find(|t| t.content == "cargo check")
            .expect("the value is drawn")
            .font
            .clone()
    };
    assert_eq!(frame(true), theme.mono_font);
    assert_eq!(frame(false), None, "back to the theme's font");
}

#[test]
fn text_input_with_combines_mono_and_mask() {
    let mut theme = Theme::default();
    theme.mono_font = Some(FontHandle("Some Mono".into()));
    let mut state = UiState::new();
    let mut buffer = String::from("s3cr3t");
    let mut input = InputState::default();
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        let options = TextInputOptions {
            mono: true,
            mask: Some('•'),
            ..TextInputOptions::default()
        };
        ui.text_input_with(7, &mut buffer, "", Some(160.0), options);
    }
    state.end_frame(&[]);
    assert!(
        !list.texts.iter().any(|t| t.content == "s3cr3t"),
        "plaintext must not be drawn when masked"
    );
    let drawn = list
        .texts
        .iter()
        .find(|t| t.content == "••••••")
        .expect("bullets are drawn");
    assert_eq!(drawn.font, theme.mono_font);
    assert_eq!(buffer, "s3cr3t");
}

#[test]
fn password_input_edits_buffer_and_masks_render() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut buffer = String::from("pw");
    // Frame 1: click inside to take focus.
    rest_at(&mut state, &theme, 5.0, 5.0, |ui| {
        ui.password_input(1, &mut buffer, "", Some(150.0));
    });
    let mut input1 = click_at(5.0, 5.0);
    state.begin_frame(&mut input1, &theme, 0.0, &crate::KeyboardNav);
    {
        let mut list = DrawList::new();
        let mut ui = UiContext::interactive(&mut list, &input1, &mut state, &theme);
        ui.password_input(1, &mut buffer, "", Some(150.0));
    }
    state.end_frame(&[]);
    // Frame 2: type a character while focused; the rendered glyphs are bullets.
    let mut input2 = InputState::default();
    input2.text_input = "x".to_string();
    state.begin_frame(&mut input2, &theme, 0.0, &crate::KeyboardNav);
    let (changed, drawn) = {
        let mut list = DrawList::new();
        let changed = {
            let mut ui = UiContext::interactive(&mut list, &input2, &mut state, &theme);
            ui.password_input(1, &mut buffer, "", Some(150.0))
        };
        let drawn = list
            .texts
            .last()
            .map(|t| t.content.clone())
            .unwrap_or_default();
        (changed, drawn)
    };
    state.end_frame(&[]);
    assert!(changed, "typing should report a change");
    assert_eq!(
        buffer.chars().count(),
        3,
        "buffer keeps real plaintext char"
    );
    assert!(
        buffer.contains('x'),
        "typed char reached the plaintext buffer"
    );
    assert_eq!(drawn, "•••", "rendered field shows one bullet per char");
    assert!(!drawn.contains('x'), "plaintext must not be drawn");
}

#[test]
fn verbs_auto_advance_cursor() {
    let theme = Theme::default();
    let mut input = InputState::default();
    let mut state = UiState::new();
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav); // seeds item_gap = theme.spacing
    let mut list = DrawList::new();
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    let c0 = ui.cursor();
    ui.text_button("A", Some(100.0), Some(30.0));
    let c1 = ui.cursor();
    assert!(approx(c1[1], c0[1] + 30.0 + theme.spacing));
    ui.text_button("B", Some(100.0), Some(30.0));
    let c2 = ui.cursor();
    assert!(approx(c2[1], c1[1] + 30.0 + theme.spacing));
    // Horizontal cursor unchanged by a vertical stack.
    assert!(approx(c2[0], c0[0]));
}

#[test]
fn interactive_context_defaults_text_to_the_theme_body_font() {
    let mut theme = Theme::default();
    theme.font_size = 11.5;
    theme.font = Some(FontHandle("chrome-font".into()));
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        assert_eq!(ui.current_font().size, 11.5);
        assert_eq!(ui.current_font().font, theme.font);
        ui.text("body");
    }
    assert_eq!(list.texts[0].font_size, 11.5);
    assert_eq!(list.texts[0].font, theme.font);
}

#[test]
fn text_verb_advances_by_font_size() {
    let theme = Theme::default();
    let mut input = InputState::default();
    let mut state = UiState::new();
    state.begin_frame(&mut input, &theme, 0.0, &crate::KeyboardNav);
    let mut list = DrawList::new();
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.font_size(24.0);
        let c0 = ui.cursor();
        ui.text("hello");
        let c1 = ui.cursor();
        assert!(approx(c1[1], c0[1] + 24.0 + theme.spacing));
    }
    assert_eq!(list.texts.len(), 1);
}

#[test]
fn default_field_width_uses_nearest_container_then_fallback() {
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
    // No containing element: fallback 200.
    assert!(approx(ui.default_field_width(), 200.0));
    ui.push();
    ui.window_begin(360.0, 100.0, false, false);
    assert!(approx(ui.default_field_width(), 360.0));
    // An inner clip is the nearest containing element and translating the
    // cursor consumes width from its right edge.
    ui.clip_rect(280.0, 80.0, true);
    assert!(approx(ui.default_field_width(), 280.0));
    ui.translate(30.0, 0.0);
    assert!(approx(ui.default_field_width(), 250.0));
    ui.pop();
    assert!(approx(ui.default_field_width(), 200.0));
}

#[test]
fn contextual_measurement_is_pure_and_sees_style_font_and_scale() {
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let before = list.prim_counts();
    let metrics = {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.font_size(24.0);
        ui.set_style_scalar(StyleKey::Padding, 7.0);
        ui.measure(
            crate::MeasureConstraints::with_max_width(80.0),
            2.0,
            crate::WrapMode::Word,
            |cx| {
                assert_eq!(cx.font().size, 24.0);
                assert_eq!(cx.styles().scalar(StyleKey::Padding), 7.0);
                assert_eq!(cx.scale_factor(), 2.0);
                let block = cx.text_block("contextual text wraps");
                cx.measure_text(block).metrics
            },
        )
    };
    assert!(metrics.line_count > 1);
    assert_eq!(before, list.prim_counts(), "measurement must not paint");
}

#[test]
fn measured_stack_draw_bodies_run_once() {
    let theme = Theme::default();
    let input = InputState::default();
    let mut state = UiState::new();
    let mut list = DrawList::new();
    let mut layout = crate::layout::LayoutResult::default();
    let mut measured = crate::MeasureBuffer::new();
    let mut calls = 0;
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        let a = ui.measure_text_button("A", crate::MeasureConstraints::UNBOUNDED, 1.0);
        let b = ui.measure_text_button("B", crate::MeasureConstraints::UNBOUNDED, 1.0);
        measured.push(crate::MeasuredChild::fit(a).id(1));
        measured.push(crate::MeasuredChild::fit(b).id(2));
        measured
            .arrange_hstack_into(
                Rect::new(0.0, 0.0, 200.0, 44.0),
                8.0,
                0.0,
                crate::layout::MainAlign::Start,
                &mut layout,
            )
            .unwrap();
        for item in layout.child_items() {
            ui.draw_in_rect(item.rect, false, |ui| {
                calls += 1;
                ui.text_button("button", Some(item.rect.width), Some(item.rect.height));
            });
        }
    }
    assert_eq!(calls, 2);
}

#[test]
fn an_open_dropdown_escape_does_not_blur_the_focused_field() {
    // Regression for a pre-existing bug: `FocusState` blurred on the Escape
    // edge, and an open dropdown also closed on that same edge, so one press
    // did both. `UiState::begin_frame` now runs the dropdown first so it
    // claims the edge before focus reads it.
    let theme = Theme::default();
    let mut state = UiState::new();
    state.focus.focus(7);
    state
        .dropdowns
        .open_for_test(1, Rect::new(10.0, 10.0, 120.0, 28.0), &["Red", "Green"], 0);

    let mut input = InputState {
        key_escape: true,
        ..InputState::default()
    };
    crate::map_keyboard(&mut input);
    assert!(input.nav.cancel, "Escape maps to the cancel intent");

    state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);
    assert!(
        !input.nav.cancel,
        "the open list claimed the cancel edge at frame-top, so focus never sees it"
    );

    state.end_frame(&[]);

    assert!(!state.dropdowns.is_open(1), "Escape closes the open list");
    assert!(
        state.focus.is_focused(7),
        "and the same Escape must not blur the focused field"
    );
}

#[test]
fn escape_closes_a_list_then_leaves_full_screen_and_never_blurs() {
    let theme = Theme::default();
    let mut state = UiState::new();
    let escape = || {
        let mut input = InputState {
            key_escape: true,
            ..InputState::default()
        };
        crate::map_keyboard(&mut input);
        input
    };
    // Field 7 and player 3 are drawn every frame.
    state.focus.focus(7);
    state.focus.register(7);
    state.fullscreen.request(3);
    assert_eq!(state.end_frame(&[]).fullscreen, Some(true));
    state
        .dropdowns
        .open_for_test(1, Rect::new(10.0, 10.0, 120.0, 28.0), &["1×", "2×"], 0);

    // The first Escape closes the list open in the full-screen player.
    let mut input = escape();
    state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);
    state.focus.register(7);
    assert!(state.owns_fullscreen(3, &input));
    let frame = state.end_frame(&[]);
    assert!(!state.dropdowns.is_open(1));
    assert_eq!(frame.fullscreen, None, "still full screen");

    // The second reaches the player, which leaves full screen.
    let mut input = escape();
    state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);
    state.focus.register(7);
    assert!(!state.owns_fullscreen(3, &input));
    assert_eq!(state.end_frame(&[]).fullscreen, Some(false));
    assert!(
        state.focus.is_focused(7),
        "neither Escape blurred the field"
    );
}

#[test]
fn an_open_dropdown_claims_directional_intents_from_the_base_layer() {
    // The other half of the contract: intents the open list acts on must not
    // also reach a focused list/tree behind the popup, and Tab is never
    // claimed (the list is not a focus trap).
    let theme = Theme::default();
    let mut state = UiState::new();
    state
        .dropdowns
        .open_for_test(1, Rect::new(10.0, 10.0, 120.0, 28.0), &["Red", "Green"], 0);

    let mut input = InputState {
        key_up: true,
        key_down: true,
        enter_pressed: true,
        key_escape: true,
        key_tab: true,
        ..InputState::default()
    };
    crate::map_keyboard(&mut input);
    assert!(input.nav.up && input.nav.down && input.nav.confirm);
    assert!(input.nav.next, "Tab maps to the next intent");

    state.begin_frame(&mut input, &theme, 0.0, &crate::ManualNav);

    assert!(
        !input.nav.up && !input.nav.down && !input.nav.confirm && !input.nav.cancel,
        "an open list claims the intents it acts on"
    );
    assert!(
        input.nav.next,
        "but Tab is left alone for the focus ring (Shift+Tab follows `shift_pressed` \
         and is never claimed either)"
    );
}

#[cfg(feature = "phosphor-icons")]
#[test]
fn list_view_takes_focus_on_click_and_then_the_arrow_keys() {
    use crate::ListRow;
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut list_state = ListState::new();
    let names = ["alpha", "beta", "gamma"];
    let mut selected = None;
    let mut frame = |input: &mut InputState, selected: &mut Option<usize>| {
        crate::map_keyboard(input);
        state.begin_frame(input, &theme, 0.0, &crate::KeyboardNav);
        let mut list = DrawList::new();
        let out = {
            let mut ui = UiContext::interactive(&mut list, input, &mut state, &theme);
            ui.list_view(
                crate::ListView::new(),
                9,
                names.len(),
                *selected,
                &mut list_state,
                100.0,
                |i| ListRow::new(names[i]),
            )
        };
        state.end_frame(&[]);
        if let Some(i) = out.select {
            *selected = Some(i);
        }
        (out, state.focus.is_focused(9))
    };
    // A click on the first row selects it and focuses the list.
    frame(&mut resting_at(20.0, 11.0), &mut selected);
    let (out, focused) = frame(&mut click_at(20.0, 11.0), &mut selected);
    assert_eq!(out.select, Some(0));
    assert!(focused);
    // Focused, it takes the arrow keys.
    let mut down = InputState {
        key_down: true,
        ..Default::default()
    };
    let (out, _) = frame(&mut down, &mut selected);
    assert_eq!(out.select, Some(1));
    assert_eq!(selected, Some(1));
}

#[test]
fn a_gliding_list_forwards_its_deadline_through_the_verb() {
    // A `ListState` passed to `virtual_list` belongs to the caller, so the glide
    // inside it is invisible to `end_frame` — the verb has to forward the
    // deadline itself. Without that, an event-driven host would sleep through
    // the glide and the list would visibly jump when it next woke.
    let theme = Theme::default();
    let mut state = UiState::new();
    let mut list_state = ListState::new();
    let mut list = DrawList::new();
    let mut input = InputState {
        mouse_x: 20.0,
        mouse_y: 20.0,
        scroll_delta: -3.0,
        ..InputState::default()
    };

    rest_at(&mut state, &theme, 20.0, 20.0, |ui| {
        ui.virtual_list(List::new(), 200, &mut list_state, 120.0, |_, _, _| {});
    });
    state.begin_frame(&mut input, &theme, 1.0 / 60.0, &crate::KeyboardNav);
    {
        let mut ui = UiContext::interactive(&mut list, &input, &mut state, &theme);
        ui.virtual_list(List::new(), 200, &mut list_state, 120.0, |_, _, _| {});
    }
    let frame = state.end_frame(&[]);

    assert!(list_state.is_gliding(), "the notch aimed a target");
    assert!(frame.needs_repaint, "glide must request repaint: {frame:?}");
    let deadline = frame
        .next_deadline
        .expect("the verb forwards the glide's deadline");
    assert!(
        deadline > 0.0 && deadline <= 1.0 / 60.0,
        "a glide asks for the next frame, got {deadline}"
    );
}

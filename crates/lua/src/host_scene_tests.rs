//! Clicks in a Lua UI reach only the widget on top.

use super::*;
use wgpu_gameui::shared_font_system;

const NO_VIEW: [[f32; 4]; 4] = [[0.0; 4]; 4];

fn host(src: &str) -> UiHost {
    let module = ModuleSource {
        name: "main".into(),
        path: PathBuf::from("main.lua"),
        src: src.into(),
    };
    UiHost::from_modules(&[module], Theme::overlay(), shared_font_system(), |_, _| {
        Ok(())
    })
    .unwrap()
}

fn at(x: f32, y: f32) -> InputState {
    InputState {
        mouse_x: x,
        mouse_y: y,
        ..InputState::default()
    }
}

fn press(x: f32, y: f32) -> InputState {
    InputState {
        mouse_clicked: true,
        mouse_down: true,
        ..at(x, y)
    }
}

fn frame(host: &mut UiHost, input: &InputState) {
    let mut layers = LayerStack::with_font_system(shared_font_system());
    host.draw_with(
        &mut layers,
        (800.0, 600.0),
        1.0 / 60.0,
        input.clone(),
        NO_VIEW,
        [0.0; 3],
        |_| Ok(LuaValue::Nil),
    );
    assert_eq!(host.error_count, 0, "the script failed");
}

/// Whether the script's global `name` is truthy.
fn flag(host: &UiHost, name: &str) -> bool {
    match host.lua().globals().get::<LuaValue>(name).unwrap() {
        LuaValue::Nil => false,
        LuaValue::Boolean(on) => on,
        _ => true,
    }
}

/// Draw `body` once with the pointer at (20, 20), then press there.
fn pressed(body: &str) -> UiHost {
    let mut host = host(&format!("function draw()\n{body}\nend"));
    frame(&mut host, &at(20.0, 20.0));
    frame(&mut host, &press(20.0, 20.0));
    host
}

/// Each widget as an expression that is truthy when it took the press.
const WIDGETS: &[(&str, &str)] = &[
    ("UiBlankButton", "UiBlankButton(200, 60)"),
    ("UiImageButton", "UiImageButton('a.png', 200, 60)"),
    ("UiTextButton", "UiTextButton('Key', 200, 60)"),
    ("UiCheckbox", "UiCheckbox('Box', false, 200, 60)"),
    (
        "UiTreeRow",
        "UiTreeRow(1, { label = 'Row', leaf = true, width = 200, height = 60 }).clicked",
    ),
    ("UiTabs", "UiTabs({ 'One' }, 1, 200, 60).clicked"),
    ("UiHitZone", "UiHitZone(200, 60).clicked"),
    ("UiDragHandle", "UiDragHandle(5, 200, 60).started"),
    (
        "UiColorPicker",
        "UiColorPicker({ 0, 1, 1, 1 }, 9, 200, 60).dragging",
    ),
];

#[test]
fn a_widget_takes_a_press_on_it() {
    for (name, call) in WIDGETS {
        let host = pressed(&format!("UiPush() HIT = {call} UiPop()"));
        assert!(flag(&host, "HIT"), "{name}");
    }
}

#[test]
fn a_widget_under_a_key_leaves_the_press_to_it() {
    for (name, call) in WIDGETS {
        let host = pressed(&format!(
            "UiPush() UNDER = {call} UiPop() UiPush() OVER = UiBlankButton(200, 60) UiPop()"
        ));
        assert!(!flag(&host, "UNDER"), "{name} was clicked through");
        assert!(flag(&host, "OVER"), "{name} took the key's press");
    }
}

#[test]
fn a_widget_keeps_the_press_from_the_key_under_it() {
    for (name, call) in WIDGETS {
        let host = pressed(&format!(
            "UiPush() UNDER = UiBlankButton(200, 60) UiPop() UiPush() OVER = {call} UiPop()"
        ));
        assert!(!flag(&host, "UNDER"), "clicked through {name}");
        assert!(flag(&host, "OVER"), "{name}");
    }
}

#[test]
fn a_window_keeps_the_press_from_the_key_under_it() {
    let host = pressed(
        "UiPush() UNDER = UiBlankButton(200, 60) UiPop()
         UiMovableWindow(7, 'Win', 0, 0, 300, 200)",
    );
    assert!(!flag(&host, "UNDER"));
}

#[test]
fn a_row_stays_hovered_over_its_own_key_and_not_under_a_window() {
    let row = "ROW = UiIsMouseInRect(200, 60) KEY = UiBlankButton(100, 40)";
    let host = pressed(row);
    assert!(flag(&host, "ROW") && flag(&host, "KEY"));
    let host = pressed(&format!("{row} UiMovableWindow(7, 'Win', 0, 0, 300, 200)"));
    assert!(!flag(&host, "ROW") && !flag(&host, "KEY"));
}

#[test]
fn a_key_with_input_disabled_is_drawn_and_leaves_the_press_to_what_is_under_it() {
    let mut host = pressed(
        "UiPush() UNDER = UiBlankButton(200, 60) UiPop()
         UiPush() UiDisableInput() OVER = UiTextButton('Off', 200, 60) UiPop()",
    );
    assert!(flag(&host, "UNDER"));
    assert!(!flag(&host, "OVER"));
    let mut layers = LayerStack::with_font_system(shared_font_system());
    host.draw_with(
        &mut layers,
        (800.0, 600.0),
        0.0,
        at(20.0, 20.0),
        NO_VIEW,
        [0.0; 3],
        |_| Ok(LuaValue::Nil),
    );
    assert!(layers.base().texts.iter().any(|text| text.content == "Off"));
}

#[test]
fn a_scroll_area_under_a_window_does_not_scroll_and_its_rows_take_presses_without_one() {
    let area = "local _, y = UiBeginScroll('list', 200, 60, 200, 600) SCROLLED = y > 0
                ROW = UiBlankButton(150, 600) UiEndScroll()";
    let wheel = InputState {
        scroll_delta: -3.0,
        frame_dt: 1.0,
        ..press(20.0, 20.0)
    };
    for (over, open) in [
        ("", true),
        ("UiMovableWindow(7, 'Win', 0, 0, 300, 200)", false),
    ] {
        let mut host = host(&format!(
            "function draw() UiPush() {area} UiPop() {over} end"
        ));
        frame(&mut host, &at(20.0, 20.0));
        frame(&mut host, &wheel);
        assert_eq!(flag(&host, "ROW"), open, "{over}");
        for _ in 0..5 {
            frame(&mut host, &at(400.0, 400.0));
        }
        assert_eq!(flag(&host, "SCROLLED"), open, "{over}");
    }
}

#[test]
fn a_modal_keeps_the_press_from_everything_below_it() {
    let host = pressed(
        "UiPush() UNDER = UiBlankButton(200, 60) UiPop()
         UiModalBegin() UiPush() UiTranslate(300, 300) UiBlankButton(20, 20) UiPop() UiModalEnd()",
    );
    assert!(!flag(&host, "UNDER"));
}

/// Run `body` in a virtual context over `layers`, offscreen with `handle` or
/// on the screen for `None`.
fn run_virtual(
    host: &mut UiHost,
    layers: &mut LayerStack,
    input: &InputState,
    handle: Option<u32>,
    body: &str,
) {
    let lua = host.lua().clone();
    let mut image = ImageState::new();
    host.run_in_virtual_context(
        layers,
        (800.0, 600.0),
        (1600.0, 1200.0),
        input.clone(),
        NO_VIEW,
        [0.0; 3],
        None,
        handle.unwrap_or(0),
        handle.map(|_| &mut image),
        false,
        || lua.load(body).exec().unwrap(),
    );
}

/// One frame of the host's script with `body` drawn over it.
fn frame_with_mod(host: &mut UiHost, input: &InputState, body: &str) {
    let mut layers = LayerStack::with_font_system(shared_font_system());
    host.begin_cursor_frame();
    host.set_defer_focus_end(true);
    host.draw_with(
        &mut layers,
        (800.0, 600.0),
        1.0 / 60.0,
        input.clone(),
        NO_VIEW,
        [0.0; 3],
        |_| Ok(LuaValue::Nil),
    );
    run_virtual(host, &mut layers, input, None, body);
    host.end_focus_frame(&layers);
}

#[test]
fn a_virtual_context_covers_the_script_drawn_before_it() {
    let mut host = host("function draw() UNDER = UiBlankButton(200, 60) end");
    // 400 virtual pixels are 200 on screen.
    let body = "OVER = UiTextButton('Mod', 400, 120)";
    frame_with_mod(&mut host, &at(20.0, 20.0), body);
    frame_with_mod(&mut host, &press(20.0, 20.0), body);
    assert!(!flag(&host, "UNDER"));
    assert!(flag(&host, "OVER"));
    frame_with_mod(&mut host, &at(20.0, 20.0), "");
    frame_with_mod(&mut host, &press(20.0, 20.0), "");
    assert!(flag(&host, "UNDER"));
}

#[test]
fn the_modal_that_wins_takes_the_press_also_under_another() {
    let mut host = host("function draw() UNDER = UiBlankButton(200, 60) end");
    // The first modal wins; the second, drawn above it, isn't forced.
    let body = "UiPush() UiModalBegin() FIRST = UiBlankButton(400, 120) UiModalEnd() UiPop()
                UiPush() UiModalBegin() SECOND = UiBlankButton(400, 120) UiModalEnd() UiPop()";
    for input in [at(20.0, 20.0), at(20.0, 20.0), press(20.0, 20.0)] {
        frame_with_mod(&mut host, &input, body);
    }
    assert!(flag(&host, "FIRST"));
    assert!(!flag(&host, "SECOND"));
    assert!(!flag(&host, "UNDER"));
    bindings::reset_modal_arbiter_for_test();
}

#[test]
fn each_offscreen_screen_has_its_own_scene_until_it_is_no_longer_drawn() {
    let mut host = host("function draw() end");
    let draw = |host: &mut UiHost, handle, input: &InputState, body: &str| {
        let mut layers = LayerStack::with_font_system(shared_font_system());
        run_virtual(host, &mut layers, input, Some(handle), body);
    };
    let both = "UNDER = UiBlankButton(400, 120) OVER = UiBlankButton(400, 120)";
    let one = "ONLY = UiBlankButton(400, 120)";
    draw(&mut host, 1, &at(20.0, 20.0), both);
    draw(&mut host, 2, &at(20.0, 20.0), one);
    draw(&mut host, 1, &press(20.0, 20.0), both);
    draw(&mut host, 2, &press(20.0, 20.0), one);
    assert!(!flag(&host, "UNDER"));
    assert!(flag(&host, "OVER") && flag(&host, "ONLY"));

    assert_eq!(host.screen_scenes.len(), 2);
    for _ in 0..=SCREEN_SCENE_FRAMES {
        host.begin_cursor_frame();
    }
    assert!(host.screen_scenes.is_empty());
}

#[test]
fn an_error_inside_a_scroll_area_leaves_the_widgets_after_it_working() {
    let mut host = host("function draw() end");
    let draw = |host: &mut UiHost, input: &InputState| {
        let lua = host.lua().clone();
        let mut layers = LayerStack::with_font_system(shared_font_system());
        let mut image = ImageState::new();
        host.run_in_virtual_context(
            &mut layers,
            (800.0, 600.0),
            (800.0, 600.0),
            input.clone(),
            NO_VIEW,
            [0.0; 3],
            None,
            3,
            Some(&mut image),
            false,
            || {
                let checkpoint = bindings::push_ui_checkpoint();
                let failed = lua
                    .load("UiTranslate(0, 300) UiBeginScroll('s', 100, 50, 100, 500) error('x')")
                    .exec();
                assert!(failed.is_err());
                bindings::restore_ui_checkpoint(checkpoint);
                lua.load("AT = { UiGetCursorPos() } KEY = UiBlankButton(200, 60)")
                    .exec()
                    .unwrap();
            },
        );
    };
    draw(&mut host, &at(20.0, 20.0));
    draw(&mut host, &press(20.0, 20.0));
    assert!(flag(&host, "KEY"));
    let at: Vec<f32> = host.lua().globals().get("AT").unwrap();
    assert_eq!(at, [0.0, 0.0]);
}

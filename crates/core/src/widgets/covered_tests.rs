//! What is drawn over a widget on its own layer takes the pointer from it:
//! one click reaches one widget. Each case here draws a widget, clicks it
//! alone (it reacts), then clicks it under something else (it must act as if
//! the pointer were nowhere near).

use super::*;
use crate::layout::Rect;
use crate::{CursorState, Hsva, InputState, InteractionScene, Theme, WidgetId};

const COVER: WidgetId = WidgetId(0xC0);
const ID: u64 = 7;

/// Draws one widget, whose state it owns, and says what the widget reported.
type Draw = Box<dyn FnMut(&mut DrawContext, &mut DragCapture) -> String>;

struct Case {
    name: &'static str,
    /// Where to click it.
    at: [f32; 2],
    /// The widget, new.
    new: fn() -> Draw,
}

#[derive(Clone, Copy, PartialEq)]
enum Over {
    Nothing,
    /// A key drawn after the widget, over the pointer.
    Key,
}

fn input(at: [f32; 2]) -> InputState {
    InputState {
        mouse_x: at[0],
        mouse_y: at[1],
        ..InputState::default()
    }
}

/// Rest on `at`, press and let go there. What the widget said in the press
/// and release frames, with who holds the drag, the focus and the cursor; and
/// whether the key over it was clicked.
fn click(new: fn() -> Draw, at: [f32; 2], over: Over) -> (Vec<String>, bool) {
    let press = InputState {
        mouse_down: true,
        mouse_clicked: true,
        ..input(at)
    };
    let release = InputState {
        mouse_released: true,
        ..input(at)
    };
    run(new, [input(at), press, release], over)
}

/// What the widget says with the pointer resting at `at` and nothing pressed.
fn rest(new: fn() -> Draw, at: [f32; 2]) -> Vec<String> {
    run(new, [input(at), input(at), input(at)], Over::Nothing).0
}

fn run(new: fn() -> Draw, inputs: [InputState; 3], over: Over) -> (Vec<String>, bool) {
    let mut draw = new();
    let theme = Theme::default();
    let mut scene = InteractionScene::new();
    let mut capture = DragCapture::new();
    let mut focus = FocusState::new();
    let mut seen = Vec::new();
    let mut key = false;
    for (frame, input) in inputs.iter().enumerate() {
        scene.begin_frame(input);
        focus.begin_frame(input);
        let mut cursor = CursorState::default();
        let mut list = DrawList::new();
        let said = {
            let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, input, 800.0, 600.0)
                .with_cursor(&mut cursor)
                .with_interactions(&mut scene);
            let said = draw(&mut ctx, &mut capture);
            if over == Over::Key {
                let rect = Rect::new(input.mouse_x - 4.0, input.mouse_y - 4.0, 8.0, 8.0);
                key |= ctx.sense(COVER, rect).clicked;
            }
            said
        };
        focus.end_frame(None);
        scene.end_frame(&[]);
        if frame > 0 {
            seen.push(format!(
                "{said} drag={} focus={:?} cursor={cursor:?}",
                !capture.is_free(),
                focus.focused(),
            ));
        }
    }
    (seen, key)
}

macro_rules! case {
    ($name:literal, $at:expr, $state:expr, $draw:expr $(,)?) => {
        Case {
            name: $name,
            at: $at,
            new: || {
                let mut state = $state;
                let draw: fn(&mut _, &mut DrawContext, &mut DragCapture) -> String = $draw;
                Box::new(move |ctx, capture| draw(&mut state, ctx, capture))
            },
        }
    };
}

const BAR: Rect = Rect {
    x: 10.0,
    y: 10.0,
    width: 200.0,
    height: 24.0,
};
const BOX: Rect = Rect {
    x: 10.0,
    y: 10.0,
    width: 200.0,
    height: 160.0,
};

fn field() -> TextInput {
    TextInput::new(BAR.x, BAR.y, BAR.width, BAR.height).with_value("4")
}

fn cases() -> Vec<Case> {
    vec![
        case!("AssetGrid", [40.0, 40.0], (), |_, ctx, _| {
            format!("{:?}", AssetGrid::new(&["a", "b"], "x").draw(BOX, 1, ctx))
        }),
        case!("SpanTabs", [160.0, 22.0], (), |_, ctx, _| {
            let tabs = [SpanTab::new("One"), SpanTab::new("Two")];
            format!("{:?}", SpanTabs::new(&tabs).draw_focusable(BAR, 0, ID, ctx))
        }),
        case!("Breadcrumb", [16.0, 22.0], (), |_, ctx, _| {
            format!("{:?}", Breadcrumb::new(&["World", "Props"]).draw(BAR, ctx))
        }),
        case!("ColorPicker", [60.0, 60.0], (), |_, ctx, cap| {
            let hsva = Hsva {
                h: 0.1,
                s: 0.9,
                v: 0.9,
                a: 1.0,
            };
            ColorPicker::new().draw(hsva, ID, cap, BOX, ctx);
            String::new()
        }),
        case!("ComboBox", [60.0, 22.0], (), |_, ctx, _| {
            format!(
                "{:?}",
                combo_box::draw_trigger(BAR, "One", false, false, ctx)
            )
        }),
        case!("ComboBox list", [60.0, 26.0], (), |_, ctx, _| {
            format!(
                "{:?}",
                combo_box::draw_list(BOX, &["One", "Two"], None, "", 0.0, ctx)
            )
        }),
        case!("CurveEditor", [60.0, 60.0], { None }, |drag, ctx, cap| {
            let keys = [[0.0, 0.0], [1.0, 1.0]];
            format!(
                "{:?}",
                curve_editor::draw(BOX, &keys, 0, drag, cap, ID, ctx)
            )
        }),
        case!("DocTabs", [30.0, 22.0], (), |_, ctx, _| {
            let tab = |label| DocTab {
                label,
                dirty: false,
            };
            format!(
                "{:?}",
                doc_tabs::draw(BAR, &[tab("One"), tab("Two")], 1, ctx)
            )
        }),
        case!(
            "DockPanel",
            [30.0, 20.0],
            { DockPanelState::new(200.0) },
            |state, ctx, _| {
                let tabs = [DockTab::new("One"), DockTab::new("Two")];
                format!(
                    "{:?}",
                    DockPanel::new(DockSide::Bottom, &tabs)
                        .draw(BOX, state, ctx)
                        .tab_clicked
                )
            }
        ),
        case!("DragHandle", [60.0, 22.0], (), |_, ctx, cap| {
            format!("{:?}", DragHandle::new().draw(ID, cap, BAR, ctx))
        }),
        case!(
            "DragList",
            [60.0, 22.0],
            { DragListState::new() },
            |state, ctx, cap| {
                let items = [DragItem::new("One"), DragItem::new("Two")];
                DragList::new(&items).draw(ID, BOX, state, cap, ctx);
                format!("{:?}", state.dragging())
            }
        ),
        case!(
            "Dropdown",
            [60.0, 22.0],
            { DropdownState::new() },
            |state, ctx, _| {
                Dropdown::new(&["One", "Two"], 0).draw(ID, BAR, state, ctx);
                format!("{}", state.is_open(ID))
            }
        ),
        case!("GradientRamp", [110.0, 22.0], { None }, |drag, ctx, cap| {
            let stops = [
                gradient_ramp::GradientStop::new(0.0, [0.0, 0.0, 0.0, 1.0]),
                gradient_ramp::GradientStop::new(1.0, [1.0; 4]),
            ];
            format!(
                "{:?}",
                gradient_ramp::draw(BAR, &stops, 0, drag, cap, ID, ctx)
            )
        }),
        case!("Scrubber", [110.0, 22.0], (), |_, ctx, cap| {
            format!("{:?}", Scrubber::new(60.0).draw(3.0, ID, cap, BAR, ctx))
        }),
        case!("MenuList", [110.0, 75.0], { 1usize }, |selected, ctx, _| {
            MenuList::new(&["One", "Two"]).draw(BOX, selected, ctx);
            format!("{selected}")
        }),
        case!(
            "NumberInput",
            [60.0, 22.0],
            { field() },
            |text: &mut TextInput, ctx, _| {
                let out = NumberInput::new().draw(4.0, ID, text, BAR, ctx);
                format!("{}", out.value)
            }
        ),
        case!("PropertyGroup", [60.0, 22.0], { true }, |open, ctx, _| {
            PropertyGroup::new("Transform").draw(BAR, open, ctx);
            format!("{open}")
        }),
        case!(
            "PropertyRow",
            [20.0, 22.0],
            { PropertyScrub::new() },
            |scrub, ctx, cap| {
                format!(
                    "{:?}",
                    PropertyRow::new("Mass").draw(ID, BAR, 4.0, scrub, cap, ctx)
                )
            }
        ),
        case!("RadioGroup", [20.0, 22.0], (), |_, ctx, _| {
            format!("{:?}", RadioGroup::new(&["Low", "High"]).draw(1, BAR, ctx))
        }),
        case!("Slider", [110.0, 22.0], (), |_, ctx, cap| {
            let out = Slider::new(0.0, 1.0).draw(0.1, ID, cap, BAR, ctx);
            format!("{}", out.value)
        }),
        case!("Splitter", [60.0, 22.0], (), |_, ctx, cap| {
            format!("{:?}", Splitter::vertical(4.0).draw(ID, cap, BAR, ctx))
        }),
        case!(
            "TagInput",
            [150.0, 22.0],
            { field() },
            |text: &mut TextInput, ctx, _| {
                TagInput::new(&["one".to_string()]).draw(text, ID, BAR, ctx);
                String::new()
            }
        ),
        case!(
            "TextInput",
            [60.0, 22.0],
            { field() },
            |text: &mut TextInput, ctx, _| { format!("{}", text.draw(ID, ctx)) }
        ),
        case!("Toggle", [20.0, 22.0], (), |_, ctx, _| {
            format!("{}", Toggle::new().draw(false, BAR, ctx))
        }),
        case!(
            "TreeNode",
            [60.0, 22.0],
            { TreeState::new() },
            |state, ctx, _| { format!("{:?}", TreeNode::new("Crate").draw(ID, BAR, state, ctx)) }
        ),
        case!("VectorField", [100.0, 18.0], { None }, |scrub, ctx, cap| {
            let rows = [("Position", [1.0, 2.0, 3.0])];
            format!(
                "{:?}",
                VectorField::new(&rows).draw(BAR, scrub, cap, ID, ctx)
            )
        }),
        case!(
            "ViewGizmo",
            [50.0, 50.0],
            { ViewGizmoState::new() },
            |state, ctx, cap| {
                let rect = Rect::new(10.0, 10.0, 80.0, 80.0);
                let gizmo = ViewGizmo::new(ID, ViewRotation::IDENTITY);
                format!("{:?}", gizmo.draw(rect, state, cap, ctx))
            }
        ),
        case!(
            "Window",
            [60.0, 20.0],
            { WindowState::new(BOX) },
            |state, ctx, cap| { format!("{:?}", Window::new(ID, "Tools").draw(state, cap, ctx)) }
        ),
        case!("Popover", [194.0, 20.0], (), |_, ctx, _| {
            format!(
                "{:?}",
                Popover.draw(BOX, PopoverSide::Below, "Tip", &["line"], ctx)
            )
        }),
        case!("Button without an id", [60.0, 22.0], (), |_, ctx, _| {
            format!("{}", Button::new("Save").draw(BAR, ctx))
        }),
    ]
}

/// The widgets that only exist with the icon font.
#[cfg(feature = "phosphor-icons")]
fn icon_cases() -> Vec<Case> {
    vec![
        case!(
            "DockStack",
            [60.0, 18.0],
            { DockStackState::new(&[DockSection::new("One"), DockSection::new("Two")]) },
            |state, ctx, cap| {
                let sections = [DockSection::new("One"), DockSection::new("Two")];
                DockStack::new(&sections).draw(ID, BOX, state, cap, ctx);
                format!("{}", state.is_collapsed(0))
            }
        ),
        case!(
            "SearchField",
            [60.0, 22.0],
            { field() },
            |text: &mut TextInput, ctx, _| {
                format!("{}", SearchField::new().draw(text, ID, BAR, ctx))
            }
        ),
        case!(
            "Timeline",
            [260.0, 80.0],
            { TimelineState::new() },
            |state, ctx, cap| {
                let rect = Rect::new(10.0, 10.0, 600.0, 200.0);
                let mut tracks = [Track::new(1, "Position").keys([Keyframe::new(0)])];
                let out =
                    Timeline::new(ID).draw(rect, &mut tracks, &mut Vec::new(), state, cap, ctx);
                format!("{out:?}")
            }
        ),
    ]
}

#[cfg(not(feature = "phosphor-icons"))]
fn icon_cases() -> Vec<Case> {
    Vec::new()
}

#[test]
fn a_click_on_what_covers_a_widget_does_not_reach_it() {
    let away = [700.0, 500.0];
    let mut wrong = Vec::new();
    for case in cases().into_iter().chain(icon_cases()) {
        let untouched = rest(case.new, away);
        let (alone, _) = click(case.new, case.at, Over::Nothing);
        if alone == untouched {
            wrong.push(format!("{}: ignores a click of its own", case.name));
        }
        let (covered, key) = click(case.new, case.at, Over::Key);
        if !key {
            wrong.push(format!("{}: takes the click from the key", case.name));
        }
        if covered != untouched {
            wrong.push(format!(
                "{}: covered, it says {covered:?}, not {untouched:?}",
                case.name
            ));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_widget_drawn_over_a_key_takes_its_click() {
    for case in cases().into_iter().chain(icon_cases()) {
        let mut draw = (case.new)();
        let theme = Theme::default();
        let mut scene = InteractionScene::new();
        let mut capture = DragCapture::new();
        let mut focus = FocusState::new();
        let press = InputState {
            mouse_down: true,
            mouse_clicked: true,
            ..input(case.at)
        };
        for input in [input(case.at), press] {
            scene.begin_frame(&input);
            let mut list = DrawList::new();
            {
                let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &input, 800.0, 600.0)
                    .with_interactions(&mut scene);
                let rect = Rect::new(case.at[0] - 4.0, case.at[1] - 4.0, 8.0, 8.0);
                let under = ctx.sense(COVER, rect);
                assert!(
                    !under.clicked,
                    "{}: the key under it was clicked",
                    case.name
                );
                draw(&mut ctx, &mut capture);
            }
            scene.end_frame(&[]);
        }
    }
}

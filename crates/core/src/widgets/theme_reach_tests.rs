//! The theme's colours reach the widgets that draw with them. Each case gives
//! one theme value a marker colour and draws a widget; the marker must show up
//! in what it drew, or the widget draws that part in a colour of its own.

use super::*;
use crate::color::text_color;
use crate::layout::Rect;
use crate::{
    BoxShadow, ColumnWidth, EdgeStyle, InputState, StyleKey, StyleValue, TableCell, TableColumn,
    Theme,
};

const MARK: [f32; 4] = [0.9, 0.2, 0.7, 1.0];
const BOX: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 200.0,
    height: 120.0,
};
const AWAY: [f32; 2] = [-50.0, -50.0];

struct Case {
    name: &'static str,
    mark: fn(&mut Theme),
    /// Where the pointer is.
    at: [f32; 2],
    draw: fn(&mut DrawContext),
}

fn case(
    name: &'static str,
    mark: fn(&mut Theme),
    at: [f32; 2],
    draw: fn(&mut DrawContext),
) -> Case {
    Case {
        name,
        mark,
        at,
        draw,
    }
}

fn line(edge: &mut EdgeStyle) {
    edge.color = MARK;
}

fn shade(shadow: &mut BoxShadow) {
    shadow.color = MARK;
}

fn key(theme: &mut Theme, key: StyleKey) {
    theme.set(key, StyleValue::Color(MARK));
}

/// Whether anything in `list` is drawn in the marker, at any alpha.
fn marked(list: &DrawList) -> bool {
    let is = |c: [f32; 4]| c[3] > 0.0 && (0..3).all(|i| (c[i] - MARK[i]).abs() < 1e-4);
    list.vertices.iter().any(|v| is(v.color))
        || (list.chrome_instances()).any(|c| is(c.bg) || is(c.bg2) || is(c.border))
        || list.shadow_instances().any(|s| is(s.color))
        || list.circle_instances.iter().any(|c| is(c.color))
        || list.texts.iter().any(|t| t.color == text_color(MARK))
}

fn tabs(ctx: &mut DrawContext) {
    let tabs = [SpanTab::new("One"), SpanTab::new("Two")];
    let strip = Rect::new(0.0, 0.0, 200.0, 27.0);
    SpanTabs::new(&tabs).draw(strip, 0, ctx.draw_list, &ctx.styles(), ctx.input);
}

fn grid(ctx: &mut DrawContext) {
    AssetGrid::new(&["a"], "x").draw(BOX, usize::MAX, ctx);
}

fn bubble(ctx: &mut DrawContext) {
    CountBubble::new(3).draw(ctx.draw_list, &ctx.styles(), 0.0, 0.0);
}

fn gizmo(ctx: &mut DrawContext) {
    let gizmo = ViewGizmo::new(1, ViewRotation::from_yaw_pitch(35.0, 25.0));
    let [w, h] = gizmo.outer_size(ctx.draw_list, &ctx.styles());
    gizmo.draw(
        Rect::new(0.0, 0.0, w, h),
        &mut ViewGizmoState::new(),
        &mut DragCapture::new(),
        ctx,
    );
}

fn measure(ctx: &mut DrawContext) {
    MeasureLine::new([10.0, 10.0], [90.0, 60.0]).draw(ctx.draw_list, &ctx.styles());
}

fn readout(ctx: &mut DrawContext) {
    TransformReadout::new(GizmoHandle::X, GizmoValue::Translate([0.5, 0.0, 0.0])).draw(
        ctx.draw_list,
        &ctx.styles(),
        [10.0, 10.0],
        Rect::new(0.0, 0.0, 800.0, 600.0),
    );
}

fn scroll(ctx: &mut DrawContext) {
    let mut state = ScrollState::default();
    state.content_size = [400.0, 400.0];
    let mut input = ctx.input.clone();
    let view = ScrollView::new(BOX);
    let begun = view.begin(&mut state, ctx.draw_list, &mut input);
    view.end(&mut state, ctx.draw_list, &ctx.styles(), &input, begun);
}

fn scatter(ctx: &mut DrawContext) {
    let points = [0.0, 0.5, 1.0].map(|x| ScatterPoint {
        x,
        y: 1.0 + x,
        flagged: false,
        tip: None,
    });
    ScatterPlot::new(&points, &|v| v.to_string()).draw(
        0.0,
        0.0,
        200.0,
        ctx.draw_list,
        &ctx.styles(),
        ctx.input,
    );
}

fn table(ctx: &mut DrawContext) {
    let columns = [TableColumn::new("A", ColumnWidth::Flex(1.0))];
    let rows: Vec<_> = (0..3)
        .map(|i| vec![TableCell::new(i.to_string())])
        .collect();
    let mut input = ctx.input.clone();
    Table::new(&columns)
        .with_row_height(24.0)
        .with_header(false)
        .with_zebra_stripe(true)
        .draw(
            BOX,
            &rows,
            &mut ScrollState::default(),
            ctx.draw_list,
            &ctx.styles(),
            &mut input,
        );
}

fn tree_row(ctx: &mut DrawContext) {
    let actions = [TreeAction::key(1, "eye")];
    let row = Rect::new(0.0, 0.0, 200.0, 20.0);
    TreeNode::leaf("Node")
        .with_trailing(&actions)
        .draw(1, row, &mut TreeState::new(), ctx);
}

fn number(ctx: &mut DrawContext) {
    let mut field = TextInput::new(0.0, 0.0, 120.0, 24.0);
    let rect = Rect::new(0.0, 0.0, 120.0, 24.0);
    NumberInput::new().draw(4.0, 1, &mut field, rect, ctx);
}

fn cases() -> Vec<Case> {
    vec![
        case(
            "strip",
            |t| t.chrome.span_tabs.strip = [MARK; 2],
            AWAY,
            tabs,
        ),
        case(
            "strip light",
            |t| line(&mut t.chrome.span_tabs.highlight),
            AWAY,
            tabs,
        ),
        case(
            "strip rule",
            |t| line(&mut t.chrome.span_tabs.rule),
            AWAY,
            tabs,
        ),
        case(
            "open tab",
            |t| t.chrome.span_tabs.active = [MARK; 2],
            AWAY,
            tabs,
        ),
        case(
            "open tab edge",
            |t| t.chrome.span_tabs.active_edge = MARK,
            AWAY,
            tabs,
        ),
        case(
            "open tab light",
            |t| line(&mut t.chrome.span_tabs.active_highlight),
            AWAY,
            tabs,
        ),
        case("idle tab", |t| t.chrome.span_tabs.idle = MARK, AWAY, tabs),
        case(
            "idle tab edge",
            |t| t.chrome.span_tabs.idle_edge = MARK,
            AWAY,
            tabs,
        ),
        case(
            "idle tab recess",
            |t| shade(&mut t.chrome.span_tabs.idle_recess),
            AWAY,
            tabs,
        ),
        case(
            "hovered tab",
            |t| t.chrome.span_tabs.hover = MARK,
            [150.0, 10.0],
            tabs,
        ),
        case(
            "plate",
            |t| t.chrome.asset_grid.plate = [MARK; 2],
            AWAY,
            grid,
        ),
        case(
            "plate edge",
            |t| t.chrome.asset_grid.edge = MARK,
            AWAY,
            grid,
        ),
        case(
            "plate light",
            |t| line(&mut t.chrome.asset_grid.highlight),
            AWAY,
            grid,
        ),
        case(
            "bubble",
            |t| t.chrome.count_bubble.face = [MARK; 2],
            AWAY,
            bubble,
        ),
        case(
            "bubble edge",
            |t| t.chrome.count_bubble.edge = MARK,
            AWAY,
            bubble,
        ),
        case(
            "bubble light",
            |t| shade(&mut t.chrome.count_bubble.highlight),
            AWAY,
            bubble,
        ),
        case(
            "bubble drop",
            |t| shade(&mut t.chrome.count_bubble.shadow),
            AWAY,
            bubble,
        ),
        case(
            "bubble ink",
            |t| t.chrome.count_bubble.ink = MARK,
            AWAY,
            bubble,
        ),
        case(
            "knob ink",
            |t| t.chrome.viewport_marks.ink = MARK,
            AWAY,
            gizmo,
        ),
        case(
            "hollow knob",
            |t| t.chrome.viewport_marks.hollow = MARK,
            AWAY,
            gizmo,
        ),
        case(
            "gizmo disc",
            |t| t.chrome.viewport_marks.disc = MARK,
            [40.0, 40.0],
            gizmo,
        ),
        case(
            "gizmo rim",
            |t| t.chrome.viewport_marks.disc_rim = MARK,
            [40.0, 40.0],
            gizmo,
        ),
        case(
            "chip ink",
            |t| t.chrome.viewport_marks.ink = MARK,
            AWAY,
            readout,
        ),
        case(
            "measure end",
            |t| t.chrome.viewport_marks.measure_end = MARK,
            AWAY,
            measure,
        ),
        case("gutter", |t| t.chrome.scrollbar.gutter = MARK, AWAY, scroll),
        case(
            "gutter near line",
            |t| line(&mut t.chrome.scrollbar.gutter_edges[0]),
            AWAY,
            scroll,
        ),
        case(
            "gutter far line",
            |t| line(&mut t.chrome.scrollbar.gutter_edges[1]),
            AWAY,
            scroll,
        ),
        case(
            "scroll channel",
            |t| shade(&mut t.chrome.scrollbar.channel_shadow),
            AWAY,
            scroll,
        ),
        case("scatter", |t| key(t, StyleKey::ChartSeries), AWAY, scatter),
        case("zebra row", |t| key(t, StyleKey::RowZebra), AWAY, table),
        case(
            "hovered row",
            |t| key(t, StyleKey::RowHover),
            [50.0, 10.0],
            table,
        ),
        case(
            "tree action",
            |t| key(t, StyleKey::ActionHover),
            [190.0, 10.0],
            tree_row,
        ),
        case(
            "number stepper",
            |t| key(t, StyleKey::InputBorder),
            AWAY,
            number,
        ),
    ]
}

#[test]
fn each_colour_of_the_theme_shows_in_its_widget() {
    for case in cases() {
        for (theme_name, base) in [("forge", Theme::forge()), ("overlay", Theme::overlay())] {
            let drawn = |theme: &Theme| {
                let input = InputState {
                    mouse_x: case.at[0],
                    mouse_y: case.at[1],
                    ..InputState::default()
                };
                let (mut list, mut focus) = (DrawList::new(), FocusState::new());
                let mut ctx = DrawContext::new(&mut list, &mut focus, theme, &input, 800.0, 600.0);
                (case.draw)(&mut ctx);
                marked(&list)
            };
            let name = case.name;
            assert!(
                !drawn(&base),
                "{name}, {theme_name}: the marker is no colour of its own"
            );
            let mut theme = base.clone();
            (case.mark)(&mut theme);
            assert!(
                drawn(&theme),
                "{name}, {theme_name}: not read from the theme"
            );
        }
    }
}

/// The hover glow of a knob: the pointer has to find one first.
#[test]
fn a_hovered_knobs_glow_is_the_themes() {
    let mut theme = Theme::forge();
    theme.chrome.viewport_marks.hover_glow = MARK;
    let glows = (0..100)
        .step_by(4)
        .flat_map(|y| (0..100).step_by(4).map(move |x| (x, y)));
    let lit = glows
        .filter(|&(x, y)| {
            let input = InputState {
                mouse_x: x as f32,
                mouse_y: y as f32,
                ..InputState::default()
            };
            let (mut list, mut focus) = (DrawList::new(), FocusState::new());
            let mut ctx = DrawContext::new(&mut list, &mut focus, &theme, &input, 800.0, 600.0);
            gizmo(&mut ctx);
            marked(&list)
        })
        .count();
    assert!(lit > 0, "some knob lit up in the theme's glow");
}

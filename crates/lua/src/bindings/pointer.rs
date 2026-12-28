//! How the bindings ask about the pointer: through the surface's
//! [`UiScene`], so what is drawn over a widget keeps the pointer from it.

use wgpu_gameui::layout::Rect;
use wgpu_gameui::{DrawContext, DrawList, InputState, Sensor, Theme};

use super::{UiCtx, is_input_disabled};
use crate::scene::UiScene;

/// The active surface's scene. None without one, and none while input is
/// disabled: a widget that takes no input then doesn't keep the pointer from
/// what is under it either.
fn scene_of<'a>(ctx: &UiCtx) -> Option<&'a mut UiScene> {
    if is_input_disabled(ctx) {
        return None;
    }
    // SAFETY: null, or valid for the active draw (module invariant); the
    // scene is apart from everything else the context points to.
    unsafe { ctx.scene.as_mut() }
}

/// Draw a widget with a [`DrawContext`] over the active list and scene.
/// `input` is in the list's local space; a widget drawn while input is
/// disabled sees it consumed.
pub(super) fn draw_widget<R>(
    ctx: &UiCtx,
    theme: &Theme,
    input: &InputState,
    draw: impl FnOnce(&mut DrawContext<'_>) -> R,
) -> R {
    let consumed = is_input_disabled(ctx).then(|| input.consumed());
    // SAFETY: valid for the active draw and disjoint (module invariant).
    let (ui, focus) = unsafe { (&mut *ctx.ui, &mut *ctx.focus) };
    let layer = ui.active_layer();
    let mut cx = DrawContext::new(
        ui.list(),
        focus,
        theme,
        consumed.as_ref().unwrap_or(input),
        ctx.screen.0,
        ctx.screen.1,
    )
    .with_active_layer(layer);
    if let Some(scene) = scene_of(ctx) {
        cx = cx.with_interactions(&mut scene.hits);
    }
    draw(&mut cx)
}

fn with_sensor<R>(ctx: &UiCtx, ask: impl FnOnce(&mut Sensor<'_>, &mut DrawList) -> R) -> R {
    // SAFETY: as in `draw_widget`.
    let ui = unsafe { &mut *ctx.ui };
    let layer = ui.active_layer();
    let hits = scene_of(ctx).map(|scene| &mut scene.hits);
    ask(&mut Sensor::new(hits, &ctx.input, layer), ui.list())
}

/// Whether a widget that tests the pointer itself, drawn in `rect` of the
/// list's local space, may read it: input isn't disabled, and nothing drawn
/// over it has the pointer. The widget keeps the pointer from what is under
/// it. Ask once for each widget drawn, wherever the pointer is.
pub(super) fn reaches(ctx: &UiCtx, rect: Rect) -> bool {
    !is_input_disabled(ctx)
        && with_sensor(ctx, |sensor, list| {
            sensor.area(list, rect, |own, _| !own.input().mouse_consumed)
        })
}

/// Whether the pointer is over `rect`, taking it from nothing (see
/// [`Sensor::pointer_over`]).
pub(super) fn is_over(ctx: &UiCtx, rect: Rect) -> bool {
    !is_input_disabled(ctx) && with_sensor(ctx, |sensor, list| sensor.pointer_over(list, rect))
}

/// `input` for a widget that takes one instead of a [`DrawContext`]: consumed
/// where the pointer doesn't [reach](reaches) it.
pub(super) fn input_in(ctx: &UiCtx, rect: Rect, input: InputState) -> InputState {
    if is_input_disabled(ctx) {
        input.consumed()
    } else {
        InputState {
            mouse_consumed: !reaches(ctx, rect),
            ..input
        }
    }
}

/// An area opened with [`open_area`].
#[derive(Clone, Copy, Debug)]
pub(super) struct OpenArea {
    /// Whether the pointer is kept from the widget.
    pub(super) covered: bool,
    /// Whether the scene has it, so [`close_area`] is due.
    pub(super) in_scene: bool,
}

/// Open the area of a widget whose content is drawn between two calls.
pub(super) fn open_area(ctx: &UiCtx, rect: Rect) -> OpenArea {
    let in_scene = scene_of(ctx).is_some();
    let covered =
        is_input_disabled(ctx) || with_sensor(ctx, |sensor, list| sensor.open_area(list, rect));
    OpenArea { covered, in_scene }
}

/// Close the innermost area that [`open_area`] put in the scene.
pub(super) fn close_area(ctx: &UiCtx) {
    // SAFETY: as in `scene_of`.
    if let Some(scene) = unsafe { ctx.scene.as_mut() } {
        Sensor::new(Some(&mut scene.hits), &ctx.input, None).close_area();
    }
}

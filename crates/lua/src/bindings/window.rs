//! A movable HUD window over gameui's [`Window`] (not Teardown's
//! `UiWindow(w, h, clip)`, which only scopes a sub-area): a title strip that drags
//! it, a close key, and a body rect for the caller to draw into. The debug
//! perf window (`ui/hud/perf_window.lua`) is its first user.
//!
//! - `UiMovableWindow(id, title, x, y, w, h) -> win` draws the window with its
//!   outer rect at (`x`, `y`) in the current transform's space, `w`×`h`,
//!   kept on screen. `win` has the rect after this frame's drag (`x`, `y`,
//!   `w`, `h`), the body (`body_x`, `body_y`, `body_w`, `body_h`), `closed`
//!   (the close key was clicked), `moving` (the title strip owns the drag)
//!   and `ended` (a move was released this frame). The caller keeps `x`
//!   and `y` and passes them back next frame. `id` must be unique among the
//!   HUD's drag participants; the window also claims `id + 1`.
//! - `UiMovableWindowSize(body_w, body_h) -> w, h` is the outer size of a window
//!   whose body is `body_w`×`body_h`, for sizing it to its contents.
//!
//! A window only moves while the HUD receives the pointer (the F1 dock or
//! another overlay frees the cursor); under `UiDisableInput` or a modal it
//! draws but ignores the pointer.

use mlua::prelude::*;
use wgpu_gameui::layout::Rect;
use wgpu_gameui::{DragId, DrawContext, StyleKey, StyleResolver, Window, WindowState};

use super::{is_input_disabled, theme_of, ui_of, with_ctx};

/// The title strip height and the border width the window paints with.
fn chrome_metrics(style: &StyleResolver) -> (f32, f32) {
    let title_h = style.scalar(StyleKey::WindowTitleHeight).max(1.0);
    let border = style.window().surface.border_widths.top.max(0.0);
    (title_h, border)
}

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    g.set(
        "UiMovableWindow",
        lua.create_function(
            |lua, (id, title, x, y, w, h): (i64, String, f32, f32, f32, f32)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let disabled = is_input_disabled(ctx);
                    let (screen_w, screen_h) = ctx.screen;
                    let ui = ui_of(ctx);
                    let inv = ui.list().current_transform().inverse();
                    // The screen in this transform's space, so the window
                    // can never be dragged off it.
                    let bounds = inv.transform_rect_aabb(Rect::new(0.0, 0.0, screen_w, screen_h));
                    let mut input = ctx.input.clone();
                    let [mx, my] = inv.transform_point([input.mouse_x, input.mouse_y]);
                    input.mouse_x = mx;
                    input.mouse_y = my;
                    if disabled {
                        input.mouse_consumed = true;
                    }
                    let mut state = WindowState::new(Rect::new(x, y, w.max(1.0), h.max(1.0)));
                    // SAFETY: as every widget binding: the frame's context
                    // outlives this call, and `ui`, `focus` and `drag` are
                    // disjoint fields of it.
                    let ui = unsafe { &mut *ctx.ui };
                    let list = ui.list();
                    let focus = unsafe { &mut *ctx.focus };
                    let drag = unsafe { &mut *ctx.drag_capture };
                    let mut draw_ctx =
                        DrawContext::new(list, focus, &theme, &input, ctx.screen.0, ctx.screen.1);
                    let out = Window::new(id as DragId, &title).bounds(bounds).draw(
                        &mut state,
                        drag,
                        &mut draw_ctx,
                    );
                    let t = lua.create_table()?;
                    t.set("x", state.rect.x)?;
                    t.set("y", state.rect.y)?;
                    t.set("w", state.rect.width)?;
                    t.set("h", state.rect.height)?;
                    t.set("body_x", out.body.x)?;
                    t.set("body_y", out.body.y)?;
                    t.set("body_w", out.body.width)?;
                    t.set("body_h", out.body.height)?;
                    t.set("closed", out.close_clicked)?;
                    t.set("moving", out.dragging)?;
                    t.set("ended", out.interaction_ended)?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    g.set(
        "UiMovableWindowSize",
        lua.create_function(|lua, (body_w, body_h): (f32, f32)| {
            let theme = theme_of(lua);
            let (title_h, border) = chrome_metrics(&StyleResolver::new(&theme));
            Ok((
                body_w.max(0.0) + 2.0 * border,
                body_h.max(0.0) + title_h + border,
            ))
        })?,
    )?;
    Ok(())
}

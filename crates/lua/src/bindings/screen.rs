//! The screen, the clip and window scopes, and where the mouse is.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Screen / window ----
    // UiWidth/UiHeight are window-aware (Teardown): inside a UiWindow they report
    // the window size, else the full screen.
    g.set(
        "UiWidth",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_w = ctx.screen.0;
                ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).width)
                    .unwrap_or(screen_w)
            }))
        })?,
    )?;
    g.set(
        "UiHeight",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_h = ctx.screen.1;
                ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).height)
                    .unwrap_or(screen_h)
            }))
        })?,
    )?;
    // UiCenter/UiMiddle return HALF the current window/screen width/height
    // (Teardown: the center/middle coordinate, NOT alignment setters).
    g.set(
        "UiCenter",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_w = ctx.screen.0;
                let w = ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).width)
                    .unwrap_or(screen_w);
                w * 0.5
            }))
        })?,
    )?;
    g.set(
        "UiMiddle",
        lua.create_function(|_, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let inv = ctx.root_transform_inv;
                let screen_h = ctx.screen.1;
                let h = ui_of(ctx)
                    .current_window_rect()
                    .map(|r| inv.transform_rect_aabb(r).height)
                    .unwrap_or(screen_h);
                h * 0.5
            }))
        })?,
    )?;
    // UiGetScreen returns the active in-world <screen> EntityRegistry handle
    // (or 0 outside an in-world screen draw).
    g.set(
        "UiGetScreen",
        lua.create_function(|_, ()| Ok(with_ctx(0u32, |ctx| ctx.current_screen_handle)))?,
    )?;
    // UiGetScreenSize / UiCanvasSize always report the real screen.
    g.set(
        "UiGetScreenSize",
        lua.create_function(|_, ()| Ok(with_ctx((0.0, 0.0), |ctx| ctx.screen)))?,
    )?;
    // Teardown 2.2.0: `UiCanvasSize()` returns a table `{ w = width, h = height }`.
    g.set(
        "UiCanvasSize",
        lua.create_function(|lua, ()| {
            let (w, h) = with_ctx((0.0f32, 0.0f32), |ctx| ctx.screen);
            let tbl = lua.create_table()?;
            tbl.set("w", w)?;
            tbl.set("h", h)?;
            Ok(tbl)
        })?,
    )?;
    // UiSafeMargins: a fixed 1920×1080 area centered in the screen (Teardown).
    g.set(
        "UiSafeMargins",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32, 0.0f32, 0.0f32), |ctx| {
                let (sw, sh) = ctx.screen;
                let w = 1920.0_f32.min(sw);
                let h = 1080.0_f32.min(sh);
                let x0 = (sw - w) * 0.5;
                let y0 = (sh - h) * 0.5;
                (x0, y0, x0 + w, y0 + h)
            }))
        })?,
    )?;

    // ---- Clip / window (Teardown) ----
    g.set(
        "UiClipRect",
        lua.create_function(|_, (w, h, inherit): (f32, f32, Option<bool>)| {
            with_ctx((), |ctx| {
                ui_of(ctx).clip_rect(w, h, inherit.unwrap_or(false))
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiWindow",
        lua.create_function(
            |_, (w, h, clip, inherit): (f32, f32, Option<bool>, Option<bool>)| {
                with_ctx((), |ctx| {
                    let ui = ui_of(ctx);
                    // Honor active UiAlign (e.g. `UiAlign("center middle"); UiWindow(w, h)`),
                    // shifting the window origin to its aligned top-left and resetting inner
                    // alignment to `"top left"` (matching Teardown's UiWindow behavior).
                    let world = ui.place_rect(w, h);
                    let inv = ui.list().current_transform().inverse();
                    let local = inv.transform_rect_aabb(world);
                    if local.x != 0.0 || local.y != 0.0 {
                        ui.translate(local.x, local.y);
                    }
                    ui.align("top left");
                    ui.window_begin(w, h, clip.unwrap_or(false), inherit.unwrap_or(false));
                });
                Ok(())
            },
        )?,
    )?;
    // UiGetCurrentWindow() -> tl_x, tl_y, br_x, br_y (in virtual canvas coords,
    // matching UiGetCursorPos / UiGetScale / UiCanvasSize).
    g.set(
        "UiGetCurrentWindow",
        lua.create_function(|_, ()| {
            Ok(with_ctx(
                (0.0f32, 0.0f32, 0.0f32, 0.0f32),
                |ctx| match ui_of(ctx).current_window_rect() {
                    Some(r) => {
                        let vr = ctx.root_transform_inv.transform_rect_aabb(r);
                        (vr.x, vr.y, vr.x + vr.width, vr.y + vr.height)
                    }
                    None => (0.0, 0.0, ctx.screen.0, ctx.screen.1),
                },
            ))
        })?,
    )?;
    g.set(
        "UiIsInClipRegion",
        lua.create_function(|_, (x, y): (f32, f32)| {
            Ok(with_ctx(true, |ctx| {
                let Some(c) = ui_of(ctx).list().current_clip() else {
                    return true;
                };
                if c.width <= 0.0 || c.height <= 0.0 {
                    return false;
                }
                let vc = ctx.root_transform_inv.transform_rect_aabb(c);
                x >= vc.x && x <= vc.x + vc.width && y >= vc.y && y <= vc.y + vc.height
            }))
        })?,
    )?;
    g.set(
        "UiIsRectFullyClipped",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                ui_of(ctx).is_rect_fully_clipped(w, h)
            }))
        })?,
    )?;

    // ---- Mouse / input ----
    // UiGetMousePos() -> (x, y): mouse position relative to the current cursor
    // origin (after active transforms), matching Teardown's UiGetMousePos.
    g.set(
        "UiGetMousePos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                let inv = ui_of(ctx).list().current_transform().inverse();
                let [lx, ly] = inv.transform_point([mx, my]);
                (lx, ly)
            }))
        })?,
    )?;
    // UiGetCanvasMousePos() -> (x, y): mouse position in virtual canvas space.
    g.set(
        "UiGetCanvasMousePos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let [vx, vy] = ctx
                    .root_transform_inv
                    .transform_point([ctx.input.mouse_x, ctx.input.mouse_y]);
                (vx, vy)
            }))
        })?,
    )?;
    // UiIsMouseInRect(w, h) -> bool: align-aware hit test of a w×h rect at the
    // current origin against the mouse (Teardown semantics). It takes the mouse
    // from nothing, so a row can ask before drawing its own keys; what is drawn
    // over the rect and reaches outside it hides it.
    g.set(
        "UiIsMouseInRect",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                let (mx, my) = (ctx.input.mouse_x, ctx.input.mouse_y);
                let teardown_compat = ctx.teardown_compat;
                let ui = ui_of(ctx);
                let shown = !teardown_compat || ui.is_in_clip_region(mx, my);
                let world = ui.place_rect(w, h);
                let inv = ui.list().current_transform().inverse();
                // Asked wherever the mouse is: the scene answers from what was
                // drawn over the rect the frame before.
                pointer::is_over(ctx, inv.transform_rect_aabb(world))
                    && shown
                    && world.contains(mx, my)
            }))
        })?,
    )?;
    Ok(())
}

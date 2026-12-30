//! Rects, circles, gradients and lines.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Shapes (white; current tint colorizes) ----
    g.set(
        "UiRect",
        lua.create_function(|_, (w, h): (f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w, h);
                if is_scale_collapsed(ctx) {
                    return;
                }
                if let Some(img) = ctx.fill_image_stack.last().cloned().flatten() {
                    if w > 0.0 && h > 0.0 && image_size_of(ctx, &img).is_some() {
                        ui_of(ctx).icon(&img, w, h);
                    } else {
                        request_image(ctx, &img);
                    }
                } else {
                    let bg_blur = *ctx.bg_blur_stack.last().unwrap_or(&0.0);
                    let base = if bg_blur > 0.001 {
                        [0.24, 0.24, 0.24, 0.92]
                    } else {
                        [1.0, 1.0, 1.0, 1.0]
                    };
                    ui_of(ctx).quad(w, h, base);
                }
            });
            Ok(())
        })?,
    )?;
    // UiHorizontalGradient(w, h, lr, lg, lb, la, rr, rg, rb, ra) — a w×h quad
    // whose colour runs from the left rgba at its left edge to the right rgba
    // at its right edge (the current tint multiplies both, as for UiRect).
    g.set(
        "UiHorizontalGradient",
        lua.create_function(
            |_,
             (w, h, lr, lg, lb, la, rr, rg, rb, ra): (
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
                f32,
            )| {
                with_ctx((), |ctx| {
                    record_item_size(ctx, w, h);
                    if is_scale_collapsed(ctx) {
                        return;
                    }
                    ui_of(ctx).horizontal_gradient(w, h, [lr, lg, lb, la], [rr, rg, rb, ra]);
                });
                Ok(())
            },
        )?,
    )?;
    g.set(
        "UiRoundedRect",
        lua.create_function(
            |_, (w, h, radius, _square_format): (f32, f32, f32, Option<bool>)| {
                with_ctx((), |ctx| {
                    record_item_size(ctx, w, h);
                    if is_scale_collapsed(ctx) {
                        return;
                    }
                    if let Some(img) = ctx.fill_image_stack.last().cloned().flatten() {
                        if w > 0.0 && h > 0.0 && image_size_of(ctx, &img).is_some() {
                            ui_of(ctx).icon(&img, w, h);
                        } else {
                            request_image(ctx, &img);
                        }
                    } else {
                        let bg_blur = *ctx.bg_blur_stack.last().unwrap_or(&0.0);
                        let base = if bg_blur > 0.001 {
                            [0.24, 0.24, 0.24, 0.92]
                        } else {
                            [1.0, 1.0, 1.0, 1.0]
                        };
                        ui_of(ctx).rounded_rect(w, h, radius, base);
                    }
                });
                Ok(())
            },
        )?,
    )?;
    g.set(
        "UiRectOutline",
        lua.create_function(|_, (w, h, thickness): (f32, f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w, h);
                ui_of(ctx).rect_outline(w, h, thickness, [1.0, 1.0, 1.0, 1.0]);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiRoundedRectOutline",
        lua.create_function(|_, (w, h, radius, thickness): (f32, f32, f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w, h);
                ui_of(ctx).rounded_rect_outline(w, h, radius, thickness, [1.0, 1.0, 1.0, 1.0]);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiCircle",
        lua.create_function(|_, radius: f32| {
            with_ctx((), |ctx| {
                let d = radius * 2.0;
                record_item_size(ctx, d, d);
                if let Some(img) = ctx.fill_image_stack.last().cloned().flatten() {
                    if d > 0.0 && image_size_of(ctx, &img).is_some() {
                        ui_of(ctx).icon(&img, d, d);
                    } else {
                        request_image(ctx, &img);
                    }
                } else {
                    ui_of(ctx).circle(radius, [1.0, 1.0, 1.0, 1.0]);
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiCircleOutline",
        lua.create_function(|_, (radius, thickness): (f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, radius * 2.0, radius * 2.0);
                ui_of(ctx).circle_outline(radius, thickness, [1.0, 1.0, 1.0, 1.0]);
            });
            Ok(())
        })?,
    )?;
    // `UiArc(radius, thickness, start, sweep, [cap])`: see `voxel_ui_script::arc`.
    g.set(
        "UiArc",
        lua.create_function(
            |_, (radius, thickness, start, sweep, cap): (f32, f32, f32, f32, Option<String>)| {
                let stroke = crate::arc::arc_stroke(thickness, cap.as_deref())?;
                let (start, sweep) = crate::arc::arc_radians(start, sweep);
                with_ctx((), |ctx| {
                    record_item_size(ctx, radius * 2.0, radius * 2.0);
                    ui_of(ctx).arc(radius, start, sweep, &stroke, [1.0, 1.0, 1.0, 1.0]);
                });
                Ok(())
            },
        )?,
    )?;
    Ok(())
}

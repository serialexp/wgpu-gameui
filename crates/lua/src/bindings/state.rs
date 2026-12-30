//! Layout and the drawing state: the push/pop stack, transform, colour and
//! alignment.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Layout (gameui `layout::vstack_fit`) ----
    // UiVStack(width, spacing, padding, heights) -> { w, h, children = {{x,y,w,h},…} }
    // Lays `heights` out as a fit-sized vertical stack and returns the container
    // size + each row's rect, so a script sizes a panel background and places its
    // rows from one source of truth (no hand-tracked panel height). Pure layout —
    // draws nothing.
    g.set(
        "UiVStack",
        lua.create_function(
            |lua, (width, spacing, padding, heights): (f32, f32, f32, Vec<f32>)| {
                let result = vstack_fit(width, spacing, padding, &heights);
                vstack_result_to_table(lua, &result)
            },
        )?,
    )?;

    // ---- State stack ----
    g.set(
        "UiPush",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                let (cur_tx, cur_tint) = {
                    let l = ui_of(ctx).list();
                    (l.current_transform(), l.current_tint())
                };
                ctx.saved_transforms.push(cur_tx);
                ctx.saved_tints.push(cur_tint);
                ui_of(ctx).push();
                let top = ctx.text_style.last().cloned().unwrap_or_default();
                ctx.text_style.push(top);
                let fill = ctx.fill_image_stack.last().cloned().flatten();
                ctx.fill_image_stack.push(fill);
                let disabled = *ctx.input_disabled_stack.last().unwrap_or(&false);
                ctx.input_disabled_stack.push(disabled);
                let skip_limit = *ctx.frame_skip_limit_stack.last().unwrap_or(&0);
                ctx.frame_skip_limit_stack.push(skip_limit);
                let dc = *ctx.draw_color_stack.last().unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ctx.draw_color_stack.push(dc);
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ctx.color_filter_stack.push(cf);
                let bgb = *ctx.bg_blur_stack.last().unwrap_or(&0.0);
                ctx.bg_blur_stack.push(bgb);
                let av = *ctx.align_v_stack.last().unwrap_or(&0);
                ctx.align_v_stack.push(av);
                let mid = *ctx.modal_id_stack.last().unwrap_or(&0);
                ctx.modal_id_stack.push(mid);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiPop",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ui_of(ctx).pop();
                if ctx.text_style.len() > 1 {
                    ctx.text_style.pop();
                }
                if ctx.fill_image_stack.len() > 1 {
                    ctx.fill_image_stack.pop();
                }
                if ctx.input_disabled_stack.len() > 1 {
                    ctx.input_disabled_stack.pop();
                }
                if ctx.frame_skip_limit_stack.len() > 1 {
                    ctx.frame_skip_limit_stack.pop();
                }
                if ctx.draw_color_stack.len() > 1 {
                    ctx.draw_color_stack.pop();
                }
                if ctx.color_filter_stack.len() > 1 {
                    ctx.color_filter_stack.pop();
                }
                if ctx.bg_blur_stack.len() > 1 {
                    ctx.bg_blur_stack.pop();
                }
                if ctx.align_v_stack.len() > 1 {
                    ctx.align_v_stack.pop();
                }
                if ctx.modal_id_stack.len() > 1 {
                    let popped_depth = ctx.modal_id_stack.len();
                    ctx.modal_id_stack.pop();
                    while ctx
                        .modal_prev_ids
                        .last()
                        .is_some_and(|&(d, _)| d >= popped_depth)
                    {
                        ctx.modal_prev_ids.pop();
                    }
                }
                ctx.saved_transforms.pop();
                ctx.saved_tints.pop();
            });
            Ok(())
        })?,
    )?;

    // UiAutoAdvance(enabled): toggle Teardown-style vertical auto-advance for
    // the rest of this frame. On (the default) every auto-advancing verb
    // (UiText/UiTextButton/UiNumberInput/UiCheckbox/…) drops the cursor below
    // itself after drawing. Off lets a script lay widgets out explicitly with
    // UiTranslate (e.g. horizontal rows) without wrapping each in UiPush/UiPop.
    // Resets to on next frame, so loaded Teardown scripts are unaffected.
    g.set(
        "UiAutoAdvance",
        lua.create_function(|_, enabled: bool| {
            with_ctx((), |ctx| ui_of(ctx).set_auto_advance(enabled));
            Ok(())
        })?,
    )?;

    // ---- Transform ----
    g.set(
        "UiTranslate",
        lua.create_function(|_, (x, y): (Option<f32>, Option<f32>)| {
            let dx = x.unwrap_or(0.0);
            let dy = y.unwrap_or(0.0);
            if dx != 0.0 || dy != 0.0 {
                with_ctx((), |ctx| ui_of(ctx).translate(dx, dy));
            }
            Ok(())
        })?,
    )?;
    g.set(
        "UiRotate",
        lua.create_function(|_, degrees: f32| {
            with_ctx((), |ctx| ui_of(ctx).rotate(degrees.to_radians()));
            Ok(())
        })?,
    )?;
    g.set(
        "UiScale",
        lua.create_function(|_, (sx, sy): (f32, Option<f32>)| {
            with_ctx((), |ctx| ui_of(ctx).scale(sx, sy.unwrap_or(sx)));
            Ok(())
        })?,
    )?;
    // UiGetScale() -> (sx, sy): the active transform's per-axis scale factors
    // in virtual-canvas space (dividing out any mod root scale installed by
    // `run_in_mod_ui_context`, matching `UiGetCursorPos` and `UiCanvasSize`).
    g.set(
        "UiGetScale",
        lua.create_function(|_, ()| {
            Ok(with_ctx((1.0, 1.0), |ctx| {
                let (sx, sy) = ui_of(ctx).current_scale();
                let inv = ctx.root_transform_inv;
                let p0 = inv.transform_point([0.0, 0.0]);
                let px = inv.transform_point([1.0, 0.0]);
                let py = inv.transform_point([0.0, 1.0]);
                let inv_sx = ((px[0] - p0[0]).hypot(px[1] - p0[1])).max(1e-6);
                let inv_sy = ((py[0] - p0[0]).hypot(py[1] - p0[1])).max(1e-6);
                (sx * inv_sx, sy * inv_sy)
            }))
        })?,
    )?;

    // ---- Color (sets tint; geometry/text drawn white is colorized) ----
    g.set(
        "UiColor",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, Option<f32>)| {
            let rgba = [r, g, b, a.unwrap_or(1.0)];
            with_ctx((), |ctx| {
                if let Some(top) = ctx.draw_color_stack.last_mut() {
                    *top = rgba;
                }
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ui_of(ctx).color(
                    rgba[0] * cf[0],
                    rgba[1] * cf[1],
                    rgba[2] * cf[2],
                    rgba[3] * cf[3],
                );
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiColorFilter",
        lua.create_function(|_, (r, g, b, a): (f32, f32, f32, Option<f32>)| {
            let mult = [r, g, b, a.unwrap_or(1.0)];
            with_ctx((), |ctx| {
                if let Some(top) = ctx.color_filter_stack.last_mut() {
                    top[0] *= mult[0];
                    top[1] *= mult[1];
                    top[2] *= mult[2];
                    top[3] *= mult[3];
                }
                let dc = *ctx.draw_color_stack.last().unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ui_of(ctx).color(dc[0] * cf[0], dc[1] * cf[1], dc[2] * cf[2], dc[3] * cf[3]);
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiResetColor",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.draw_color_stack.last_mut() {
                    *top = [1.0, 1.0, 1.0, 1.0];
                }
                let cf = *ctx
                    .color_filter_stack
                    .last()
                    .unwrap_or(&[1.0, 1.0, 1.0, 1.0]);
                ui_of(ctx).color(cf[0], cf[1], cf[2], cf[3]);
                // Teardown's UiResetColor also clears outline + shadow.
                if let Some(top) = ctx.text_style.last_mut() {
                    top.outline = None;
                    top.shadow = None;
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Alignment ----
    g.set(
        "UiAlign",
        lua.create_function(|_, spec: String| {
            with_ctx((), |ctx| {
                ui_of(ctx).align(&spec);
                if let Some(av) = ctx.align_v_stack.last_mut() {
                    for tok in spec.split_ascii_whitespace() {
                        match tok {
                            "top" => *av = 0,
                            "middle" | "center_v" => *av = 1,
                            "bottom" => *av = 2,
                            _ => {}
                        }
                    }
                }
            });
            Ok(())
        })?,
    )?;
    Ok(())
}

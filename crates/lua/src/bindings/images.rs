//! Images by file path.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Images (by file path, deferred-loaded) ----
    // UiImage(path, [w], [h]). Draws an image at the current origin (align
    // aware). `path` doubles as the atlas key: a pre-registered key (e.g. the
    // object browser's `objprev:*` thumbnails) draws immediately; any other path
    // is loaded from disk after this frame (see ImageState::flush) and appears
    // next frame. When w/h are omitted the image's natural pixel size is used
    // (0×0 → nothing drawn until the size is known — Teardown-faithful). No
    // implicit cursor advance: position is set via UiTranslate (Teardown layout).
    g.set(
        "UiImage",
        lua.create_function(
            |_,
             (key, a, b, x1, y1): (
                String,
                Option<f32>,
                Option<f32>,
                Option<f32>,
                Option<f32>,
            )| {
                with_ctx((), |ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    let (nw, nh) = image_size_of(ctx, &resolved).unwrap_or((0, 0));
                    let crop = match (a, b, x1, y1) {
                        // Teardown 5-arg crop form: UiImage(path, x0, y0, x1, y1)
                        (Some(x0), Some(y0), Some(rx1), Some(ry1)) => {
                            Some((x0, y0, (rx1 - x0).max(0.0), (ry1 - y0).max(0.0)))
                        }
                        _ => None,
                    };
                    let (dw, dh) = match crop {
                        Some((_, _, cw, ch)) => (cw, ch),
                        None => (a.unwrap_or(nw as f32), b.unwrap_or(nh as f32)),
                    };
                    if dw > 0.0 && dh > 0.0 {
                        record_item_size(ctx, dw, dh);
                        if is_scale_collapsed(ctx) {
                            return;
                        }
                        if let Some((x0, y0, cw, ch)) = crop {
                            if nw > 0 && nh > 0 {
                                let ui = ui_of(ctx);
                                let world = ui.place_rect(cw, ch);
                                let inv = ui.list().current_transform().inverse();
                                let local = inv.transform_rect_aabb(world);
                                ui.push();
                                ui.align("top left");
                                ui.translate(local.x, local.y);
                                ui.clip_rect(cw, ch, true);
                                ui.translate(-x0, -y0);
                                ui.icon(&resolved, nw as f32, nh as f32);
                                ui.pop();
                            }
                        } else {
                            ui_of(ctx).icon(&resolved, dw, dh);
                        }
                    }
                    request_image(ctx, &resolved);
                });
                Ok(())
            },
        )?,
    )?;
    // UiImageBox(path, w, h, [borderW], [borderH]).
    // Draws a 9-slice panel when either border > 0, preserving crisp unstretched
    // corners/edges via gameui's instanced nine-slice pipeline; falls back to a
    // plain stretched image when both borders are 0/omitted.
    g.set(
        "UiImageBox",
        lua.create_function(
            |_, (key, w, h, bw, bh): (String, f32, f32, Option<f32>, Option<f32>)| {
                with_ctx((), |ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    let raw_bw = bw.unwrap_or(0.0);
                    let raw_bh = bh.unwrap_or(0.0);
                    // Teardown negative borders outset the 9-slice panel beyond (w, h)
                    // (used by drop shadows like `UiImageBox("box-shadow.png", w, h, -50, -50)`).
                    let outset_x = (-raw_bw).max(0.0);
                    let outset_y = (-raw_bh).max(0.0);
                    let bw_px = raw_bw.abs().round() as u32;
                    let bh_px = raw_bh.abs().round() as u32;
                    if w > 0.0 && h > 0.0 {
                        record_item_size(ctx, w, h);
                        if is_scale_collapsed(ctx) {
                            return;
                        }
                        if bw_px > 0 || bh_px > 0 {
                            if let Some(ns_id) = nine_slice_of(ctx, &resolved, bw_px, bh_px) {
                                let ui = ui_of(ctx);
                                let world = ui.place_rect(w, h);
                                let inv = ui.list().current_transform().inverse();
                                let local = inv.transform_rect_aabb(world);
                                ui.list().nine_slice_id(
                                    ns_id,
                                    local.x - outset_x,
                                    local.y - outset_y,
                                    local.width + 2.0 * outset_x,
                                    local.height + 2.0 * outset_y,
                                    [1.0, 1.0, 1.0, 1.0],
                                );
                            } else {
                                request_nine_slice(ctx, &resolved, bw_px, bh_px);
                            }
                        } else {
                            if image_size_of(ctx, &resolved).is_some() {
                                ui_of(ctx).icon(&resolved, w, h);
                            }
                            request_image(ctx, &resolved);
                        }
                    } else if bw_px > 0 || bh_px > 0 {
                        request_nine_slice(ctx, &resolved, bw_px, bh_px);
                    } else {
                        request_image(ctx, &resolved);
                    }
                });
                Ok(())
            },
        )?,
    )?;
    // UiFillImage(path): Teardown 2.2.0 state setter (pushed/popped by UiPush/UiPop)
    // that fills subsequent `UiRect`, `UiRoundedRect`, and `UiCircle` calls with `path`.
    g.set(
        "UiFillImage",
        lua.create_function(|_, key: Option<String>| {
            with_ctx((), |ctx| {
                let resolved = key
                    .as_deref()
                    .filter(|s| !s.is_empty())
                    .map(|k| resolve_ui_path(ctx, k));
                if let Some(ref path) = resolved {
                    request_image(ctx, path);
                }
                if let Some(top) = ctx.fill_image_stack.last_mut() {
                    *top = resolved;
                }
            });
            Ok(())
        })?,
    )?;
    // UiHasImage(path) -> bool (checks both loaded GPU atlas and resolved file on disk;
    // also works when called from `init()` / `tick()` outside `draw()`).
    g.set(
        "UiHasImage",
        lua.create_function(|_, key: String| {
            let in_draw = UI.with(|c| {
                c.borrow_mut().as_mut().map(|ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    image_size_of(ctx, &resolved).is_some()
                        || (!resolved.is_empty() && std::path::Path::new(&resolved).is_file())
                })
            });
            if let Some(found) = in_draw {
                return Ok(found);
            }
            let mod_root = crate::hooks::active_mod_root();
            let resolved = resolve_ui_path_with_root(mod_root.as_deref(), &key);
            Ok(!resolved.is_empty() && std::path::Path::new(&resolved).is_file())
        })?,
    )?;
    // UiGetImageSize(path) -> (w, h) (works both inside `draw()` and from `init()`/`tick()`).
    g.set(
        "UiGetImageSize",
        lua.create_function(|_, key: String| {
            let in_draw = UI.with(|c| {
                c.borrow_mut().as_mut().map(|ctx| {
                    let resolved = resolve_ui_path(ctx, &key);
                    request_image(ctx, &resolved);
                    let (w, h) = probe_image_size_of(ctx, &resolved).unwrap_or((0, 0));
                    (w as f32, h as f32)
                })
            });
            if let Some(dims) = in_draw {
                return Ok(dims);
            }
            let mod_root = crate::hooks::active_mod_root();
            let resolved = resolve_ui_path_with_root(mod_root.as_deref(), &key);
            let (w, h) = if !resolved.is_empty() && std::path::Path::new(&resolved).is_file() {
                image::image_dimensions(&resolved).unwrap_or((0, 0))
            } else {
                (0, 0)
            };
            Ok((w as f32, h as f32))
        })?,
    )?;
    // UiUnloadImage(path). Drops the cached image (next reference re-loads). The
    // atlas slot is not reclaimed (the atlas has no reclamation) — see
    // image_cache.rs. Takes effect on the next flush; the size cache is cleared
    // immediately so a same-frame UiHasImage reflects it.
    g.set(
        "UiUnloadImage",
        lua.create_function(|_, key: String| {
            with_ctx((), |ctx| {
                let resolved = resolve_ui_path(ctx, &key);
                // SAFETY: see module safety invariant; pointer valid during draw().
                let img = unsafe { &mut *ctx.image };
                img.unloads.insert(resolved.clone());
                img.sizes.remove(&resolved);
                img.nine_slices.retain(|(p, _, _), _| p != &resolved);
            });
            Ok(())
        })?,
    )?;
    // UiImageButton(path, [w], [h]) -> pressed. Draws the image at the current
    // origin (align aware) and reports a click anywhere inside its rect. Natural
    // size when w/h omitted (no hit area until the size is known).
    g.set(
        "UiImageButton",
        lua.create_function(|_, (key, w, h): (String, Option<f32>, Option<f32>)| {
            Ok(with_ctx(false, |ctx| {
                let resolved = resolve_ui_path(ctx, &key);
                let (nw, nh) = image_size_of(ctx, &resolved).unwrap_or((0, 0));
                let dw = w.unwrap_or(nw as f32);
                let dh = h.unwrap_or(nh as f32);
                let (mx, my, clicked_flag) = (
                    ctx.input.mouse_x,
                    ctx.input.mouse_y,
                    ctx.input.mouse_clicked,
                );
                let down_flag = ctx.input.mouse_down;
                let style = ctx.text_style.last().cloned().unwrap_or_default();
                let hit = if dw > 0.0 && dh > 0.0 {
                    let ui = ui_of(ctx);
                    let rect = ui.place_rect(dw, dh);
                    let inv = ui.list().current_transform().inverse();
                    let in_clip = ui.is_in_clip_region(mx, my);
                    let hovered = pointer::reaches(ctx, inv.transform_rect_aabb(rect))
                        && in_clip
                        && rect.contains(mx, my);
                    let ui = ui_of(ctx);
                    let pressed = hovered && down_flag;
                    let filter = if pressed {
                        style.btn_press_color.or(style.btn_hover_color)
                    } else if hovered {
                        style.btn_hover_color
                    } else {
                        None
                    };
                    let [pdx, pdy] = if pressed {
                        style.btn_press_dist
                    } else {
                        [0.0, 0.0]
                    };
                    let needs_scope = filter.is_some() || pdx != 0.0 || pdy != 0.0;
                    if needs_scope {
                        ui.push();
                        if let Some(c) = filter {
                            ui.color_filter(c[0], c[1], c[2], c[3]);
                        }
                        if pdx != 0.0 || pdy != 0.0 {
                            ui.translate(pdx, pdy);
                        }
                    }
                    // Drawn even before the image has loaded: an explicit size
                    // gives a hit area now, and the renderer skips a sprite key
                    // that isn't registered yet, exactly as `UiImage` relies on.
                    ui.icon(&resolved, dw, dh);
                    if needs_scope {
                        ui.pop();
                    }
                    record_item_world_rect(ctx, dw, dh, rect);
                    hovered && clicked_flag
                } else {
                    false
                };
                request_image(ctx, &resolved);
                hit
            }))
        })?,
    )?;
    Ok(())
}

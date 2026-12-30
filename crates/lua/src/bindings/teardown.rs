//! What Teardown scripts expect beyond drawing: modals and input gating,
//! cursor, focus, sound, frames, world space and text helpers.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Teardown parity: modals, input gating, cursor, focus, world-space ----

    // UiModalBegin([force [, noNavReset]]) — begin a modal scope. Disables input
    // for everything outside the winning modal until UiModalEnd (or UiPop).
    // Passing `force = true` overrides earlier modals drawn in the same frame so
    // topmost dialogs / dropdown popups exclusively receive input.
    g.set(
        "UiModalBegin",
        lua.create_function(|_, (force, _no_nav_reset): (Option<bool>, Option<bool>)| {
            let force = force.unwrap_or(false);
            with_ctx((), |ctx| {
                if ctx.teardown_compat && !ctx.ignore_modal_arbiter {
                    let depth = ctx.modal_id_stack.len();
                    let prev_id = ctx.modal_id_stack.last().copied().unwrap_or(0);
                    let id = if !force && prev_id != 0 {
                        // Nested non-forced `UiModalBegin()` inside an already-active modal
                        // (e.g. `menu.lua` wrapping `drawOptions`/`drawExpansions`) stays
                        // inside the enclosing modal scope rather than shadowing it with a
                        // non-winning ID.
                        prev_id
                    } else {
                        MODAL_ARBITER.with(|m| m.borrow_mut().begin_modal(force))
                    };
                    ctx.modal_prev_ids.push((depth, prev_id));
                    if let Some(top) = ctx.modal_id_stack.last_mut() {
                        *top = id;
                    }
                }
                ctx.next_layer_index += 1;
                ctx.modal_depth += 1;
                ctx.layer_push_base_stack.push(ctx.saved_transforms.len());
                let ui = ui_of(ctx);
                let prev_tx = ui.list().current_transform();
                let prev_tint = ui.list().current_tint();
                let r = ui.place_rect(1.0, 1.0); // modal covers current placement area
                ui.modal_begin(r);
                let layer = ui.active_layer();
                // Preserve the active transform & tint (e.g. mod 1920x1080 virtual-canvas
                // scale and window animator fade) on the freshly pushed modal layer.
                apply_affine_to_ui(ui, prev_tx);
                ui.list().set_tint(prev_tint);
                if ctx.teardown_compat
                    && !ctx.ignore_modal_arbiter
                    && let Some(layer) = layer
                    // SAFETY: null, or valid during draw().
                    && let Some(scene) = unsafe { ctx.scene.as_mut() }
                {
                    let id = ctx.modal_id_stack.last().copied().unwrap_or(0);
                    scene.ranked_modals.push((layer, id));
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiModalEnd",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                let depth = ctx.modal_id_stack.len();
                if ctx.modal_prev_ids.last().is_some_and(|&(d, _)| d == depth) {
                    let (_, prev_id) = ctx.modal_prev_ids.pop().unwrap();
                    if let Some(top) = ctx.modal_id_stack.last_mut() {
                        *top = prev_id;
                    }
                }
                if ctx.modal_depth > 0 {
                    ctx.modal_depth -= 1;
                }
                if ctx.layer_push_base_stack.len() > 1 {
                    ctx.layer_push_base_stack.pop();
                }
                ui_of(ctx).modal_end();
            });
            Ok(())
        })?,
    )?;

    // UiDisableInput() / UiEnableInput() — toggle a flag scoped to UiPush/UiPop.
    g.set(
        "UiDisableInput",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.input_disabled_stack.last_mut() {
                    *top = true;
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiEnableInput",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.input_disabled_stack.last_mut() {
                    *top = false;
                }
            });
            Ok(())
        })?,
    )?;
    // UiReceivesInput() -> bool
    g.set(
        "UiReceivesInput",
        lua.create_function(|_, ()| {
            Ok(with_ctx(true, |ctx| {
                !is_input_disabled(ctx) && !ctx.input.mouse_consumed
            }))
        })?,
    )?;

    // UiMakeInteractive() — signal the game to enable UI interaction without
    // pausing. Must be called continuously every frame.
    g.set(
        "UiMakeInteractive",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                // SAFETY: valid during draw(); single-threaded.
                unsafe { *ctx.make_interactive = true };
            });
            Ok(())
        })?,
    )?;

    // UiSetCursorState(state) — 0=show, 1=hide, 2=hide+lock. We map 0 to
    // requesting the Default cursor; 1/2 to hiding (the game handles the
    // windowing side).
    g.set(
        "UiSetCursorState",
        lua.create_function(|_, state: i64| {
            with_ctx((), |ctx| {
                // SAFETY: valid during draw(); single-threaded.
                let cursor = unsafe { &mut *ctx.cursor };
                if state == 0 {
                    cursor.request(CursorIcon::Default);
                }
                // state 1/2: the game hides the cursor; we don't model it
                // here (the game checks the value it received).
            });
            Ok(())
        })?,
    )?;

    // UiBlur(amount) — request a backdrop blur. The game drains this after
    // draw() and applies `UiRenderer::blur_backdrop`. Teardown's `UiBlur` is a
    // Gaussian screen blur (not a focus blur).
    g.set(
        "UiBlur",
        lua.create_function(|_, amount: f32| {
            let amt = amount.clamp(0.0, 1.0);
            with_ctx((), |ctx| {
                // SAFETY: valid during draw(); single-threaded.
                unsafe { *ctx.blur_request = Some(amt) };
                push_blur_layer(ctx, amt);
            });
            Ok(())
        })?,
    )?;

    // UiGetCursorPos() -> x, y — returns the current UI drawing cursor origin
    // in root/virtual-canvas coordinates (Teardown semantics).
    g.set(
        "UiGetCursorPos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let c = ui_of(ctx).cursor();
                let [vx, vy] = ctx.root_transform_inv.transform_point(c);
                (vx, vy)
            }))
        })?,
    )?;
    // UiSound(path [, volume, pitch, pan]) — queue a UI sound effect.
    g.set(
        "UiSound",
        lua.create_function(
            |_, (path, volume, _pitch, _pan): (String, Option<f32>, Option<f32>, Option<f32>)| {
                with_ctx((), |ctx| {
                    let resolved = resolve_ui_path(ctx, &path);
                    ctx.ui_sounds
                        .push((resolved, volume.unwrap_or(1.0).clamp(0.0, 2.0)));
                });
                Ok(())
            },
        )?,
    )?;
    // Teardown cursor-state constants.
    g.set("UI_CURSOR_SHOW", 0i64)?;
    g.set("UI_CURSOR_HIDE", 1i64)?;
    g.set("UI_CURSOR_HIDE_AND_LOCK", 2i64)?;

    // UiBackgroundBlur(amount) — per-shape frosted backdrop blur state (scoped
    // to UiPush/UiPop, consumed by UiRect/UiRoundedRect). Distinct from
    // full-screen `UiBlur(amount)` so dropdown cards never blur the Options
    // modal behind them or split the layer stack mid-UiPush.
    g.set(
        "UiBackgroundBlur",
        lua.create_function(|_, amount: Option<f32>| {
            let amt = amount.unwrap_or(0.0).clamp(0.0, 1.0);
            with_ctx((), |ctx| {
                if let Some(top) = ctx.bg_blur_stack.last_mut() {
                    *top = amt;
                }
            });
            Ok(())
        })?,
    )?;
    // UiSoundLoop(path [, volume, pitch]) — per-frame UI looping sound keepalive.
    // Do NOT push into one-shot `ui_sounds` (calling it every frame at 240 Hz
    // would stack hundreds of overlapping copies).
    g.set(
        "UiSoundLoop",
        lua.create_function(
            |_, (_path, _volume, _pitch): (String, Option<f32>, Option<f32>)| Ok(()),
        )?,
    )?;
    // UiMute(amount [, music]) — mute game audio and optionally music for the next frame.
    g.set(
        "UiMute",
        lua.create_function(|_, (amount, _music): (Option<f32>, Option<bool>)| {
            let amt = amount.unwrap_or(0.0).clamp(0.0, 1.0);
            with_ctx((), |ctx| {
                ctx.mute_amount = amt;
            });
            Ok(())
        })?,
    )?;
    // UiGetItemSize() -> w, h
    g.set(
        "UiGetItemSize",
        lua.create_function(|_, ()| Ok(with_ctx((0.0f32, 0.0f32), |ctx| ctx.last_item_size)))?,
    )?;
    // UiAutoTranslate(value)
    g.set(
        "UiAutoTranslate",
        lua.create_function(|_, value: Option<bool>| {
            with_ctx((), |ctx| {
                ctx.auto_translate = value.unwrap_or(false);
            });
            Ok(())
        })?,
    )?;
    // UiBeginFrame() / UiResetFrame() / UiFrameOccupy(w, h) / UiEndFrame() / UiFrameSkipItem(skip)
    g.set(
        "UiBeginFrame",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                ctx.frame_stack.push(UiFrameBounds::default());
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiResetFrame",
        lua.create_function(|_, ()| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.frame_stack.last_mut() {
                    *top = UiFrameBounds::default();
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiFrameOccupy",
        lua.create_function(|_, (w, h): (f32, f32)| {
            with_ctx((), |ctx| {
                record_item_size(ctx, w.max(0.0), h.max(0.0));
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiEndFrame",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0f32, 0.0f32), |ctx| {
                let (w, h) = ctx
                    .frame_stack
                    .pop()
                    .map(|f| f.size())
                    .unwrap_or((0.0, 0.0));
                let new_len = ctx.frame_stack.len();
                for lim in &mut ctx.frame_skip_limit_stack {
                    *lim = (*lim).min(new_len);
                }
                ctx.last_item_size = (w, h);
                (w, h)
            }))
        })?,
    )?;
    g.set(
        "UiFrameSkipItem",
        lua.create_function(|_, skip: Option<bool>| {
            with_ctx((), |ctx| {
                let depth = ctx.frame_stack.len();
                if let Some(top) = ctx.frame_skip_limit_stack.last_mut() {
                    if skip.unwrap_or(false) {
                        *top = depth;
                    } else {
                        *top = (*top).min(depth.saturating_sub(1));
                    }
                }
            });
            Ok(())
        })?,
    )?;
    // UiGetFrameNo() -> frameNo (constant within a single rendered frame;
    // incremented once per frame by `advance_frame_no()`).
    g.set(
        "UiGetFrameNo",
        lua.create_function(|_, ()| Ok(current_frame_no()))?,
    )?;
    // UiGetLanguage() -> index (0 = English, synced with options.game.language)
    g.set(
        "UiGetLanguage",
        lua.create_function(|_, ()| Ok(crate::hooks::current_language()))?,
    )?;

    // UiGetRelativePos() -> (x, y): cursor position relative to the current
    // UiWindow origin (or canvas origin when no UiWindow is active), in virtual
    // canvas coordinates.
    g.set(
        "UiGetRelativePos",
        lua.create_function(|_, ()| {
            Ok(with_ctx((0.0_f32, 0.0_f32), |ctx| {
                let inv = ctx.root_transform_inv;
                let ui = ui_of(ctx);
                let c = ui.cursor();
                let [vx, vy] = inv.transform_point(c);
                match ui.current_window_rect() {
                    Some(w) => {
                        let vw = inv.transform_rect_aabb(w);
                        (vx - vw.x, vy - vw.y)
                    }
                    None => (vx, vy),
                }
            }))
        })?,
    )?;

    // UiIsInCurrentWindow(x, y) -> bool (canvas coords)
    g.set(
        "UiIsInCurrentWindow",
        lua.create_function(|_, (x, y): (f32, f32)| {
            Ok(with_ctx(true, |ctx| {
                match ui_of(ctx).current_window_rect() {
                    Some(r) => ctx.root_transform_inv.transform_rect_aabb(r).contains(x, y),
                    None => true, // no window active: everything is "in" it
                }
            }))
        })?,
    )?;

    // UiIsFullyClipped(w, h) -> bool — true when the rect at the current
    // cursor position is fully outside the clip region.
    g.set(
        "UiIsFullyClipped",
        lua.create_function(|_, (w, h): (f32, f32)| {
            Ok(with_ctx(false, |ctx| {
                ui_of(ctx).is_rect_fully_clipped(w, h)
            }))
        })?,
    )?;

    // UiForceFocus(id) — force focus onto a component by string id.
    //
    // In Teardown (`teardown_compat`), `UiForceFocus` / `UiIsComponentInFocus`
    // belong to the gamepad/keyboard navigation system (never `UiTextInput`,
    // which takes an explicit `focus` arg). Routing `UiForceFocus("ITEM_...")`
    // into `wgpu-gameui`'s widget `FocusState` leaves a sticky phantom nav
    // focus across frames while using a mouse (`LastInputDevice() == 1`),
    // causing `UiList` to overwrite the mouse-hovered `focusedComponentIdx`
    // with the stale focused row (breaking dropdown selection). Keep Teardown
    // nav focus inactive in mouse mode and isolated from `UiTextInput`'s
    // `FocusState`.
    g.set(
        "UiForceFocus",
        lua.create_function(|_, id: Option<String>| {
            with_ctx((), |ctx| {
                if ctx.teardown_compat {
                    return;
                }
                if let Some(id) = id.filter(|s| !s.is_empty()) {
                    let fid = focus_id_from_str(&id);
                    // SAFETY: valid during draw(); single-threaded.
                    unsafe { (*ctx.focus).request(fid) };
                }
            });
            Ok(())
        })?,
    )?;
    // UiFocusedComponentId() -> string|nil
    g.set(
        "UiFocusedComponentId",
        lua.create_function(|_, ()| {
            Ok(with_ctx(None, |ctx| {
                if ctx.teardown_compat {
                    return None;
                }
                // SAFETY: valid during draw(); single-threaded.
                let focused = unsafe { (*ctx.focus).focused() };
                focused.map(|fid| fid.to_string())
            }))
        })?,
    )?;
    // UiIsComponentInFocus(id) -> bool
    g.set(
        "UiIsComponentInFocus",
        lua.create_function(|_, id: Option<String>| {
            let Some(id) = id.filter(|s| !s.is_empty()) else {
                return Ok(false);
            };
            Ok(with_ctx(false, |ctx| {
                if ctx.teardown_compat {
                    return false;
                }
                let fid = focus_id_from_str(&id);
                // SAFETY: valid during draw(); single-threaded.
                unsafe { (*ctx.focus).focused() == Some(fid) }
            }))
        })?,
    )?;
    // UiFocusedComponentRect([n]) -> w, h, x, y — last-drawn focused widget
    // rect. The `n` (parent group) arg is accepted but ignored (we don't
    // model nav groups).
    g.set(
        "UiFocusedComponentRect",
        lua.create_function(|_, _n: Option<i64>| {
            Ok(with_ctx(
                (0.0f32, 0.0f32, 0.0f32, 0.0f32),
                |ctx| match ctx.focused_widget_rect {
                    Some(r) => (r.width, r.height, r.x, r.y),
                    None => (0.0, 0.0, 0.0, 0.0),
                },
            ))
        })?,
    )?;

    // UiWorldToPixel(point) -> x, y, distance — project a 3D world point to UI
    // pixel coords. `point` is a table {x=, y=, z=} or {1=, 2=, 3=}.
    g.set(
        "UiWorldToPixel",
        lua.create_function(|_, point: LuaTable| {
            Ok(with_ctx((0.0f32, 0.0f32, 0.0f32), |ctx| {
                let px = point
                    .get::<f32>("x")
                    .or_else(|_| point.get(1))
                    .unwrap_or(0.0);
                let py = point
                    .get::<f32>("y")
                    .or_else(|_| point.get(2))
                    .unwrap_or(0.0);
                let pz = point
                    .get::<f32>("z")
                    .or_else(|_| point.get(3))
                    .unwrap_or(0.0);
                // Project into real logical viewport pixels (matching `view_proj`'s
                // render viewport), then invert `current_transform()` into the caller's
                // local UI space (handling virtual 1920×1080 scaling, letterboxing, and
                // any active `UiTranslate`/`UiScale`/`UiWindow` in one step).
                match wgpu_gameui::world_to_screen(
                    [px, py, pz],
                    &ctx.view_proj,
                    ctx.viewport.0,
                    ctx.viewport.1,
                ) {
                    Some((sx, sy, w)) => {
                        let inv = ui_of(ctx).list().current_transform().inverse();
                        let [lx, ly] = inv.transform_point([sx, sy]);
                        (lx, ly, w)
                    }
                    None => (0.0, 0.0, -1.0), // behind camera
                }
            }))
        })?,
    )?;

    // UiPixelToWorld(x, y) -> Vec(dx, dy, dz) — unproject a UI pixel (in the
    // caller's current local UI coordinate space) to a unit world-space ray
    // direction from the camera.
    g.set(
        "UiPixelToWorld",
        lua.create_function(|lua, (x, y): (f32, f32)| {
            let dir = with_ctx([0.0f32, 0.0, -1.0], |ctx| {
                // Convert local UI `(x, y)` into real logical viewport pixels first so
                // virtual-canvas scaling, letterboxing, and nested `UiTranslate`/`UiScale`
                // are exact inverses of `UiWorldToPixel`.
                let [sx, sy] = ui_of(ctx)
                    .list()
                    .current_transform()
                    .transform_point([x, y]);
                let ndc_x = 2.0 * sx / ctx.viewport.0.max(1.0) - 1.0;
                let ndc_y = 1.0 - 2.0 * sy / ctx.viewport.1.max(1.0);
                unproject_ray_dir(&ctx.view_proj, ndc_x, ndc_y)
            });
            let t = lua.create_table_with_capacity(3, 0)?;
            t.raw_set(1, dir[0])?;
            t.raw_set(2, dir[1])?;
            t.raw_set(3, dir[2])?;
            Ok(t)
        })?,
    )?;

    // ---- Teardown parity: text helpers ----

    // UiTextDisableWildcards(disable) — no-op stub. We don't support [[icon]]
    // wildcard markup, so this is always a no-op.
    g.set(
        "UiTextDisableWildcards",
        lua.create_function(|_, disable: bool| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.disable_wildcards = disable;
                }
            });
            Ok(())
        })?,
    )?;

    // UiTextUniformHeight(uniform) — toggle fixed line height.
    g.set(
        "UiTextUniformHeight",
        lua.create_function(|_, uniform: bool| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.uniform_height = uniform;
                }
            });
            Ok(())
        })?,
    )?;

    // UiGetSymbolsCount(text) -> int — UTF-8 grapheme cluster count.
    g.set(
        "UiGetSymbolsCount",
        lua.create_function(|_, text: String| {
            use unicode_segmentation::UnicodeSegmentation;
            Ok(text.graphemes(true).count() as i64)
        })?,
    )?;

    // UiTextSymbolsSub(text, from, to) -> string — grapheme-aware substring.
    // Teardown uses 1-based indices.
    g.set(
        "UiTextSymbolsSub",
        lua.create_function(|_, (text, from, to): (String, i64, i64)| {
            use unicode_segmentation::UnicodeSegmentation;
            let graphemes: Vec<&str> = text.graphemes(true).collect();
            let from = (from.max(1) as usize).min(graphemes.len() + 1);
            let to = (to.max(0) as usize).min(graphemes.len());
            if from > to {
                return Ok(String::new());
            }
            Ok(graphemes[from - 1..to].concat())
        })?,
    )?;
    Ok(())
}

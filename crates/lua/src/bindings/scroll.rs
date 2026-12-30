//! Scroll areas.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Scroll area (non-Teardown extension, backed by ScrollView) ----
    // UiBeginScroll(id, vw, vh, content_w, content_h) -> ox, oy, inner_w, inner_h.
    // Opens a clipped, scrollable viewport at the current origin. The caller then
    // draws content in **content-local coords** (0..content_h), and content
    // outside the viewport is clipped/scrolled. Must be matched by UiEndScroll.
    g.set(
        "UiBeginScroll",
        lua.create_function(|_, (id, vw, vh, cw, ch): (String, f32, f32, f32, f32)| {
            Ok(with_ctx((0.0f32, 0.0f32, 0.0f32, 0.0f32), |ctx| {
                // Pull the raw pointers out first so the field borrows of
                // `ctx.input` / `ctx.scroll_stack` below don't alias them.
                let ui_ptr = ctx.ui;
                let scroll_ptr = ctx.scroll_states;
                // SAFETY: both valid for the active draw() window (module
                // invariant); single-threaded; not otherwise aliased here.
                let ui = unsafe { &mut *ui_ptr };
                let states = unsafe { &mut *scroll_ptr };

                // `place_rect` yields a WORLD rect (alignment offset +
                // active transform applied). If we hand that to ScrollView,
                // its internal `push_clip` transforms it a SECOND time,
                // landing the clip at 2× the intended position (the "tree
                // invisible / wonky positions" bug). Instead recover the
                // LOCAL rect (alignment offset preserved, transform peeled
                // off) via the inverse, so `push_clip` transforms it exactly
                // once. The scrollbar hit-tests and content drawing all run
                // in this same local space — so localize the mouse to match.
                let world = ui.place_rect(vw, vh);
                let m = ui.list().current_transform();
                let inv = m.inverse();
                let (viewport_local, mut local_input) = localize(inv, world, &ctx.input);
                let outer_consumed = ctx.input.mouse_consumed;
                let area = pointer::open_area(ctx, viewport_local);
                // SAFETY: as above; borrowed again after the call used it.
                let ui = unsafe { &mut *ui_ptr };
                local_input.mouse_consumed |= area.covered;
                let state = states.entry(id.clone()).or_default();
                state.content_size = [cw, ch];
                let view = ScrollView::new(viewport_local);
                let begun = view.begin(state, ui.list(), &mut local_input);
                // Propagate wheel consumption back to the real input so outer
                // scrollables / widgets don't also react to the same wheel.
                ctx.input.scroll_consumed = local_input.scroll_consumed;
                ctx.input.scroll_delta = local_input.scroll_delta;
                // The content doesn't see the mouse where the region doesn't,
                // or where a floating scrollbar thumb lies over it.
                ctx.input.mouse_consumed = local_input.mouse_consumed;
                let result = (
                    state.offset[0],
                    state.offset[1],
                    begun.inner.width,
                    begun.inner.height,
                );
                let layer = ui.active_layer();
                ctx.scroll_stack.push(OpenScroll {
                    id,
                    viewport: viewport_local,
                    transform: m,
                    begun,
                    area,
                    outer_consumed,
                    layer,
                });
                result
            }))
        })?,
    )?;
    // UiScrollRevealY(id, top, bottom, viewport_h, content_h): minimally adjust
    // a named scroll area's persistent Y offset so the content range is visible.
    // This is intentionally called before UiBeginScroll, which makes it usable
    // for virtualized lists whose target row is not currently being drawn.
    g.set(
        "UiScrollRevealY",
        lua.create_function(
            |_, (id, top, bottom, viewport_h, content_h): (String, f32, f32, f32, f32)| {
                with_ctx((), |ctx| {
                    let states = unsafe { &mut *ctx.scroll_states };
                    let state = states.entry(id).or_default();
                    state.content_size[1] = content_h;
                    state.scroll_range_into_view(1, top, bottom, viewport_h);
                });
                Ok(())
            },
        )?,
    )?;
    g.set(
        "UiEndScroll",
        lua.create_function(|lua, ()| {
            with_ctx((), |ctx| {
                let Some(open) = ctx.scroll_stack.pop() else {
                    log::warn!("UiEndScroll called without a matching UiBeginScroll — ignored");
                    return;
                };
                if open.area.in_scene {
                    pointer::close_area(ctx);
                }
                ctx.input.mouse_consumed = open.outer_consumed;
                let ui_ptr = ctx.ui;
                let scroll_ptr = ctx.scroll_states;
                // SAFETY: see UiBeginScroll.
                let ui = unsafe { &mut *ui_ptr };
                let states = unsafe { &mut *scroll_ptr };
                if let Some(state) = states.get_mut(&open.id) {
                    // The viewport is in local space (see UiBeginScroll); the
                    // bar hit-tests run against it, so localize the mouse into
                    // the same space using the begin-time transform.
                    let (_, mut local_input) =
                        localize(open.transform.inverse(), open.viewport, &ctx.input);
                    local_input.mouse_consumed |= open.area.covered;
                    ScrollView::new(open.viewport).end(
                        state,
                        ui.list(),
                        &wgpu_gameui::StyleResolver::new(&theme_of(lua)),
                        &local_input,
                        open.begun,
                    );
                }
            });
            Ok(())
        })?,
    )?;
    Ok(())
}

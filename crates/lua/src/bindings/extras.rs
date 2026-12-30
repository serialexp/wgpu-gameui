//! Widgets Teardown has no verb for: bars, banners, groups, tabs, pickers,
//! tooltips and toasts.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Beyond-Teardown: non-interactive widgets ----
    // These widgets draw through a StyleResolver and don't need input/focus.

    // UiSeparator([orientation]) — draw a horizontal (0) or vertical (1) rule.
    // Defaults to horizontal. Advances the cursor by the separator thickness.
    g.set(
        "UiSeparator",
        lua.create_function(|lua, orientation: Option<i64>| {
            with_ctx((), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = unsafe { &mut *ctx.ui };
                let thickness = style.scalar(StyleKey::BorderWidth).max(1.0);
                let w = ctx.screen.0; // full width by default
                let (width, height) = match orientation.unwrap_or(0) {
                    1 => (thickness, theme.list_row_height), // vertical: one row tall
                    _ => (w, thickness),                     // horizontal: full width, thin
                };
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let list = ui.list();
                let sep = match orientation.unwrap_or(0) {
                    1 => Separator::vertical(),
                    _ => Separator::horizontal(),
                };
                sep.draw(local, list, &style);
                ui_of(ctx).advance_cursor(height);
            });
            Ok(())
        })?,
    )?;

    // UiProgressBar(value, [w], [h], [show_text], [mode]) — draw a progress bar.
    // `value` is 0.0..=1.0 (or elapsed seconds when `mode == "indeterminate"`).
    // `mode` may be `"accent"` / `"solid"` (Forge accent fill across the full
    // range, for neutral/loading progress) or `"indeterminate"` (sweeping accent
    // shimmer). Defaults to stat-banded fill. Advances the cursor by height.
    g.set(
        "UiProgressBar",
        lua.create_function(
            |lua,
             (value, w, h, show_text, mode): (
                f32,
                Option<f32>,
                Option<f32>,
                Option<bool>,
                Option<String>,
            )| {
                with_ctx((), |ctx| {
                    let theme = theme_of(lua);
                    let style = StyleResolver::new(&theme);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let height = h.unwrap_or(22.0).max(1.0);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let local = inv.transform_rect_aabb(world);
                    let list = ui.list();
                    let bar = match mode.as_deref() {
                        Some("indeterminate") => {
                            let elapsed = std::time::Duration::from_secs_f32(value.max(0.0));
                            ProgressBar::indeterminate(indeterminate_step(elapsed))
                        }
                        Some("accent" | "solid") => ProgressBar::new(value.clamp(0.0, 1.0))
                            .with_fill(ProgressFill::Solid(StyleKey::Accent))
                            .with_text(show_text.unwrap_or(false)),
                        _ => ProgressBar::new(value.clamp(0.0, 1.0))
                            .with_text(show_text.unwrap_or(false)),
                    };
                    bar.draw(local, list, &style);
                    ui_of(ctx).advance_cursor(height);
                });
                Ok(())
            },
        )?,
    )?;

    // UiSpinner(radius, phase, [sweep]) — draw gameui's Forge busy spinner
    // (subtle track ring + rotating accent arc) centered at the aligned box of
    // size `2*radius × 2*radius`. Does not advance the cursor.
    g.set(
        "UiSpinner",
        lua.create_function(|lua, (radius, phase, sweep): (f32, f32, Option<f32>)| {
            with_ctx((), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let r = radius.max(2.0);
                let d = r * 2.0;
                let ui = unsafe { &mut *ctx.ui };
                let world = ui.place_rect(d, d);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let center = (local.x + local.width * 0.5, local.y + local.height * 0.5);
                busy_spinner(ui.list(), &style, center, r, phase, sweep.unwrap_or(1.8));
            });
            Ok(())
        })?,
    )?;

    // UiBanner(severity, message, [title], [w], [action]) -> pressed — draw a
    // severity banner, with an optional action key at its trailing edge.
    // severity: 0=info, 1=success, 2=warning, 3=error. Advances cursor by its
    // measured height; returns whether the action was pressed.
    g.set(
        "UiBanner",
        lua.create_function(
            |lua,
             (severity, message, title, w, action): (
                i64,
                String,
                Option<String>,
                Option<f32>,
                Option<String>,
            )| {
                Ok(with_ctx(false, |ctx| {
                    let theme = theme_of(lua);
                    let style = StyleResolver::new(&theme);
                    // SAFETY: valid during draw() (module invariant); not aliased.
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(300.0).max(1.0);
                    let sev = match severity {
                        1 => Severity::Success,
                        2 => Severity::Warning,
                        3 => Severity::Error,
                        _ => Severity::Info,
                    };
                    let mut banner = Banner::new(sev, &message);
                    if let Some(t) = &title {
                        banner = banner.with_title(t);
                    }
                    if let Some(a) = &action {
                        banner = banner.action(a);
                    }
                    let height = banner.measure_height(ui.list(), &style, width);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let pressed =
                        pointer::draw_widget(ctx, &theme, &input, |cx| banner.draw(rect, cx))
                            && !is_input_disabled(ctx);
                    ui_of(ctx).advance_cursor(height);
                    pressed
                }))
            },
        )?,
    )?;

    // UiGroupBegin(title, [w], [h]) -> content_rect {x, y, w, h}
    // Begins a titled group container. Caller draws children inside the
    // returned content rect, then calls UiGroupEnd(). The group auto-advances
    // by the full outer height.
    g.set(
        "UiGroupBegin",
        lua.create_function(|lua, (title, w, h): (String, Option<f32>, Option<f32>)| {
            with_ctx(Ok(LuaValue::Nil), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = unsafe { &mut *ctx.ui };
                let width = w.unwrap_or(300.0).max(1.0);
                let height = h.unwrap_or(120.0).max(1.0);
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let list = ui.list();
                let content = Group::new(&title).draw(local, list, &style);
                // Store the group info for UiGroupEnd to advance cursor.
                // We push onto a group stack stored in... we don't have one.
                // For now, advance by height and return content rect.
                ui_of(ctx).advance_cursor(height);
                let t = lua.create_table()?;
                t.set("x", content.x)?;
                t.set("y", content.y)?;
                t.set("w", content.width)?;
                t.set("h", content.height)?;
                Ok(LuaValue::Table(t))
            })
        })?,
    )?;

    // UiGroupEnd() — end a group scope. In Teardown, UiGroupBegin pushes
    // layout state. We simplify: the group is self-contained so this is a
    // no-op (cursor was already advanced by UiGroupBegin).
    g.set("UiGroupEnd", lua.create_function(|_, ()| Ok(()))?)?;

    // UiPanel([w], [h]) — draw a plain panel at the current cursor position.
    // Advances cursor by height.
    g.set(
        "UiPanel",
        lua.create_function(|lua, (w, h): (Option<f32>, Option<f32>)| {
            with_ctx((), |ctx| {
                let theme = theme_of(lua);
                let style = StyleResolver::new(&theme);
                let ui = unsafe { &mut *ctx.ui };
                let width = w.unwrap_or(200.0).max(1.0);
                let height = h.unwrap_or(60.0).max(1.0);
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                let list = ui.list();
                // `draw` returns the content rect; `UiPanel` is a bare frame the
                // script fills itself via the cursor, so it has no use for it.
                Panel::new().draw(local, list, &style);
                ui_of(ctx).advance_cursor(height);
            });
            Ok(())
        })?,
    )?;

    // ---- Beyond-Teardown: interactive widgets ----

    // UiTabs(labels, active, [w], [h]) -> {clicked, rect{x,y,w,h}}
    // `labels` is an array-table of strings. `active` is the 1-based index of
    // the active tab (matching the 1-based `clicked` return). Returns which tab
    // was clicked (nil if none) and the tab bar rect. Advances cursor by tab
    // height.
    g.set(
        "UiTabs",
        lua.create_function(
            |lua, (labels, active, w, h): (LuaTable, usize, Option<f32>, Option<f32>)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(300.0).max(1.0);
                    let height = h.unwrap_or(theme.dock_tab_height).max(1.0);
                    // Collect label strings
                    let mut label_vec: Vec<String> = Vec::new();
                    for entry in labels.sequence_values::<String>() {
                        label_vec.push(entry.unwrap_or_default());
                    }
                    let label_refs: Vec<&str> = label_vec.iter().map(|s| s.as_str()).collect();
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let input = pointer::input_in(ctx, rect, input);
                    let list = ui_of(ctx).list();
                    let style = StyleResolver::new(&theme);
                    // Lua passes a 1-based active index (symmetric with the
                    // 1-based `clicked` return); the widget wants 0-based.
                    let active0 = active.saturating_sub(1);
                    let out =
                        Tabs::new(&label_refs).draw(rect, active0, list, &style, &input, None);
                    ui_of(ctx).advance_cursor(height);
                    let t = lua.create_table()?;
                    t.set("clicked", out.clicked.map(|c| c as i64 + 1))?; // 1-based for Lua
                    let rt = lua.create_table()?;
                    rt.set("x", out.rect.x)?;
                    rt.set("y", out.rect.y)?;
                    rt.set("w", out.rect.width)?;
                    rt.set("h", out.rect.height)?;
                    t.set("rect", rt)?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    // UiColorPicker(hsva, id, [w], [h]) -> {hsva, rgba, changed, dragging}
    // `hsva` is an array-table {h, s, v, a}. `id` is a unique integer for
    // drag arbitration. Returns the (possibly updated) color. Advances cursor
    // by height.
    g.set(
        "UiColorPicker",
        lua.create_function(
            |lua, (hsva, id, w, h): (LuaTable, i64, Option<f32>, Option<f32>)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let height = h.unwrap_or(180.0).max(1.0);
                    let h_val = hsva.get::<f32>(1).unwrap_or(0.0);
                    let s_val = hsva.get::<f32>(2).unwrap_or(1.0);
                    let v_val = hsva.get::<f32>(3).unwrap_or(1.0);
                    let a_val = hsva.get::<f32>(4).unwrap_or(1.0);
                    let color = Hsva {
                        h: h_val.clamp(0.0, 360.0),
                        s: s_val.clamp(0.0, 1.0),
                        v: v_val.clamp(0.0, 1.0),
                        a: a_val.clamp(0.0, 1.0),
                    };
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let drag = unsafe { &mut *ctx.drag_capture };
                    let out = pointer::draw_widget(ctx, &theme, &input, |cx| {
                        ColorPicker::new().with_alpha(true).draw(
                            color,
                            id as DragId,
                            drag,
                            rect,
                            cx,
                        )
                    });
                    ui_of(ctx).advance_cursor(height);
                    let t = lua.create_table()?;
                    let hsva_t = lua.create_table()?;
                    hsva_t.set(1, out.hsva.h)?;
                    hsva_t.set(2, out.hsva.s)?;
                    hsva_t.set(3, out.hsva.v)?;
                    hsva_t.set(4, out.hsva.a)?;
                    t.set("hsva", hsva_t)?;
                    let rgba_t = lua.create_table()?;
                    rgba_t.set(1, out.rgba[0])?;
                    rgba_t.set(2, out.rgba[1])?;
                    rgba_t.set(3, out.rgba[2])?;
                    rgba_t.set(4, out.rgba[3])?;
                    t.set("rgba", rgba_t)?;
                    t.set("changed", out.changed)?;
                    t.set("dragging", out.dragging)?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    // UiDragHandle(id, [w], [h], [label]) -> {dragging, started, released, delta_x, delta_y}
    // A draggable grab-zone. `id` is a unique integer for drag arbitration.
    // Advances cursor by height.
    g.set(
        "UiDragHandle",
        lua.create_function(
            |lua, (id, w, h, label): (i64, Option<f32>, Option<f32>, Option<String>)| {
                with_ctx(Ok(LuaValue::Nil), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let height = h.unwrap_or(24.0).max(1.0);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let drag = unsafe { &mut *ctx.drag_capture };
                    let mut handle = DragHandle::new();
                    if let Some(lbl) = &label {
                        handle = handle.with_label(lbl);
                    }
                    let out = pointer::draw_widget(ctx, &theme, &input, |cx| {
                        handle.draw(id as DragId, drag, rect, cx)
                    });
                    ui_of(ctx).advance_cursor(height);
                    let t = lua.create_table()?;
                    t.set("dragging", out.dragging)?;
                    t.set("started", out.started)?;
                    t.set("released", out.released)?;
                    t.set("delta_x", out.delta[0])?;
                    t.set("delta_y", out.delta[1])?;
                    Ok(LuaValue::Table(t))
                })
            },
        )?,
    )?;

    // UiRadioGroup(options, selected, [w], [h], [focus_id]) -> new_selected or nil
    // `options` is an array-table of strings. `selected` is the 0-based index
    // of the currently-selected option. Returns the new index if it changed
    // this frame, or nil. Advances cursor by total group height.
    g.set(
        "UiRadioGroup",
        lua.create_function(
            |lua,
             (options, selected, w, h, focus_id): (
                LuaTable,
                usize,
                Option<f32>,
                Option<f32>,
                Option<i64>,
            )| {
                with_ctx(Ok(None), |ctx| {
                    let theme = theme_of(lua);
                    let ui = unsafe { &mut *ctx.ui };
                    let width = w.unwrap_or(200.0).max(1.0);
                    let style = StyleResolver::new(&theme);
                    let font_size = style.scalar(StyleKey::FontSize);
                    let spacing = style.scalar(StyleKey::Spacing);
                    // Collect option strings
                    let mut opt_vec: Vec<String> = Vec::new();
                    for entry in options.sequence_values::<String>() {
                        opt_vec.push(entry.unwrap_or_default());
                    }
                    let option_count = opt_vec.len();
                    let opt_refs: Vec<&str> = opt_vec.iter().map(|s| s.as_str()).collect();
                    let row_h = font_size + 8.0;
                    let total_h =
                        option_count as f32 * row_h + (option_count.max(1) - 1) as f32 * spacing;
                    let height = h.unwrap_or(total_h).max(1.0);
                    let world = ui.place_rect(width, height);
                    let inv = ui.list().current_transform().inverse();
                    let (rect, input) = localize(inv, world, &ctx.input);
                    let mut rg = RadioGroup::new(&opt_refs);
                    if let Some(fid) = focus_id {
                        rg = rg.focusable(fid as FocusId);
                    }
                    let new_sel =
                        pointer::draw_widget(ctx, &theme, &input, |cx| rg.draw(selected, rect, cx));
                    ui_of(ctx).advance_cursor(height);
                    Ok(new_sel)
                })
            },
        )?,
    )?;

    // UiHitZone([w], [h]) -> {hovered, pressed, clicked, released, right_clicked,
    //   middle_clicked, double_clicked, held, scroll_delta, local_x, local_y}
    // A zero-draw sensor region. Advances cursor by height.
    g.set(
        "UiHitZone",
        lua.create_function(|lua, (w, h): (Option<f32>, Option<f32>)| {
            with_ctx(Ok(LuaValue::Nil), |ctx| {
                let ui = unsafe { &mut *ctx.ui };
                let width = w.unwrap_or(100.0).max(1.0);
                let height = h.unwrap_or(100.0).max(1.0);
                let world = ui.place_rect(width, height);
                let inv = ui.list().current_transform().inverse();
                let (local, input) = localize(inv, world, &ctx.input);
                let input = pointer::input_in(ctx, local, input);
                let out = HitZone::new().test(local, &input);
                ui_of(ctx).advance_cursor(height);
                let t = lua.create_table()?;
                t.set("hovered", out.hovered)?;
                t.set("pressed", out.pressed)?;
                t.set("clicked", out.clicked)?;
                t.set("released", out.released)?;
                t.set("right_clicked", out.right_clicked)?;
                t.set("middle_clicked", out.middle_clicked)?;
                t.set("double_clicked", out.double_clicked)?;
                t.set("held", out.held)?;
                t.set("scroll_delta", out.scroll_delta)?;
                if let Some(pos) = out.local_pos {
                    t.set("local_x", pos[0])?;
                    t.set("local_y", pos[1])?;
                }
                Ok(LuaValue::Table(t))
            })
        })?,
    )?;

    // ---- Beyond-Teardown: tooltip and toast ----

    // UiTooltip(text, [title]) — register a tooltip at the current cursor
    // position. The tooltip appears when the cursor hovers over the registered
    // rect for the configured delay. Call each frame to keep the region active.
    g.set(
        "UiTooltip",
        lua.create_function(|_, (text, title): (String, Option<String>)| {
            with_ctx((), |ctx| {
                let ui = unsafe { &mut *ctx.ui };
                // Register a tooltip region at the current cursor position.
                // We use a small rect at the cursor to serve as the hover zone.
                let world = ui.place_rect(1.0, 1.0);
                let inv = ui.list().current_transform().inverse();
                let local = inv.transform_rect_aabb(world);
                // The tooltip layer needs a Region that covers the widget
                // area. We use the last placed rect as the hover zone.
                // Actually, we need to know the widget size. For simplicity,
                // we use the current cursor position and a default size.
                let content = if let Some(t) = title {
                    TooltipContent::text_with_title(t, text)
                } else {
                    TooltipContent::text(text)
                };
                // SAFETY: pointer valid during draw()
                unsafe { (*ctx.tooltip_layer).register(local, content) };
            });
            Ok(())
        })?,
    )?;

    // UiToast(severity, message, [title], [ttl]) — push a toast notification.
    // severity: 0=info, 1=success, 2=warning, 3=error. ttl defaults to 4.0s.
    g.set(
        "UiToast",
        lua.create_function(
            |_, (severity, message, title, ttl): (i64, String, Option<String>, Option<f32>)| {
                with_ctx((), |ctx| {
                    let sev = match severity {
                        1 => Severity::Success,
                        2 => Severity::Warning,
                        3 => Severity::Error,
                        _ => Severity::Info,
                    };
                    let mut toast = Toast::new(sev, message);
                    if let Some(t) = title {
                        toast = toast.with_title(t);
                    }
                    if let Some(ttl_val) = ttl {
                        toast = toast.with_ttl(ttl_val);
                    }
                    // SAFETY: pointer valid during draw()
                    unsafe { (*ctx.toast_stack).push(toast) };
                });
                Ok(())
            },
        )?,
    )?;
    Ok(())
}

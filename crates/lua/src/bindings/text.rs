//! Fonts, text style and drawing text.

use super::*;

pub(super) fn register(lua: &Lua, g: &LuaTable) -> LuaResult<()> {
    // ---- Font / size ----
    g.set(
        "UiFont",
        lua.create_function(|_, (path, size): (String, Option<f32>)| {
            with_ctx((), |ctx| {
                let handle = resolve_font(ctx, &path);
                let lower = path.to_ascii_lowercase();
                // Teardown's bold.ttf is Lato Black (900), medium.ttf is Lato Medium (500),
                // and regular.ttf is Lato Regular (400) — all share the "Lato" family so
                // cosmic-text needs the matching Weight to pick the right face.
                let weight = if lower.contains("bold") {
                    Weight::BLACK
                } else if lower.contains("medium") {
                    Weight::MEDIUM
                } else {
                    Weight::NORMAL
                };
                // Teardown's UiFont takes stbtt pixel height (ascent - descent ≈ 1.22× em);
                // wgpu-gameui / cosmic-text takes em-size, so convert in teardown_compat mode.
                let td_scale = if ctx.teardown_compat { 0.82 } else { 1.0 };
                if let Some(top) = ctx.text_style.last_mut() {
                    top.font = handle;
                    top.weight = weight;
                    if let Some(s) = size {
                        top.size = (s * td_scale).max(4.0);
                    }
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Text style (apply to the next UiText/UiTextEllipsis) ----
    g.set(
        "UiTextAlignment",
        lua.create_function(|_, spec: String| {
            with_ctx((), |ctx| {
                let a = parse_text_align(&spec);
                if let Some(top) = ctx.text_style.last_mut() {
                    top.align = a;
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiWordWrap",
        lua.create_function(|_, width: f32| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.wrap_width = if width > 0.0 { Some(width) } else { None };
                }
            });
            Ok(())
        })?,
    )?;
    g.set(
        "UiTextLineSpacing",
        lua.create_function(|_, value: f32| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.line_spacing = Some(value);
                }
            });
            Ok(())
        })?,
    )?;
    // UiTextOutline(r,g,b,a,[thickness=0.1]) — thickness is a fraction of font
    // size (Teardown semantics), resolved to pixels at draw time.
    g.set(
        "UiTextOutline",
        lua.create_function(
            |_, (r, g, b, a, thickness): (f32, f32, f32, f32, Option<f32>)| {
                with_ctx((), |ctx| {
                    if let Some(top) = ctx.text_style.last_mut() {
                        top.outline =
                            Some((chan(r), chan(g), chan(b), chan(a), thickness.unwrap_or(0.1)));
                    }
                });
                Ok(())
            },
        )?,
    )?;
    // UiTextShadow(r,g,b,a,[distance=1.0],[blur=0.5]) — distance is the px offset
    // (applied on both axes), blur is the px softness.
    g.set(
        "UiTextShadow",
        lua.create_function(
            |_, (r, g, b, a, distance, blur): (f32, f32, f32, f32, Option<f32>, Option<f32>)| {
                with_ctx((), |ctx| {
                    if let Some(top) = ctx.text_style.last_mut() {
                        top.shadow = Some((
                            chan(r),
                            chan(g),
                            chan(b),
                            chan(a),
                            distance.unwrap_or(1.0),
                            blur.unwrap_or(0.5),
                        ));
                    }
                });
                Ok(())
            },
        )?,
    )?;

    g.set(
        "UiTextUnderline",
        lua.create_function(|_, underline: Option<bool>| {
            with_ctx((), |ctx| {
                if let Some(top) = ctx.text_style.last_mut() {
                    top.underline = underline.unwrap_or(false);
                }
            });
            Ok(())
        })?,
    )?;

    // ---- Text ----
    g.set(
        "UiGetTextSize",
        lua.create_function(|lua, text: String| {
            let (w, h) = with_ctx((0.0, 0.0), |ctx| {
                let text = if ctx.auto_translate || ctx.teardown_compat {
                    crate::hooks::translate_text(&text)
                } else {
                    text
                };
                let style = ctx.text_style.last().cloned();
                let size = style
                    .as_ref()
                    .map(|s| s.size)
                    .unwrap_or_else(|| theme_of(lua).font_size);
                let disable_wc = style.as_ref().is_some_and(|s| s.disable_wildcards);
                let wrap = style.as_ref().and_then(|s| s.wrap_width);
                let font = style.as_ref().and_then(|s| s.font.clone());
                if let Some(segs) = parse_inline_segments(&text, size, disable_wc) {
                    measure_inline_segments(ui_of(ctx).list(), &segs, size, font.as_ref(), wrap)
                } else if let Some(ref st) = style {
                    let mut block = TextBlock::new(text.as_str(), 0.0, 0.0).with_size(size);
                    if let Some(w) = wrap {
                        block = block.with_max_width(w);
                    }
                    let block = apply_text_style(block, st);
                    ui_of(ctx).list().measure_block(&block)
                } else {
                    ui_of(ctx)
                        .list()
                        .measure_text_with_font(&text, size, wrap, font.as_ref())
                }
            });
            Ok((w, h))
        })?,
    )?;
    // UiMeasureText(space, text) -> (w, h): measure at the current font/size.
    // `space` (Teardown's wrap width arg) is honored when > 0.
    g.set(
        "UiMeasureText",
        lua.create_function(|lua, (space, text): (f32, String)| {
            let (w, h) = with_ctx((0.0, 0.0), |ctx| {
                let text = if ctx.auto_translate || ctx.teardown_compat {
                    crate::hooks::translate_text(&text)
                } else {
                    text
                };
                let style = ctx.text_style.last().cloned();
                let size = style
                    .as_ref()
                    .map(|s| s.size)
                    .unwrap_or_else(|| theme_of(lua).font_size);
                let disable_wc = style.as_ref().is_some_and(|s| s.disable_wildcards);
                let font = style.as_ref().and_then(|s| s.font.clone());
                let wrap = if space > 0.0 { Some(space) } else { None };
                if let Some(segs) = parse_inline_segments(&text, size, disable_wc) {
                    measure_inline_segments(ui_of(ctx).list(), &segs, size, font.as_ref(), wrap)
                } else if let Some(ref st) = style {
                    let mut block = TextBlock::new(text.as_str(), 0.0, 0.0).with_size(size);
                    if let Some(w) = wrap {
                        block = block.with_max_width(w);
                    }
                    let block = apply_text_style(block, st);
                    ui_of(ctx).list().measure_block(&block)
                } else {
                    ui_of(ctx)
                        .list()
                        .measure_text_with_font(&text, size, wrap, font.as_ref())
                }
            });
            Ok((w, h))
        })?,
    )?;
    // UiFontHeight() -> number: line height at the current font size.
    g.set(
        "UiFontHeight",
        lua.create_function(|lua, ()| {
            Ok(with_ctx(0.0, |ctx| {
                let size = ctx
                    .text_style
                    .last()
                    .map(|s| s.size)
                    .unwrap_or_else(|| theme_of(lua).font_size);
                // Measure a representative ascender/descender sample.
                let font = ctx.text_style.last().and_then(|s| s.font.clone());
                ui_of(ctx)
                    .list()
                    .measure_text_with_font("Ag", size, None, font.as_ref())
                    .1
            }))
        })?,
    )?;
    g.set(
        "UiText",
        lua.create_function(|_, text: Option<String>| {
            let text = text.unwrap_or_default();
            let (w, h, link_id) = with_ctx((0.0, 0.0, None), |ctx| {
                let text = if ctx.auto_translate || ctx.teardown_compat {
                    crate::hooks::translate_text(&text)
                } else {
                    text
                };
                let style = ctx.text_style.last().cloned().unwrap_or_default();
                let td_compat = ctx.teardown_compat;
                let align_v = *ctx.align_v_stack.last().unwrap_or(&0);
                if is_scale_collapsed(ctx) {
                    let (tw, th) = ui_of(ctx).list().measure_text_with_font(
                        &text,
                        style.size,
                        style.wrap_width,
                        style.font.as_ref(),
                    );
                    if !td_compat {
                        ui_of(ctx).advance_cursor(th);
                    }
                    return (tw, th, None);
                }
                if let Some(segs) =
                    parse_inline_segments(&text, style.size, style.disable_wildcards)
                {
                    let (tw, th, world, local) = {
                        let ui = ui_of(ctx);
                        let (tw, th) = measure_inline_segments(
                            ui.list(),
                            &segs,
                            style.size,
                            style.font.as_ref(),
                            style.wrap_width,
                        );
                        let box_w = style.wrap_width.map(|w| w.max(tw)).unwrap_or(tw);
                        let world = ui.place_rect(box_w, th);
                        let inv = ui.list().current_transform().inverse();
                        let local = inv.transform_rect_aabb(world);
                        (tw, th, world, local)
                    };
                    let y_trim = if td_compat {
                        match align_v {
                            0 => -0.24 * style.size,
                            1 => -0.055 * style.size,
                            _ => 0.0,
                        }
                    } else {
                        0.0
                    };
                    let link_id = draw_inline_segments_at(
                        ctx,
                        &style,
                        style.size,
                        &segs,
                        local.x,
                        local.y + y_trim,
                        local.width,
                        local.height,
                        style.wrap_width,
                        true,
                    );
                    // Advance only after drawing: `local` is relative to the
                    // pre-advance transform, exactly as the plain-text path below.
                    if !td_compat {
                        ui_of(ctx).advance_cursor(th);
                    }
                    record_item_world_rect(ctx, tw, th, world);
                    (tw, th, link_id)
                } else {
                    let inv = ctx.root_transform_inv;
                    let ui = ui_of(ctx);
                    // The layout box width is the explicit UiWordWrap width if set,
                    // else the measured single-line width (so without UiWordWrap the
                    // text stays on one line and UiAlign offsets the actual glyphs).
                    let (mw, (tw, th)) = match style.wrap_width {
                        Some(wrap) => (
                            wrap.max(1.0),
                            ui.list().measure_text_with_font(
                                &text,
                                style.size,
                                Some(wrap),
                                style.font.as_ref(),
                            ),
                        ),
                        None => {
                            let m = ui.list().measure_text_with_font(
                                &text,
                                style.size,
                                None,
                                style.font.as_ref(),
                            );
                            (m.0.max(1.0), m)
                        }
                    };
                    let y_trim = if td_compat {
                        match align_v {
                            0 => -0.24 * style.size,
                            1 => -0.055 * style.size,
                            _ => 0.0,
                        }
                    } else {
                        0.0
                    };
                    let world = ui.place_rect(tw, th);
                    let mut block = TextBlock::new(text, 0.0, y_trim)
                        .with_size(style.size)
                        .with_color(255, 255, 255)
                        .with_max_width(mw);
                    if style.wrap_width.is_none() {
                        block = block.with_wrap(WrapMode::None);
                    }
                    let scaled = is_lua_scaled(ui, inv);
                    let block = apply_text_style(block, &style).with_hinting(!scaled);
                    ui.text_block(block);
                    if !td_compat {
                        ui.advance_cursor(th);
                    }
                    record_item_world_rect(ctx, tw, th, world);
                    (tw, th, None)
                }
            });
            Ok((w, h, 0.0_f32, 0.0_f32, link_id))
        })?,
    )?;
    // UiTextEllipsis(text, max_width) -> (max_width, line_height). Single-line
    // label truncated with '…' to fit `max_width` (gameui ellipsis mode). Use for
    // labels that must stay inside a fixed-width box.
    g.set(
        "UiTextEllipsis",
        lua.create_function(|_, (text, max_width): (String, f32)| {
            let (w, h) = with_ctx((0.0, 0.0), |ctx| {
                let style = ctx.text_style.last().cloned().unwrap_or_default();
                let max_w = max_width.max(1.0);
                let inv = ctx.root_transform_inv;
                let ui = ui_of(ctx);
                let (_tw, th) =
                    ui.list()
                        .measure_text_with_font(&text, style.size, None, style.font.as_ref());
                let scaled = is_lua_scaled(ui, inv);
                let block = apply_text_style(
                    TextBlock::new(text, 0.0, 0.0)
                        .with_size(style.size)
                        .with_color(255, 255, 255)
                        .with_max_width(max_w),
                    &style,
                )
                .with_ellipsis()
                .with_hinting(!scaled);
                ui.text_block(block);
                ui.advance_cursor(th);
                (max_w, th)
            });
            Ok((w, h))
        })?,
    )?;
    Ok(())
}
